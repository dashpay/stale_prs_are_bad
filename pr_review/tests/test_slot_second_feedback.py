"""Recovery after missed events, bounded provenance and uncertain publication."""

import copy
import unittest
from unittest.mock import Mock, patch

from pr_review import event, main
from pr_review.github import GitHub, GitHubError
from pr_review.policy import evaluate
from pr_review.tests.test_policy import NOW
from pr_review.tests import test_slots


class DiscoveryRecoveryTests(unittest.TestCase):
    def setUp(self):
        self.case = test_slots.SlotReconciliationTests()
        self.case.setUp()

    def test_missed_only_pr_retarget_is_discovered_without_visible_marks(self):
        case = self.case
        case.prs = {1: case.prs[1]}
        case.sync([1])
        case.prs[1].update(base='outside-policy', labels=[], body='')
        case.api.open_prs.side_effect = lambda **_scope: [
            {k: copy.deepcopy(v) for k, v in case.prs[1].items()
             if k not in {'controller_state', 'controller_comment_id', 'controller_diff', 'comments'}}]
        for selected in ([['--batch-size', '6']], [[]]):
            with self.subTest(selected=selected):
                matrix = event.discover(case.api, case.policy, 'workflow_dispatch', {}, selected)
                self.assertEqual(matrix[0]['numbers'], [1])
                case.sync(matrix[0]['numbers'])
                self.assertIsNone(case.prs[1]['controller_state']['admitted_at'])
                self.assertEqual(case.prs[1]['requested_reviewers'], [])

    def test_off_policy_history_failure_cannot_cancel_governed_build_discovery(self):
        case = self.case
        case.prs = {1: case.prs[1], 6: dict(case.prs[6], base='outside-policy', labels=['ready-for-human'])}
        case.record(1, main.state_record(case.prs[1], dict(number=1, head=case.prs[1]['head'],
                    state='waiting-build', admitted_at=None, ready_since=None), 'c' * 64), main.POINTER)
        def histories(numbers):
            if 6 in numbers:
                raise GitHubError('off-policy record unavailable')
            return {n: dict(comments=copy.deepcopy(case.prs[n]['comments']), lifecycle_at=None) for n in numbers}
        case.api.histories.side_effect = histories
        matrix = event.discover(case.api, case.policy, 'schedule', {}, [['--waiting-on-build']])
        self.assertEqual(matrix, [dict(author='alice', numbers=[1], failure_scope='bounded')])

    def test_hidden_record_discovery_is_bounded_and_missing_probes_do_not_invent_targets(self):
        case = self.case
        case.prs = {n: dict(case.ready(n)[1], base='outside-policy') for n in range(1, 40)}
        case.api.histories.return_value = {}
        case.api.histories.side_effect = None
        self.assertEqual(event.discover(case.api, case.policy, 'schedule', {}, [['--batch-size', '6']]), [])
        self.assertTrue(case.api.histories.called)
        self.assertLessEqual(sum(len(c.args[0]) for c in case.api.histories.call_args_list), 6)


