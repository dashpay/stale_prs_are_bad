import io
import json
import os
from pathlib import Path
import tempfile
import unittest
from unittest.mock import patch

from pr_review import event
from pr_review.event import BUILD_SCAN_CRON, selections


class EventTests(unittest.TestCase):
    def test_serialized_matrix_preserves_frozen_targets_and_failure_origin(self):
        with tempfile.TemporaryDirectory() as directory:
            payload = Path(directory) / 'event.json'
            payload.write_text(json.dumps({'pull_request': {'number': 7}}))
            environment = dict(GITHUB_EVENT_PATH=str(payload), GITHUB_EVENT_NAME='pull_request_target',
                               GITHUB_REPOSITORY='dashpay/platform', PR_REVIEW_SERIALIZED_AUTHOR='alice',
                               PR_REVIEW_TARGETS='[7]', PR_REVIEW_FAILURE_SCOPE='bounded')
            with patch.dict(os.environ, environment), patch.object(event, 'run', return_value=0) as run:
                self.assertEqual(event.main(), 0)
            options = run.call_args.args[0]
            self.assertEqual(options[-6:], ['--author', 'alice', '--numbers', '[7]', '--failure-scope', 'bounded'])

    def test_schedule_push_and_dispatch_are_bounded(self):
        for kind in ['schedule','push','workflow_dispatch']:
            self.assertEqual(selections(kind,{}),[['--batch-size','6']])

    def test_the_two_schedules_are_told_apart_by_which_cron_fired(self):
        # One workflow, two crons. If they were not distinguished the frequent
        # one would run a full sweep every fifteen minutes.
        with patch.dict(os.environ, {'PR_REVIEW_AUTOMATION_ENABLED': 'true'}):
            self.assertEqual(selections('schedule', {'schedule': BUILD_SCAN_CRON}), [['--waiting-on-build']])
        self.assertEqual(selections('schedule', {'schedule': '17 * * * *'}), [['--batch-size', '6']])
        self.assertEqual(selections('schedule', {}), [['--batch-size', '6']])

    def test_the_scan_does_nothing_where_this_controller_does_not_write(self):
        # Nothing is recorded as waiting on a build where writes are off, so
        # the scan would list every pull request to find an empty set, three
        # times an hour, for ever.
        with patch.dict(os.environ, {'PR_REVIEW_AUTOMATION_ENABLED': 'false'}):
            self.assertEqual(selections('schedule', {'schedule': BUILD_SCAN_CRON}), [])

    def test_a_schedule_this_engine_does_not_know_is_reported(self):
        # A caller can carry a cron an older pinned engine has never heard of.
        # Falling through sweeps on it; saying nothing would sweep four times
        # an hour and look like nothing had changed.
        with patch.dict(os.environ, {'PR_REVIEW_AUTOMATION_ENABLED': 'true'}):
            with patch('sys.stderr', new_callable=io.StringIO) as err:
                self.assertEqual(selections('schedule', {'schedule': '5,20,35,50 * * * *'}),
                                 [['--batch-size', '6']])
        self.assertIn('Unrecognised schedule', err.getvalue())

    def test_a_dispatch_can_ask_for_every_governed_pull_request(self):
        # The sweep's rotation takes hours to reach them all; when what the
        # status means changes, every head must carry a current answer first.
        with patch.dict(os.environ, {'PR_REVIEW_SCOPE': 'all'}):
            self.assertEqual(selections('workflow_dispatch', {}), [[]], 'no selector: everything')
        with patch.dict(os.environ, {'PR_REVIEW_SCOPE': 'batch'}):
            self.assertEqual(selections('workflow_dispatch', {}), [['--batch-size', '6']])
        with patch.dict(os.environ, {'PR_REVIEW_SCOPE': 'all'}):
            self.assertEqual(selections('schedule', {'schedule': '17 * * * *'}), [['--batch-size', '6']],
                             'only a dispatch can ask for everything')

    def test_event_number_only_selects_freshly_refetched_pr(self):
        self.assertEqual(selections('issue_comment',{'issue':{'number':44,'pull_request':{}}}),[['--pr','44']])
        self.assertEqual(selections('issue_comment',{'issue':{'number':44}}),[])
        with self.assertRaises(ValueError):
            selections('pull_request_target',{'pull_request':{'number':'$(secret)'}})

    def test_review_events_reconcile_their_own_pull_request(self):
        self.assertEqual(selections('pull_request_review',{'pull_request':{'number':12}}),[['--pr','12']])
        def check_run(name='Manki', slug='manki-review', numbers=(12, 13)):
            return {'check_run': {'name': name, 'app': {'slug': slug},
                                  'pull_requests': [{'number': n} for n in numbers]}}
        self.assertEqual(selections('check_run', check_run()), [['--pr', '12'], ['--pr', '13']])
        # A fork's head lists no pull requests: the sweep finds it.
        self.assertEqual(selections('check_run', check_run(numbers=())), [])
        # Only Manki's own check is a verdict this controller reads.
        self.assertEqual(selections('check_run', check_run(name='Tests')), [])
        self.assertEqual(selections('check_run', check_run(slug='someone-else')), [])
        with self.assertRaises(ValueError):
            selections('workflow_run',{'workflow_run':{'pull_requests':[{'number':12}]}})

    def test_workflow_passes_calling_repository_and_both_roots_to_the_engine(self):
        with tempfile.TemporaryDirectory() as directory:
            payload = Path(directory) / 'event.json'
            payload.write_text(json.dumps({'pull_request': {'number': 7}}))
            environment = {'GITHUB_EVENT_PATH': str(payload), 'GITHUB_EVENT_NAME': 'pull_request_target',
                           'GITHUB_REPOSITORY': 'dashpay/tenderdash', 'PR_REVIEW_POLICIES_ROOT': '/live/policies',
                           'PR_REVIEW_REPOSITORY_ROOT': '/target'}
            with patch.dict(os.environ, environment), patch.object(event, 'run', return_value=0) as run:
                self.assertEqual(event.main(), 0)
            self.assertEqual(run.call_args.args[0], ['sync', '--repo', 'dashpay/tenderdash', '--repository-root', '/target',
                                                     '--policies-root', '/live/policies', '--pr', '7'])


if __name__ == '__main__':
    unittest.main()
