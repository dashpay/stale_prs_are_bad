import contextlib
import copy
import json
import os
from pathlib import Path
import tempfile
import io
import unittest
from unittest.mock import Mock, patch

from pr_review import main
from pr_review.github import GitHubError
from pr_review.policy import NUDGE_MARKER, evaluate, nudged_at
from pr_review.tests.test_policy import HEAD, fixture, NOW, platform_policy


@contextlib.contextmanager
def broken_policies_root(policy=None):
    with tempfile.TemporaryDirectory() as directory:
        root = Path(directory)
        (root / 'repositories.json').write_text(json.dumps({'version': 1, 'repositories': [
            {'repository': 'dashpay/platform', 'policy': 'platform.json', 'mode': 'preview'}]}))
        (root / 'platform.json').write_text(json.dumps(policy) if policy is not None else '{broken json')
        yield str(root)


class PublicationTests(unittest.TestCase):
    def setUp(self):
        self.pr = {'number': 1, 'author': 'alice', 'head': 'a' * 40,
                   'base': 'v4.2-dev', 'base_sha': 'b' * 40, 'state': 'open',
                   'draft': False, 'labels': [], 'requested_reviewers': [],
                   'controller_comment_id': None, 'reviews': [], 'comments': [],'created_at':NOW,
                   'lifecycle_at': None, 'build': 'green', 'body': ''}
        self.result = {'number': 1, 'head': 'a' * 40, 'author': 'alice',
                       'state': 'ready-to-merge', 'status': 'success',
                       'blockers': [], 'reviewers': [], 'areas': ['core'],
                       'admitted_at': '2026-09-11T00:00:00Z', 'ready_since': None}
        self.api = Mock()
        self.api.state_comment_body.side_effect = main.GitHub.state_comment_body
        self.api.snapshot.return_value = copy.deepcopy(self.pr)
        self.api.open_prs.return_value = [copy.deepcopy(self.pr)]
        self.api.pull.return_value = copy.deepcopy(self.pr)
        self.api.comments.return_value = []
        self.api.activity.return_value = None
        # One query answers the admission evidence for every candidate.
        self.api.histories.side_effect = lambda numbers: {
            number: {'comments': [], 'lifecycle_at': None} for number in numbers}
        self.policy, _ = fixture()
        self.pr['created_at'] = NOW

    def wrote_status_after(self, name):
        names = [call[0] for call in self.api.mock_calls]
        return 'post_status' in names[names.index(name) + 1:]

    def test_preview_never_mutates_github(self):
        main.publish(self.api, {}, self.pr, self.result, [self.pr], apply=False)
        self.assertEqual(self.api.mock_calls, [])

    def test_review_change_during_publication_cannot_publish_success(self):
        changed = copy.deepcopy(self.pr)
        changed['reviews'] = [{'id': 2, 'state': 'CHANGES_REQUESTED'}]
        self.api.snapshot.side_effect = [copy.deepcopy(self.pr), changed]
        with patch.object(main, 'fingerprint', side_effect=lambda p: repr(p['reviews'])):
            with patch.object(main, 'evaluate', return_value=self.result):
                main.publish(self.api, self.policy, self.pr, self.result, [self.pr], apply=True)
        states = [c.args[1] for c in self.api.post_status.call_args_list]
        self.assertNotIn('success', states)

    def test_new_head_aborts_before_any_mutation(self):
        self.api.pull.return_value['head'] = 'c' * 40
        main.publish(self.api, {}, self.pr, self.result, [self.pr], apply=True)
        self.api.post_status.assert_not_called()
        self.api.upsert_state.assert_not_called()

    def test_user_report_includes_pending_author_work_and_review_requests(self):
        rows = [dict(self.result, state='waiting-bots', title='Owned PR', url='u'),
                dict(self.result, number=2, author='bob', state='ready-for-human', reviewers=['alice'], title='Review PR', url='v')]
        text = main.render_report(rows, '2026-09-11T00:00:00Z', user='alice')
        self.assertIn('Owned PR', text)
        self.assertIn('Review PR', text)
        self.assertIn('waiting-bots', text)

    def test_user_report_names_the_areas_the_user_is_asked_for(self):
        row = dict(self.result, number=2, author='bob', state='ready-for-human', reviewers=['alice', 'carol'],
                   title='Review PR', url='v',
                   approvals=[{'area': 'core', 'files': [], 'approvers': ['alice', 'carol'], 'approved_by': [],
                               'owned': False}])
        text = main.render_report([row], '2026-09-11T00:00:00Z', user='alice')
        self.assertIn('needs `core`: alice or carol; your part: `core` (you or carol)', text)

    def test_foreign_controller_history_is_rejected(self):
        state = {'number':2, 'admitted_at':NOW}
        with patch.object(main, 'parse_controller_state', return_value=(state,7)):
            with self.assertRaises(main.GitHubError):
                main.collect(self.api,self.policy)

    def test_unreadable_history_revokes_every_known_head_only_in_apply(self):
        # Admission is decided from every candidate's history, so a history
        # that cannot be read leaves no pull request's slot knowable.
        self.api.histories.side_effect = main.GitHubError('missing history')
        with self.assertRaises(main.GitHubError):
            main.collect(self.api,self.policy,apply=True)
        self.assertEqual(self.api.post_status.call_args.args[1], 'error')
        self.api.post_status.reset_mock()
        with self.assertRaises(main.GitHubError):
            main.collect(self.api,self.policy)
        self.api.post_status.assert_not_called()

    def test_unreadable_evidence_marks_only_the_pull_request_it_belongs_to(self):
        # One rate-limited read used to mark everything selected an error —
        # and a full pass selects everything open. Admission is already
        # decided by then; the one pull request says so, the rest proceed.
        other = dict(self.pr, number=2, head='b' * 40)
        self.api.open_prs.return_value = [self.pr, other]
        self.api.pull.side_effect = lambda n: {1: self.pr, 2: other}[n]
        good = dict(self.pr, number=2, head='b' * 40)
        self.api.snapshot.side_effect = lambda n, policy, history=None: (
            good if n == 2 else (_ for _ in ()).throw(main.GitHubError('rate limited')))
        prs, candidates, snapshots = main.collect(self.api, self.policy, apply=True)
        self.assertEqual([s['number'] for s in snapshots], [2], 'the readable one is reconciled')
        errors = [c for c in self.api.post_status.call_args_list if c.args[1] == 'error']
        self.assertEqual([c.args[0] for c in errors], [self.pr['head']], 'only the unreadable head')

    def unreadable_queue(self):
        """Two authors' pull requests on their own heads, and a listing GitHub
        answers while the history query every one of them shares times out."""
        prs = [dict(self.pr, number=n, author=author, head=head)
               for n, author, head in ((1, 'alice', 'a' * 40), (2, 'alice', 'b' * 40), (3, 'bob', 'c' * 40))]
        self.api.open_prs.return_value = prs
        self.api.pull.side_effect = lambda n: copy.deepcopy(next(p for p in prs if p['number'] == n))
        self.api.histories.side_effect = GitHubError('HTTP 504: Gateway Timeout (https://api.github.com/graphql)')
        return prs

    def test_an_unreadable_history_in_a_sweep_or_build_scan_writes_no_status(self):
        # A sweep or a build scan picks its pull requests by the clock or by
        # their record, not because any of them changed. When a read the
        # whole selection depends on fails, the work did not happen, and no
        # pull request is known to carry a stale status. Marking everything
        # it selected would turn one timed-out query into a repository of red
        # heads, each unmergeable until the rotation reached it. The job
        # still fails: that is the diagnostic.
        self.unreadable_queue()
        for selection in ({'batch_size': 6}, {'waiting_on_build': True}):
            with self.subTest(**selection):
                self.api.post_status.reset_mock()
                with self.assertRaises(GitHubError):
                    main.collect(self.api, self.policy, apply=True, reconcile_author=True, **selection)
                self.api.post_status.assert_not_called()
        with self.subTest('the build scan asks a head with no record for its last status, and cannot'):
            self.api.post_status.reset_mock()
            self.api.histories.side_effect = lambda numbers: {
                number: {'comments': [], 'lifecycle_at': None} for number in numbers}
            self.api.policy_statuses.side_effect = GitHubError('HTTP 502: Bad Gateway')
            with self.assertRaises(GitHubError):
                main.collect(self.api, self.policy, apply=True, reconcile_author=True, waiting_on_build=True)
            self.api.post_status.assert_not_called()

    def test_an_unreadable_history_marks_only_the_pull_request_the_event_names(self):
        # The event says this pull request's evidence changed, so the status
        # it carries may be stale and must not stay green. Its author's other
        # pull requests had no event. What the failed read leaves unknown is
        # their admission slots, and a slot only decides whether reviewers are
        # asked, never whether a pull request passes, so the verdicts they
        # carry are as good as they were before the run.
        prs = self.unreadable_queue()
        with self.subTest('its author has another open pull request'):
            with self.assertRaises(GitHubError):
                main.collect(self.api, self.policy, number=1, apply=True, reconcile_author=True)
            self.assertEqual([c.args for c in self.api.post_status.call_args_list],
                             [('a' * 40, 'error', 'Incomplete policy evidence; reconciliation required')])
        with self.subTest('a draft is marked too: it cannot merge either way'):
            self.api.post_status.reset_mock()
            prs = self.unreadable_queue()
            prs[0]['draft'] = True
            with self.assertRaises(GitHubError):
                main.collect(self.api, self.policy, number=1, apply=True, reconcile_author=True)
            self.assertEqual([c.args[0] for c in self.api.post_status.call_args_list], ['a' * 40])
        with self.subTest('a closed pull request cannot merge, so no status needs revoking'):
            self.api.post_status.reset_mock()
            prs = self.unreadable_queue()
            self.api.open_prs.return_value = prs[1:]
            closed = dict(prs[0], state='closed')
            self.api.pull.side_effect = lambda n: copy.deepcopy(
                closed if n == 1 else next(p for p in prs if p['number'] == n))
            with self.assertRaises(GitHubError):
                main.collect(self.api, self.policy, number=1, apply=True, reconcile_author=True)
            self.api.post_status.assert_not_called()

    def test_an_unreadable_history_in_a_full_pass_marks_every_governed_head(self):
        # A full pass exists to replace every head's status with one computed
        # now. When it cannot read, no earlier verdict is trusted, whoever's
        # pull request it is.
        self.unreadable_queue()
        with self.assertRaises(GitHubError):
            main.collect(self.api, self.policy, apply=True, reconcile_author=True)
        self.assertEqual([c.args[0] for c in self.api.post_status.call_args_list], ['a' * 40, 'b' * 40, 'c' * 40])

    def test_a_surplus_of_admissions_is_detected(self):
        candidates = [dict(self.pr,number=n,controller_state={'admitted_at':NOW}) for n in range(1,7)]
        self.assertEqual(main.admission_conflicts(self.policy,candidates), {'alice'})

    def test_changed_other_pr_admission_blocks_success(self):
        other = dict(self.pr,number=2,controller_state=None)
        baseline = [self.pr,other]
        changed = [dict(self.pr,controller_state={'admitted_at':self.result['admitted_at']}),
                   dict(other,controller_state={'admitted_at':NOW})]
        self.api.open_prs.return_value = baseline
        with patch.object(main,'load_histories',side_effect=[baseline,changed]), patch.object(main,'evaluate',return_value=self.result):
            main.publish(self.api,self.policy,self.pr,self.result,baseline,apply=True,candidates=baseline)
        self.assertNotIn('success',[c.args[1] for c in self.api.post_status.call_args_list])

    def test_new_head_before_request_does_not_invite_reviewers(self):
        self.result.update(state='ready-for-human',status='pending',reviewers=['reviewer'])
        other_head = dict(self.pr,head='c'*40)
        self.api.pull.side_effect = [self.pr,self.pr,self.pr,other_head]
        with patch.object(main,'admit',return_value={1:self.result['admitted_at']}):
            main.publish(self.api,self.policy,self.pr,self.result,[self.pr],apply=True)
        self.api.request_reviewers.assert_not_called()

    def test_own_new_admission_is_expected_during_success_revalidation(self):
        baseline = [self.pr]
        after = [dict(self.pr,controller_state={'admitted_at':self.result['admitted_at']})]
        with patch.object(main,'load_histories',side_effect=[baseline,after]), patch.object(main,'evaluate',return_value=self.result):
            main.publish(self.api,self.policy,self.pr,self.result,baseline,apply=True,candidates=baseline)
        self.assertEqual(self.api.post_status.call_args.args[1], 'success')

    def test_event_collection_scopes_to_author_and_closed_trigger_releases_slots(self):
        sibling = dict(self.pr,number=2)
        outsider = dict(self.pr,number=3,author='bob')
        self.api.open_prs.return_value = [sibling,outsider]
        self.api.pull.return_value = dict(self.pr,state='closed')
        _, candidates, _ = main.collect(self.api,self.policy,number=1,reconcile_author=True)
        self.assertEqual([p['number'] for p in candidates],[2])
        self.api.snapshot.assert_not_called()
        self.api.histories.assert_called_once_with([2])

    def test_a_pull_request_mid_stack_is_collected_with_its_trunks_pull_requests(self):
        stacked = dict(self.pr, number=2, base='chore/gitleaks-clean-tree', stack_base='v4.2-dev')
        loose = dict(self.pr, number=3, base='chore/other', stack_base=None)
        self.api.open_prs.return_value = [stacked, loose]
        _, candidates, _ = main.collect(self.api, self.policy)
        self.assertEqual([p['number'] for p in candidates], [2])

    def test_a_ready_pull_request_mid_stack_can_turn_green(self):
        # Its slot is read again just before success is posted. Counted by the
        # branch it targets it would hold none there, and a ready pull request
        # in a stack would wait at pending for ever.
        stacked = dict(self.pr, base='chore/below-in-stack', stack_base='v4.2-dev',
                       controller_state={'admitted_at': self.result['admitted_at']})
        for read in (self.api.snapshot, self.api.pull):
            read.return_value = copy.deepcopy(stacked)
        self.api.open_prs.return_value = [copy.deepcopy(stacked)]
        # The history read answers for exactly the pull requests it is asked
        # about, each still holding the slot it was given.
        read_back = lambda api, prs: [copy.deepcopy(p) for p in prs]
        with patch.object(main, 'load_histories', side_effect=read_back), \
             patch.object(main, 'evaluate', return_value=self.result):
            main.publish(self.api, self.policy, stacked, self.result, [stacked], apply=True)
        self.assertEqual(self.api.post_status.call_args.args[1], 'success')

    def test_a_configuration_error_is_not_posted_on_a_pull_request_unstacked_meanwhile(self):
        # Governed only through its stack, it leaves the policy when the stack
        # is dissolved, while the branch it targets stays the same.
        stacked = dict(self.pr, base='chore/below-in-stack', stack_base='v4.2-dev')
        for still_stacked, posted in ((True, 1), (False, 0)):
            with self.subTest(still_stacked=still_stacked):
                api = Mock()
                api.open_prs.return_value = [stacked]
                api.pull.side_effect = [stacked, stacked if still_stacked else dict(stacked, stack_base=None)]
                with patch.object(main, 'GitHub', return_value=api):
                    main._mark_configuration_error('dashpay/platform', self.policy, 1)
                self.assertEqual(api.post_status.call_count, posted)

    def test_pr_report_does_not_fetch_sibling_full_evidence(self):
        sibling = dict(self.pr,number=2)
        self.api.open_prs.return_value = [self.pr,sibling]
        _, candidates, _ = main.collect(self.api,self.policy,number=1)
        self.assertEqual(len(candidates),2)
        self.api.snapshot.assert_called_once_with(
            1, self.policy, history={'comments': [], 'lifecycle_at': None})

    def test_rotating_periodic_batch_covers_stable_queue(self):
        prs = [dict(self.pr,number=n) for n in range(1,69)]
        seen = set()
        for slot in range(23):
            batch = main.periodic_batch(prs,3,slot*main.SWEEP_SECONDS)
            self.assertEqual(len(batch),3)
            seen.update(p['number'] for p in batch)
        self.assertEqual(seen,set(range(1,69)))

    def test_rotation_covers_every_queue_size_at_the_real_sweep_cadence(self):
        # The cursor is derived from the clock, so it only advances by one batch
        # per sweep when it is bucketed by the interval the sweep actually runs
        # at. Bucketing by a shorter interval skips whole slices: at a queue size
        # sharing a factor with the overshoot, the same few PRs were swept for
        # ever and the rest were never repaired.
        for count in [6, 8, 12, 24, 30, 48, 57]:
            prs = [dict(self.pr, number=n) for n in range(1, count + 1)]
            seen = set()
            for sweep in range(240):
                seen.update(p['number'] for p in
                            main.periodic_batch(prs, 6, sweep * main.SWEEP_SECONDS))
            self.assertEqual(seen, set(range(1, count + 1)), f'{count} open PRs')

    def test_the_cursor_advances_once_per_sweep_at_whatever_cadence_is_given(self):
        # The cadence has to be honoured rather than merely accepted. A cursor
        # that keeps its own idea of how often the sweep runs is the defect this
        # guards against, and tests that derive their timestamps from the
        # default alone cannot see it.
        prs = [dict(self.pr, number=n) for n in range(1, 13)]
        self.assertEqual([p['number'] for p in main.periodic_batch(prs, 3, 900, cadence=900)],
                         [4, 5, 6])
        self.assertEqual([p['number'] for p in main.periodic_batch(prs, 3, 1800, cadence=900)],
                         [7, 8, 9])
        self.assertEqual(main.periodic_batch(prs, 3, 900), main.periodic_batch(prs, 3, 1800),
                         'sweeps inside one bucket of the real cadence select the same batch')
        for rejected in [0, -900, 1.5, '900', None]:
            with self.assertRaises(ValueError):
                main.periodic_batch(prs, 3, 900, cadence=rejected)

    def test_a_refused_reviewer_request_does_not_abort_the_pull_request(self):
        # The room left is read from a snapshot that another run reconciling the
        # same author can invalidate, so this POST can be refused. Setting the
        # waiver label already survives its own failure; this one aborted the
        # run and left an error status on a pull request that was otherwise fine.
        result = dict(self.result, state='ready-for-human', reviewers=['bob'])
        self.api.request_reviewers.side_effect = GitHubError('reviewer request refused')
        main.publish(self.api, self.policy, self.pr, result, [self.pr], apply=True)
        self.api.request_reviewers.assert_called_once()
        self.assertTrue(self.wrote_status_after('request_reviewers'),
                        'the run must carry on and publish a status, not stop at the refusal')

    def test_a_refused_ready_label_does_not_abort_the_pull_request(self):
        # Removing a label another run has already removed is a 404, and the
        # labels are read from a snapshot that run can invalidate. Its sibling
        # write, the waiver label, has survived its own failure from the start.
        self.api.set_state_label.side_effect = GitHubError('label does not exist')
        result = dict(self.result, state='ready-for-human')
        main.publish(self.api, self.policy, self.pr, result, [self.pr], apply=True)
        self.api.set_state_label.assert_called_once()
        self.api.set_label.assert_called_once()
        self.assertTrue(self.wrote_status_after('set_state_label'),
                        'the run must carry on and publish a status, not stop at the refusal')

    def waiting_on_build(self, *states):
        prs = [dict(self.pr, number=n + 1, head=f'{n + 1:040x}') for n in range(len(states))]
        self.api.open_prs.return_value = prs
        self.api.histories.side_effect = lambda numbers: {
            pr['number']: {'comments': [], 'lifecycle_at': None} for pr in prs}
        self.api.policy_statuses.return_value = {pr['head']: ('pending', state) if state else None
                                                 for pr, state in zip(prs, states)}
        recorded = {pr['number']: state for pr, state in zip(prs, states)}
        with patch.object(main, 'parse_controller_state',
                          side_effect=lambda comments: (None, None)):
            with patch.object(main, 'load_histories', side_effect=lambda api, selected: [
                    dict(p, comments=[], lifecycle_at=None, controller_comment_id=None,
                         controller_state={'state': recorded[p['number']], 'head': p['head'],
                                           'admitted_at': NOW, 'ready_since': None}
                         if recorded[p['number']] else None) for p in selected]):
                return main.collect(self.api, self.policy, waiting_on_build=True)

    def test_the_build_scan_looks_only_at_what_is_waiting_on_a_build(self):
        self.waiting_on_build('waiting-bots', 'waiting-build', 'ready-for-human')
        self.assertEqual([call.args[0] for call in self.api.snapshot.call_args_list], [2])

    def test_the_build_scan_costs_nothing_when_nothing_is_waiting(self):
        # The point of reading the recorded state first: on a quiet repository
        # the listing and batched reads suffice without full snapshots.
        self.waiting_on_build('waiting-bots', 'ready-for-human', None)
        self.api.snapshot.assert_not_called()

    def test_the_build_scan_selects_its_own_pull_requests(self):
        # Combining it with a selector silently discarded that selector, and
        # asking for one pull request that was not waiting reported it as not
        # open on a configured branch, which was not true.
        for extra in [['--pr', '1'], ['--batch-size', '6']]:
            with self.assertRaises(SystemExit):
                main.run(['sync', '--repo', 'dashpay/platform', '--waiting-on-build'] + extra)

    def test_a_scan_can_carry_a_pull_request_out_of_waiting_for_a_build(self):
        # The point of the whole schedule: a build that went green with no
        # event to announce it still reaches a human.
        from pr_review.tests.test_policy import fixture
        policy, pr = fixture()
        # The default fixture's author owns the area it touches, so nobody is
        # asked; this is the shape that needs a human.
        pr['author'] = pr['comments'][0]['user'] = 'reviewer'
        pr.update(build='green', ready_published=False,
                  controller_state=dict(admitted_at=NOW, head=pr['head'],
                                        state='waiting-build', ready_since=None))
        result = main.evaluate(policy, pr, NOW, NOW)
        self.assertEqual(result['state'], 'ready-for-human', 'the scan found it green')
        self.policy = policy
        self.api.snapshot.return_value = copy.deepcopy(pr)
        self.api.pull.return_value = copy.deepcopy(pr)
        self.api.open_prs.return_value = [copy.deepcopy(pr)]
        # The admission re-read must see the same recorded state the candidate
        # carries, or publish stops at "admission context changed".
        with patch.object(main, 'load_histories', side_effect=lambda api, selected: [copy.deepcopy(pr)]):
            main.publish(self.api, self.policy, pr, result, [pr], apply=True)
        self.api.request_reviewers.assert_called_once()
        self.api.set_state_label.assert_called_once()
        self.assertEqual(self.api.set_state_label.call_args.args[1], 'ready-for-human', 'the label goes on')

    def test_the_build_scan_rotates_at_its_own_cadence(self):
        # The rotation cursor is read from the clock, so a slice bucketed by the
        # hourly sweep would advance four times per scan and skip the rest —
        # the defect that left the same six pull requests swept for ever.
        with patch.object(main, 'periodic_batch', return_value=[]) as batch:
            self.waiting_on_build('waiting-build')
        self.assertEqual(batch.call_args.args[1], main.BUILD_SCAN_SIZE)
        self.assertEqual(batch.call_args.kwargs['cadence'], main.BUILD_SCAN_SECONDS)

    def test_someone_elses_push_does_not_demote_a_ready_pull_request(self):
        # The admission context used to be every open pull request in the
        # repository, so a push anywhere during a run sent the one being
        # published back to pending — and on a busy repository something moves
        # every few minutes. Only the author's own pull requests decide slots.
        mine = dict(self.pr, number=1, author='me', head='a' * 40)
        theirs = dict(self.pr, number=2, author='someone', head='b' * 40)
        before = main.context_fingerprint([mine, theirs], 'me')
        theirs_pushed = dict(theirs, head='c' * 40)
        self.assertEqual(main.context_fingerprint([mine, theirs_pushed], 'me'), before)
        # Nor does the author's own push to a different pull request: a slot
        # depends on which of their pull requests are open and not drafts, not
        # on what any of them currently points at.
        mine_pushed = dict(mine, head='d' * 40)
        self.assertEqual(main.context_fingerprint([mine_pushed, theirs], 'me'), before)
        mine_drafted = dict(mine, draft=True)
        self.assertNotEqual(main.context_fingerprint([mine_drafted, theirs], 'me'), before)
        mine_closed = dict(mine, state='closed')
        self.assertNotEqual(main.context_fingerprint([mine_closed, theirs], 'me'), before)

    def test_a_surplus_of_admissions_heals_instead_of_erroring_the_author(self):
        # Two runs reconciling two pull requests of one author can both admit
        # past the check. Six persisted admissions then marked every pull
        # request of that author an error — under a required check, an outage
        # for that person. admit() keeps the five oldest; the sixth waits.
        from pr_review.tests.test_policy import fixture
        policy, base = fixture()
        prs = [dict(copy.deepcopy(base), number=n, author='busy', head=str(n) * 40,
                    controller_state=dict(admitted_at=f'2026-09-10T0{n}:00:00Z', head=str(n) * 40,
                                          state='waiting-bots', ready_since=None))
               for n in range(1, 7)]
        for pr in prs:
            pr['comments'][0]['user'] = 'busy'
        for pr in prs:
            pr["controller_state"].update(state="ready-for-human", ready_since=NOW)
            for review in pr["reviews"]:
                review["body"] = review["body"].replace(HEAD, pr["head"])
                review["commit_id"] = pr["head"]
            pr["comments"][0]["body"] = f"/self-reviewed {pr['head']}"
        rows = main.evaluate_snapshots(policy, prs, prs, prs, NOW)
        states = {row["number"]: row["state"] for row in rows}
        self.assertEqual(states[6], "too-many-open-prs")
        self.assertEqual([n for n, s in states.items() if s == "ready-for-human"], [1, 2, 3, 4, 5])

    def test_a_policy_directory_gone_from_the_tree_does_not_fail_the_sweep(self):
        # The validate step reports it. Failing the reconcile too marked every
        # open pull request an error — as the gate, unmergeable — until a policy
        # change landed, over a directory someone legitimately removed.
        import tempfile
        from pr_review.policy import missing_paths
        policy = platform_policy()
        with tempfile.TemporaryDirectory() as root, broken_policies_root(policy) as policies:
            root = Path(root)
            for area in policy['areas'][1:]:
                for prefix in area['paths']:
                    (root / prefix).mkdir(parents=True, exist_ok=True)
            gone = policy['areas'][0]['paths']
            self.assertEqual(missing_paths(policy, root), sorted(gone))
            with patch('sys.stderr', new_callable=io.StringIO) as err:
                with patch.object(main, 'collect', return_value=([], [], [])) as collect:
                    with patch.object(main, 'GitHub'):
                        main.run(['report', '--repo', 'dashpay/platform', '--policies-root', policies,
                                  '--repository-root', str(root)])
            self.assertIn(gone[0], err.getvalue(), 'said, not fatal')
            self.assertTrue(collect.called, 'the reconcile went ahead')
            with self.assertRaises(ValueError):
                main.run(['validate', '--repo', 'dashpay/platform', '--policies-root', policies,
                          '--repository-root', str(root)])

    def test_labels_read_like_the_status(self):
        # One state label at a time, the waiver beside it, unrelated labels
        # untouched — so a pull request list says what the status says.
        for state, waived, labels, correct in [
            ('waiting-bots', [], ['waiting-bots'], True),
            ('waiting-bots', [], ['ready-for-human'], False),
            ('waiting-bots', ['thepastaclaw'], ['waiting-bots', 'bot-review-skipped', 'bug'], True),
            ('waiting-bots', ['thepastaclaw'], ['waiting-bots'], False),
            ('ready-to-merge', [], ['ready-to-merge', 'bug'], True),
            ('draft', [], ['waiting-bots'], False),
            ('draft', [], ['bug'], True),
        ]:
            result = dict(self.result, state=state, waived=waived)
            pr = dict(self.pr, labels=labels, controller_state=main.state_record(
                self.pr, result, main.context_fingerprint([self.pr], self.pr['author'])))
            self.api.reset_mock()
            self.api.snapshot.return_value = copy.deepcopy(pr)
            self.api.pull.return_value = copy.deepcopy(pr)
            # The result carries no checklist, so neither the comment nor the
            # status has a move line to say: only the labels are under test.
            with patch.object(main, 'move_text', return_value=None), patch.object(main, 'move_line', return_value=None):
                main.publish(self.api, self.policy, pr, result, [pr], apply=True)
            self.assertEqual(self.api.set_state_label.called, not correct, (state, waived, labels))

    def test_failed_read_invalidates_the_same_head_after_its_governed_base_advances(self):
        self.api.pull.return_value = dict(self.pr, base_sha="c" * 40)
        main._mark_unreadable(self.api, self.policy, self.pr)
        self.api.post_status.assert_called_once_with(self.pr["head"], "error", "Incomplete policy evidence; reconciliation required")

    def test_a_failed_writer_cannot_mark_a_newer_head_in_error(self):
        self.api.pull.return_value = dict(self.pr, head="c" * 40)
        main._mark_unreadable(self.api, self.policy, self.pr)
        self.api.pull.assert_called_once_with(self.pr["number"])
        self.api.post_status.assert_not_called()

    def test_a_pass_gives_every_pull_request_its_turn_before_failing(self):
        # Stopping at the first failure left the rest with whatever status
        # they had — on a full pass, possibly a passing one from before the
        # check became the gate. Every one is attempted; then the run fails.
        one, two, three = (dict(self.pr, number=n, head=str(n) * 40) for n in (1, 2, 3))
        with patch.object(main, 'collect', return_value=([one, two, three], [one, two, three], [one, two, three])):
            with patch.object(main, 'evaluate_snapshots', return_value=[dict(self.result, number=n, head=str(n) * 40)
                                                                        for n in (1, 2, 3)]):
                with patch.object(main, 'publish', side_effect=[main.GitHubError('boom'), None, None]) as publish:
                    with patch.object(main, 'GitHub', return_value=self.api):
                        with patch('sys.stderr', new_callable=io.StringIO):
                            with self.assertRaises(main.GitHubError) as failure:
                                main.run(['sync', '--repo', 'dashpay/platform'])
        self.assertEqual(publish.call_count, 3, 'the two after the failure still ran')
        self.assertIn('#1', str(failure.exception))

    def test_a_run_aimed_at_one_pull_request_does_not_sweep_the_repository(self):
        # `--pr N` is what a pull_request event runs, dozens of times an hour.
        # The context it loads is the author's other pull requests, which are
        # nobody's business on that event: clearing marks there would write to
        # pull requests the event never named.
        one = dict(self.pr, number=1, head='1' * 40)
        for number, sweeps in ((1, False), (None, True)):
            with patch.object(main, 'collect', return_value=([one], [one], [one])):
                with patch.object(main, 'evaluate_snapshots', return_value=[dict(self.result, number=1, head='1' * 40)]):
                    with patch.object(main, 'publish', return_value=None):
                        with patch.object(main, 'clear_marks') as clear:
                            with patch.object(main, 'GitHub', return_value=self.api):
                                with patch('sys.stdout', new_callable=io.StringIO):
                                    main.run(['sync', '--repo', 'dashpay/platform']
                                             + (['--pr', str(number)] if number else []))
            self.assertEqual(clear.called, sweeps, f'--pr {number}')

    def test_draft_records_its_state_without_opening_a_comment(self):
        pr = dict(self.pr, draft=True, controller_comment_id=None)
        result = dict(self.result, state='draft', status='pending')
        self.api.snapshot.return_value = copy.deepcopy(pr)
        self.api.pull.return_value = copy.deepcopy(pr)
        self.api.open_prs.return_value = [copy.deepcopy(pr)]
        main.publish(self.api, self.policy, pr, result, [pr], apply=True, candidates=[pr])
        self.api.upsert_state.assert_not_called()
        self.assertEqual(self.api.post_status.call_args.args[1:], ('pending', 'draft'))

    def test_periodic_collection_bounds_snapshots_and_author_history(self):
        prs = [dict(self.pr,number=n,author=f'user{n}') for n in range(1,69)]
        self.api.open_prs.return_value = prs
        with patch.object(main,'periodic_batch',return_value=prs[:3]):
            _, candidates, _ = main.collect(self.api,self.policy,batch_size=3)
        self.assertEqual(len(candidates),3)
        self.assertEqual(self.api.snapshot.call_count,3)
        # Three candidates, still one query, not one request each.
        self.assertEqual(self.api.histories.call_count,1)
        self.assertEqual(sorted(self.api.histories.call_args.args[0]),[1,2,3])

    def test_invalid_configuration_does_not_turn_a_sweep_into_repository_wide_error_writes(self):
        environment = {'GITHUB_ACTIONS':'true', 'GITHUB_REPOSITORY':'dashpay/platform',
                       'PR_REVIEW_AUTOMATION_ENABLED':'true', 'PR_REVIEW_SERIALIZED_AUTHOR':'alice'}
        with patch.dict(os.environ,environment), patch.object(main,'GitHub',return_value=self.api), \
                broken_policies_root() as root:
            with self.assertRaises(ValueError):
                main.run(['sync','--apply','--author','alice','--numbers','[1]','--policies-root',root])
        self.api.open_prs.assert_not_called()
        self.api.post_status.assert_not_called()

    def test_invalid_configuration_preview_never_revokes_status(self):
        with patch.object(main,'GitHub',return_value=self.api), broken_policies_root() as root:
            with self.assertRaises(ValueError):
                main.run(['sync','--policies-root',root])
        self.api.post_status.assert_not_called()

    def test_event_does_not_rescan_unchanged_author_pr_reviews(self):
        prs = [dict(self.pr,number=n,controller_state={'number':n,'admitted_at':NOW} if n<=5 else {'state':'too-many-open-prs','ready_since':NOW,'admitted_at':None})
               for n in range(1,15)]
        self.api.open_prs.return_value = prs
        with patch.object(main,'load_histories',return_value=prs):
            main.collect(self.api,self.policy,number=2,reconcile_author=True)
        self.assertEqual([call.args[0] for call in self.api.snapshot.call_args_list],[2, 1, 3, 4, 5, 6, 7, 8, 9, 10, 11, 12, 13])

    def test_close_event_refreshes_newly_admitted_waiter(self):
        prs = [dict(self.pr,number=n,controller_state={'number':n,'admitted_at':NOW} if n<=5 else {'state':'too-many-open-prs','ready_since':NOW,'admitted_at':None})
               for n in range(1,8) if n!=2]
        self.api.open_prs.return_value = prs
        self.api.pull.return_value = dict(self.pr,number=2,state='closed')
        with patch.object(main,'load_histories',return_value=prs):
            main.collect(self.api,self.policy,number=2,reconcile_author=True)
        self.assertEqual([call.args[0] for call in self.api.snapshot.call_args_list],[1, 3, 4, 5, 6, 7])

    def test_noop_success_rechecks_reviews_after_admission_history_reads(self):
        self.pr['controller_state'] = main.state_record(self.pr,self.result,main.context_fingerprint([self.pr], self.pr['author']))
        changed = dict(self.pr,reviews=[{'id':9,'state':'DISMISSED'}])
        self.api.snapshot.side_effect = [self.pr,changed]
        with patch.object(main,'load_histories',return_value=[self.pr]), patch.object(main,'evaluate',return_value=self.result):
            main.publish(self.api,self.policy,self.pr,self.result,[self.pr],apply=True,candidates=[self.pr])
        self.assertNotIn('success',[c.args[1] for c in self.api.post_status.call_args_list])


