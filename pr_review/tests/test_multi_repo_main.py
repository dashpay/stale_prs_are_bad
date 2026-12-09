import contextlib
import io
import json
import os
from pathlib import Path
import tempfile
import unittest
from unittest.mock import Mock, patch

from pr_review import main
from pr_review.tests.test_policy import fixture, NOW


class MultiRepositoryTests(unittest.TestCase):
    def test_same_pr_number_in_different_repositories_keeps_identity(self):
        policy, pr = fixture()
        for repo in ['dashpay/platform', 'dashpay/rust-dashcore']:
            policy['repository'] = repo
            rows = main.evaluate_snapshots(policy, [pr], [pr], [pr], NOW)
            self.assertEqual(rows[0]['repository'], repo)
            self.assertEqual(rows[0]['number'], 1)

    def test_shared_evaluation_preserves_ambiguous_head_blocker(self):
        policy, pr = fixture()
        rows = main.evaluate_snapshots(policy, [pr,dict(pr,number=2)], [pr], [pr], NOW)
        self.assertEqual(rows[0]['status'], 'error')
        self.assertIn('shares this head', rows[0]['blockers'][-1])

    def test_shared_engine_reads_registered_policy_and_checks_target_tree(self):
        policy, pr = fixture()
        policy['repository'] = 'dashpay/rust-dashcore'
        with tempfile.TemporaryDirectory() as directory:
            root = Path(directory)
            (root / 'target/packages/drive').mkdir(parents=True)
            (root / 'policies').mkdir()
            (root / 'policies/repositories.json').write_text(json.dumps({'version': 1, 'repositories': [
                {'repository': policy['repository'], 'policy': 'p.json', 'mode': 'preview'}]}))
            (root / 'policies/p.json').write_text(json.dumps(policy))
            options = ['--repo', policy['repository'], '--policies-root', str(root / 'policies')]
            with patch.object(main,'collect',return_value=([pr],[pr],[pr])), contextlib.redirect_stdout(io.StringIO()) as output:
                self.assertEqual(main.run(['report', *options, '--repository-root', str(root / 'target'), '--format', 'json']), 0)
            self.assertEqual(json.loads(output.getvalue())['pull_requests'][0]['repository'],policy['repository'])
            with self.assertRaises(ValueError):
                main.run(['validate', *options, '--repository-root', str(root)])
            with contextlib.redirect_stdout(io.StringIO()):
                self.assertEqual(main.run(['validate', *options]), 0)

    def test_explicit_policy_file_cannot_be_applied(self):
        environment = {'GITHUB_ACTIONS':'true','GITHUB_REPOSITORY':'dashpay/platform',
                       'PR_REVIEW_AUTOMATION_ENABLED':'true', 'PR_REVIEW_SERIALIZED_AUTHOR':'alice'}
        with patch.dict(os.environ,environment), patch.object(main,'GitHub') as api, contextlib.redirect_stderr(io.StringIO()):
            with self.assertRaises(SystemExit):
                main.run(['sync','--repo','dashpay/platform','--apply','--policy','/tmp/anything.json'])
            api.assert_not_called()

    def test_unregistered_caller_fails_without_writing_any_statuses(self):
        api = Mock()
        api.open_prs.return_value = [{'number': 1, 'head': 'a' * 40}]
        environment = {'GITHUB_ACTIONS':'true','GITHUB_REPOSITORY':'dashpay/unknown',
                       'PR_REVIEW_AUTOMATION_ENABLED':'true', 'PR_REVIEW_SERIALIZED_AUTHOR':'alice'}
        with patch.dict(os.environ,environment), patch.object(main,'GitHub',return_value=api):
            with self.assertRaises(ValueError):
                main.run(['sync','--repo','dashpay/unknown','--apply','--author','alice','--numbers','[1]'])
        api.open_prs.assert_not_called()
        api.post_status.assert_not_called()

    def test_cross_repository_writer_token_is_rejected_before_api_calls(self):
        environment = {'GITHUB_ACTIONS':'true','GITHUB_REPOSITORY':'dashpay/platform',
                       'PR_REVIEW_AUTOMATION_ENABLED':'true', 'PR_REVIEW_SERIALIZED_AUTHOR':'alice'}
        with patch.dict(os.environ,environment), patch.object(main,'GitHub') as api, contextlib.redirect_stderr(io.StringIO()):
            with self.assertRaises(SystemExit):
                main.run(['sync','--repo','dashpay/rust-dashcore','--apply','--author','alice','--numbers','[1]'])
            api.assert_not_called()


if __name__ == '__main__':
    unittest.main()
