"""Regression boundaries for author jobs, durable reservations, and review episodes."""

import copy
import json
import os
from pathlib import Path
import tempfile
import unittest
from unittest.mock import patch

from pr_review import event, main
from pr_review.github import GitHubError
from pr_review.policy import evaluate
from pr_review.tests import test_slots
from pr_review.tests.test_policy import NOW


class PublicationBoundaryTests(unittest.TestCase):
    def setUp(self):
        self.case = test_slots.SlotReconciliationTests()
        self.case.setUp()

    def test_deleted_never_governed_sibling_is_not_an_admission_prerequisite(self):
        case = self.case
        case.prs[6]['base'] = 'outside-policy'
        case.api.histories.side_effect = lambda numbers: {
            n: dict(comments=copy.deepcopy(case.prs[n]['comments']), lifecycle_at=None) for n in numbers if n != 6}
        reads = 0
        def listing(**_scope):
            nonlocal reads
            reads += 1
            if reads > 1:
                case.prs.pop(6, None)
            return copy.deepcopy(list(case.prs.values()))
        case.api.open_prs.side_effect = listing
        case.sync([1])
        self.assertEqual(case.invitations, [1])
        self.assertTrue(all(6 not in call.args[0] for call in case.api.histories.call_args_list if 1 in call.args[0]))

    def test_never_governed_event_does_not_publish_a_policy_status(self):
        case = self.case
        case.prs = {6: dict(case.prs[6], base='outside-policy')}
        case.sync([6])
        case.api.post_status.assert_not_called()
        case.api.upsert_state.assert_not_called()

    def test_new_governed_author_peer_still_invalidates_an_admission_plan(self):
        case = self.case
        case.prs = {1: case.prs[1]}
        reads = 0
        def listing(**_scope):
            nonlocal reads
            reads += 1
            if reads == 2:
                case.prs[2] = case.ready(2)[1]
            return copy.deepcopy(list(case.prs.values()))
        case.api.open_prs.side_effect = listing
        case.sync([1])
        self.assertEqual(case.invitations, [])
        self.assertTrue(any('admission context changed' in c.args[2] for c in case.api.post_status.call_args_list))

    def test_peer_index_filter_keeps_the_complete_dashboard_open_list(self):
        case = self.case
        case.prs[6]['base'] = 'outside-policy'
        context, _, snapshots = main.collect(case.api, case.policy, author='alice', numbers=[1])
        self.assertEqual([p['number'] for p in context], [1, 2, 3, 4, 5, 6])
        self.assertEqual([p['number'] for p in snapshots], [1])

    def test_readiness_is_rechecked_after_admission_history_can_change_ci(self):
        case = self.case
        case.prs = {1: case.prs[1]}
        reads = 0
        def histories(numbers):
            nonlocal reads
            reads += 1
            if reads == 2:
                case.prs[1]['build'] = 'failed'
            return {n: dict(comments=copy.deepcopy(case.prs[n]['comments']), lifecycle_at=None) for n in numbers}
        case.api.histories.side_effect = histories
        case.sync([1])
        self.assertEqual(case.invitations, [])
        case.api.upsert_state.assert_not_called()

    def test_failure_before_any_reservation_write_cannot_park_a_ready_peer(self):
        case = self.case
        case.sync([2, 3, 4, 5])
        case.prs[1]['comments'] = []
        def status(head, state, description, **kwargs):
            if head == case.prs[1]['head'] and state == 'pending':
                raise GitHubError('pending status failed before reservation')
        case.api.post_status.side_effect = status
        with self.assertRaises(GitHubError):
            case.sync([1, 6])
        self.assertEqual(case.invitations, [2, 3, 4, 5, 6])

    def test_ambiguous_reservation_response_keeps_capacity_until_recovery(self):
        case = self.case
        case.sync([2, 3, 4, 5])
        def record(n, state, text, comment_id=None, diff=None):
            case.record(n, state, text, comment_id, diff)
            if n == 1 and state['admitted_at']:
                raise GitHubError('reservation committed but response lost')
        case.api.upsert_state.side_effect = record
        with self.assertRaises(GitHubError):
            case.sync([1, 6])
        self.assertNotIn(6, case.invitations)
        self.assertIsNotNone(case.prs[1]['controller_state']['admitted_at'])
        case.api.upsert_state.side_effect = case.record
        case.sync([1, 6])
        self.assertEqual(case.invitations, [2, 3, 4, 5, 1])

    def test_marked_retargeted_holder_still_releases_before_promotion(self):
        case = self.case
        case.sync(list(case.prs))
        case.prs[1]['base'] = 'outside-policy'
        case.sync([6])
        self.assertEqual(case.withdrawals, [1])
        self.assertEqual(case.invitations, [1, 2, 3, 4, 5, 6])

    def test_retargeted_reservation_remains_known_when_all_visible_marks_are_missing(self):
        case = self.case
        case.sync(list(case.prs))
        case.prs[1].update(base='outside-policy', labels=[], body='')
        def listing(**_scope):
            return [dict((k, copy.deepcopy(v)) for k, v in p.items()
                         if k not in {'controller_state', 'controller_diff', 'controller_comment_id', 'comments'})
                    for p in case.prs.values() if p['state'] == 'open']
        case.api.open_prs.side_effect = listing
        case.sync([6])
        self.assertEqual(case.withdrawals, [1])
        self.assertEqual(case.invitations, [1, 2, 3, 4, 5, 6])

    def test_unavailable_optional_peer_defers_invitations_without_blocking_manual_approval(self):
        case = self.case
        case.prs[6]['base'] = 'outside-policy'
        case.api.histories.side_effect = lambda numbers: {
            n: dict(comments=copy.deepcopy(case.prs[n]['comments']), lifecycle_at=None) for n in numbers if n != 6}
        case.sync([1])
        self.assertEqual(case.invitations, [])
        self.assertEqual(case.api.set_state_label.call_args.args[1], 'configuration-error')
        self.assertNotIn('Reviewer requests paused', case.api.set_checklist.call_args.args[1])
        case.prs[1]['reviews'].append(dict(id=100, user='owner', state='APPROVED', commit_id=case.prs[1]['head'],
                                         submitted_at=NOW, body=''))
        case.sync([1])
        self.assertEqual(case.api.post_status.call_args.args[1], 'success')
        self.assertEqual(case.invitations, [])

    def test_optional_read_failure_holds_an_unmarked_reservation_until_recovery(self):
        case = self.case
        case.sync(list(case.prs))
        case.prs[1].update(base='outside-policy', labels=[], body='')
        case.api.open_prs.side_effect = lambda **_scope: [dict((k, copy.deepcopy(v)) for k, v in p.items()
            if k not in {'controller_state', 'controller_diff', 'controller_comment_id', 'comments'}) for p in case.prs.values()]
        def histories(numbers):
            if 1 in numbers:
                raise GitHubError('unmarked peer temporarily unreadable')
            return {n: dict(comments=copy.deepcopy(case.prs[n]['comments']), lifecycle_at=None) for n in numbers}
        case.api.histories.side_effect = histories
        case.sync([6])
        self.assertNotIn(6, case.invitations)
        self.assertEqual(case.withdrawals, [])
        self.assertIsNotNone(case.prs[1]['controller_state']['admitted_at'])
        case.api.histories.side_effect = lambda numbers: {
            n: dict(comments=copy.deepcopy(case.prs[n]['comments']), lifecycle_at=None) for n in numbers}
        case.sync([6])
        self.assertEqual(case.withdrawals, [1])
        self.assertEqual(case.invitations, [1, 2, 3, 4, 5, 6])


