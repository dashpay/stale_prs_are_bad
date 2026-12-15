"""Exercise scheduled discovery against persisted records and public commit statuses."""
import unittest
from unittest.mock import Mock, patch

from pr_review import event, main
from pr_review.github import GitHub, GitHubError
from pr_review.tests.test_policy import NOW, fixture


class FrequentScanTests(unittest.TestCase):
    def setUp(self):
        self.policy, self.pr = fixture()
        self.api = Mock()
        self.prs = []
        self.histories = {}
        self.statuses = {}
        self.api.open_prs.return_value = self.prs
        self.api.histories.side_effect = lambda numbers: {n: self.histories[n] for n in numbers}
        self.api.policy_statuses.return_value = self.statuses

    def add(self, number, state, status, previous=False):
        head = f'{number:040x}'
        pr = dict(self.pr, number=number, head=head)
        self.prs.append(pr)
        comments = []
        if state:
            record = dict(number=number, version=1, head='f' * 40 if previous else head, state=state,
                          admitted_at=None, ready_since=None, context='c' * 64, evidence='e' * 64)
            comments.append(dict(id=number, user='github-actions[bot]', body=GitHub.state_comment_body(record, ''),
                                 created_at=NOW, updated_at=NOW))
        self.histories[number] = dict(comments=comments, lifecycle_at=None)
        self.statuses[head] = status

    def discover(self):
        return event.discover(self.api, self.policy, 'schedule', {}, [['--waiting-on-build']])

    def test_deferred_or_unpublished_verdict_reaches_writer_in_both_entry_points(self):
        self.add(1695, 'ready-to-merge', ('pending', 'Review evidence changed; reconciliation required'))
        self.add(2, 'ready-to-merge', ('success', 'ready-to-merge'))
        self.add(3, 'ready-to-merge', None)
        self.add(4, 'ready-for-human', ('success', 'ready-to-merge'))
        self.add(5, None, ('pending', 'Evaluating current review policy'))
        self.add(6, 'ready-to-merge', None, previous=True)
        self.add(7, 'waiting-author', ('pending', 'waiting-self-review: Tick the checkbox'))
        self.add(8, 'too-many-open-prs', ('pending', 'Missing human approval'))
        self.add(9, 'ready-to-merge', ('error', 'configuration-error'))
        self.add(10, None, None)
        expected = [3, 4, 5, 1695]
        self.assertEqual(self.discover(), [dict(author=self.pr['author'].casefold(), numbers=expected,
                                                failure_scope='bounded')])
        main.collect(self.api, self.policy, waiting_on_build=True)
        self.assertEqual(sorted(c.args[0] for c in self.api.snapshot.call_args_list), expected)
        self.statuses[self.prs[0]['head']] = ('success', 'ready-to-merge')
        self.assertNotIn(1695, self.discover()[0]['numbers'])

    def test_failed_status_batch_preserves_a_known_build_wait(self):
        self.add(1, 'waiting-build', ('pending', 'waiting-build'))
        self.add(2, 'ready-for-human', ('pending', 'ready-for-human'))
        self.api.policy_statuses.side_effect = GitHubError('GitHub unavailable')
        self.assertEqual(self.discover()[0]['numbers'], [1])

    def test_foreign_status_overwriting_a_recordless_build_wait_gets_a_fresh_writer(self):
        self.add(1, None, ('pending', 'waiting-build'))
        self.assertEqual(self.discover()[0]['numbers'], [1])
        api = GitHub('dashpay/tenderdash')
        self.api.policy_statuses.side_effect = api.policy_statuses
        foreign = dict(state='SUCCESS', description='ready-to-merge', creator=dict(__typename='User', login='someone'))
        commit = dict(oid=self.prs[0]['head'], status=dict(context=foreign))
        with patch.object(api, 'request', return_value={'data': {'repository': {'h0': commit}}}):
            self.assertEqual(self.discover()[0]['numbers'], [1])
        self.api.post_status.assert_not_called()

    def test_scan_bounds_and_rotates_work_over_three_scheduled_ticks_per_hour(self):
        for n in range(1, 49):
            self.add(n, 'ready-to-merge', None)
        seen = set()
        for minute in (2, 32, 47, 62):
            with patch.object(main, 'clock') as clock:
                clock.return_value.timestamp.return_value = minute * 60
                numbers = self.discover()[0]['numbers']
                self.assertEqual(len(numbers), 12)
                seen.update(numbers)
        self.assertEqual(seen, set(range(1, 49)))


class StatusReaderTests(unittest.TestCase):
    def test_absence_unknown_and_foreign_contexts_are_distinct_from_controller_status(self):
        api = GitHub('dashpay/tenderdash')
        heads = [f'{n:040x}' for n in range(5)]
        bot = dict(__typename='Bot', login='github-actions')
        context = dict(state='PENDING', description='Review evidence changed; reconciliation required', creator=bot)
        nodes = {f'h{i}': dict(oid=head, status=dict(context=context)) for i, head in enumerate(heads)}
        nodes['h1']['status'] = None
        nodes['h2']['status'] = dict(context=None)
        nodes['h3']['status'] = dict(context=dict(context, creator=dict(__typename='User', login='github-actions')))
        nodes['h4']['oid'] = 'e' * 40
        with patch.object(api, 'request', return_value=dict(data=dict(repository=nodes), errors=[
                dict(path=['repository', 'h2', 'status', 'context'])])) as request:
            self.assertEqual(api.policy_statuses(heads + heads), {heads[0]: ('pending', context['description']),
                                                                 heads[1]: None, heads[3]: ('foreign', '')})
        request.assert_called_once()

    def test_global_api_error_does_not_report_absent_contexts(self):
        api = GitHub('dashpay/tenderdash')
        with patch.object(api, 'request', return_value={'data': {'repository': None}, 'errors': [{}]}):
            with self.assertRaises(GitHubError):
                api.policy_statuses(['a' * 40])