class RequestHistoryRecoveryTests(unittest.TestCase):
    def response(self, nodes, previous=False, cursor=None):
        return dict(data=dict(repository=dict(pullRequest=dict(timelineItems=dict(
            nodes=nodes, pageInfo=dict(hasPreviousPage=previous, startCursor=cursor))))))

    def node(self, reviewer, actor):
        return dict(requestedReviewer=dict(login=reviewer), actor=dict(login=actor) if actor else None)

    def test_pending_request_older_than_the_first_page_recovers_its_actual_owner(self):
        for actor in ('github-actions[bot]', 'manual-writer'):
            with self.subTest(actor=actor):
                api = GitHub('dashpay/platform')
                responses = [self.response([self.node(f'other-{n}', 'manual-writer') for n in range(100)], True, 'older'),
                             self.response([self.node('Owner', actor)])]
                with patch.object(api, 'request', side_effect=responses) as request:
                    owners = api.review_requesters(1, ['owner'])
                self.assertEqual(owners['owner'], actor)
                self.assertEqual(request.call_count, 2)
                self.assertEqual(request.call_args.args[2]['variables']['before'], 'older')

    def test_unknown_newest_actor_never_inherits_an_older_automatic_request(self):
        api = GitHub('dashpay/platform')
        response = self.response([self.node('owner', 'github-actions[bot]'), self.node('owner', None)], True, 'older')
        with patch.object(api, 'request', return_value=response) as request:
            self.assertIsNone(api.review_requesters(1, ['owner'])['owner'])
        self.assertEqual(request.call_count, 1)

    def test_missing_owner_is_bounded_and_a_repeated_cursor_is_not_retried_forever(self):
        api = GitHub('dashpay/platform')
        with patch.object(api, 'request', return_value=self.response([], True, 'same')) as request:
            with self.assertRaises(GitHubError):
                api.review_requesters(1, ['owner'])
        self.assertLessEqual(request.call_count, 5)

    def test_unresolved_request_stops_after_five_valid_pages_and_does_not_invent_ownership(self):
        api = GitHub('dashpay/platform')
        responses = [self.response([self.node(f'other-{n}', 'manual-writer')], True, f'page-{n}') for n in range(5)]
        with patch.object(api, 'request', side_effect=responses) as request:
            self.assertNotIn('owner', api.review_requesters(1, ['owner']))
        self.assertEqual(request.call_count, 5)

    def test_newer_manual_request_and_partial_older_page_never_grant_automatic_ownership(self):
        api = GitHub('dashpay/platform')
        responses = [self.response([self.node('owner', 'manual-writer')], True, 'older'),
                     self.response([self.node('owner', 'github-actions[bot]'), self.node('reviewer', 'manual-writer')])]
        with patch.object(api, 'request', side_effect=responses):
            self.assertEqual(api.review_requesters(1, ['owner', 'reviewer'])['owner'], 'manual-writer')
        for partial in (self.response([None]), dict(self.response([]), errors=[dict(message='unavailable')])):
            with self.subTest(partial=partial), patch.object(api, 'request', side_effect=[
                    self.response([], True, 'older'), partial]), self.assertRaises(GitHubError):
                api.review_requesters(1, ['owner'])