class EpisodeBoundaryTests(unittest.TestCase):
    def ready(self):
        policy, pr = test_slots.ReviewSlotTests().ready(1)
        pr['controller_state'] = dict(state='ready-for-human', head=pr['head'], admitted_at=NOW, ready_since=NOW)
        return policy, pr

    def test_resolved_human_thread_still_ends_the_old_episode(self):
        policy, pr = self.ready()
        pr['threads'] = [dict(author='owner', is_resolved=True, created_at='2026-09-11T12:30:00Z', voices=[
            dict(user='owner', created_at='2026-09-11T12:30:00Z'),
            dict(user='alice', created_at='2026-09-11T13:00:00Z')])]
        pr['comments'].append(dict(id=50, user='alice', body=f'/self-reviewed {pr["head"]}',
                                   created_at='2026-09-11T13:00:00Z', updated_at='2026-09-11T13:00:00Z'))
        pr['build'] = 'failed'
        row = evaluate(policy, pr, NOW, '2026-09-11T14:00:00Z', slot_gate=False)
        self.assertEqual(row['state'], 'waiting-build')
        self.assertIsNone(row['admitted_at'])
        pr['build'] = 'green'
        row = evaluate(policy, pr, NOW, '2026-09-11T15:00:00Z', slot_gate=False)
        self.assertEqual(row['ready_since'], '2026-09-11T15:00:00Z')
        self.assertIsNone(row['admitted_at'])

    def test_resolved_bot_thread_and_author_replies_do_not_interrupt_review(self):
        policy, pr = self.ready()
        pr['threads'] = [dict(author='coderabbitai[bot]', is_resolved=True, created_at='2026-09-11T12:30:00Z', voices=[
            dict(user='owner', created_at='2026-09-11T13:00:00Z')]),
            dict(author='alice', is_resolved=True, created_at='2026-09-11T12:30:00Z')]
        pr['build'] = 'running'
        self.assertEqual(evaluate(policy, pr, NOW, '2026-09-11T14:00:00Z')['state'], 'ready-for-human')

    def test_machine_ready_record_latches_ci_even_if_final_status_was_lost(self):
        policy, pr = self.ready()
        pr.update(author='dependabot[bot]', author_is_bot=True, ready_published=False, build='running')
        pr['controller_state'].update(admitted_at=None)
        row = evaluate(policy, pr, None, '2026-09-11T14:00:00Z')
        self.assertEqual(row['state'], 'ready-for-human')
        self.assertFalse(row['slot_occupied'])


