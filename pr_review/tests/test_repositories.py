"""The sheet's repository boundaries must remain explicit and permission-neutral."""

import json
import unittest

from pr_review.policy import codeowners, evaluate, governs, validate_policy
from pr_review.registry import POLICIES, load_registry
from pr_review.tests.test_policy import fixture, NOW



def rules(text):
    """CODEOWNERS lines that GitHub would act on."""
    return [line for line in text.splitlines() if line.strip() and not line.startswith('#')]


class RepositoryConfigurationTests(unittest.TestCase):
    def setUp(self):
        self.registry = load_registry()
        self.policies = {entry['repository']: json.loads((POLICIES / entry['policy']).read_text())
                         for entry in self.registry['repositories']}

    def test_five_repository_rollout_starts_in_preview(self):
        self.assertEqual(self.registry['version'], 1)
        self.assertEqual(set(self.policies), {'dashpay/platform', 'dashpay/rust-dashcore',
                                            'dashpay/tenderdash', 'dashpay/grovedb', 'dashpay/dash-evo-tool'})
        self.assertEqual(len(self.registry['repositories']), 5)
        for entry in self.registry['repositories']:
            self.assertEqual(entry['mode'], 'preview')
            self.assertEqual(self.policies[entry['repository']]['repository'], entry['repository'])
            validate_policy(self.policies[entry['repository']])

    def test_platform_governs_every_development_branch_by_pattern(self):
        # The pattern its own branch protection uses, so a release that renames
        # the branches cannot take pull requests out of the policy.
        policy = self.policies['dashpay/platform']
        self.assertIn('v*-dev', policy['target_branches'])
        # A caller pinned to an engine that compares names exactly reads this
        # same live policy and would govern nothing from a pattern alone —
        # and strip its marks from every pull request. The current names stay
        # listed beside it, and must be ones the pattern covers anyway.
        names = [b for b in policy['target_branches'] if '*' not in b]
        self.assertTrue(names)
        self.assertTrue(all(governs(policy, name) for name in names), names)

    def test_external_whole_repository_roles_do_not_promote_contributors(self):
        expected = {'tenderdash': ('dev', ['lklimek'], ['shumkov']),
                    'grovedb': ('develop', ['QuantumExplorer'], []),
                    'dash-evo-tool': ('v1.0-dev', ['lklimek'], [])}
        for name, (branch, owners, reviewers) in expected.items():
            with self.subTest(repository=name):
                policy = self.policies['dashpay/' + name]
                self.assertEqual(policy['target_branches'], [branch])
                # The whole repository is the fallback's: a catch-all area would
                # stop any directory being carved out of it, since areas cannot nest.
                self.assertEqual([area['id'] for area in policy['areas']], ['github'])
                self.assertEqual(policy['fallback'], {'owners': owners, 'reviewers': reviewers})
                # Routing is the policy's, not CODEOWNERS'. A rule there would have
                # GitHub request these people the moment a pull request opens.
                self.assertEqual(rules(codeowners(policy)), [])

    def test_rust_dashcore_crates_are_owned_by_the_repository_wildcard(self):
        # These three crates had no owner in the responsibility sheet, and an
        # ownerless area is a configuration error for every pull request that
        # touches it — fifteen of thirty-three, once this check became the
        # gate. The repository's wildcard owners own them, as decided.
        policy = self.policies['dashpay/rust-dashcore']
        self.assertEqual(policy['target_branches'], ['dev'])
        # The fallback also names a reviewer, so more than one person can
        # unblock a pull request outside these crates. The crates themselves
        # are the policy as agreed, and stay.
        self.assertEqual(policy['fallback'], {'owners': ['xdustinface'], 'reviewers': ['ZocoLini']})
        areas = {area['id']: area for area in policy['areas']}
        self.assertEqual(set(areas), {'dash-spv', 'key-wallet', 'key-wallet-manager', 'github'})
        for name, area in areas.items():
            if name == 'github':
                continue
            self.assertEqual(area['paths'], [name + '/'])
            self.assertEqual(area['owners'], policy['fallback']['owners'])
            self.assertEqual(area['reviewers'], ['ZocoLini'])
            self.assertNotIn('unresolved', area)
            _, pr = fixture()
            pr.update(base='dev', author='ZocoLini', files=[{'filename': name + '/src/lib.rs'}], comments=[])
            pr['permissions'].update(QuantumExplorer='admin', xdustinface='admin', ZocoLini='write')
            result = evaluate(policy, pr, NOW, NOW)
            self.assertNotEqual(result['state'], 'configuration-error', name)
    def test_github_directory_is_its_own_area_with_shumkov_reviewing(self):
        # CI, release workflows and the PR Hygiene caller itself live under
        # .github/, in every repository, so ktechmidas owns them in all but
        # rust-dashcore. A second person can approve, so a change to CI never
        # waits on one account.
        # Tenderdash's maintainer co-owns it there: its routine Go and
        # dependency bumps touch workflows, and they waited on one account.
        # So does Dash Evo Tool's: its workflows (Flatpak, release, the Rust
        # toolchain they install) change together with the app's own code.
        # rust-dashcore's maintainer owns its CI outright, with its crate
        # reviewer beside shumkov.
        co_owners = {'tenderdash': ['lklimek'], 'dash-evo-tool': ['lklimek']}
        own = {'rust-dashcore': (['xdustinface'], ['shumkov', 'ZocoLini'])}
        for name, policy in self.policies.items():
            with self.subTest(repository=name):
                areas = [area for area in policy['areas'] if area['id'] == 'github']
                self.assertEqual(len(areas), 1)
                repository = name.split('/')[-1]
                owners, reviewers = own.get(repository, (['ktechmidas'] + co_owners.get(repository, []), ['shumkov']))
                self.assertEqual((areas[0]['paths'], areas[0]['owners'], areas[0]['reviewers']),
                                 (['.github/'], owners, reviewers))
                _, pr = fixture()
                pr.update(base=policy['target_branches'][0], author='someone',
                          files=[{'filename': '.github/workflows/ci.yml'}, {'filename': 'README.md'}], comments=[])
                pr['permissions'].update({handle: 'admin' for handle in
                                          ['ktechmidas', 'shumkov'] + policy['fallback']['owners'] + policy['fallback']['reviewers']})
                result = evaluate(policy, pr, NOW, NOW)
                self.assertNotEqual(result['state'], 'configuration-error', result)
                # The workflow is the github area's to approve; the rest of the
                # repository is still whoever owned it before.
                self.assertEqual(result['areas'], ['fallback', 'github'])

    def test_dash_evo_tool_maintainer_approval_satisfies_the_github_area(self):
        policy = self.policies['dashpay/dash-evo-tool']
        for approver, state in (('lklimek', 'ready-to-merge'), ('nobody', 'ready-for-human')):
            with self.subTest(approver=approver):
                _, pr = fixture()
                pr.update(base=policy['target_branches'][0], author='someone',
                          files=[{'filename': '.github/workflows/flatpak.yml'}])
                pr['comments'] = [dict(id=3, user='someone', body=f'/self-reviewed {pr["head"]}',
                                       created_at=NOW, updated_at=NOW)]
                pr['permissions'].update({handle: 'admin' for handle in ['ktechmidas', 'shumkov', 'lklimek']})
                pr['reviews'].append(dict(id=9, user=approver, state='APPROVED', commit_id=pr['head'],
                                          submitted_at=NOW, body=''))
                result = evaluate(policy, pr, NOW, NOW)
                self.assertEqual((result['areas'], result['state']), (['github'], state), result)

    def test_platform_sdk_owners_merge_their_own_bridge_and_parity_manifest(self):
        # The Kotlin JNI bridge and the Kotlin/Swift parity manifest change
        # together with the SDK code they serve. Left to the fallback, an SDK
        # owner's pull request that touched nothing but their own SDK waited
        # on QuantumExplorer or shumkov.
        policy = self.policies['dashpay/platform']
        for author, files, areas in (
                ('HashEngineering', ['packages/kotlin-sdk/sdk/Sdk.kt', 'packages/rs-unified-sdk-jni/src/lib.rs'],
                 ['kotlin-sdk']),
                ('romchornyi', ['packages/swift-sdk/Sources/Sdk.swift', 'docs/sdk/sdk-parity-manifest.json'],
                 ['sdk-parity', 'swift-sdk'])):
            with self.subTest(author=author):
                _, pr = fixture()
                pr.update(base=policy['target_branches'][0], author=author,
                          files=[{'filename': path} for path in files])
                pr['comments'] = [dict(id=3, user=author, body=f'/self-reviewed {pr["head"]}',
                                       created_at=NOW, updated_at=NOW)]
                pr['permissions'].update({handle: 'write' for area in policy['areas']
                                          for handle in area['owners'] + area['reviewers']})
                result = evaluate(policy, pr, NOW, NOW)
                self.assertEqual((result['areas'], result['state']), (areas, 'ready-to-merge'), result)

    def test_platform_agent_skills_need_one_of_their_three_owners(self):
        # Skills steer every agent that works in the repository, so they are
        # not anyone's to change alone; the three people who keep them can,
        # and any one of them approves the others' changes.
        policy = self.policies['dashpay/platform']
        for author, approver, state in (('lklimek', None, 'ready-to-merge'),
                                        ('llbartekll', None, 'ready-for-human'),
                                        ('llbartekll', 'lklimek', 'ready-to-merge')):
            with self.subTest(author=author, approver=approver):
                _, pr = fixture()
                pr.update(base=policy['target_branches'][0], author=author,
                          files=[{'filename': '.claude/skills/review/SKILL.md'}])
                pr['comments'] = [dict(id=3, user=author, body=f'/self-reviewed {pr["head"]}',
                                       created_at=NOW, updated_at=NOW)]
                pr['permissions'].update({handle: 'write' for handle in ['shumkov', 'QuantumExplorer', 'lklimek']})
                if approver:
                    pr['reviews'].append(dict(id=9, user=approver, state='APPROVED', commit_id=pr['head'],
                                              submitted_at=NOW, body=''))
                result = evaluate(policy, pr, NOW, NOW)
                self.assertEqual((result['areas'], result['state']), (['claude'], state), result)

    def test_fallbacks_name_each_repository_owner_not_platform_leads(self):
        expected = {'platform': (['QuantumExplorer', 'shumkov'], []),
                    'rust-dashcore': (['xdustinface'], ['ZocoLini']),
                    'tenderdash': (['lklimek'], ['shumkov']),
                    'grovedb': (['QuantumExplorer'], []),
                    'dash-evo-tool': (['lklimek'], [])}
        for name, (owners, reviewers) in expected.items():
            with self.subTest(repository=name):
                policy = self.policies['dashpay/' + name]
                self.assertEqual(policy['fallback'], {'owners': owners, 'reviewers': reviewers})
                self.assertIn(f'policies/{name}.json', codeowners(policy), 'the stub points at the policy')

    def test_slack_roster_preserves_selected_people(self):
        handles = set()
        for policy in self.policies.values():
            self.assertEqual(policy['max_active_prs'], 5)
            for area in [policy['fallback']] + policy['areas']:
                handles.update(area['owners'] + area['reviewers'])
        self.assertFalse({'strophy', 'silvanassss'} & {handle.lower() for handle in handles})
        slack = json.loads((POLICIES / 'slack.json').read_text())
        self.assertEqual(slack['version'], 1)
        self.assertEqual(set(slack['users']), handles)


if __name__ == '__main__':
    unittest.main()