class NudgeTests(unittest.TestCase):
    """Asking a bot to look at a head: a few times per run, best effort, never at the reconciliation's cost."""

    HEAD = 'a' * 40

    def setUp(self):
        self.pr = {'number': 7, 'head': self.HEAD, 'state': 'open'}
        self.api = Mock()
        self.api.pull.return_value = dict(self.pr)

    def nudge(self, bots, allowance):
        with patch('sys.stderr', new_callable=io.StringIO) as said:
            posted = main.nudge(self.api, self.pr, {'nudge': bots}, allowance)
        return posted, said.getvalue()

    def test_leaving_a_stack_before_a_nudge_does_not_ping_the_bot(self):
        self.pr.update(base="feature", stack_base="dev", draft=False)
        self.api.pull.return_value = dict(self.pr, stack_base=None)
        posted, _ = self.nudge(["thepastaclaw"], 1)
        self.api.pull.assert_called_once_with(self.pr["number"])
        self.assertEqual(posted, 0)
        self.api.comment.assert_not_called()

    def test_a_run_whose_allowance_is_spent_asks_nobody(self):
        # The allowance is what is left of the run's: once one pull request has
        # used it, the rest of a sweep must not mention a bot at all — not even
        # read the pull request to decide.
        posted, _ = self.nudge(['thepastaclaw', 'coderabbitai'], 0)
        self.assertEqual(posted, 0)
        self.assertEqual(self.api.mock_calls, [])

    def test_no_more_comments_than_the_allowance(self):
        # Every nudge is a comment that notifies everyone on the pull request.
        posted, _ = self.nudge(['thepastaclaw', 'coderabbitai'], 1)
        self.assertEqual(posted, 1)
        self.assertEqual(self.api.comment.call_count, 1)
        self.assertIn('@thepastaclaw review', self.api.comment.call_args.args[1])

    def test_the_comment_carries_the_marker_that_stops_a_second_ask(self):
        # The policy reads the marker back to know this head was asked about;
        # a comment it did not recognise would ask the bot again every run.
        self.nudge(['thepastaclaw'], 1)
        number, body = self.api.comment.call_args.args
        self.assertEqual(number, 7)
        self.assertTrue(body.startswith(f'{NUDGE_MARKER} bot=thepastaclaw sha={self.HEAD} -->\n@thepastaclaw review\n'))
        posted = {'user': 'github-actions[bot]', 'body': body, 'created_at': NOW}
        self.assertEqual(nudged_at([posted], 'thepastaclaw', [self.HEAD]), NOW)

    def test_a_comment_that_cannot_be_posted_is_retried_next_run_and_costs_nothing(self):
        # Best effort: the waiver that eventually unblocks the pull request does
        # not depend on the ask, so a refused comment is said and passed over,
        # never raised. Nothing was asked, so the run's one ask is still there
        # for the next bot.
        self.api.comment.side_effect = [GitHubError('HTTP 403'), {'id': 1}]
        posted, said = self.nudge(['thepastaclaw', 'coderabbitai'], 1)
        self.assertEqual(posted, 1)
        self.assertIn('PR #7: could not ask thepastaclaw to review; will retry', said)
        self.assertEqual([c.args[1].split('\n')[1] for c in self.api.comment.call_args_list],
                         ['@thepastaclaw review', '@coderabbitai review'])