class DiscoveryBoundaryTests(unittest.TestCase):
    def test_invalid_sweep_policy_is_rejected_before_listing(self):
        case = test_slots.SlotReconciliationTests()
        case.setUp()
        case.policy['unknown_future_field'] = True
        with self.assertRaises(ValueError):
            event.discover(case.api, case.policy, 'schedule', {'schedule': event.SWEEP_CRON})
        case.api.open_prs.assert_not_called()

    def test_invalid_policy_event_discovers_author_then_reaches_guarded_writer(self):
        case = test_slots.SlotReconciliationTests()
        case.setUp()
        case.policy['unknown_future_field'] = True
        with tempfile.TemporaryDirectory() as directory:
            root = Path(directory)
            (root / 'repositories.json').write_text(json.dumps(dict(version=1, repositories=[
                dict(repository='dashpay/platform', policy='platform.json', mode='preview')])))
            (root / 'platform.json').write_text(json.dumps(case.policy))
            payload = root / 'event.json'
            payload.write_text(json.dumps(dict(pull_request=dict(number=1))))
            output = root / 'output'
            env = dict(GITHUB_EVENT_PATH=str(payload), GITHUB_EVENT_NAME='pull_request_target',
                       GITHUB_REPOSITORY='dashpay/platform', GITHUB_OUTPUT=str(output), GITHUB_ACTIONS='true',
                       PR_REVIEW_DISCOVER='true', PR_REVIEW_POLICIES_ROOT=str(root), PR_REVIEW_AUTOMATION_ENABLED='true')
            with patch.dict(os.environ, env), patch.object(event, 'GitHub', return_value=case.api):
                self.assertEqual(event.main(), 0)
            matrix = json.loads(output.read_text().removeprefix('authors='))
            self.assertEqual(matrix, [dict(author='alice', numbers=[1], failure_scope='event')])
            case.api.post_status.assert_not_called()
            env.update(PR_REVIEW_DISCOVER='false', PR_REVIEW_SERIALIZED_AUTHOR=matrix[0]['author'],
                       PR_REVIEW_TARGETS=json.dumps(matrix[0]['numbers']), PR_REVIEW_FAILURE_SCOPE=matrix[0]['failure_scope'])
            with patch.dict(os.environ, env), patch.object(main, 'GitHub', return_value=case.api), self.assertRaises(ValueError):
                event.main()
            errors = [c.args[0] for c in case.api.post_status.call_args_list if c.args[1] == 'error']
            self.assertEqual(errors, [case.prs[1]['head']])
