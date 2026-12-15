import copy
import contextlib
import io
import json
import os
from pathlib import Path
import tempfile
import unittest
from unittest.mock import Mock, patch

from pr_review import main
from pr_review.policy import evaluate
from pr_review.tests.test_policy import fixture, NOW, HEAD
from pr_review.github import GitHub, GitHubError
from pr_review import event


class ReviewSlotTests(unittest.TestCase):
    def ready(self, number):
        policy, pr = fixture()
        pr["number"] = number
        head = format(number + 9, "x") * 40 if number <= 6 else format(number, '040x')
        pr["head"] = head
        for review in pr["reviews"]:
            review["commit_id"] = head
            review["body"] = review["body"].replace(HEAD, head)
        pr["comments"][0]["body"] = pr["comments"][0]["body"].replace(HEAD, head)
        pr["author"] = "alice"
        pr["comments"][0]["user"] = "alice"
        return policy, pr

    def rows(self, prs):
        policy, _ = self.ready(1)
        return main.evaluate_snapshots(policy, prs, prs, prs, NOW)

    def test_five_awaiting_self_review_do_not_park_the_only_ready_pr(self):
        prs = [self.ready(n)[1] for n in range(1, 7)]
        for pr in prs[:5]:
            pr["comments"] = []
        rows = self.rows(prs)
        self.assertEqual(rows[-1]["state"], "ready-for-human")
        self.assertEqual(rows[-1]["reviewers"], ["owner", "reviewer"])
        self.assertEqual([r["admitted_at"] for r in rows[:5]], [None] * 5)
        self.assertTrue(all(next(i for i in r["checklist"] if i["item"] == "slot")["done"] for r in rows[:5]))

    def test_queue_starts_at_eligibility_and_review_clock_at_admission(self):
        prs = [self.ready(n)[1] for n in range(1, 7)]
        rows = self.rows(prs)
        self.assertEqual([r["state"] for r in rows], ["ready-for-human"] * 5 + ["too-many-open-prs"])
        self.assertEqual(rows[-1]["ready_since"], NOW)
        self.assertIsNone(rows[-1]["admitted_at"])

    def test_initial_red_build_is_not_a_slot_warning(self):
        policy, pr = self.ready(6)
        pr["build"] = "failed"
        row = evaluate(policy, pr, None, NOW)
        self.assertEqual(row["state"], "waiting-build")
        self.assertTrue(next(i for i in row["checklist"] if i["item"] == "slot")["done"])

    def test_same_head_author_response_cannot_reuse_an_ended_review_episode(self):
        policy, pr = self.ready(1)
        pr["ready_published"] = True
        pr["controller_state"] = {"state": "waiting-author", "head": HEAD, "admitted_at": None, "ready_since": None}
        pr["build"] = "failed"
        self.assertEqual(evaluate(policy, pr, NOW, NOW)["state"], "waiting-build")

    def test_return_to_author_withdraws_even_multi_area_automatic_requests(self):
        policy, pr = self.ready(1)
        pr["comments"] = []
        pr["requested_reviewers"] = ["owner", "reviewer"]
        row = evaluate(policy, pr, NOW, NOW)
        self.assertEqual(main.stale_requests(pr, row), ["owner", "reviewer"])

    def test_fifo_uses_observed_eligibility_not_creation_order(self):
        prs = [self.ready(n)[1] for n in range(1, 7)]
        for pr in prs:
            pr['controller_state'] = dict(state='too-many-open-prs', head=pr['head'], admitted_at=None,
                                          ready_since='2026-09-11T10:00:00Z' if pr['number'] == 6 else NOW)
        rows = self.rows(prs)
        self.assertIsNotNone(rows[-1]['admitted_at'])
        self.assertEqual(rows[4]['state'], 'too-many-open-prs')

    def test_unread_peer_keeps_its_reservation(self):
        prs = [self.ready(n)[1] for n in range(1, 7)]
        for pr in prs[:5]:
            pr['controller_state'] = dict(state='ready-for-human', head=pr['head'], admitted_at=NOW, ready_since=NOW)
        policy, _ = self.ready(1)
        rows = main.evaluate_snapshots(policy, prs, prs, prs[1:], NOW)
        self.assertEqual(rows[-1]['state'], 'too-many-open-prs')

    def test_machine_authors_hold_no_slots(self):
        policy, pr = self.ready(1)
        pr.update(author='dependabot[bot]', author_is_bot=True)
        rows = main.evaluate_snapshots(policy, [pr], [pr], [pr], NOW)
        self.assertEqual(rows[0]['state'], 'ready-for-human')
        self.assertIsNone(rows[0]['admitted_at'])
        self.assertFalse(rows[0]['slot_occupied'])
        report = main.render_report(rows, '2026-09-12T12:00:00Z')
        self.assertIn('1d 0h', report)

    def test_manual_last_approval_passes_even_when_all_slots_are_taken(self):
        prs = [self.ready(n)[1] for n in range(1, 7)]
        prs[-1]['reviews'].append(dict(id=100, user='owner', state='APPROVED', commit_id=prs[-1]['head'],
                                       submitted_at=NOW, body=''))
        row = self.rows(prs)[-1]
        self.assertEqual((row['state'], row['status'], row['admitted_at']), ('ready-to-merge', 'success', None))

    def test_repository_queues_are_independent(self):
        prs = [self.ready(n)[1] for n in range(1, 7)]
        policy, _ = self.ready(1)
        self.rows(prs)
        policy['repository'] = 'dashpay/rust-dashcore'
        rows = main.evaluate_snapshots(policy, prs[-1:], prs[-1:], prs[-1:], NOW)
        self.assertEqual(rows[0]['state'], 'ready-for-human')

    def test_discovery_canonicalizes_and_freezes_multi_pr_check_targets(self):
        api = Mock()
        api.pull.side_effect = lambda n: dict(self.ready(n)[1], author='ALICE' if n == 1 else 'Bob')
        policy, _ = self.ready(1)
        check = {'check_run': {'name': 'Manki', 'app': {'slug': 'manki-review'},
                              'pull_requests': [{'number': 1}, {'number': 2}, {'number': 1}]}}
        self.assertEqual(event.discover(api, policy, 'check_run', check),
                         [{'author': 'alice', 'numbers': [1], 'failure_scope': 'event'}, {'author': 'bob', 'numbers': [2], 'failure_scope': 'event'}])
        self.assertEqual(event.discover(api, policy, 'check_run', dict(check_run=dict(check['check_run'], pull_requests=[]))), [])

    def test_full_discovery_refuses_matrix_overflow_before_writers(self):
        api = Mock()
        api.open_prs.return_value = [dict(self.ready(n)[1], author=f'author-{n}') for n in range(1, 258)]
        policy, _ = self.ready(1)
        with patch.dict(os.environ, {'PR_REVIEW_SCOPE': 'all'}), self.assertRaisesRegex(ValueError, 'matrix exceeds'):
            event.discover(api, policy, 'workflow_dispatch', {})

    def test_discovery_keeps_marked_retargeted_prs_in_the_cleanup_rotation(self):
        policy, pr = self.ready(1)
        pr.update(base='outside-policy', labels=['ready-for-human'])
        api = Mock()
        api.open_prs.return_value = [pr]
        self.assertEqual(event.discover(api, policy, 'schedule', {'schedule': event.SWEEP_CRON}),
                         [dict(author='alice', numbers=[1], failure_scope='bounded')])

    def test_partial_history_does_not_confirm_absence(self):
        policy, pr = self.ready(1)
        api = Mock()
        api.histories.return_value = {}
        with self.assertRaisesRegex(GitHubError, 'unavailable'):
            main.load_histories(api, [pr])

    def test_frozen_writer_history_failure_retains_the_originating_failure_scope(self):
        policy, pr = self.ready(1)
        sibling = dict(pr, number=2, head='b' * 40)
        api = Mock()
        api.open_prs.return_value = [pr, sibling]
        api.pull.side_effect = lambda n: {1: pr, 2: sibling}[n]
        api.histories.side_effect = GitHubError('unavailable')
        with self.assertRaises(GitHubError):
            main.collect(api, policy, apply=True, author='alice', numbers=[1])
        self.assertEqual([c.args[0] for c in api.post_status.call_args_list], [pr['head']])
        api.post_status.reset_mock()
        with self.assertRaises(GitHubError):
            main.collect(api, policy, apply=True, author='alice', numbers=[1], failure_scope='bounded')
        api.post_status.assert_not_called()
        api.open_prs.return_value += [dict(sibling, number=3, author='bob')]
        with self.assertRaises(GitHubError):
            main.collect(api, policy, apply=True, author='alice', numbers=[1, 2], failure_scope='all')
        self.assertEqual([c.args[0] for c in api.post_status.call_args_list], [pr['head']])

    def test_unknown_draft_holder_is_reserved_until_request_cleanup_is_observed(self):
        prs = [self.ready(n)[1] for n in range(1, 7)]
        for pr in prs[:5]:
            pr['controller_state'] = dict(state='ready-for-human', head=pr['head'], admitted_at=NOW, ready_since=NOW)
        prs[0]['draft'] = True
        policy, _ = self.ready(1)
        rows = main.evaluate_snapshots(policy, prs, prs, prs[1:], NOW)
        self.assertEqual(rows[-1]['state'], 'too-many-open-prs')