class PublicationRecoveryTests(unittest.TestCase):
    def setUp(self):
        self.case = test_slots.SlotReconciliationTests()
        self.case.setUp()

    def test_an_old_automatic_request_can_release_its_reservation_without_manual_intervention(self):
        case = self.case
        case.sync(list(case.prs))
        case.prs[1]['comments'] = [c for c in case.prs[1]['comments'] if c['user'] != 'alice']
        history = RequestHistoryRecoveryTests()
        adapter = GitHub('dashpay/platform')
        responses = [history.response([history.node('reviewer', 'github-actions[bot]')] +
                                      [history.node(f'other-{n}', 'manual-writer') for n in range(99)], True, 'older'),
                     history.response([history.node('owner', 'github-actions[bot]')])]
        case.api.review_requesters.side_effect = adapter.review_requesters
        with patch.object(adapter, 'request', side_effect=responses):
            case.sync([1], '2026-09-11T14:00:00Z')
        self.assertIn(1, case.withdrawals)
        self.assertIn(6, case.invitations)

    def test_satisfied_gate_stays_green_while_failed_automatic_cleanup_keeps_its_slot(self):
        case = self.case
        case.sync(list(case.prs))
        admission = case.prs[1]['controller_state']['admitted_at']
        case.prs[1]['reviews'].append(dict(id=100, user='owner', state='APPROVED',
                                          commit_id=case.prs[1]['head'], submitted_at='2026-09-11T13:00:00Z', body=''))
        case.api.withdraw_reviewers.side_effect = GitHubError('withdrawal unavailable')
        case.sync([1], '2026-09-11T14:00:00Z')
        self.assertEqual(case.prs[1]['controller_state']['admitted_at'], admission)
        self.assertNotIn(6, case.invitations)
        statuses = [c.args[1] for c in case.api.post_status.call_args_list if c.args[0] == case.prs[1]['head']]
        self.assertEqual(statuses[-1], 'success')
        case.sync([1], '2026-09-11T15:00:00Z')
        self.assertNotIn(6, case.invitations)
        case.api.withdraw_reviewers.side_effect = case.withdraw
        case.sync([1], '2026-09-11T16:00:00Z')
        self.assertIsNone(case.prs[1]['controller_state']['admitted_at'])
        self.assertIn(6, case.invitations)

    def test_unknown_request_ownership_keeps_capacity_without_vetoing_a_manual_approval(self):
        case = self.case
        case.sync(list(case.prs))
        case.prs[1]['reviews'].append(dict(id=100, user='owner', state='APPROVED',
                                          commit_id=case.prs[1]['head'], submitted_at='2026-09-11T13:00:00Z', body=''))
        case.api.review_requesters.side_effect = None
        case.api.review_requesters.return_value = {'owner': None, 'reviewer': None}
        case.sync([1], '2026-09-11T14:00:00Z')
        self.assertNotIn(6, case.invitations)
        case.api.withdraw_reviewers.assert_not_called()
        self.assertIsNotNone(case.prs[1]['controller_state']['admitted_at'])
        self.assertEqual([c.args[1] for c in case.api.post_status.call_args_list
                          if c.args[0] == case.prs[1]['head']][-1], 'success')

    def test_retained_legacy_machine_reservation_does_not_invent_human_occupancy(self):
        case = self.case
        case.prs = {1: case.prs[1]}
        pr = case.prs[1]
        pr['author_is_bot'] = True
        pr['requested_reviewers'] = ['owner', 'reviewer']
        case.record(1, main.state_record(pr, dict(number=1, head=pr['head'], state='ready-for-human',
                    admitted_at=NOW, ready_since=NOW), 'c' * 64), main.POINTER)
        pr['reviews'].append(dict(id=100, user='owner', state='APPROVED', commit_id=pr['head'],
                                  submitted_at='2026-09-11T13:00:00Z', body=''))
        case.api.withdraw_reviewers.side_effect = GitHubError('automatic cleanup unavailable')
        with patch.object(main.push, 'write') as pushed:
            case.sync([1], '2026-09-11T14:00:00Z')
        self.assertEqual(pr['controller_state']['admitted_at'], NOW)
        row = pushed.call_args.args[3][0]
        self.assertEqual(row['state'], 'ready-to-merge')
        self.assertFalse(row['slot_occupied'])

    def test_cleanup_failure_cannot_reuse_an_approval_dismissed_before_final_publication(self):
        case = self.case
        case.sync(list(case.prs))
        pr = case.prs[1]
        pr['reviews'].append(dict(id=100, user='owner', state='APPROVED', commit_id=pr['head'],
                                  submitted_at='2026-09-11T13:00:00Z', body=''))
        def withdraw(n, reviewers):
            case.prs[n]['reviews'] = [r for r in case.prs[n]['reviews'] if r['id'] != 100]
            raise GitHubError('withdrawal unavailable while an approval was dismissed')
        case.api.withdraw_reviewers.side_effect = withdraw
        case.sync([1], '2026-09-11T14:00:00Z')
        self.assertIsNotNone(pr['controller_state']['admitted_at'])
        self.assertNotIn(6, case.invitations)
        self.assertEqual([c.args[1] for c in case.api.post_status.call_args_list if c.args[0] == pr['head']][-1], 'pending')

    def test_failed_release_reorders_displaced_holders_before_any_promotion(self):
        for fail_ten in (False, True):
            with self.subTest(fail_ten=fail_ten):
                case = test_slots.SlotReconciliationTests()
                case.setUp()
                case.prs = {n: case.ready(n)[1] for n in (1, 2, 3, 10, 20)}
                case.sync(list(case.prs))
                case.prs[4] = case.ready(4)[1]
                case.record(4, main.state_record(case.prs[4], dict(number=4, head=case.prs[4]['head'],
                            state='too-many-open-prs', admitted_at=None, ready_since='2026-09-11T13:00:00Z'), 'c' * 64), main.POINTER)
                for n in (10, 20):
                    pr = case.prs[n]
                    pr['reviews'].append(dict(id=100, user='owner', state='CHANGES_REQUESTED', commit_id=pr['head'],
                                              submitted_at='2026-09-11T13:30:00Z', body=''))
                    pr['comments'].append(dict(id=90, user='alice', body=f'/self-reviewed {pr["head"]}',
                                               created_at='2026-09-11T14:00:00Z', updated_at='2026-09-11T14:00:00Z'))
                peaks = []
                def record(*args):
                    case.record(*args)
                    peaks.append(sum(bool((p.get('controller_state') or {}).get('admitted_at')) for p in case.prs.values()))
                def withdraw(n, reviewers):
                    if n == 20 or fail_ten and n == 10:
                        raise GitHubError('withdrawal failed')
                    case.withdraw(n, reviewers)
                case.api.upsert_state.side_effect = record
                case.api.withdraw_reviewers.side_effect = withdraw
                with self.assertRaises(GitHubError):
                    case.sync(list(case.prs), '2026-09-11T15:00:00Z')
                self.assertLessEqual(max(peaks, default=5), 5)
                self.assertEqual(4 in case.invitations, not fail_ten)
                case.api.withdraw_reviewers.side_effect = case.withdraw
                case.sync(list(case.prs), '2026-09-11T16:00:00Z')
                self.assertIn(4, case.invitations)
                self.assertLessEqual(max(peaks, default=5), 5)
                self.assertEqual(case.invitations[5], 4, 'the oldest waiter is invited before restarted episodes')