class StaleRequestTests(unittest.TestCase):
    """A request lasts while that person's review is wanted."""

    def setUp(self):
        self.policy, self.pr = fixture()
        self.policy['areas'].append(dict(id='core', paths=['packages/core/'], owners=['core-owner'], reviewers=[]))
        # Written by somebody who owns neither area, so both need an approval.
        self.pr.update(author='someone', files=[{'filename': 'packages/drive/a.rs'}, {'filename': 'packages/core/b.rs'}],
                       comments=[dict(id=3, user='someone', body=f'/self-reviewed {HEAD}',
                                      created_at='2026-09-11T11:00:00Z', updated_at='2026-09-11T11:00:00Z')])
        self.pr['permissions'].update({'someone': 'write', 'core-owner': 'write'})

    def review(self, user, state):
        self.pr['reviews'].append(dict(id=len(self.pr['reviews']) + 10, user=user, state=state, commit_id=HEAD,
                                       submitted_at=NOW, body=''))

    def stale(self, *requested):
        pr = dict(self.pr, requested_reviewers=list(requested))
        result = evaluate(self.policy, pr, NOW, NOW)
        return result['state'], main.stale_requests(pr, result)

    def test_a_bot_finding_takes_every_request_back(self):
        # The move is the author's until the finding is answered, and nobody
        # is asked to review code that is about to change.
        self.review('thepastaclaw', 'CHANGES_REQUESTED')
        self.assertEqual(self.stale('owner', 'core-owner'), ('waiting-author', ['owner', 'core-owner']))

    def test_once_an_area_is_covered_its_other_people_are_let_go(self):
        # One approval per area is enough: the other owner of a covered area
        # has nothing left to do here.
        self.review('reviewer', 'APPROVED')
        self.assertEqual(self.stale('owner', 'core-owner'), ('ready-for-human', ['owner']))

    def test_a_pull_request_ready_to_merge_asks_nobody(self):
        self.review('reviewer', 'APPROVED')
        self.review('core-owner', 'APPROVED')
        self.assertEqual(self.stale('owner'), ('ready-to-merge', ['owner']))

    def test_during_a_human_objection_the_other_areas_stay_asked(self):
        # The author answers one reviewer's objection; the owners of areas
        # nobody has approved can review in parallel, and their approval
        # outlives a fix to a different area.
        self.review('reviewer', 'CHANGES_REQUESTED')
        self.assertEqual(self.stale('owner', 'core-owner'), ('waiting-author', ['owner', 'core-owner']))

    def test_a_build_or_an_unreadable_snapshot_changes_nothing(self):
        # A new head with the same diff waits for its build with every review
        # still carried; taking the requests back and asking again on green
        # would notify every reviewer on every branch update.
        self.review('reviewer', 'APPROVED')
        self.pr['build'] = 'running'
        self.assertEqual(self.stale('owner', 'core-owner'), ('waiting-build', ['owner', 'core-owner']))
        self.pr.update(build='green', complete=False)
        self.assertEqual(self.stale('owner', 'core-owner'), ('configuration-error', []))

    def test_whoever_still_holds_an_objection_stays_asked(self):
        # reviewer objected, the author answered, and reviewer was asked to
        # look again; then core-owner objects. Until it is withdrawn or
        # resolved, reviewer's objection still holds the merge, so the ask
        # stands while the author answers the newer one.
        earlier = '2026-09-11T10:30:00Z'
        self.review('owner', 'APPROVED')
        self.review('core-owner', 'CHANGES_REQUESTED')
        held = {
            'a change request': dict(reviews=self.pr['reviews'] + [dict(
                id=9, user='reviewer', state='CHANGES_REQUESTED', commit_id=HEAD, submitted_at=earlier, body='')]),
            'an open thread': dict(threads=[dict(id='t1', author='reviewer', is_resolved=False, created_at=earlier,
                                                 voices=[dict(user='reviewer', created_at=earlier)])]),
        }
        for how, changes in held.items():
            with self.subTest(held_by=how):
                pr = dict(self.pr, requested_reviewers=['reviewer'], **changes)
                result = evaluate(self.policy, pr, NOW, NOW)
                self.assertEqual((result['state'], main.stale_requests(pr, result)), ('waiting-author', ['reviewer']))

    def test_an_objection_since_approved_holds_nobody(self):
        # reviewer once requested changes and later approved, on an earlier
        # head. Only the newest decisive review stands, as in `evaluate`: with
        # both areas covered on this head, reviewer's request is let go.
        self.pr['reviews'] += [
            dict(id=20, user='reviewer', state='CHANGES_REQUESTED', commit_id='c' * 40,
                 submitted_at='2026-09-11T09:00:00Z', body=''),
            dict(id=21, user='reviewer', state='APPROVED', commit_id='c' * 40,
                 submitted_at='2026-09-11T09:30:00Z', body='')]
        self.review('owner', 'APPROVED')
        self.review('core-owner', 'APPROVED')
        self.assertEqual(self.stale('reviewer'), ('ready-to-merge', ['reviewer']))

    def test_logins_compare_whatever_their_case(self):
        # GitHub spells a login its own way and the policy file its own; the
        # request is withdrawn under GitHub's spelling.
        self.review('reviewer', 'APPROVED')
        self.assertEqual(self.stale('Owner', 'Core-Owner'), ('ready-for-human', ['Owner']))


if __name__ == '__main__':
    unittest.main()