class SlotReconciliationTests(unittest.TestCase):
    """Durable records and requests across whole serialized author runs."""

    ready = ReviewSlotTests.ready

    def setUp(self):
        self.policy, _ = self.ready(1)
        self.prs = {n: self.ready(n)[1] for n in range(1, 7)}
        self.api = Mock()
        self.invitations = []
        self.withdrawals = []
        self.api.open_prs.side_effect = lambda **_scope: copy.deepcopy([p for p in self.prs.values() if p['state'] == 'open'])
        self.api.pull.side_effect = lambda n: copy.deepcopy(self.prs[n])
        self.api.snapshot.side_effect = lambda n, policy, history=None: copy.deepcopy(self.prs[n])
        self.api.histories.side_effect = lambda ns: {n: dict(comments=copy.deepcopy(self.prs[n]['comments']), lifecycle_at=None) for n in ns}
        self.api.review_requesters.side_effect = lambda n, requested=None: {r.lower(): 'github-actions[bot]' for r in self.prs[n]['requested_reviewers']}
        self.api.state_comment_body.side_effect = GitHub.state_comment_body
        self.api.upsert_state.side_effect = self.record
        self.api.set_state_label.side_effect = lambda n, state, labels: self.prs[n].update(labels=[main.LABEL_FOR_STATE[state]] if state in main.LABEL_FOR_STATE else [])
        self.api.set_checklist.side_effect = lambda n, block: self.prs[n].update(body=block)
        self.api.request_reviewers.side_effect = self.invite
        self.api.withdraw_reviewers.side_effect = self.withdraw

    def record(self, n, state, text, comment_id=None, diff=None):
        pr = self.prs[n]
        comment_id = comment_id or 1000 + n
        comment = dict(id=comment_id, user='github-actions[bot]', body=GitHub.state_comment_body(state, text, diff),
                       created_at=NOW, updated_at=NOW)
        pr['comments'] = [c for c in pr['comments'] if c['id'] != comment_id] + [comment]
        pr.update(controller_state=copy.deepcopy(state), controller_comment_id=comment_id, controller_diff=diff)

    def invite(self, n, reviewers):
        self.invitations.append(n)
        self.prs[n]['requested_reviewers'] += reviewers

    def withdraw(self, n, reviewers):
        self.withdrawals.append(n)
        self.prs[n]['requested_reviewers'] = [r for r in self.prs[n]['requested_reviewers'] if r not in reviewers]

    def sync(self, numbers, now=NOW):
        with tempfile.TemporaryDirectory() as directory:
            root = Path(directory)
            (root / 'repositories.json').write_text(json.dumps({'version': 1, 'repositories': [dict(repository='dashpay/platform', policy='platform.json', mode='preview')]}))
            (root / 'platform.json').write_text(json.dumps(self.policy))
            env = dict(GITHUB_ACTIONS='true', GITHUB_REPOSITORY='dashpay/platform', PR_REVIEW_AUTOMATION_ENABLED='true',
                       PR_REVIEW_SERIALIZED_AUTHOR='alice', RUNNER_TEMP='')
            with patch.dict(os.environ, env), patch.object(main, 'GitHub', return_value=self.api, state_comment_body=GitHub.state_comment_body), \
                    patch.object(main, 'utc_now', return_value=now), patch.object(main.telemetry, 'fetch', return_value=None), \
                    contextlib.redirect_stdout(io.StringIO()), contextlib.redirect_stderr(io.StringIO()):
                return main.run(['sync', '--repo', 'dashpay/platform', '--author', 'alice', '--numbers', json.dumps(numbers),
                                 '--apply', '--policies-root', directory])

    def test_six_ready_release_promotes_and_replay_does_not_invite_again(self):
        self.sync(list(self.prs))
        self.assertEqual(self.invitations, [1, 2, 3, 4, 5])
        self.prs[1]['comments'] = [c for c in self.prs[1]['comments'] if c['user'] != 'alice']
        self.sync([1], '2026-09-11T13:00:00Z')
        self.assertEqual(self.withdrawals, [1])
        self.assertEqual(self.invitations, [1, 2, 3, 4, 5, 6])
        self.assertEqual(self.prs[6]['controller_state']['ready_since'], NOW)
        self.assertEqual(self.prs[6]['controller_state']['admitted_at'], '2026-09-11T13:00:00Z')
        self.sync([1], '2026-09-11T14:00:00Z')
        self.assertEqual(self.invitations, [1, 2, 3, 4, 5, 6])

    def finish_with_slot_release(self, target, interrupted, announce):
        pr = self.prs[target]
        self.prs[1].update(draft=True, lifecycle_at='2026-09-11T13:00:00Z')
        self.api.upsert_state.reset_mock()
        self.api.post_status.reset_mock()

        def checked_record(*args):
            self.record(*args)
            self.assertLessEqual(sum(bool((p.get('controller_state') or {}).get('admitted_at'))
                                     for p in self.prs.values()), 5)

        self.api.upsert_state.side_effect = checked_record
        if interrupted:
            def status(head, verdict, text):
                if head == pr['head'] and verdict == 'success':
                    raise InterruptedError('final status response lost after the durable record')
            self.api.post_status.side_effect = status
            with self.assertRaises(InterruptedError):
                self.sync([1, target], '2026-09-11T14:00:00Z')
        else:
            self.sync([1, target], '2026-09-11T14:00:00Z')
        self.assertEqual(pr['controller_state']['state'], 'ready-to-merge')
        self.assertIsNone(pr['controller_state']['admitted_at'])
        self.api.post_status.side_effect = None
        replay_from = len(self.api.post_status.call_args_list)
        writes_before_replay = [c for c in self.api.upsert_state.call_args_list if c.args[0] == target]
        for hour in (15, 16):
            self.sync([target], f'2026-09-11T{hour}:00:00Z')
        notifications = [c for c in self.api.upsert_state.call_args_list
                         if c.args[0] == target and c.args[3] is None and 'state=ready-to-merge' in c.args[2]]
        self.assertEqual(len(notifications), int(announce))
        self.assertEqual([c for c in self.api.upsert_state.call_args_list if c.args[0] == target], writes_before_replay)
        self.assertIn(1, self.withdrawals)
        self.assertIn(7, self.invitations)
        replay_statuses = [c.args[1] for c in self.api.post_status.call_args_list[replay_from:] if c.args[0] == pr['head']]
        self.assertTrue(replay_statuses)
        self.assertEqual(replay_statuses[-1], 'success')

    def test_approval_only_is_quiet_when_slots_release_even_if_final_status_is_interrupted(self):
        for target in (2, 6):
            for interrupted in (False, True):
                with self.subTest(target=target, interrupted=interrupted):
                    self.setUp()
                    self.prs[7] = self.ready(7)[1]
                    self.prs[target]['head_seen_at'] = '2026-09-11T09:00:00Z'
                    self.sync(list(self.prs))
                    pr = self.prs[target]
                    self.assertEqual(pr['controller_state']['state'],
                                     'ready-for-human' if target == 2 else 'too-many-open-prs')
                    pr['reviews'].append(dict(id=100, user='owner', state='APPROVED', commit_id=pr['head'],
                                              submitted_at='2026-09-11T13:00:00Z', body=''))
                    self.finish_with_slot_release(target, interrupted, announce=False)

    def test_ci_waiver_and_simultaneous_completion_announce_once_with_slot_release(self):
        for target in (2, 6):
            for event in ('ci', 'waiver', 'approval-and-ci'):
                for interrupted in (False, True):
                    with self.subTest(target=target, event=event, interrupted=interrupted):
                        self.setUp()
                        self.prs[7] = self.ready(7)[1]
                        self.prs[target]['head_seen_at'] = '2026-09-11T09:00:00Z'
                        self.sync(list(self.prs))
                        pr = self.prs[target]
                        if event == 'waiver':
                            pr['reviews'] = [r for r in pr['reviews'] if r['user'] != 'coderabbitai[bot]']
                        else:
                            pr['build'] = 'running'
                        approval = dict(id=100, user='owner', state='APPROVED', commit_id=pr['head'],
                                        submitted_at='2026-09-11T12:30:00Z', body='')
                        if event != 'approval-and-ci':
                            pr['reviews'].append(approval)
                        self.sync([target], '2026-09-11T13:00:00Z')
                        if event == 'waiver':
                            pr['comments'].append(dict(id=90, user='owner', body='/skip-bots',
                                                       created_at='2026-09-11T13:30:00Z', updated_at='2026-09-11T13:30:00Z'))
                        else:
                            pr['build'] = 'green'
                        if event == 'approval-and-ci':
                            pr['reviews'].append(approval)
                        self.finish_with_slot_release(target, interrupted, announce=True)

    def test_failed_withdrawal_holds_reservation_until_recovery(self):
        self.sync(list(self.prs))
        self.prs[1]['comments'] = [c for c in self.prs[1]['comments'] if c['user'] != 'alice']
        self.api.withdraw_reviewers.side_effect = GitHubError('temporary failure')
        with self.assertRaises(GitHubError):
            self.sync([1])
        self.assertIsNotNone(self.prs[1]['controller_state']['admitted_at'])
        self.assertNotIn(6, self.invitations)
        self.api.withdraw_reviewers.side_effect = self.withdraw
        self.sync([1])
        self.assertIn(6, self.invitations)

    def test_manual_requests_survive_release(self):
        self.sync(list(self.prs))
        self.api.review_requesters.side_effect = lambda n, requested=None: {r.lower(): 'human' for r in self.prs[n]['requested_reviewers']}
        self.prs[1]['comments'] = [c for c in self.prs[1]['comments'] if c['user'] != 'alice']
        self.sync([1])
        self.assertEqual(self.prs[1]['requested_reviewers'], ['owner', 'reviewer'])
        self.assertIn(6, self.invitations)

    def test_restart_after_reservation_retries_only_missing_invitation(self):
        self.api.request_reviewers.side_effect = GitHubError('request failed after reservation')
        self.sync(list(self.prs))
        self.assertTrue(all(self.prs[n]['controller_state']['admitted_at'] for n in range(1, 6)))
        self.api.request_reviewers.side_effect = self.invite
        self.sync([1])
        self.assertEqual(self.invitations, [1, 2, 3, 4, 5])

    def test_build_turning_red_before_first_invitation_does_not_admit(self):
        calls = 0
        def snapshot(n, policy, history=None):
            nonlocal calls
            calls += 1
            pr = copy.deepcopy(self.prs[n])
            if calls > 1:
                pr['build'] = 'failed'
            return pr
        self.prs = {1: self.prs[1]}
        self.api.snapshot.side_effect = snapshot
        self.sync([1])
        self.assertEqual(self.invitations, [])

    def test_same_head_response_after_release_requires_green_and_rejoins_tail(self):
        self.sync(list(self.prs))
        pr = self.prs[1]
        pr['reviews'].append(dict(id=100, user='owner', state='CHANGES_REQUESTED', commit_id=pr['head'],
                                  submitted_at='2026-09-11T12:30:00Z', body=''))
        self.sync([1], '2026-09-11T13:00:00Z')
        self.assertIsNone(pr['controller_state']['admitted_at'])
        pr['build'] = 'failed'
        pr['ready_published'] = True
        pr['comments'].append(dict(id=50, user='alice', body=f'/self-reviewed {pr["head"]}',
                                   created_at='2026-09-11T14:00:00Z', updated_at='2026-09-11T14:00:00Z'))
        self.sync([1], '2026-09-11T14:00:00Z')
        self.assertEqual(pr['controller_state']['state'], 'waiting-build')
        self.assertIsNone(pr['controller_state']['ready_since'])
        pr['build'] = 'green'
        self.sync([1], '2026-09-11T15:00:00Z')
        self.assertEqual(pr['controller_state']['state'], 'too-many-open-prs')
        self.assertEqual(pr['controller_state']['ready_since'], '2026-09-11T15:00:00Z')

    def test_unknown_request_provenance_cannot_release_a_reservation(self):
        self.sync(list(self.prs))
        self.prs[1]['comments'] = [c for c in self.prs[1]['comments'] if c['user'] != 'alice']
        self.api.review_requesters.return_value = {}
        self.api.review_requesters.side_effect = None
        with self.assertRaises(GitHubError):
            self.sync([1])
        self.assertNotIn(6, self.invitations)

    def test_two_events_with_four_existing_holders_never_invite_six(self):
        self.sync([1, 2, 3, 4])
        self.sync([6])
        self.sync([5])
        self.assertEqual(self.invitations, [1, 2, 3, 4, 6])
        self.assertEqual(self.prs[5]['controller_state']['state'], 'too-many-open-prs')
        self.sync([1])
        self.assertEqual(self.invitations, [1, 2, 3, 4, 6])

    def test_temporary_access_failure_does_not_end_review_during_ci_rerun(self):
        self.sync(list(self.prs))
        pr = self.prs[1]
        pr['permissions']['owner'] = None
        self.sync([1], '2026-09-11T13:00:00Z')
        self.assertEqual(pr['controller_state']['state'], 'ready-for-human')
        self.assertEqual([c.args[1] for c in self.api.post_status.call_args_list if c.args[0] == pr['head']][-1], 'error')
        self.assertIsNotNone(pr['controller_state']['admitted_at'])
        pr['permissions']['owner'] = 'write'
        pr['build'] = 'running'
        self.sync([1], '2026-09-11T14:00:00Z')
        self.assertEqual(pr['controller_state']['state'], 'ready-for-human')
        self.assertEqual(pr['controller_state']['ready_since'], NOW)
        self.assertNotIn(1, self.withdrawals)

    def test_failed_draft_withdrawal_keeps_the_old_reservation(self):
        self.sync(list(self.prs))
        self.prs[1].update(draft=True, lifecycle_at='2026-09-11T13:00:00Z')
        self.api.withdraw_reviewers.side_effect = GitHubError('temporary failure')
        with self.assertRaises(GitHubError):
            self.sync([1], '2026-09-11T14:00:00Z')
        self.assertNotIn(6, self.invitations)
        self.assertIsNotNone(self.prs[1]['controller_state']['admitted_at'])

    def test_null_request_actor_is_unknown_ownership(self):
        self.sync(list(self.prs))
        self.prs[1]['comments'] = [c for c in self.prs[1]['comments'] if c['user'] != 'alice']
        self.api.review_requesters.side_effect = lambda n, requested=None: {r.lower(): None for r in self.prs[n]['requested_reviewers']}
        with self.assertRaises(GitHubError):
            self.sync([1])
        self.assertNotIn(6, self.invitations)

    def test_initial_build_is_reloaded_through_the_real_adapter_cache(self):
        self.prs = {1: self.prs[1]}
        adapter = GitHub('dashpay/platform')
        state = ['SUCCESS']
        def query(method, path, payload=None):
            contexts = dict(totalCount=1, pageInfo=dict(hasNextPage=False, endCursor=None), nodes=[
                dict(__typename='StatusContext', context='ci', state=state[0], createdAt=NOW)])
            commit = dict(oid=self.prs[1]['head'], statusCheckRollup=dict(contexts=contexts))
            return dict(data=dict(repository=dict(pullRequest=dict(commits=dict(nodes=[dict(commit=commit)])))))
        adapter.request = Mock(side_effect=query)
        self.api.forget_cached_access.side_effect = adapter.forget_cached_access
        def snapshot(n, policy, history=None):
            pr = copy.deepcopy(self.prs[n])
            pr['build'] = adapter.build_state(n, pr['head'])
            state[0] = 'FAILURE'
            return pr
        self.api.snapshot.side_effect = snapshot
        self.sync([1])
        self.assertEqual(self.invitations, [])

    def test_retry_after_durable_green_reservation_keeps_the_active_episode_during_ci_rerun(self):
        self.prs = {1: self.prs[1]}
        self.api.request_reviewers.side_effect = GitHubError('request failed after reservation')
        self.sync([1])
        reserved = copy.deepcopy(self.prs[1]['controller_state'])
        self.assertEqual(reserved['state'], 'ready-for-human')
        self.prs[1]['build'] = 'running'
        self.api.request_reviewers.side_effect = self.invite
        self.sync([1], '2026-09-11T13:00:00Z')
        self.assertEqual(self.invitations, [1])
        self.assertEqual(self.prs[1]['controller_state']['admitted_at'], reserved['admitted_at'])

    def test_ungoverned_peer_does_not_deadlock_invitation_or_merge_success(self):
        self.prs[6]['base'] = 'outside-policy'
        self.sync([1])
        self.assertEqual(self.invitations, [1])
        pr = self.prs[1]
        pr['reviews'].append(dict(id=100, user='owner', state='APPROVED', commit_id=pr['head'], submitted_at=NOW, body=''))
        self.sync([1])
        self.assertEqual(self.api.post_status.call_args.args[1], 'success')

    def test_delayed_objection_and_response_still_end_the_review_episode(self):
        self.sync(list(self.prs))
        pr = self.prs[1]
        pr['reviews'].append(dict(id=100, user='owner', state='CHANGES_REQUESTED', commit_id=pr['head'],
                                  submitted_at='2026-09-11T12:30:00Z', body=''))
        pr['comments'].append(dict(id=50, user='alice', body=f'/self-reviewed {pr["head"]}',
                                   created_at='2026-09-11T13:00:00Z', updated_at='2026-09-11T13:00:00Z'))
        pr['build'] = 'failed'
        self.sync([1], '2026-09-11T14:00:00Z')
        self.assertEqual(pr['controller_state']['state'], 'waiting-build')
        self.assertIsNone(pr['controller_state']['admitted_at'])
        self.assertIn(6, self.invitations)
        pr['build'] = 'green'
        self.sync([1], '2026-09-11T15:00:00Z')
        self.assertEqual(pr['controller_state']['state'], 'too-many-open-prs')
        self.assertEqual(pr['controller_state']['ready_since'], '2026-09-11T15:00:00Z')

    def test_legacy_inventory_repairs_in_bounded_batches_after_a_failed_read(self):
        self.prs = {n: self.ready(n)[1] for n in range(1, 18)}
        for n, pr in self.prs.items():
            if n == 17:
                continue
            pr['comments'] = []
            state = main.state_record(pr, dict(number=n, head=pr['head'], state='waiting-self-review',
                                              admitted_at=NOW, ready_since=None), 'c' * 64)
            self.record(n, state, main.POINTER)
        def snapshot(n, policy, history=None):
            if n == 2:
                raise GitHubError('temporary read failure')
            return copy.deepcopy(self.prs[n])
        self.api.snapshot.side_effect = snapshot
        self.sync([17])
        self.assertEqual(self.api.snapshot.call_count, 13)
        self.assertEqual(self.invitations, [])
        self.api.snapshot.side_effect = lambda n, policy, history=None: copy.deepcopy(self.prs[n])
        self.sync([17], '2026-09-11T13:00:00Z')
        self.assertEqual(self.invitations, [17])
        self.assertTrue(all(self.prs[n]['controller_state']['admitted_at'] is None for n in range(1, 17)))
        self.sync([17], '2026-09-11T14:00:00Z')
        self.assertEqual(self.invitations, [17])

    def test_frozen_event_invalid_policy_revokes_only_its_current_head(self):
        self.policy['unknown_future_field'] = True
        with self.assertRaises(ValueError):
            self.sync([1])
        errors = [c.args[0] for c in self.api.post_status.call_args_list if c.args[1] == 'error']
        self.assertEqual(errors, [self.prs[1]['head']])


if __name__ == "__main__":
    unittest.main()