class EpisodeRecoveryTests(unittest.TestCase):
    def ready(self):
        return test_slots.SlotReconciliationTests().ready(1)

    def test_confirmed_review_survives_unrelated_changes_to_an_already_observed_tied_objection(self):
        for change in ('rebase', 'title', 'commented-review', 'legacy-permission-error'):
            with self.subTest(change=change):
                case = test_slots.SlotReconciliationTests()
                case.setUp()
                case.prs = {1: case.prs[1]}
                pr = case.prs[1]
                pr['threads'] = [dict(id=10, author='owner', created_at=NOW, is_resolved=True)]
                pr['files'][0].update(content='same-content', shape='same-patch')
                case.sync([1])
                admission = pr['controller_state']['admitted_at']
                if change == 'rebase':
                    pr.update(head='0' * 40, base_sha='1' * 40)
                elif change == 'title':
                    pr['title'] += ' clarified'
                elif change == 'commented-review':
                    pr['reviews'].append(dict(id=90, user='reviewer', state='COMMENTED', commit_id=pr['head'],
                                              submitted_at='2026-09-11T13:00:00Z', body='Reading this now'))
                else:
                    case.record(1, pr['controller_state'], 'Human review is in progress.',
                                pr['controller_comment_id'], pr['controller_diff'])
                    pr['permissions']['owner'] = None
                    case.sync([1], '2026-09-11T13:00:00Z')
                    pr['permissions']['owner'] = 'write'
                pr['build'] = 'failed'
                for hour in (14, 15):
                    case.sync([1], f'2026-09-11T{hour}:00:00Z')
                    self.assertEqual(pr['controller_state']['state'], 'ready-for-human')
                    self.assertEqual(pr['controller_state']['admitted_at'], admission)
                self.assertEqual(case.withdrawals, [])
                self.assertEqual(case.invitations, [1])

    def test_invalid_bot_roster_returns_configuration_error_without_dropping_a_reservation(self):
        for invalid in (None, 42, {}, 'bot'):
            with self.subTest(invalid=invalid):
                policy, pr = self.ready()
                policy['bot_authors'] = invalid
                pr['controller_state'] = dict(head=pr['head'], state='ready-for-human', admitted_at=NOW, ready_since=NOW)
                result = evaluate(policy, pr, NOW, NOW)
                self.assertEqual((result['state'], result['admitted_at']), ('configuration-error', NOW))

    def test_an_objection_already_recorded_in_the_episode_second_does_not_end_it_again(self):
        policy, pr = self.ready()
        pr['threads'] = [dict(id=10, author='owner', created_at=NOW, is_resolved=True)]
        row = evaluate(policy, pr, NOW, NOW)
        pr['controller_state'] = main.state_record(pr, row, 'c' * 64)
        pr['build'] = 'running'
        self.assertEqual(evaluate(policy, pr, NOW, '2026-09-11T13:00:00Z')['state'], 'ready-for-human')

    def test_same_second_bot_author_and_non_writer_voices_do_not_interrupt_review(self):
        for critic in ('coderabbitai[bot]', 'alice', 'reader'):
            with self.subTest(critic=critic):
                policy, pr = self.ready()
                pr['permissions']['reader'] = 'read'
                pr['controller_state'] = main.state_record(pr, evaluate(policy, pr, NOW, NOW), 'c' * 64)
                pr['threads'] = [dict(id=10, author=critic, created_at=NOW, is_resolved=True)]
                pr['build'] = 'running'
                self.assertEqual(evaluate(policy, pr, NOW, '2026-09-11T13:00:00Z')['state'], 'ready-for-human')

    def test_repeated_configuration_errors_retain_only_a_verified_prior_episode(self):
        for prior in ('waiting-bots', 'configuration-error', 'ready-for-human'):
            with self.subTest(prior=prior):
                policy, pr = self.ready()
                pr['controller_state'] = dict(number=1, head=pr['head'], state=prior, admitted_at=NOW, ready_since=None)
                for _ in range(2):
                    pr['complete'] = False
                    error = evaluate(policy, pr, NOW, NOW)
                    pr['controller_state'] = main.state_record(pr, error, 'c' * 64)
                    self.assertEqual(pr['controller_state']['state'], prior)
                pr['complete'] = True
                pr['build'] = 'failed'
                self.assertEqual(evaluate(policy, pr, NOW, '2026-09-11T13:00:00Z')['state'],
                                 'ready-for-human' if prior == 'ready-for-human' else 'waiting-build')

    def test_unknown_observation_cannot_replace_a_verified_waits_notification_evidence(self):
        policy, pr = self.ready()
        pr['controller_state'] = main.state_record(pr, evaluate(policy, pr, NOW, NOW), 'c' * 64)
        previous = copy.deepcopy(pr['controller_state'])
        pr['reviews'].append(dict(id=90, user='reviewer', state='COMMENTED', commit_id=pr['head'],
                                  submitted_at='2026-09-11T13:00:00Z', body='Reading this now'))
        pr['complete'] = False
        error = evaluate(policy, pr, NOW, '2026-09-11T14:00:00Z')
        record = main.state_record(pr, error, 'c' * 64)
        self.assertEqual(record['evidence'], previous['evidence'])
        self.assertEqual((record['state'], record['head']), (previous['state'], previous['head']))

    def test_unknown_recovery_does_not_turn_legacy_uninvited_reservation_into_active_review(self):
        for prior, since, expected in (('waiting-bots', NOW, 'waiting-build'),
                                        ('ready-for-human', None, 'ready-for-human')):
            with self.subTest(prior=prior):
                policy, pr = self.ready()
                pr['controller_state'] = dict(number=1, head=pr['head'], state=prior, admitted_at=NOW, ready_since=since)
                pr['permissions']['owner'] = None
                error = evaluate(policy, pr, NOW, NOW)
                self.assertEqual(error['state'], 'configuration-error')
                pr['controller_state'] = main.state_record(pr, error, 'c' * 64)
                pr['permissions']['owner'] = 'write'
                pr['build'] = 'failed'
                self.assertEqual(evaluate(policy, pr, NOW, '2026-09-11T13:00:00Z')['state'], expected)


if __name__ == '__main__':
    unittest.main()
