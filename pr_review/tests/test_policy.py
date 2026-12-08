import copy
import json
from pathlib import Path
import unittest

from pr_review.policy import admit, codeowners, evaluate, fingerprint, governs, validate_policy


HEAD = 'a' * 40
NOW = '2026-09-11T12:00:00Z'


def platform_policy():
    """dashpay/platform's policy as it stood when the tests that use it were written.

    A realistic policy, frozen: what those tests hand the engine must not move
    when the live one under policies/ is edited. Tests of the live policies
    read policies/ themselves.
    """
    return json.loads((Path(__file__).resolve().parent / 'fixtures' / 'platform.json').read_text())


def rules(text):
    """CODEOWNERS lines that GitHub would act on."""
    return [line for line in text.splitlines() if line.strip() and not line.startswith('#')]


OLD_HEAD = 'f' * 40


def fixture():
    policy = dict(version=1, repository='dashpay/platform', max_active_prs=5,
                  target_branches=['v4.2-dev'], fallback={'owners': ['fallback'], 'reviewers': []},
                  areas=[dict(id='drive', paths=['packages/drive/'], owners=['owner'], reviewers=['reviewer'])])
    pr = dict(number=1, author='owner', head=HEAD, base='v4.2-dev', base_sha='b'*40,
              created_at='2026-09-10T00:00:00Z', draft=False, state='open', url='url', title='title',
              files=[{'filename': 'packages/drive/a.rs'}],
              reviews=[dict(id=1,user='thepastaclaw',state='COMMENTED',commit_id=HEAD,
                            submitted_at='2026-09-11T10:00:00Z',
                            body=f'<!-- thepastaclaw-review-phase v1 phase=final sha={HEAD} -->'),
                       dict(id=2,user='coderabbitai[bot]',state='APPROVED',commit_id=HEAD,
                            submitted_at='2026-09-11T10:00:00Z',body='')],
              comments=[dict(id=3,user='owner',body=f'/self-reviewed {HEAD}',
                             created_at='2026-09-11T11:00:00Z',updated_at='2026-09-11T11:00:00Z')],
              threads=[], requested_reviewers=[], permissions={'owner':'write','reviewer':'write','fallback':'write'},
              controller_state=None, labels=[], complete=True, build='green')
    return policy, pr


class PolicyTests(unittest.TestCase):
    def test_a_pull_request_with_no_changed_files_is_the_authors_move_not_a_configuration_error(self):
        # dash-evo-tool#1230 and #1231: their changes had already landed on
        # the base another way, so GitHub listed nothing against it, and a red
        # error asked a maintainer to fix a configuration that was fine.
        p, pr = fixture()
        pr['files'] = []
        result = evaluate(p, pr, NOW, NOW)
        self.assertEqual((result['state'], result['status']), ('waiting-author', 'pending'))
        self.assertEqual(result['blockers'],
                         ['No changes against the base branch: close this pull request or push changes'])
        self.assertEqual((result['approvals'], result['reviewers'], result['areas']), ([], [], []))
        # A list that could not be read completely still fails closed.
        pr['complete'] = False
        self.assertEqual((evaluate(p, pr, NOW, NOW)['state'], evaluate(p, pr, NOW, NOW)['status']),
                         ('configuration-error', 'error'))

    def test_manki_is_answered_by_its_check_on_the_head(self):
        at = '2026-09-11T10:30:00Z'
        def manki(conclusion, title=''):
            return dict(conclusion=conclusion, title=title, at=at if conclusion else None)
        waiting = 'manki-review has not reported for the current head; post `/manki review` to start it'
        held = 'manki-review did not approve this head ({}); {}'
        fix = 'fix or answer its threads, or post `/manki review`'
        for check, expected, blocker in [
                (None, 'waiting-bots', waiting),
                (manki(None), 'waiting-bots', waiting),
                (manki('SUCCESS', 'Approved'), 'ready-to-merge', None),
                # Anything but an approval holds, whatever Manki calls it, and
                # says how that conclusion clears.
                (manki('FAILURE', 'Changes requested'), 'waiting-author', held.format('Changes requested', fix)),
                (manki('NEUTRAL', 'Any held approval'), 'waiting-author',
                 held.format('Any held approval', 'if it waits for a person, post `/skip-bots`')),
                (manki('ACTION_REQUIRED', 'Automatic review paused'), 'waiting-author',
                 held.format('Automatic review paused', 'post `/manki review` to resume it')),
                (manki('SKIPPED', 'Review skipped'), 'waiting-author', held.format('Review skipped', fix)),
                (manki('TIMED_OUT'), 'waiting-author', held.format('timed_out', fix))]:
            with self.subTest(check=check):
                p, pr = fixture()
                p['required_bots'] = ['manki-review']
                pr['manki_check'] = check
                result = evaluate(p, pr, NOW, NOW)
                self.assertEqual(result['state'], expected)
                if blocker:
                    self.assertIn(blocker, result['blockers'])
                if check and check['at'] and expected != 'waiting-bots':
                    # Its report is when the bots last spoke, so a new hold is announced.
                    self.assertEqual(result['bot_completed_at'], at)
        # Its threads never hold the pull request by themselves: its check
        # already counts them, and a reply it accepted clears one left open.
        p, pr = fixture()
        p['required_bots'] = ['manki-review']
        pr['manki_check'] = manki('SUCCESS', 'Approved')
        pr['threads'] = [bot_thread('manki-review', [])]
        self.assertEqual(evaluate(p, pr, NOW, NOW)['state'], 'ready-to-merge')
        # Its approval is a bot's, never the approval a human owner owes.
        pr.update(author='reviewer', threads=[])
        pr['comments'][0]['user'] = 'reviewer'
        self.assertEqual(evaluate(p, pr, NOW, NOW)['state'], 'ready-for-human')
        # A repository that names no required bots does not wait for Manki.
        p, pr = fixture()
        self.assertEqual(evaluate(p, pr, NOW, NOW)['state'], 'ready-to-merge')

    def test_only_skip_bots_drops_a_silent_manki_or_a_hold_for_a_person(self):
        # Manki withdraws an approval by dismissing it, after dismissing its own
        # changes request when it approved, so its reviews show no verdict at
        # all. A pause posts no review on the new head either. Its check says
        # both, and neither the window nor `/skip-bots` drops them.
        dismissed = [dict(id=id, user='manki-review[bot]', state='DISMISSED', commit_id=HEAD,
                          submitted_at='2026-09-11T10:30:00Z', body='') for id in (8, 9)]
        for title, conclusion in [('Changes requested', 'FAILURE'), ('Automatic review paused', 'ACTION_REQUIRED')]:
            with self.subTest(title=title):
                p, pr = fixture()
                p['required_bots'] = ['manki-review']
                p['bot_timeouts'] = {'nudge_after_hours': 1, 'waive_after_hours': 2}
                pr['head_seen_at'] = '2026-09-10T00:00:00Z'
                pr['reviews'] += dismissed
                pr['manki_check'] = dict(conclusion=conclusion, title=title, at='2026-09-11T10:40:00Z')
                pr['comments'].append(dict(id=4, user='owner', body='/skip-bots', created_at=NOW, updated_at=NOW))
                result = evaluate(p, pr, NOW, NOW)
                self.assertEqual((result['state'], result['waived']), ('waiting-author', []))
        p, pr = fixture()
        p['required_bots'] = ['manki-review']
        p['bot_timeouts'] = {'nudge_after_hours': 1, 'waive_after_hours': 2}
        pr['head_seen_at'] = '2026-09-10T00:00:00Z'
        result = evaluate(p, pr, NOW, NOW)
        self.assertEqual((result['state'], result['waived'], result['nudge']), ('waiting-bots', [], []))
        pr['comments'].append(dict(id=4, user='owner', body='/skip-bots', created_at=NOW, updated_at=NOW))
        self.assertEqual(evaluate(p, pr, NOW, NOW)['waived'], ['manki-review'])
        # A neutral check holds the approval for a person, such as for files no
        # model read, and Manki leaves it neutral after one approves. Only
        # `/skip-bots` lets the owner's approval through.
        p, pr = fixture()
        p['required_bots'] = ['manki-review']
        pr['head_seen_at'] = '2026-09-10T00:00:00Z'
        pr['manki_check'] = dict(conclusion='NEUTRAL', title='Approval held: some changed files were not read',
                                 at='2026-09-11T10:40:00Z')
        self.assertEqual(evaluate(p, pr, NOW, NOW)['state'], 'waiting-author')
        pr['comments'].append(dict(id=4, user='owner', body='/skip-bots', created_at=NOW, updated_at=NOW))
        result = evaluate(p, pr, NOW, NOW)
        self.assertEqual((result['state'], result['waived'], result['skipped_by']),
                         ('ready-to-merge', ['manki-review'], 'owner'))
        self.assertIn('Proceeded without manki-review: skipped by @owner', result['blockers'])

    def test_claudbot_findings_are_bot_blockers_regardless_of_permission(self):
        for login in ('claudbot[bot]', 'CLAUDBOT[BOT]'):
            for permission in (None, 'read'):
                with self.subTest(login=login, permission=permission):
                    p, pr = fixture()
                    pr['permissions']['claudbot[bot]'] = permission
                    pr['threads'] = [dict(id='claudbot-thread', author=login, is_resolved=False,
                                          created_at=NOW, severities=[])]
                    result = evaluate(p, pr, NOW, NOW)
                    self.assertEqual(result['blockers'],
                                     ['claudbot left review threads unresolved; resolve them'])
                    self.assertIn('claudbot 1 thread unresolved', str(result['checklist']))
                    pr['threads'][0]['is_resolved'] = True
                    self.assertEqual(evaluate(p, pr, NOW, NOW)['state'], 'ready-to-merge')

    def test_claudbot_is_optional_but_current_head_changes_requested_blocks(self):
        p, pr = fixture()
        pr['permissions']['claudbot[bot]'] = 'read'
        pr['reviews'].append(dict(id=4, user='claudbot[bot]', state='COMMENTED',
                                  commit_id=HEAD, submitted_at=NOW, body='Approving with comments.'))
        self.assertEqual(evaluate(p, pr, NOW, NOW)['state'], 'ready-to-merge')
        pr['reviews'][-1]['state'] = 'CHANGES_REQUESTED'
        self.assertEqual(evaluate(p, pr, NOW, NOW)['blockers'],
                         ['claudbot requested changes on this head; dismiss the review or push a fix'])
        pr['reviews'][-1]['user'] = 'claudbot'
        pr['permissions']['claudbot'] = 'read'
        self.assertEqual(evaluate(p, pr, NOW, NOW)['state'], 'ready-to-merge')

    def test_skipping_missing_bots_cannot_waive_claudbot_findings(self):
        p, pr = fixture()
        pr['head_seen_at'] = '2026-09-11T10:00:00Z'
        pr['reviews'] = []
        pr['permissions']['claudbot[bot]'] = 'read'
        pr['threads'] = [dict(id='claudbot-thread', author='claudbot[bot]', is_resolved=False,
                              created_at=NOW, severities=[])]
        pr['comments'].append(dict(id=4, user='owner', body='/skip-bots',
                                   created_at=NOW, updated_at=NOW))
        result = evaluate(p, pr, NOW, NOW)
        self.assertEqual(result['waived'], ['coderabbitai', 'thepastaclaw'])
        self.assertIn('claudbot left review threads unresolved; resolve them', result['blockers'])

    def test_owner_exemption_does_not_apply_to_reviewer(self):
        p, pr = fixture()
        self.assertEqual(evaluate(p, pr, NOW, NOW)['status'], 'success')
        pr['author'] = pr['comments'][0]['user'] = 'reviewer'
        result = evaluate(p, pr, NOW, NOW)
        self.assertEqual(result['state'], 'ready-for-human')
        self.assertEqual(result['reviewers'], ['owner'])

    def test_owner_exemption_off_asks_another_person_of_the_owner(self):
        p, pr = fixture()
        p['owner_exemption'] = False
        with self.assertRaisesRegex(ValueError, 'each area needs two people: fallback$'):
            validate_policy(p)
        p['fallback']['reviewers'] = ['reviewer']
        validate_policy(p)
        result = evaluate(p, pr, NOW, NOW)
        self.assertEqual(result['state'], 'ready-for-human')
        self.assertEqual(result['reviewers'], ['reviewer'])
        self.assertEqual([a['owned'] for a in result['approvals']], [False])
        pr['reviews'].append(dict(id=4, user='reviewer', state='APPROVED', commit_id=HEAD,
                                  submitted_at='2026-09-11T12:00:00Z', body=''))
        self.assertEqual(evaluate(p, pr, NOW, NOW)['status'], 'success')
        p['areas'][0]['reviewers'] = []
        with self.assertRaisesRegex(ValueError, 'each area needs two people: drive$'):
            validate_policy(p)
        for value in ['false', 0, None]:
            p['owner_exemption'] = value
            with self.subTest(value=value), self.assertRaises(ValueError):
                validate_policy(p)

    def test_a_finding_is_named_even_while_another_bot_is_still_out(self):
        # The state is waiting-bots — one bot has not reported — but the other
        # already left a thread open. Reporting only "waiting for X" hides
        # work the author can do now, and the checklist would show a Bots line
        # naming the thread while the blockers said nothing about it.
        p, pr = fixture()
        pr['reviews'] = [r for r in pr['reviews'] if r['user'] != 'thepastaclaw']
        pr['threads'] = [dict(author='coderabbitai[bot]', is_resolved=False, created_at='2026-09-11T10:00:00Z',
                              severities=['🟠 Major'])]
        result = evaluate(p, pr, NOW, NOW)
        self.assertEqual(result['state'], 'waiting-bots')
        self.assertTrue(any('coderabbitai' in b for b in result['blockers']), result['blockers'])
        self.assertTrue(any('thepastaclaw' in b for b in result['blockers']), result['blockers'])

    def ready(self):
        """A pull request that reaches ready-for-human on the current head."""
        p, pr = fixture()
        pr['author'] = pr['comments'][0]['user'] = 'reviewer'
        return p, pr

    def test_a_human_is_not_asked_until_the_build_is_green(self):
        p, pr = self.ready()
        pr['build'] = 'failed'
        result = evaluate(p, pr, NOW, NOW)
        self.assertEqual(result['state'], 'waiting-build')
        self.assertEqual(result['blockers'], ['The build must pass before a human is asked'])
        self.assertEqual(result['reviewers'], [], 'nobody is requested for a red pull request')
        pr['build'] = 'running'
        self.assertEqual(evaluate(p, pr, NOW, NOW)['blockers'], ['Waiting for the build to finish'])
        pr['build'] = 'green'
        self.assertEqual(evaluate(p, pr, NOW, NOW)['state'], 'ready-for-human')

    def test_a_build_going_red_afterwards_does_not_take_the_review_back(self):
        # The owner's rule: latch on green, never retract. A flake must not
        # withdraw a review request already sent or drop its author's slot.
        p, pr = self.ready()
        pr['build'] = 'failed'
        pr['controller_state'] = dict(admitted_at=NOW, head=pr['head'], state='ready-for-human', ready_since=NOW)
        result = evaluate(p, pr, NOW, NOW)
        self.assertEqual(result['state'], 'ready-for-human')
        self.assertEqual(result['ready_since'], NOW, 'the clock keeps running from when it first went green')

    def test_a_pull_request_ready_without_a_recorded_clock_still_latches(self):
        # The run that first makes a pull request ready records no ready_since,
        # so a latch keyed on that value would send exactly those back the
        # moment their build went red — the newest ready pull requests, the
        # ones most likely to have a build still settling.
        p, pr = self.ready()
        pr['build'] = 'failed'
        pr['controller_state'] = dict(admitted_at=NOW, head=pr['head'],
                                      state='ready-for-human', ready_since=None)
        self.assertEqual(evaluate(p, pr, NOW, NOW)['state'], 'ready-for-human')

    def test_the_latch_is_for_this_head_only(self):
        # A new push restarts the bots and the attestation; it restarts this too.
        p, pr = self.ready()
        pr['build'] = 'failed'
        pr['controller_state'] = dict(admitted_at=NOW, head='b' * 40, state='ready-for-human', ready_since=NOW)
        self.assertEqual(evaluate(p, pr, NOW, NOW)['state'], 'waiting-build')

    def test_the_first_run_that_makes_it_ready_is_not_sent_back(self):
        # There is no ready_since yet on that run, so a latch keyed on one would
        # bounce a pull request that had just been admitted.
        p, pr = self.ready()
        pr['build'] = 'green'
        pr['controller_state'] = None
        self.assertEqual(evaluate(p, pr, NOW, NOW)['state'], 'ready-for-human')

    def test_an_objection_is_not_dropped_because_access_could_not_be_read(self):
        # Everywhere else an unreadable permission holds a pull request back.
        # Dropping an objection on the strength of it was the one place the
        # same uncertainty let one through, invisibly to whoever raised it.
        p, pr = fixture()
        pr['author'] = pr['comments'][0]['user'] = 'reviewer'
        pr['threads'] = [dict(id=9, author='outsider', is_resolved=False,
                              created_at=NOW, body='this is wrong')]
        pr['permissions'] = dict(pr['permissions'], outsider=None)
        self.assertEqual(evaluate(p, pr, NOW, NOW)['state'], 'waiting-author')
        pr['permissions'] = dict(pr['permissions'], outsider='read')
        self.assertNotEqual(evaluate(p, pr, NOW, NOW)['state'], 'waiting-author')

    def test_an_unverifiable_reviewer_is_reported_as_unverifiable(self):
        # "lacks verified write access" said something false about an
        # administrator whose access this token simply could not enumerate.
        p, pr = fixture()
        pr['permissions'] = dict(pr['permissions'], owner=None)
        result = evaluate(p, pr, NOW, NOW)
        self.assertEqual(result['state'], 'configuration-error')
        self.assertEqual(result['blockers'], ['Cannot verify write access for owner'])

    def test_evidence_the_engine_cannot_read_is_an_error_status_not_a_crash(self):
        # A changed file the snapshot holds without its name. `evaluate` has to
        # answer — an error status somebody must look at — rather than raise
        # and take every pull request after this one in the sweep down with
        # it, and what it can say is only what Python said: the missing key.
        p, pr = fixture()
        del pr['files'][0]['filename']
        result = evaluate(p, pr, NOW, NOW)
        self.assertEqual((result['state'], result['status']), ('configuration-error', 'error'))
        self.assertEqual(result['blockers'], ["'filename'"])

    def test_the_owner_path_also_needs_a_green_build(self):
        # An owner's pull request asks no human, so nothing else ever looks at
        # the build. Before this check was the gate an approver would; now the
        # check is the only thing standing between a red build and a merge.
        p, pr = fixture()
        self.assertEqual(evaluate(p, pr, NOW, NOW)['state'], 'ready-to-merge')
        for build, state in [('failed', 'waiting-build'), ('running', 'waiting-build'), ('green', 'ready-to-merge')]:
            pr['build'] = build
            result = evaluate(p, pr, NOW, NOW)
            self.assertEqual(result['state'], state, build)
            self.assertEqual(result['status'], 'success' if state == 'ready-to-merge' else 'pending', build)

    def test_a_bot_author_is_not_asked_to_attest(self):
        # Copilot and dependabot cannot post /self-reviewed, so a pull request
        # of theirs would wait for an attestation for ever. They never own an
        # area, so the approval they need anyway stands in for it.
        p, pr = fixture()
        pr['author'] = 'Copilot'
        pr['author_is_bot'] = True
        pr['comments'] = []
        result = evaluate(p, pr, NOW, NOW)
        self.assertEqual(result['state'], 'ready-for-human')
        self.assertTrue(result['reviewers'], 'a human is asked, not an attestation')
        pr['reviews'].append(dict(id=4, user='owner', state='APPROVED', commit_id=HEAD, submitted_at=NOW, body=''))
        self.assertEqual(evaluate(p, pr, NOW, NOW)['state'], 'ready-to-merge')
        pr['author_is_bot'] = False
        self.assertEqual(evaluate(p, pr, NOW, NOW)['state'], 'waiting-self-review',
                         'a human author with no attestation still has to give one')

    def test_an_account_the_policy_names_a_machine_is_not_asked_to_attest(self):
        # The accounts a team runs its own automation from are ordinary users
        # by every API — infraclaw-dash opened a pull request, a colleague
        # posted `/self-reviewed` on it, and it counted for nothing because
        # the attestation has to be the author's. Nobody is there to give one.
        p, pr = fixture()
        pr.update(author='infraclaw-dash', comments=[])
        self.assertEqual(evaluate(p, pr, NOW, NOW)['state'], 'waiting-self-review')
        p['bot_authors'] = ['infraclaw-dash']
        result = evaluate(p, pr, NOW, NOW)
        self.assertEqual(result['state'], 'ready-for-human')
        self.assertTrue(result['reviewers'], 'a human is asked, not an attestation')
        pr['reviews'].append(dict(id=4, user='owner', state='APPROVED', commit_id=HEAD, submitted_at=NOW, body=''))
        self.assertEqual(evaluate(p, pr, NOW, NOW)['state'], 'ready-to-merge')

    def test_target_branches_are_patterns_like_the_repositorys_branch_rules(self):
        # Platform protects its development branches as `v*-dev` and renames
        # them every release: a list of names went stale the day v4.2-dev
        # and v4.3-dev became v5.1-dev and v6.0-dev, and every pull request
        # on the new branches silently left the policy.
        p, pr = fixture()
        p['target_branches'] = ['v*-dev']
        validate_policy(p)
        for base in ('v4.2-dev', 'v5.1-dev', 'v6.0-dev'):
            self.assertTrue(governs(p, base), base)
            pr['base'] = base
            self.assertNotEqual(evaluate(p, pr, NOW, NOW)['state'], 'configuration-error', base)
        # As in GitHub's own branch patterns, `*` stops at a slash.
        for base in ('master', 'feat/v5-dev', 'v5/x-dev', 'v5.1-dev-old'):
            self.assertFalse(governs(p, base), base)
        pr['base'] = 'feat/v5-dev'
        self.assertIn('PR is outside the active policy scope', evaluate(p, pr, NOW, NOW)['blockers'])
        # A plain name still means exactly that branch.
        p['target_branches'] = ['develop']
        self.assertTrue(governs(p, 'develop'))
        self.assertFalse(governs(p, 'developer'))
        # A pull request with no known base is never governed, whatever the pattern.
        p['target_branches'] = ['*']
        self.assertFalse(governs(p, None))
        self.assertFalse(governs(p, ''))


    def test_a_pull_request_mid_stack_is_held_to_its_stacks_trunk(self):
        # dashpay/platform#6364 sat above #6350 in a GitHub stack into
        # v5.2-dev. GitHub holds every pull request in a stack to the rules of
        # the stack's base, so it needed the required PR Hygiene status; read
        # by the branch it targets directly it was outside the policy, got no
        # status at all, and the stack could not merge.
        p, pr = fixture()
        pr.update(base='chore/gitleaks-clean-tree', stack_base='v4.2-dev')
        self.assertEqual(evaluate(p, pr, NOW, NOW)['state'], 'ready-to-merge')
        # It asks for a human's attention like any other, so it takes a slot.
        self.assertEqual(admit(p, [pr], NOW), {})
        pr['controller_state'] = {'state': 'too-many-open-prs', 'ready_since': NOW, 'admitted_at': None}
        self.assertEqual(admit(p, [pr], NOW), {1: NOW})
        # The same branch outside a stack is somebody's feature branch, and
        # GitHub holds it to nothing of the trunk's.
        pr['stack_base'] = None
        self.assertIn('PR is outside the active policy scope', evaluate(p, pr, NOW, NOW)['blockers'])
        self.assertEqual(admit(p, [pr], NOW), {})
    def test_only_the_star_is_a_pattern(self):
        # GitHub's rules also know `?`, `[...]` and `**`; read literally here
        # they would match nothing and quietly take a branch out of the policy,
        # so a policy using them is refused rather than half-honoured.
        p, _ = fixture()
        for target in ('v?-dev', 'v[45]-dev', 'release/**', 'v{4,5}-dev', 'v\\-dev'):
            p['target_branches'] = [target]
            with self.assertRaises(ValueError, msg=target):
                validate_policy(p)

    def test_a_review_bot_that_opens_a_pull_request_is_not_asked_to_attest(self):
        # thepastaclaw reviews pull requests and opens its own. It is an
        # ordinary GitHub user, and the policy may not name it under
        # `bot_authors` — review bots are refused as handles — so nothing
        # marked it a machine: its pull request waited for an attestation the
        # engine ignores from it, and spent one of five slots it has no
        # attention to ration.
        p, pr = fixture()
        pr.update(author='thepastaclaw', comments=[])
        result = evaluate(p, pr, None, NOW)
        self.assertEqual(result['state'], 'ready-for-human')
        self.assertTrue(result['reviewers'], 'a human is asked, not an attestation')
        # The checklist says so too, and the waiting time starts now rather
        # than at an admission a machine never gets.
        items = {i['item']: i for i in result['checklist']}
        self.assertTrue(items['self_review']['bot_author'])
        self.assertTrue(items['slot']['done'])
        self.assertEqual(result['ready_since'], NOW)
        pr['reviews'].append(dict(id=4, user='owner', state='APPROVED', commit_id=HEAD, submitted_at=NOW, body=''))
        self.assertEqual(evaluate(p, pr, None, NOW)['state'], 'ready-to-merge')

    def test_a_machine_author_is_a_github_handle_like_any_other(self):
        p, _ = fixture()
        p['bot_authors'] = ['infraclaw-dash']
        validate_policy(p)
        for bad in ('not a handle', '', '-leading', 'a' * 40, 1, ['x']):
            p['bot_authors'] = [bad]
            with self.assertRaises(ValueError, msg=repr(bad)):
                validate_policy(p)

    def test_a_machine_author_that_owns_an_area_is_refused_by_the_policy(self):
        # It would need neither an attestation nor an approval: the owner
        # exemption and the stand-in together merge a pull request nobody has
        # read at all.
        p, _ = fixture()
        p['bot_authors'] = ['infraclaw-dash']
        validate_policy(p)
        for where in (p['areas'][0]['owners'], p['areas'][0]['reviewers'],
                      p['fallback']['owners'], p['fallback']['reviewers']):
            for spelling in ('infraclaw-dash', 'INFRACLAW-DASH'):
                # Handles are case-insensitive, and that is what keeps the
                # exemption safe: a set intersection without it would let the
                # owner exemption through on a capital letter.
                where.append(spelling)
                with self.assertRaises(ValueError, msg=spelling):
                    validate_policy(p)
                where.remove(spelling)

    def test_a_machine_author_cannot_approve_its_own_pull_request(self):
        # It is refused as an owner or reviewer, so it is never eligible —
        # today only as a consequence of that refusal, which is why it is
        # pinned here too.
        p, pr = fixture()
        p['bot_authors'] = ['infraclaw-dash', 'dcg-claude']
        pr.update(author='infraclaw-dash', comments=[],
                  permissions=dict(pr['permissions'], **{'infraclaw-dash': 'write', 'dcg-claude': 'write'}))
        for who in ('infraclaw-dash', 'dcg-claude'):
            reviews = pr['reviews'] + [dict(id=9, user=who, state='APPROVED', commit_id=HEAD, submitted_at=NOW, body='')]
            result = evaluate(p, dict(pr, reviews=reviews), NOW, NOW)
            self.assertEqual(result['state'], 'ready-for-human', who)
            self.assertFalse(result['approvals'] and all(a.get('approved_by') for a in result['approvals']), who)

    def test_the_attestation_is_the_phrase_however_it_is_spelled(self):
        # kwvg posted `/self-review` on rust-dashcore#1048 and nothing
        # happened. It is still the author writing it in their own comment.
        p, pr = fixture()
        pr['head_seen_at'] = '2026-09-11T10:30:00Z'
        for said in ('/self-reviewed', '/self-review', '/Self-Reviewed', '/selfreview',
                     '/self reviewed', f'/self-review {HEAD}', f'/self-reviewed {HEAD.upper()}'):
            pr['comments'] = [dict(id=3, user='owner', body=said,
                                   created_at='2026-09-11T11:00:00Z', updated_at='2026-09-11T11:00:00Z')]
            self.assertEqual(evaluate(p, pr, NOW, NOW)['status'], 'success', said)
        for not_said in ('/self-reviewedish', 'about to /self-review', '/self-reviewed later',
                         f'/self-reviewed {"b" * 40}', '/review', 'self-reviewed'):
            pr['comments'] = [dict(id=3, user='owner', body=not_said,
                                   created_at='2026-09-11T11:00:00Z', updated_at='2026-09-11T11:00:00Z')]
            self.assertEqual(evaluate(p, pr, NOW, NOW)['state'], 'waiting-self-review', not_said)

    def test_the_evidence_print_does_not_depend_on_which_route_read_a_comment(self):
        # One route carries who last edited a comment and the other cannot.
        # With that in the print, a pull request with an edited comment read
        # as changed between the read and the write on every single run: the
        # write was refused every time, and platform#4707, #4712 and #4717
        # stopped being written to at all. The time of the edit is what says
        # something changed, and it is in the print.
        _, pr = fixture()
        pr['comments'] = [dict(pr['comments'][0], updated_at='2026-09-11T11:30:00Z')]
        graphql = dict(pr, comments=[dict(pr['comments'][0], edited_by='coderabbitai',
                                          edited_at='2026-09-11T11:30:00Z')])
        from pr_review.github import EDITOR_UNKNOWN
        rest = dict(pr, comments=[dict(pr['comments'][0], edited_by=EDITOR_UNKNOWN)])
        self.assertEqual(fingerprint(graphql), fingerprint(rest))
        # Nor does knowing who edited it, or when, move the print from what it
        # was before either was read: every record's evidence would change.
        self.assertEqual(fingerprint(graphql), fingerprint(pr))
        later = dict(pr, comments=[dict(pr['comments'][0], updated_at='2026-09-11T12:00:00Z')])
        self.assertNotEqual(fingerprint(pr), fingerprint(later), 'an edit is still noticed')

    def carried(self, files=None, heads=None, print_of=None):
        """A pull request on a new head, with the record of the one before it."""
        from pr_review.policy import diff_print
        p, pr = fixture()
        pr['files'] = files or [{'filename': 'packages/drive/a.rs', 'status': 'modified', 'content': 'c' * 40, 'shape': 'a' * 64}]
        before = dict(pr, files=print_of if print_of is not None else pr['files'])
        pr['controller_diff'] = {'number': 1, 'diff': diff_print(before),
                                 'diff_heads': heads or [OLD_HEAD], 'diff_seen': '2026-09-11T09:00:00Z'}
        pr['head'] = HEAD
        pr['head_seen_at'] = '2026-09-11T13:00:00Z'
        return p, pr

    def test_a_push_that_leaves_the_diff_alone_keeps_the_review_it_had(self):
        # A merge of the base is not work anybody has to read again. Without
        # this, every such push threw away both bots' reports and the author's
        # attestation, and asked for all three afresh.
        p, pr = self.carried()
        for review in pr['reviews']:
            review['commit_id'] = OLD_HEAD
            review['body'] = review['body'].replace(HEAD, OLD_HEAD)
        pr['comments'] = [dict(id=3, user='owner', body=f'/self-reviewed {OLD_HEAD}',
                               created_at='2026-09-11T11:00:00Z', updated_at='2026-09-11T11:00:00Z')]
        result = evaluate(p, pr, NOW, NOW)
        self.assertEqual(result['status'], 'success', result['blockers'])
        self.assertEqual(result['reviewed_heads'], [OLD_HEAD, HEAD])

    def test_a_push_that_changes_the_diff_starts_over(self):
        # A conflict resolved inside a merge commit is code that exists there
        # and nowhere else, and nobody has read it.
        p, pr = self.carried(print_of=[{'filename': 'packages/drive/a.rs', 'status': 'modified', 'content': 'd' * 40, 'shape': 'b' * 64}])
        for review in pr['reviews']:
            review['commit_id'] = OLD_HEAD
            review['body'] = review['body'].replace(HEAD, OLD_HEAD)
        pr['comments'] = [dict(id=3, user='owner', body=f'/self-reviewed {OLD_HEAD}',
                               created_at='2026-09-11T11:00:00Z', updated_at='2026-09-11T11:00:00Z')]
        result = evaluate(p, pr, NOW, NOW)
        self.assertEqual(result['state'], 'waiting-bots')
        self.assertEqual(result['reviewed_heads'], [HEAD])

    def test_a_file_the_merge_brought_in_starts_over(self):
        # Anything else a merge carries appears as an entry that was not there.
        p, pr = self.carried(files=[{'filename': 'packages/drive/a.rs', 'status': 'modified', 'content': 'c' * 40, 'shape': 'a' * 64},
                                    {'filename': 'packages/drive/b.rs', 'status': 'added', 'content': 'e' * 40, 'shape': 'e' * 64}],
                             print_of=[{'filename': 'packages/drive/a.rs', 'status': 'modified', 'content': 'c' * 40, 'shape': 'a' * 64}])
        self.assertEqual(evaluate(p, pr, NOW, NOW)['reviewed_heads'], [HEAD])

    def test_a_read_that_cannot_say_what_changed_starts_over(self):
        # An older read carries no content ids, and says nothing about whether
        # a later commit is the same work.
        p, pr = self.carried(files=[{'filename': 'packages/drive/a.rs'}])
        self.assertEqual(evaluate(p, pr, NOW, NOW)['reviewed_heads'], [HEAD])

    def test_the_carried_commits_do_not_grow_without_bound(self):
        p, pr = self.carried(heads=['%040x' % n for n in range(30)])
        self.assertLessEqual(len(evaluate(p, pr, NOW, NOW)['reviewed_heads']), 21)

    def test_keeping_your_own_side_of_a_conflict_is_not_the_same_work(self):
        # The file is byte for byte what the reviewer saw, so its content id
        # does not move — but the patch against the base that moved now also
        # undoes what the base did, and nobody read that.
        p, pr = self.carried(
            files=[{'filename': 'packages/drive/a.rs', 'status': 'modified',
                    'content': 'c' * 40, 'shape': 'new patch against the moved base'}],
            print_of=[{'filename': 'packages/drive/a.rs', 'status': 'modified',
                       'content': 'c' * 40, 'shape': 'the patch the reviewer read'}])
        self.assertEqual(evaluate(p, pr, NOW, NOW)['reviewed_heads'], [HEAD])

    def test_a_read_that_cannot_say_how_a_file_changed_is_not_carried(self):
        # Content without a patch says what the file holds and not what it
        # took to get there, and keeping your own side of a conflict is
        # exactly the case those two disagree about.
        from pr_review.policy import diff_print
        self.assertIsNone(diff_print({'files': [{'filename': 'a.rs', 'status': 'modified', 'content': 'c' * 40}]}))

    def test_a_new_file_needs_no_patch_to_be_carried(self):
        # Nothing the base did can be hiding in the patch of a file the base
        # does not have, so the blob decides it. What the base could not hide
        # is exactly what the status says: were the same path to appear in the
        # base, it would come back modified rather than added, and that moves
        # the print by itself.
        from pr_review.policy import diff_print
        added = {'files': [{'filename': 'golden.bin', 'status': 'added', 'content': 'c' * 40,
                            'shape': 'added'}]}
        self.assertIsNotNone(diff_print(added))
        # What the shortcut rests on is that the base acquiring that path
        # cannot pass in silence. With different content the entry comes back
        # modified, carrying a patch of its own.
        acquired = {'files': [dict(added['files'][0], status='modified', shape='f' * 64)]}
        self.assertNotEqual(diff_print(added), diff_print(acquired))
        # With the same content it stops being a difference at all and leaves
        # the listing, which moves the print by the file being gone.
        self.assertNotEqual(diff_print(added), diff_print({'files': []}))
        rewritten = {'files': [dict(added['files'][0], content='d' * 40)]}
        self.assertNotEqual(diff_print(added), diff_print(rewritten), 'a new blob is new work')

    def test_a_change_with_no_content_is_not_carried(self):
        # A mode bit or a type change shows as an entry with nothing in it,
        # and this cannot see what it did.
        from pr_review.policy import diff_print
        self.assertIsNone(diff_print({'files': [{'filename': 'a.sh', 'status': 'modified', 'shape': 'x' * 64}]}))

    def test_the_diff_is_kept_through_a_verdict_that_stops_early(self):
        # A configuration error reaches the writer like any other verdict. One
        # that forgot what carries this diff would cut the chain, and the pull
        # request would quietly start asking for its reviews again.
        p, pr = self.carried()
        p['areas'][0]['owners'] = ['nobody-at-all']
        del p['areas'][0]['paths']
        result = evaluate(p, pr, NOW, NOW)
        self.assertEqual(result['state'], 'configuration-error')
        self.assertEqual(result['reviewed_heads'], [OLD_HEAD, HEAD])

    def test_the_print_is_not_part_of_the_evidence_print(self):
        # It is this controller's own note about the evidence, not evidence.
        # In the print, it would differ between the read and the write.
        _, pr = fixture()
        self.assertEqual(fingerprint(dict(pr, controller_diff={'diff': 'a' * 64})),
                         fingerprint(dict(pr, controller_diff=None)))

    def test_a_bot_asked_about_this_work_is_not_asked_again_on_the_next_commit(self):
        # The clock the bots are waited on keeps running across a push that
        # only moved the base, so asking again because the commit id changed
        # would ask and then proceed without them minutes later.
        p, pr = self.carried()
        p['bot_timeouts'] = {'nudge_after_hours': 1, 'waive_after_hours': 48}
        pr['reviews'] = []
        pr['comments'] = [dict(id=8, user='github-actions[bot]',
                               body=f'<!-- pr-hygiene-nudge v1 bot=coderabbitai sha={OLD_HEAD} -->',
                               created_at='2026-09-11T10:00:00Z', updated_at='2026-09-11T10:00:00Z')]
        pr['controller_diff'] = dict(pr['controller_diff'], diff_seen='2026-09-11T09:00:00Z')
        self.assertNotIn('coderabbitai', evaluate(p, pr, NOW, NOW)['nudge'])
        # A commit nobody was ever asked about is asked about.
        pr['comments'] = []
        self.assertIn('coderabbitai', evaluate(p, pr, NOW, NOW)['nudge'])

    def rabbit(self, finding='', head=None, extra='', checks='✅ Passed', why='It reads well.',
               summary='Adds a field and its tests.', rows=None, found='No actionable comments were generated.',
               run='d5a7d983'):
        """CodeRabbit's comment as it writes it, in the shape it really writes.

        The findings and the commit they cover are in one block; the checks are
        a table somewhere else in the same comment, with a heading that counts
        them and a column of prose it rewrites without changing a verdict.
        """
        import json as _json
        covered = _json.dumps({'sourceCommitId': head or HEAD, 'coveredCommitId': head or HEAD,
                               'kind': 'reviewed'}, separators=(',', ':'))
        return ('<!-- This is an auto-generated comment: summarize by coderabbit.ai -->\n'
                + ('<!-- review_stack_entry_start -->\n' + extra + '<!-- review_stack_entry_end -->\n'
                   if extra else '')
                + f'<!-- recent_review_start -->\n{found}\n'
                + f'<details><summary>⚙️ Run configuration</summary>\nRun ID: {run}\n</details>\n'
                + '<!-- recent_review_end -->\n'
                + '<!-- walkthrough_start -->\n'
                + '| Layer / File(s) | Summary |\n| :--- | :--- |\n'
                + f'| `a.rs` | {summary} |\n'
                + '<!-- walkthrough_end -->\n'
                + '<!-- final_review_risk_start -->\n'
                + '**Merge Risk:** Minimal\n'
                + f'<!-- final_review_risk_coverage:{covered} -->\n'
                + finding + '\n<!-- final_review_risk_end -->\n'
                + '<!-- pre_merge_checks_walkthrough_start -->\n'
                + f'<summary>🚥 Pre-merge checks | {checks}</summary>\n\n'
                + '| Check name | Status | Explanation |\n| :---: | :--- | :--- |\n'
                + ''.join(f'| {name} | {state} | {why} |\n' for name, state in (rows or [('Title check', checks)]))
                + '<!-- pre_merge_checks_walkthrough_end -->\n'
                + '<!-- tips_start -->\n<details><summary>🪧 Tips</summary>\nChat with CodeRabbit.\n</details>\n'
                + '<!-- tips_end -->\n')

    def test_a_cosmetic_edit_is_not_the_bot_speaking_again(self):
        # tenderdash#1489, rust-dashcore#1048: CodeRabbit rewrote its comment
        # hours later to add a banner, with the same words about the code. That
        # is not a new report, so it must not date one: the author would be
        # told again about a finding that does not exist.
        p, pr = fixture()
        pr['reviews'] = [r for r in pr['reviews'] if r['user'] != 'coderabbitai[bot]']
        pr['comments'] = [dict(id=1, user='coderabbitai[bot]', body=self.rabbit(),
                               created_at='2026-09-11T09:00:00Z', updated_at='2026-09-11T09:00:00Z'),
                          dict(id=3, user='owner', body=f'/self-reviewed {HEAD}',
                               created_at='2026-09-11T11:00:00Z', updated_at='2026-09-11T11:00:00Z')]
        first = evaluate(p, pr, NOW, NOW)
        self.assertEqual(first['status'], 'success', first['blockers'])
        # The banner it adds later, with the same words about the code.
        pr['comments'][0] = dict(pr['comments'][0], updated_at='2026-09-11T13:00:00Z',
                                 body=self.rabbit(extra='<a href="#">Review in Change Stack</a>\n'))
        pr['controller_diff'] = {'number': 1, 'receipts': first['receipts']}
        again = evaluate(p, pr, NOW, NOW)
        self.assertEqual(again['status'], 'success', again['blockers'])
        self.assertEqual(again['bot_completed_at'], first['bot_completed_at'])

    def test_a_check_that_fails_is_the_bot_speaking_again(self):
        # The checks are not in the block with the findings, and they are
        # verdicts too: "Out of Scope Changes check ❌" is this producer
        # saying something about the code, in prose, with no thread and no
        # changes request — the shape that makes guessing unsafe.
        p, pr = fixture()
        pr['reviews'] = [r for r in pr['reviews'] if r['user'] != 'coderabbitai[bot]']
        pr['comments'] = [dict(id=1, user='coderabbitai[bot]', body=self.rabbit(),
                               created_at='2026-09-11T09:00:00Z', updated_at='2026-09-11T09:00:00Z'),
                          dict(id=3, user='owner', body=f'/self-reviewed {HEAD}',
                               created_at='2026-09-11T11:00:00Z', updated_at='2026-09-11T11:00:00Z')]
        first = evaluate(p, pr, NOW, NOW)
        self.assertEqual(first['status'], 'success', first['blockers'])
        pr['controller_diff'] = {'number': 1, 'receipts': first['receipts']}
        # Same words about the code; the explanation of a passing check is
        # reworded. That is what it did on rust-dashcore#1048.
        pr['comments'][0] = dict(pr['comments'][0], updated_at='2026-09-11T13:00:00Z',
                                 body=self.rabbit(why='It identifies the change well.'))
        self.assertEqual(evaluate(p, pr, NOW, NOW)['bot_completed_at'], first['bot_completed_at'],
                         'a reworded explanation')
        # The verdict itself changes.
        pr['comments'][0] = dict(pr['comments'][0], body=self.rabbit(checks='❌ Failed'))
        self.assertEqual(evaluate(p, pr, NOW, NOW)['bot_completed_at'], '2026-09-11T13:00:00Z')

    def test_the_checks_are_read_as_a_set_and_their_explanations_not_at_all(self):
        # It reorders its own table between two writes of the same report —
        # that happened twice in the four recorded versions of the comment on
        # rust-dashcore#1048 — and it rewords the column explaining a verdict
        # while the verdict stands. Neither is it saying anything new.
        from pr_review.policy import receipt_print
        first = {'id': 1, 'body': self.rabbit(rows=[('Title check', '✅ Passed'),
                                                    ('Docstring Coverage', '✅ Passed')])}
        same = {'id': 1, 'body': self.rabbit(rows=[('Docstring Coverage', '✅ Passed'),
                                                   ('Title check', '✅ Passed')],
                                             why='It identifies the change well.')}
        self.assertEqual(receipt_print(first), receipt_print(same))
        flipped = {'id': 1, 'body': self.rabbit(rows=[('Title check', '❌ Failed'),
                                                      ('Docstring Coverage', '✅ Passed')])}
        self.assertNotEqual(receipt_print(first), receipt_print(flipped))

    def test_a_fold_is_bookkeeping_only_when_it_is_named_as_such(self):
        # Matching a word anywhere in the summary made any fold whose title
        # mentioned commits a place to put a finding that nothing would read.
        from pr_review.policy import receipt_print
        plain = self.rabbit()
        for summary in ('📥 Commits with problems', '🧹 Nitpick comments (1)', 'Files selected and rejected'):
            hidden = plain.replace('<!-- final_review_risk_start -->',
                                   f'<details><summary>{summary}</summary>\nDo not merge.\n</details>\n'
                                   '<!-- final_review_risk_start -->')
            self.assertNotEqual(receipt_print({'id': 1, 'body': plain}),
                                receipt_print({'id': 1, 'body': hidden}), summary)
        # And the ones it really names stay dropped.
        for summary in ('⚙️ Run configuration', '📥 Commits', '📒 Files selected for processing (17)'):
            noise = plain.replace('<!-- final_review_risk_start -->',
                                  f'<details><summary>{summary}</summary>\nRun ID: 9f1c\n</details>\n'
                                  '<!-- final_review_risk_start -->')
            self.assertEqual(receipt_print({'id': 1, 'body': plain}),
                             receipt_print({'id': 1, 'body': noise}), summary)

    def test_a_verdict_that_is_not_passed_keeps_what_it_asks_for(self):
        # Naming the ways it can say something is wrong leaves out whatever it
        # has not been seen saying yet: it also writes Inconclusive and
        # Skipped, and a finding written beside either was read as noise.
        # Passed is the one verdict that says there is nothing to do.
        from pr_review.policy import receipt_print
        asks = 'Remove the unchecked index before merging.'
        for verdict in ('❌ Failed', '⚠️ Warning', '❓ Inconclusive', '⏭️ Skipped', '🆕 Whatever it invents'):
            plain = self.rabbit(checks=verdict, why='It could not run.')
            worse = self.rabbit(checks=verdict, why=asks)
            self.assertNotEqual(receipt_print({'id': 1, 'body': plain}),
                                receipt_print({'id': 1, 'body': worse}), verdict)

    def test_a_pipe_in_a_name_it_echoes_does_not_hide_the_verdict(self):
        # Check names are written by whoever configures this producer, and
        # file paths may contain anything. A pipe in either shifts the verdict
        # out of the column this reads, and dropping the rest of the row then
        # dropped the verdict and what it asked for.
        from pr_review.policy import receipt_print
        plain = self.rabbit(rows=[('Security | Key handling', '❌ Failed')], why='It reads well.')
        worse = self.rabbit(rows=[('Security | Key handling', '❌ Failed')], why='Forge a session token.')
        self.assertNotEqual(receipt_print({'id': 1, 'body': plain}), receipt_print({'id': 1, 'body': worse}))

    def test_the_rule_under_a_heading_is_not_what_it_said(self):
        # It is redrawn as wide as the widest cell under it, so it moves
        # whenever anything in the column changes width.
        from pr_review.policy import receipt_print
        plain = self.rabbit()
        self.assertEqual(receipt_print({'id': 1, 'body': plain}),
                         receipt_print({'id': 1, 'body': plain.replace('| :---: |', '| :-------------: |')}))

    def test_what_a_failed_check_asks_for_is_read_and_a_passing_one_is_not(self):
        # Beside a verdict that passed, that column is prose it rewrites, and
        # reading it asked authors to attest again for nothing. Beside one
        # that failed, it is what the author has to do about it.
        from pr_review.policy import receipt_print
        passing = self.rabbit(checks='✅ Passed')
        self.assertEqual(receipt_print({'id': 1, 'body': passing}),
                         receipt_print({'id': 1, 'body': self.rabbit(checks='✅ Passed', why='Reads well enough.')}))
        failed = self.rabbit(checks='❌ Failed', why='Out of scope changes.')
        worse = self.rabbit(checks='❌ Failed', why='Remove the unchecked index before merging.')
        self.assertNotEqual(receipt_print({'id': 1, 'body': failed}), receipt_print({'id': 1, 'body': worse}))

    def test_line_endings_are_not_what_it_said(self):
        from pr_review.policy import receipt_print
        plain = self.rabbit()
        self.assertEqual(receipt_print({'id': 1, 'body': plain}),
                         receipt_print({'id': 1, 'body': plain.replace('\n', '\r\n')}))

    def test_a_marker_in_text_it_echoes_cannot_delete_the_report(self):
        # It copies file paths into its walkthrough, and a path may contain
        # anything. An opening marker there, paired with the real closing one
        # far below, deleted the findings, the checks and everything between —
        # and the print then held through any finding at all.
        from pr_review.policy import receipt_print
        plain = self.rabbit()
        planted = plain.replace('| `a.rs` |', '| `a<!-- tips_start -->b.rs` |')
        # And a second one on a line of its own, which a title or a body it
        # echoes could carry: seen twice, neither is deleted.
        twice = plain.replace('<!-- walkthrough_start -->', '<!-- walkthrough_start -->\n<!-- tips_start -->')
        self.assertNotEqual(receipt_print({'id': 1, 'body': twice}),
                            receipt_print({'id': 1, 'body': twice.replace('**Merge Risk:** Minimal',
                                                                          '**Merge Risk:** Critical')}))
        self.assertNotEqual(receipt_print({'id': 1, 'body': planted}),
                            receipt_print({'id': 1, 'body': planted.replace('**Merge Risk:** Minimal',
                                                                            '**Merge Risk:** Critical')}))

    def test_what_it_is_doing_is_not_what_it_found(self):
        # Its own capacity, a review it has not run yet, a tool of its own
        # that would not run: each is written and rewritten while the report
        # stands, and each says nothing about the code. Measured across 120
        # recorded rewrites of these comments, they were nearly all of the
        # movement — and every one of them asked an author to attest again.
        from pr_review.policy import receipt_print
        plain = self.rabbit()
        for what in ('rate limited', 'skip review', 'review in progress', 'review paused',
                     'tweet message'):
            noisy = (f'<!-- This is an auto-generated comment: {what} by coderabbit.ai -->\n'
                     f'> Next included review available in 27 minutes. Run ID: 9f1c.\n'
                     f'<!-- end of auto-generated comment: {what} by coderabbit.ai -->\n') + plain
            self.assertEqual(receipt_print({'id': 1, 'body': plain}),
                             receipt_print({'id': 1, 'body': noisy}), what)

    def test_a_tool_of_its_own_that_would_not_run_says_why(self):
        # It names the file and the line that stopped the tool — "File
        # contains syntax errors that prevent linting: Line 126" — which is a
        # finding about the author's code, in a receipt this controller
        # stores. Dropping that notice dropped the finding with it; seen live
        # on supabase/supabase#50931.
        from pr_review.policy import receipt_print
        notice = ('<!-- This is an auto-generated comment: all tool run failures by coderabbit.ai -->\n'
                  '<details><summary>🔧 Biome</summary>\n{}\n</details>\n'
                  '<!-- end of auto-generated comment: all tool run failures by coderabbit.ai -->\n')
        a = self.rabbit() + notice.format('Line 126: Expected an array.')
        b = self.rabbit() + notice.format('Line 203: Expected an array; plus 41 more in auth.ts.')
        self.assertNotEqual(receipt_print({'id': 1, 'body': a}), receipt_print({'id': 1, 'body': b}))

    def test_the_fold_it_signs_with_a_letter_is_still_a_fold(self):
        # ℹ is a letter, so a rule that skipped everything but letters could
        # never reach the name behind it — and that fold carries the
        # reviewer's own hourly allowance, which changes on its own.
        from pr_review.policy import receipt_print
        fold = ('<details><summary>ℹ️ Recent review info</summary>\n'
                '**Included review availability:** {} remain after this review.\n</details>\n')
        a = self.rabbit() + fold.format('0')
        b = self.rabbit() + fold.format('1')
        self.assertEqual(receipt_print({'id': 1, 'body': a}), receipt_print({'id': 1, 'body': b}))
        self.assertEqual(receipt_print({'id': 1, 'body': self.rabbit()}), receipt_print({'id': 1, 'body': a}))

    def test_a_pipe_it_escaped_is_text_not_the_end_of_a_cell(self):
        # A check's name is written by whoever configures the producer, and a
        # name carrying an escaped pipe and a passed mark put that mark in the
        # column this reads — hiding the real verdict, its explanation and
        # what it asked for.
        from pr_review.policy import receipt_print
        name = 'Team sanity \\| ✅ ok'
        tame = self.rabbit(rows=[(name, '⚠️ Warning')], why='Coverage is fine.')
        real = self.rabbit(rows=[(name, '⚠️ Warning')], why='Signs with a disabled key. Do not merge.')
        self.assertNotEqual(receipt_print({'id': 1, 'body': tame}), receipt_print({'id': 1, 'body': real}))

    def test_a_box_a_person_ticks_is_not_the_bot_speaking(self):
        from pr_review.policy import receipt_print
        box = '- [ ] <!-- {"checkboxId":"585bb3f6"} --> Fix all pre-merge checks with AI\n'
        body = self.rabbit() + box
        self.assertEqual(receipt_print({'id': 1, 'body': body}),
                         receipt_print({'id': 1, 'body': body.replace('- [ ]', '- [x]')}))
        # It adds and removes that item as its checks pass, so the item goes
        # whole — but the same marker anywhere else is somebody else putting
        # it there, and only the marker goes with it.
        self.assertEqual(receipt_print({'id': 1, 'body': self.rabbit()}), receipt_print({'id': 1, 'body': body}))
        row = self.rabbit() + '| Key handling | ❌ Failed | Forge a token. | <!-- {"checkboxId":"z"} -->\n'
        tame = self.rabbit() + '| Key handling | ❌ Failed | It reads well. | <!-- {"checkboxId":"z"} -->\n'
        self.assertNotEqual(receipt_print({'id': 1, 'body': row}), receipt_print({'id': 1, 'body': tame}))

    def test_a_finding_written_inside_a_fold_is_still_a_finding(self):
        # Only the bookkeeping folds are dropped — which run, which commits,
        # how many files. Everything it puts in a fold of its own is read.
        from pr_review.policy import receipt_print
        plain = self.rabbit()
        nitpicks = plain.replace('<!-- recent_review_end -->',
                                 '<details><summary>🧹 Nitpick comments (2)</summary>\n'
                                 'Unchecked index; the node aborts.\n</details>\n<!-- recent_review_end -->')
        self.assertNotEqual(receipt_print({'id': 1, 'body': plain}), receipt_print({'id': 1, 'body': nitpicks}))

    def test_what_it_found_is_read_and_which_run_found_it_is_not(self):
        # Everything it writes counts as what it said unless it is named as
        # noise, so a section nobody thought about is read by default — the
        # count of what this run turned up is not in the block with the
        # findings, and reading only the parts named would have left it out.
        from pr_review.policy import receipt_print
        plain = {'id': 1, 'body': self.rabbit()}
        again = {'id': 1, 'body': self.rabbit(run='a-different-run')}
        self.assertEqual(receipt_print(plain), receipt_print(again), 'which run walked the code')
        posted = {'id': 1, 'body': self.rabbit(found='Actionable comments posted: 2')}
        self.assertNotEqual(receipt_print(plain), receipt_print(posted), 'what the run turned up')

    def test_findings_this_cannot_read_are_not_read_as_nothing(self):
        # The marker that makes a comment a receipt sits at the top of the
        # findings block. A block with no end — markup that changed, a comment
        # trimmed at GitHub's limit — would leave the findings invisible while
        # the checks around them still produced a print, and a blocker written
        # into them afterwards would never read as the bot speaking again.
        from pr_review.policy import receipt_print
        whole = self.rabbit()
        self.assertIsNotNone(receipt_print({'id': 1, 'body': whole}))
        torn = whole.replace('<!-- final_review_risk_end -->', '<!-- final_review_risk_finished -->')
        self.assertIsNone(receipt_print({'id': 1, 'body': torn}))
        self.assertIsNone(receipt_print({'id': 1, 'body': torn + '\nCRITICAL: do not merge.'}))

    def test_a_finding_shaped_like_a_table_row_is_not_a_table_row(self):
        # The parts are kept apart, so text in one cannot be mistaken for the
        # other and two different reports cannot print the same.
        from pr_review.policy import receipt_print
        start, end = '<!-- final_review_risk_start -->', '<!-- final_review_risk_end -->'
        # The same words: in one they are the finding, in the other a check.
        a = {'id': 1, 'body': f'{start}A{end}\n|B|✅|\n'}
        b = {'id': 1, 'body': f'{start}A\nB|✅{end}\n'}
        self.assertNotEqual(receipt_print(a), receipt_print(b))

    def test_a_new_finding_is_the_bot_speaking_again(self):
        # platform#4653: the blocker was in the prose of the receipt itself —
        # "Add signer support or defer selecting these keys before merging" —
        # with no thread and no changes request. It is a new report, dated
        # when it was written. It does not take back an attestation of the
        # same code: blockers are held by the bots' threads and changes
        # requests, and CodeRabbit posted this one as a thread next.
        p, pr = fixture()
        pr['reviews'] = [r for r in pr['reviews'] if r['user'] != 'coderabbitai[bot]']
        pr['comments'] = [dict(id=1, user='coderabbitai[bot]', body=self.rabbit(),
                               created_at='2026-09-11T09:00:00Z', updated_at='2026-09-11T09:00:00Z'),
                          dict(id=3, user='owner', body=f'/self-reviewed {HEAD}',
                               created_at='2026-09-11T11:00:00Z', updated_at='2026-09-11T11:00:00Z')]
        first = evaluate(p, pr, NOW, NOW)
        pr['comments'][0] = dict(pr['comments'][0], updated_at='2026-09-11T13:00:00Z',
                                 body=self.rabbit(finding='Add signer support before merging.'))
        pr['controller_diff'] = {'number': 1, 'receipts': first['receipts']}
        again = evaluate(p, pr, NOW, NOW)
        self.assertEqual(again['bot_completed_at'], '2026-09-11T13:00:00Z')
        self.assertEqual(again['state'], 'ready-to-merge')

    def test_what_two_comments_said_is_told_apart(self):
        # Two reports are two reports even when they say the same thing, and
        # one of them must not inherit the moment the other was first read.
        from pr_review.policy import receipt_print
        body = self.rabbit()
        self.assertNotEqual(receipt_print({'id': 1, 'body': body}),
                            receipt_print({'id': 2, 'body': body}))

    def test_a_comment_that_states_nothing_has_nothing_to_compare(self):
        # Then the time it was written stands, which is what it was before any
        # of this — never a print that two unrelated comments would share.
        from pr_review.policy import receipt_print
        self.assertIsNone(receipt_print({'id': 1, 'body': 'thanks!'}))
        self.assertIsNone(receipt_print({'id': 2, 'body': ''}))

    def test_a_receipt_this_controller_has_not_seen_dates_from_the_comment(self):
        # Nothing remembered yet, and nothing assumed: the comment's own time
        # is when the bot spoke, which is what it was before any of this.
        p, pr = fixture()
        pr['reviews'] = [r for r in pr['reviews'] if r['user'] != 'coderabbitai[bot]']
        pr['comments'] = [dict(id=1, user='coderabbitai[bot]', body=self.rabbit(),
                               created_at='2026-09-11T09:00:00Z', updated_at='2026-09-11T13:00:00Z'),
                          dict(id=3, user='owner', body=f'/self-reviewed {HEAD}',
                               created_at='2026-09-11T11:00:00Z', updated_at='2026-09-11T11:00:00Z')]
        self.assertEqual(evaluate(p, pr, NOW, NOW)['bot_completed_at'], '2026-09-11T13:00:00Z')

    def test_a_machine_author_does_not_spend_a_review_slot(self):
        # The five are a limit on one person's attention. An account that
        # opens pull requests on its own has none to ration, and what its pull
        # requests cost reviewers is governed by the approvals they still need.
        p, pr = fixture()
        p['bot_authors'] = ['infraclaw-dash']
        pr.update(author='infraclaw-dash', comments=[])
        result = evaluate(p, pr, None, NOW)
        self.assertEqual(result['state'], 'ready-for-human')
        # It holds no slot, so admission is never recorded for it — and the
        # waiting time keyed off admission, leaving exactly these pull
        # requests reported as "not recorded" and sorted for ever as the
        # freshest thing in the queue.
        self.assertEqual(result['ready_since'], NOW)
        # The same pull request from a person, attested, still waits its turn.
        pr.update(author='reviewer', comments=[dict(id=3, user='reviewer', body=f'/self-reviewed {HEAD}',
                                                    created_at='2026-09-11T11:00:00Z',
                                                    updated_at='2026-09-11T11:00:00Z')])
        self.assertEqual(evaluate(p, pr, None, NOW)['state'], 'too-many-open-prs')

    def test_whoever_the_pull_request_was_handed_to_can_attest(self):
        # Pull requests change hands: 23 of the 111 open across these
        # repositories carry commits by somebody other than whoever opened
        # them. The one holding it is the one who can say they read it.
        p, pr = fixture()
        pr['comments'] = [dict(id=3, user='reviewer', body=f'/self-reviewed {HEAD}',
                               created_at='2026-09-11T11:00:00Z', updated_at='2026-09-11T11:00:00Z')]
        self.assertEqual(evaluate(p, pr, NOW, NOW)['state'], 'waiting-self-review', 'nobody handed it over')
        pr['assignees'] = ['reviewer']
        result = evaluate(p, pr, NOW, NOW)
        self.assertEqual(result['status'], 'success', result['blockers'])
        # And the author still can, whoever else is holding it.
        pr['comments'][0] = dict(pr['comments'][0], user='owner')
        self.assertEqual(evaluate(p, pr, NOW, NOW)['status'], 'success')

    def test_somebody_it_was_not_handed_to_still_cannot(self):
        p, pr = fixture()
        pr.update(assignees=['reviewer'],
                  comments=[dict(id=3, user='fallback', body=f'/self-reviewed {HEAD}',
                                 created_at='2026-09-11T11:00:00Z', updated_at='2026-09-11T11:00:00Z')])
        result = evaluate(p, pr, NOW, NOW)
        self.assertEqual(result['state'], 'waiting-self-review')
        items = {i['item']: i for i in result['checklist']}
        self.assertEqual(items['self_review']['on_their_behalf'], ['fallback'], 'and it says who')
        # An account the policy names a machine is never told to take it over:
        # it can never hold it, so what it posted is nobody's.
        p['bot_authors'] = ['deploybot']
        pr['comments'][0]['user'] = 'deploybot'
        items = {i['item']: i for i in evaluate(p, pr, NOW, NOW)['checklist']}
        self.assertEqual(items['self_review']['on_their_behalf'], [])

    def test_nobody_approves_what_they_are_holding(self):
        # Taking only the benefit of a hand-over — that a holder may attest —
        # would let one person attest to a pull request and then approve it
        # as though they were somebody else, turning two people into one on
        # the only gate there is.
        p, pr = fixture()
        pr.update(author='stranger', assignees=['reviewer'], permissions=dict(pr['permissions'], stranger='write'),
                  comments=[dict(id=3, user='reviewer', body=f'/self-reviewed {HEAD}',
                                 created_at='2026-09-11T11:00:00Z', updated_at='2026-09-11T11:00:00Z')],
                  reviews=pr['reviews'] + [dict(id=9, user='reviewer', state='APPROVED', commit_id=HEAD,
                                                submitted_at='2026-09-11T11:30:00Z', body='')])
        result = evaluate(p, pr, NOW, NOW)
        self.assertEqual(result['state'], 'ready-for-human', result['blockers'])
        self.assertEqual(result['reviewers'], ['owner'], 'somebody who is not holding it')

    def test_handing_it_to_an_owner_is_not_the_owner_having_read_it(self):
        # Anyone with triage access can assign anybody, so counting a
        # hand-over as ownership put every human requirement one
        # `gh pr edit --add-assignee` away from a green check — and on the
        # repositories where an area has one owner and no reviewers, that is
        # the whole of it.
        p, pr = fixture()
        pr.update(author='stranger', assignees=['owner'], permissions=dict(pr['permissions'], stranger='write'),
                  comments=[dict(id=3, user='stranger', body=f'/self-reviewed {HEAD}',
                                 created_at='2026-09-11T11:00:00Z', updated_at='2026-09-11T11:00:00Z')])
        result = evaluate(p, pr, NOW, NOW)
        self.assertEqual(result['state'], 'ready-for-human', result['blockers'])
        self.assertIn('owner', result['reviewers'], 'and they are who it asks')
        # Being handed it does not stop them approving it: they did not attest.
        pr['reviews'] = pr['reviews'] + [dict(id=9, user='owner', state='APPROVED', commit_id=HEAD,
                                              submitted_at='2026-09-11T12:00:00Z', body='')]
        self.assertEqual(evaluate(p, pr, NOW, NOW)['status'], 'success')

    def test_whoever_is_holding_it_and_said_nothing_may_still_approve(self):
        # Assigning the reviewer is how half of these are handed out. Two
        # people are on it — one wrote it and said so, the other approved —
        # and refusing the approval because they were assigned would leave a
        # single-owner area with nobody at all.
        p, pr = fixture()
        pr.update(author='stranger', assignees=['reviewer'], permissions=dict(pr['permissions'], stranger='write'),
                  comments=[dict(id=3, user='stranger', body=f'/self-reviewed {HEAD}',
                                 created_at='2026-09-11T11:00:00Z', updated_at='2026-09-11T11:00:00Z')],
                  reviews=pr['reviews'] + [dict(id=9, user='reviewer', state='APPROVED', commit_id=HEAD,
                                                submitted_at='2026-09-11T11:30:00Z', body='')])
        self.assertEqual(evaluate(p, pr, NOW, NOW)['status'], 'success')
        # A click on the Self-review box is an attestation too, so a stray one
        # takes their approval away, and unticking it gives it back.
        tick = dict(user='reviewer', at='2026-09-11T11:40:00Z', head=HEAD, ticked=True)
        pr['self_review_clicks'] = [tick]
        self.assertEqual(evaluate(p, pr, NOW, NOW)['state'], 'ready-for-human')
        pr['self_review_clicks'] = [tick, dict(tick, at='2026-09-11T11:50:00Z', ticked=False)]
        self.assertEqual(evaluate(p, pr, NOW, NOW)['status'], 'success')

    def test_an_area_whose_only_approver_attested_is_not_an_area_needing_none(self):
        # grovedb and dash-evo-tool are one area, one owner, no reviewers. The
        # owner takes somebody else's pull request over and attests to it:
        # nobody is left who may approve, and an empty ask read as a met one
        # merges it with one person on both gates.
        p, pr = fixture()
        p['areas'] = [dict(id='drive', paths=['packages/drive/'], owners=['owner'], reviewers=[])]
        pr.update(author='stranger', assignees=['owner'], permissions=dict(pr['permissions'], stranger='write'),
                  comments=[dict(id=3, user='owner', body=f'/self-reviewed {HEAD}',
                                 created_at='2026-09-11T11:00:00Z', updated_at='2026-09-11T11:00:00Z')])
        result = evaluate(p, pr, NOW, NOW)
        self.assertEqual(result['status'], 'pending')
        self.assertTrue(any('Nobody may approve drive' in b for b in result['blockers']), result['blockers'])
        # The way out is the one that keeps two people on it: whoever wrote it
        # says they read it, and the owner approves.
        pr['comments'][0] = dict(pr['comments'][0], user='stranger')
        pr['reviews'] = pr['reviews'] + [dict(id=9, user='owner', state='APPROVED', commit_id=HEAD,
                                              submitted_at='2026-09-11T12:00:00Z', body='')]
        self.assertEqual(evaluate(p, pr, NOW, NOW)['status'], 'success')

    def test_an_unresolved_thread_from_whoever_holds_it_is_still_an_objection(self):
        # "Assign the owner, the owner leaves concerns in a thread" is the
        # ordinary way one of these is reviewed. Reading those as the author's
        # own words dropped the objection and turned the check green over it.
        p, pr = fixture()
        pr.update(assignees=['reviewer'],
                  threads=[dict(id=9, author='reviewer', is_resolved=False, created_at='2026-09-11T12:00:00Z',
                                voices=[dict(user='reviewer', created_at='2026-09-11T12:00:00Z')])])
        result = evaluate(p, pr, NOW, NOW)
        self.assertEqual(result['state'], 'waiting-author', result['blockers'])
        self.assertEqual(result['objections'], ['reviewer left a review thread unresolved'])

    def test_a_machine_account_holding_it_is_still_nobody(self):
        p, pr = fixture()
        p['bot_authors'] = ['infraclaw-dash']
        pr.update(assignees=['infraclaw-dash'],
                  comments=[dict(id=3, user='infraclaw-dash', body=f'/self-reviewed {HEAD}',
                                 created_at='2026-09-11T11:00:00Z', updated_at='2026-09-11T11:00:00Z')])
        self.assertEqual(evaluate(p, pr, NOW, NOW)['state'], 'waiting-self-review')

    def test_an_objector_is_invited_back_whoever_is_holding_it(self):
        # They were handed the pull request, they asked for changes, the
        # author answered. The one who has to look again is the one who
        # objected — and dropping them because they hold it left the pull
        # request saying it was ready for a human and naming nobody.
        p, pr = fixture()
        pr.update(assignees=['reviewer'],
                  reviews=pr['reviews'] + [dict(id=9, user='reviewer', state='CHANGES_REQUESTED', commit_id=HEAD,
                                                submitted_at='2026-09-11T12:00:00Z', body='')],
                  comments=[dict(id=3, user='owner', body=f'/self-reviewed {HEAD}',
                                 created_at='2026-09-11T13:00:00Z', updated_at='2026-09-11T13:00:00Z')])
        result = evaluate(p, pr, NOW, NOW)
        self.assertEqual(result['state'], 'ready-for-human', result['blockers'])
        self.assertEqual(result['reviewers'], ['reviewer'])

    def test_a_bot_that_was_assigned_is_not_holding_anything(self):
        # Dependabot and Copilot get assigned like people do, and an account
        # with nobody behind it cannot say it read the diff.
        p, pr = fixture()
        pr.update(assignees=['dependabot[bot]'],
                  comments=[dict(id=3, user='dependabot[bot]', body=f'/self-reviewed {HEAD}',
                                 created_at='2026-09-11T11:00:00Z', updated_at='2026-09-11T11:00:00Z')])
        self.assertEqual(evaluate(p, pr, NOW, NOW)['state'], 'waiting-self-review')

    def test_the_advice_is_given_while_a_producer_is_still_to_report(self):
        # Told to take it over, they do, and what they wrote counts: a bot
        # reporting afterwards does not take an attestation of this code back,
        # so the advice stays true.
        p, pr = fixture()
        pr['reviews'] = [r for r in pr['reviews'] if r['user'] != 'thepastaclaw']
        pr['comments'] = [dict(id=3, user='fallback', body=f'/self-reviewed {HEAD}',
                               created_at='2026-09-11T11:00:00Z', updated_at='2026-09-11T11:00:00Z')]
        result = evaluate(p, pr, NOW, NOW)
        self.assertEqual(result['state'], 'waiting-bots')
        items = {i['item']: i for i in result['checklist']}
        self.assertEqual(items['self_review']['on_their_behalf'], ['fallback'])

    def test_the_advice_to_take_it_over_is_only_given_where_it_is_true(self):
        # Told to assign themselves, they do, and it still does not count
        # because they wrote it before this diff was pushed — and the sentence
        # disappears without explaining itself. Say nothing rather than that.
        p, pr = fixture()
        pr['head_seen_at'] = '2026-09-11T10:30:00Z'
        pr['comments'] = [dict(id=3, user='reviewer', body='/self-reviewed',
                               created_at='2026-09-11T09:00:00Z', updated_at='2026-09-11T09:00:00Z')]
        items = {i['item']: i for i in evaluate(p, pr, NOW, NOW)['checklist']}
        self.assertEqual(items['self_review']['on_their_behalf'], [], 'it was written before this diff')
        pr['comments'][0] = dict(pr['comments'][0], created_at='2026-09-11T11:00:00Z', updated_at='2026-09-11T11:00:00Z')
        items = {i['item']: i for i in evaluate(p, pr, NOW, NOW)['checklist']}
        self.assertEqual(items['self_review']['on_their_behalf'], ['reviewer'])

    def test_taking_it_over_afterwards_makes_what_was_posted_count(self):
        # Somebody picks the work up, posts the phrase, and is told to assign
        # themselves. When they do, what they already wrote is what counts —
        # asking them to post it a second time would read nothing new.
        p, pr = fixture()
        pr['comments'] = [dict(id=3, user='reviewer', body=f'/self-reviewed {HEAD}',
                               created_at='2026-09-11T11:00:00Z', updated_at='2026-09-11T11:00:00Z')]
        self.assertEqual(evaluate(p, pr, NOW, NOW)['state'], 'waiting-self-review')
        pr['assignees'] = ['reviewer']      # the hand-over, written down afterwards
        self.assertEqual(evaluate(p, pr, NOW, NOW)['status'], 'success')

    def test_a_reviewers_objection_inside_the_authors_thread_still_counts(self):
        # The author opens a thread; a reviewer replies objecting. Reading
        # only who opened it dropped the objection — and as the gate, merged.
        p, pr = fixture()
        pr['threads'] = [dict(id=9, author='owner', is_resolved=False, created_at='2026-09-11T11:00:00Z',
                              voices=[dict(user='owner', created_at='2026-09-11T11:00:00Z'),
                                      dict(user='reviewer', created_at='2026-09-11T12:00:00Z')])]
        self.assertEqual(evaluate(p, pr, NOW, NOW)['state'], 'waiting-author')

    def test_an_authors_own_thread_is_not_an_objection(self):
        # It made the author an objector to their own pull request, which then
        # asked for a human with nobody to name — and, as the gate, would have
        # held the pull request with no one able to release it.
        p, pr = fixture()
        pr['threads'] = [dict(id=9, author='owner', is_resolved=False, created_at=NOW, body='note to self')]
        result = evaluate(p, pr, NOW, NOW)
        self.assertEqual(result['state'], 'ready-to-merge')

    def test_missing_build_evidence_is_not_a_pass(self):
        # A repository with no CI reads green from the snapshot, which is what
        # keeps it moving; evidence that never arrived is a different thing and
        # a gate that treats the unknown as a pass is not a gate.
        p, pr = self.ready()
        pr.pop('build', None)
        result = evaluate(p, pr, NOW, NOW)
        self.assertEqual(result['state'], 'configuration-error')
        self.assertEqual(result['status'], 'error')

    def test_a_pull_request_already_asked_of_a_human_is_not_asked_again_for_green(self):
        # The recorded state is rewritten every run, so a pull request that
        # passes through any other state loses it — and one unresolved bot
        # thread does that. The published status cannot be edited or deleted,
        # so it records that a human was asked and nothing takes it back.
        p, pr = self.ready()
        pr['build'] = 'failed'
        pr['controller_state'] = dict(admitted_at=NOW, head=pr['head'],
                                      state='waiting-bots', ready_since=None)
        self.assertEqual(evaluate(p, pr, NOW, NOW)['state'], 'waiting-build')
        pr['ready_published'] = True
        self.assertEqual(evaluate(p, pr, NOW, NOW)['state'], 'waiting-build')
        pr['controller_state'].update(state='ready-for-human', ready_since=NOW)
        self.assertEqual(evaluate(p, pr, NOW, NOW)['state'], 'ready-for-human')

    def test_the_build_is_not_evidence_that_can_change_under_a_write(self):
        # publish re-reads and bails when the fingerprint moves. On a pull
        # request with 45 checks one finishing mid-run would strand it.
        p, pr = self.ready()
        pr['build'] = 'green'
        original = fingerprint(pr)
        pr['build'] = 'failed'
        self.assertEqual(original, fingerprint(pr))

    def test_rename_requires_source_and_destination_coverage(self):
        p, pr = fixture()
        pr['files'] = [{'filename':'packages/drive/a.rs', 'previous_filename':'root.rs'}]
        self.assertEqual(evaluate(p,pr,NOW,NOW)['reviewers'], ['fallback'])

    def test_a_bot_that_reviewed_an_earlier_commit_says_so(self):
        """platform#6406: GitHub still shows thepastaclaw's approval of an older
        commit, so a bare "not yet" read as if the engine had missed it."""
        p, pr = fixture()
        p['required_bots'] = ['thepastaclaw']
        older = 'c' * 40
        pr['reviews'] = [dict(id=1, user='thepastaclaw', state='APPROVED', commit_id=older,
                              submitted_at='2026-09-11T10:00:00Z',
                              body=f'<!-- thepastaclaw-review-phase v1 phase=final sha={older} -->')]
        result = evaluate(p, pr, NOW, NOW)
        self.assertEqual(result['state'], 'waiting-bots')
        self.assertIn('thepastaclaw reviewed an earlier commit, not yet this one', next(i for i in result['checklist'] if i['item'] == 'bots')['lines'])

    def test_a_bot_that_never_reviewed_is_simply_not_yet(self):
        p, pr = fixture()
        p['required_bots'] = ['thepastaclaw']
        pr['reviews'] = []
        result = evaluate(p, pr, NOW, NOW)
        self.assertIn('thepastaclaw not yet', next(i for i in result['checklist'] if i['item'] == 'bots')['lines'])

    def test_repository_without_coderabbit_waits_only_for_the_bots_it_runs(self):
        p, pr = fixture()
        pr['reviews'] = [r for r in pr['reviews'] if r['user'] != 'coderabbitai[bot]']
        self.assertEqual(evaluate(p, pr, NOW, NOW)['state'], 'waiting-bots')
        p['required_bots'] = ['thepastaclaw']
        self.assertEqual(evaluate(p, pr, NOW, NOW)['status'], 'success')

    def test_unrequired_bot_still_blocks_while_it_objects(self):
        p, pr = fixture()
        p['required_bots'] = ['thepastaclaw']
        pr['reviews'] = [r for r in pr['reviews'] if r['user'] != 'coderabbitai[bot]']
        pr['threads'] = [dict(id='t1', is_resolved=False, author='coderabbitai[bot]', created_at=NOW)]
        result = evaluate(p, pr, NOW, NOW)
        self.assertEqual(result['state'], 'waiting-author')
        self.assertIn('coderabbitai left review threads unresolved; resolve them', result['blockers'])

    def test_required_bots_must_name_known_producers(self):
        p, _ = fixture()
        for value in [['thepastaclaw', 'thepastaclaw'], ['dependabot'], 'thepastaclaw', [None]]:
            with self.subTest(value=value), self.assertRaises(ValueError):
                validate_policy(dict(p, required_bots=value))
        validate_policy(dict(p, required_bots=[]))

    def test_only_a_satisfied_policy_passes_the_check(self):
        # This status is a required check, so it can pass only when the policy
        # is satisfied. Anything still waiting is pending — not red, because
        # every open pull request would be red most of its life — and only a
        # configuration problem someone must fix is an error.
        p, pr = fixture()
        self.assertEqual(evaluate(p, pr, NOW, NOW)['status'], 'success', 'the owner path, satisfied')
        for shape in [dict(reviews=[], author='reviewer'), dict(draft=True), dict(build='running')]:
            q, waiting = fixture()
            waiting.update(shape)
            if 'author' in shape:
                waiting['comments'][0]['user'] = shape['author']
            result = evaluate(q, waiting, NOW, NOW)
            self.assertEqual(result['status'], 'pending', shape)
            self.assertNotEqual(result['state'], 'ready-to-merge', shape)
        p['areas'][0]['unresolved'] = ['Owner: unknown']
        result = evaluate(p, pr, NOW, NOW)
        self.assertEqual((result['state'], result['status']), ('configuration-error', 'error'))


    def test_a_bot_cannot_be_named_as_an_owner(self):
        # A bot owning an area would satisfy the owner path with no human at
        # all: the bots report, the bot author is exempt from attesting, and
        # the check passes. validate_policy is where that has to be refused.
        for bot in ('Copilot', 'coderabbitai', 'thepastaclaw'):
            p, _ = fixture()
            p['areas'][0]['owners'] = [bot]
            with self.assertRaises(ValueError, msg=bot):
                validate_policy(p)

    def test_the_verdict_says_who_must_approve_what_and_what_is_already_covered(self):
        # A pull request was held with one approval in hand: seventy-one files
        # the author owned needed none, five files no area owns needed a lead,
        # and the report said only that "human approval is required".
        p, pr = fixture()
        p['areas'].append(dict(id='docs', paths=['docs/'], owners=['scribe'], reviewers=['editor']))
        pr['author'] = pr['comments'][0]['user'] = 'owner'          # owns the fixture's first area
        pr['files'] = [{'filename': 'packages/drive/x.rs'}, {'filename': 'docs/a.md'},
                       {'filename': '.github/workflows/ci.yml'}, {'filename': 'AGENTS.md'}]
        pr['permissions'].update(scribe='write', editor='write')
        pr['reviews'].append(dict(id=7, user='editor', state='APPROVED', commit_id=HEAD, submitted_at=NOW, body=''))
        result = evaluate(p, pr, NOW, NOW)
        self.assertEqual(result['state'], 'ready-for-human')
        by_area = {a['area']: a for a in result['approvals']}
        self.assertTrue(by_area[p['areas'][0]['id']]['owned'], 'owned: no approval needed, and said so')
        self.assertEqual(by_area['docs']['approved_by'], ['editor'], 'covered, and by whom')
        self.assertEqual(by_area['fallback']['approved_by'], [])
        self.assertEqual(by_area['fallback']['files'], ['.github/workflows/ci.yml', 'AGENTS.md'], 'the files that put it in play')
        self.assertEqual(by_area['fallback']['approvers'], ['fallback'])
        self.assertEqual(result['reviewers'], ['fallback'], 'only the uncovered area is asked')

    def test_an_objection_is_named_and_the_approval_picture_still_shows(self):
        p, pr = fixture()
        pr['author'] = pr['comments'][0]['user'] = 'reviewer'
        pr['threads'] = [dict(id=9, author='owner', is_resolved=False, created_at='2026-09-11T12:30:00Z',
                              voices=[dict(user='owner', created_at='2026-09-11T12:30:00Z')])]
        result = evaluate(p, pr, NOW, '2026-09-11T13:00:00Z')
        self.assertEqual(result['state'], 'waiting-author')
        self.assertEqual(result['objections'], ['owner left a review thread unresolved'])
        self.assertTrue(result['approvals'], 'the author still sees what approval the areas need')

    def test_the_attestation_can_be_the_body_of_the_authors_own_review(self):
        # tenderdash#1490: the author submitted `/self-reviewed` as a review
        # from the files view, which is one action on the diff being attested
        # to. Nothing read it, and they had to post it again as a comment.
        p, pr = fixture()
        pr['author'] = pr['comments'][0]['user'] = 'reviewer'
        pr['comments'] = []
        pr['head_seen_at'] = '2026-09-11T09:00:00Z'
        self.assertEqual(evaluate(p, pr, NOW, NOW)['state'], 'waiting-self-review')
        pr['reviews'].append(dict(id=9, user='reviewer', state='COMMENTED', commit_id=HEAD,
                                  submitted_at='2026-09-11T12:00:00Z', body='/self-reviewed'))
        self.assertEqual(evaluate(p, pr, NOW, NOW)['state'], 'ready-for-human')
        # The same rules: it must follow this diff, and nobody else's review counts.
        pr['reviews'][-1]['submitted_at'] = '2026-09-11T08:30:00Z'
        self.assertEqual(evaluate(p, pr, NOW, NOW)['state'], 'waiting-self-review', 'before this diff')
        pr['reviews'][-1].update(submitted_at='2026-09-11T12:00:00Z', user='owner')
        self.assertEqual(evaluate(p, pr, NOW, NOW)['state'], 'waiting-self-review', 'only the author attests')

    def test_a_review_written_on_another_diff_does_not_attest_to_this_one(self):
        # A review carries no edit history, and anyone with write access can
        # edit one. An old review rewritten to name the current commit would
        # otherwise attest to code that did not exist when it was written; the
        # commit it was submitted on is what says which diff it read.
        p, pr = fixture()
        pr['author'] = 'reviewer'
        pr['comments'] = []
        pr['reviews'].append(dict(id=9, user='reviewer', state='COMMENTED', commit_id=OLD_HEAD,
                                  submitted_at='2026-09-11T11:00:00Z', body=f'/self-reviewed {HEAD}'))
        self.assertEqual(evaluate(p, pr, NOW, NOW)['state'], 'waiting-self-review')
        pr['reviews'][-1]['commit_id'] = HEAD
        self.assertEqual(evaluate(p, pr, NOW, NOW)['state'], 'ready-for-human')

    def test_an_ordinary_review_by_the_author_is_not_an_attestation(self):
        # Sixty-two of these exist across the governed repositories, most with
        # no body at all — replies to a bot's findings. Reading any of them as
        # "I have read the final diff" would attest by accident.
        p, pr = fixture()
        pr['author'] = pr['comments'][0]['user'] = 'reviewer'
        pr['comments'] = []
        pr['head_seen_at'] = '2026-09-11T09:00:00Z'
        for body in ('', 'LGTM', 'Reviewed', 'nit: rename this'):
            pr['reviews'] = [r for r in pr['reviews'] if r['user'] != 'reviewer']
            pr['reviews'].append(dict(id=9, user='reviewer', state='COMMENTED', commit_id=HEAD,
                                      submitted_at='2026-09-11T12:00:00Z', body=body))
            self.assertEqual(evaluate(p, pr, NOW, NOW)['state'], 'waiting-self-review', repr(body))

    def test_a_bot_authors_stand_in_attestation_is_dated_when_the_bots_were_done(self):
        # It stands in for an attestation, so it must not be dated when the
        # pull request opened, which can predate every objection since — each
        # would read as unanswered.
        p, pr = fixture()
        pr.update(author='Copilot', author_is_bot=True, comments=[], head_seen_at=None)
        pr['reviews'].append(dict(id=8, user='owner', state='CHANGES_REQUESTED', commit_id=HEAD,
                                  submitted_at='2026-09-11T09:30:00Z', body=''))
        pr['permissions'] = dict(pr['permissions'], owner='write')
        result = evaluate(p, pr, NOW, NOW)
        self.assertNotEqual(result['state'], 'waiting-author',
                            "the objection predates the bots finishing; a bot author cannot post an answer")

    def test_waiting_for_the_bots_means_a_bot_has_not_reported(self):
        # Forty-five pull requests sat in waiting-bots across the governed
        # repositories and only nine were waiting for a bot; the rest were
        # waiting for their author to answer what a bot had already said, and
        # eighteen of those also wore the label saying a bot had been skipped.
        # A pull request cannot be waiting for a bot it gave up on.
        p, pr = fixture()
        silent = copy.deepcopy(pr)
        silent['reviews'] = [r for r in silent['reviews'] if 'pastaclaw' not in r['user']]
        self.assertEqual(evaluate(p, silent, NOW, NOW)['state'], 'waiting-bots')
        spoke = copy.deepcopy(pr)
        spoke['threads'] = [dict(id=1, author='coderabbitai[bot]', is_resolved=False, created_at=NOW)]
        result = evaluate(p, spoke, NOW, NOW)
        self.assertEqual(result['state'], 'waiting-author')
        self.assertEqual(result['blockers'], ['coderabbitai left review threads unresolved; resolve them'])

    def test_a_skipped_bot_and_a_wait_for_the_bots_cannot_both_be_true(self):
        p, pr = fixture()
        p['bot_timeouts'] = {'nudge_after_hours': 1, 'waive_after_hours': 2}
        pr['head_seen_at'] = '2026-09-10T00:00:00Z'          # the window has run out
        pr['reviews'] = [r for r in pr['reviews'] if 'pastaclaw' not in r['user']]
        pr['threads'] = [dict(id=1, author='coderabbitai[bot]', is_resolved=False, created_at=NOW)]
        result = evaluate(p, pr, NOW, NOW)
        self.assertEqual(result['waived'], ['thepastaclaw'], 'one bot given up on')
        self.assertNotEqual(result['state'], 'waiting-bots', 'and so nothing is waiting for a bot')
        self.assertEqual(result['state'], 'waiting-author')

    def test_a_bot_receipt_after_the_attestation_does_not_take_it_back(self):
        # A bot can state a blocker in the prose of the receipt itself — "Add
        # signer support or defer selecting these keys before merging", no
        # thread, no changes request (dashpay/platform#4653). Asking for the
        # phrase again would not hold the pull request either. A bot's blocker
        # is held by its own threads and changes requests, and the attestation
        # is about the code, which the receipt did not change.
        p, pr = fixture()
        pr['head_seen_at'] = '2026-09-11T09:00:00Z'
        pr['threads'] = []
        pr['comments'][0].update(body='/self-reviewed', created_at='2026-09-11T09:30:00Z',
                                 updated_at='2026-09-11T09:30:00Z')
        self.assertEqual(evaluate(p, pr, NOW, NOW)['state'], 'ready-to-merge', 'the bots reported after it')

    def test_the_check_passes_in_exactly_one_state(self):
        # The invariant the gate rests on. Every reachable state is driven
        # here so that changing any one of them to success — one line — turns
        # this red, and the test fails if a state stops being reachable.
        def shape(**changes):
            p, pr = fixture()
            admitted = changes.pop('admitted', NOW)
            if 'author' in changes:
                pr['comments'][0]['user'] = changes['author']
            pr.update(changes)
            return evaluate(p, pr, admitted, NOW)
        objection = dict(id=9, author='reviewer', is_resolved=False, created_at='2026-09-11T12:00:00Z', body='no')
        seen = {
            'draft': shape(draft=True),
            'too-many-open-prs': shape(author='reviewer', admitted=None),
            'waiting-bots': shape(reviews=[]),
            'waiting-build': shape(build='running'),
            'waiting-self-review': shape(comments=[]),
            'waiting-author': shape(threads=[objection]),
            'ready-for-human': shape(author='reviewer'),
            'ready-to-merge': shape(),
            'configuration-error': shape(complete=False),
        }
        for expected, result in seen.items():
            self.assertEqual(result['state'], expected, 'the shape must reach the state it names')
            self.assertEqual(result['status'],
                             {'ready-to-merge': 'success', 'configuration-error': 'error'}.get(expected, 'pending'),
                             expected)
        self.assertEqual(set(seen), {'draft', 'too-many-open-prs', 'waiting-bots', 'waiting-build', 'waiting-self-review',
                                     'waiting-author', 'ready-for-human', 'ready-to-merge', 'configuration-error'})

    def test_bare_self_review_covers_everything_pushed_so_far(self):
        p, pr = fixture()
        pr['head_seen_at'] = '2026-09-11T09:00:00Z'
        pr['comments'][0]['body'] = '/self-reviewed'
        self.assertEqual(evaluate(p, pr, NOW, NOW)['status'], 'success')

    def test_bare_self_review_written_before_the_push_does_not_count(self):
        p, pr = fixture()
        pr['head_seen_at'] = '2026-09-11T12:00:00Z'
        pr['comments'][0]['body'] = '/self-reviewed'
        result = evaluate(p, pr, NOW, NOW)
        self.assertEqual(result['state'], 'waiting-self-review')

    def test_a_blocker_resolved_without_a_push_leaves_an_earlier_attestation_standing(self):
        p, pr = fixture()
        pr['head_seen_at'] = '2026-09-11T09:00:00Z'
        # A bot raised a blocker on this head after the author attested. It
        # holds the pull request while it is open; resolving it is the
        # explicit answer, and the code the author read is the same.
        pr['threads'] = [dict(id=1, author='coderabbitai', is_resolved=False, created_at='2026-09-11T10:00:00Z',
                              severities=['🟠 Major'])]
        pr['comments'][0].update(body='/self-reviewed', created_at='2026-09-11T09:30:00Z',
                                 updated_at='2026-09-11T09:30:00Z')
        self.assertEqual(evaluate(p, pr, NOW, NOW)['state'], 'waiting-author')
        pr['threads'][0]['is_resolved'] = True
        self.assertEqual(evaluate(p, pr, NOW, NOW)['state'], 'ready-to-merge')

    def test_an_attestation_sharing_a_second_with_the_heads_first_status_does_not_count(self):
        p, pr = fixture()
        # A bare attestation must follow this head's first status; in the same
        # second it cannot be told to.
        seen = pr['head_seen_at'] = '2026-09-11T11:00:00Z'
        pr['comments'][0].update(body='/self-reviewed', created_at=seen, updated_at=seen)
        self.assertEqual(evaluate(p, pr, NOW, NOW)['state'], 'waiting-self-review')

    def test_bare_self_review_needs_a_head_the_controller_has_seen(self):
        p, pr = fixture()
        pr['head_seen_at'] = None
        pr['comments'][0]['body'] = '/self-reviewed'
        self.assertEqual(evaluate(p, pr, NOW, NOW)['state'], 'waiting-self-review')

    def test_self_review_still_names_a_commit_and_rejects_other_text(self):
        p, pr = fixture()
        for body, expected in [('/self-reviewed ' + pr['head'], 'success'),
                               ('/self-reviewed ' + 'f' * 40, 'waiting-self-review'),
                               ('please /self-reviewed', 'waiting-self-review'),
                               ('/self-reviewed now', 'waiting-self-review')]:
            with self.subTest(body=body):
                pr['comments'][0]['body'] = body
                result = evaluate(p, pr, NOW, NOW)
                self.assertEqual(result.get('status') if expected == 'success' else result['state'], expected)

    def test_bot_failure_blocks_even_owner(self):
        p, pr = fixture()
        # A receipt on another commit, or one that is not the final phase, is
        # a bot that has not reported on this head: the wait is the bot's.
        for update in [{'commit_id':'c'*40}, {'body':'preliminary'}]:
            changed = copy.deepcopy(pr)
            changed['reviews'][0].update(update)
            self.assertEqual(evaluate(p,changed,NOW,NOW)['state'], 'waiting-bots', update)
        # It objected: it has reported, and answering it is the author's move.
        changed = copy.deepcopy(pr)
        changed['reviews'][0].update(state='CHANGES_REQUESTED')
        self.assertEqual(evaluate(p,changed,NOW,NOW)['state'], 'waiting-author')

    def test_self_review_requires_unedited_author_confirmation(self):
        p, pr = fixture()
        for update in [{'user':'reviewer'}, {'body':'/self-reviewed old'}, {'updated_at':NOW}]:
            changed = copy.deepcopy(pr)
            changed['comments'][0].update(update)
            self.assertEqual(evaluate(p,changed,NOW,NOW)['state'], 'waiting-self-review')

    def test_fixed_owner_pr_returns_to_objecting_reviewers_queue(self):
        p, pr = fixture()
        pr['reviews'].append(dict(id=4,user='reviewer',state='CHANGES_REQUESTED',commit_id='c'*40,
                                 submitted_at='2026-09-11T10:30:00Z',body=''))
        self.assertEqual(evaluate(p,pr,NOW,NOW)['reviewers'], ['reviewer'])
        pr['reviews'][-1]['submitted_at'] = '2026-09-11T11:30:00Z'
        self.assertEqual(evaluate(p,pr,NOW,NOW)['state'], 'waiting-author')

    def test_dismissal_and_stale_approval_do_not_satisfy_human_area(self):
        p, pr = fixture()
        pr['author'] = pr['comments'][0]['user'] = 'reviewer'
        review = dict(id=4,user='owner',state='APPROVED',commit_id=HEAD,submitted_at=NOW,body='')
        pr['reviews'].append(review)
        self.assertEqual(evaluate(p,pr,NOW,NOW)['state'], 'ready-to-merge')
        review['state'] = 'DISMISSED'
        self.assertEqual(evaluate(p,pr,NOW,NOW)['state'], 'ready-for-human')
        review.update(state='APPROVED',commit_id='c'*40)
        self.assertEqual(evaluate(p,pr,NOW,NOW)['state'], 'ready-for-human')

    def test_sixth_waits_without_blocking_admitted_five(self):
        p, pr = fixture()
        prs = [dict(copy.deepcopy(pr),number=n,controller_state={'state':'too-many-open-prs', 'ready_since': NOW, 'admitted_at': None}) for n in range(1,7)]
        prs[-1]['controller_state'] = {'admitted_at':'2026-09-10T01:00:00Z'}
        slots = admit(p,prs,NOW)
        self.assertEqual(set(slots), {1,2,3,4,6})
        # The five slots limit human attention. The sixth waits for one only
        # when it needs a human; the fixture's author owns what it touches, so
        # it needs none and merges without taking a slot from the others.
        self.assertEqual(evaluate(p,prs[4],slots.get(5),NOW)['state'], 'ready-to-merge')
        prs[4]['author'] = prs[4]['comments'][0]['user'] = 'reviewer'
        sixth = evaluate(p,prs[4],slots.get(5),NOW)
        self.assertEqual(sixth['state'], 'too-many-open-prs')
        self.assertEqual(sixth['reviewers'], [], 'nobody is asked while it waits')

    def test_incomplete_or_unresolved_never_succeeds(self):
        p, pr = fixture()
        pr['complete'] = False
        self.assertEqual(evaluate(p,pr,NOW,NOW)['status'], 'error')
        pr['complete'] = True
        p['areas'][0]['unresolved'] = ['Daniel']
        self.assertEqual(evaluate(p,pr,NOW,NOW)['state'], 'configuration-error')

    def test_integer_configuration_does_not_accept_float_lookalikes(self):
        for key,value in [('version',1.0),('max_active_prs',5.0)]:
            policy,_ = fixture()
            policy[key] = value
            with self.subTest(key=key), self.assertRaises(ValueError):
                validate_policy(policy)

    def test_validation_rejects_overlap_and_excluded_identity(self):
        p, _ = fixture()
        validate_policy(p)
        p['areas'][0]['paths'].append('packages/drive/nested/')
        with self.assertRaises(ValueError): validate_policy(p)
        p, _ = fixture()
        p['areas'][0]['reviewers'] = ['strophy']
        with self.assertRaises(ValueError): validate_policy(p)

    def test_fingerprint_ignores_controller_effects_but_not_evidence(self):
        _, pr = fixture()
        original = fingerprint(pr)
        pr['labels'] = ['ready-for-human']
        pr['requested_reviewers'] = ['reviewer']
        pr['comments'].append(dict(user='github-actions[bot]',body='<!-- platform-pr-review-state-v1 -->'))
        self.assertEqual(original,fingerprint(pr))
        pr['reviews'][0]['state'] = 'CHANGES_REQUESTED'
        self.assertNotEqual(original,fingerprint(pr))

    def test_an_edited_bot_summary_is_a_new_report_not_a_new_attestation(self):
        p, pr = fixture()
        pr['reviews'] = pr['reviews'][:1]
        pr['threads'] = [dict(id=1, author='coderabbitai[bot]', is_resolved=True, created_at='2026-09-11T10:00:00Z')]
        pr['comments'].append(dict(id=8,user='coderabbitai[bot]',created_at='2026-09-11T10:00:00Z',
                                  updated_at='2026-09-11T10:00:00Z',
                                  body='<!-- final_review_risk_coverage:{"kind":"reviewed","coveredCommitId":"'+HEAD+'"} -->'))
        self.assertEqual(evaluate(p,pr,NOW,NOW)['status'], 'success')
        pr['comments'][-1]['updated_at'] = NOW
        edited = evaluate(p,pr,NOW,NOW)
        self.assertEqual((edited['status'], edited['bot_completed_at']), ('success', NOW))
        pr['comments'][-1]['body'] = 'Skipped review'
        self.assertEqual(evaluate(p,pr,NOW,NOW)['state'], 'waiting-bots')

    def test_unresolved_bot_and_human_threads_have_different_queue_effects(self):
        p, pr = fixture()
        pr['threads'] = [dict(id='thread',is_resolved=False,author='reviewer',created_at='2026-09-11T10:00:00Z')]
        self.assertEqual(evaluate(p,pr,NOW,NOW)['state'], 'ready-for-human')
        pr['threads'][0]['author'] = 'thepastaclaw'
        self.assertEqual(evaluate(p,pr,NOW,NOW)['state'], 'waiting-author')

    def test_non_writer_thread_cannot_block_owner_pr(self):
        for permission in ['read', 'triage', 'none']:
            for created in ['2026-09-11T10:00:00Z', NOW]:
                with self.subTest(permission=permission, created=created):
                    p, pr = fixture()
                    pr['permissions']['outsider'] = permission
                    pr['threads'] = [dict(id='thread', is_resolved=False,
                                          author='outsider', created_at=created)]
                    self.assertEqual(evaluate(p, pr, NOW, NOW)['state'], 'ready-to-merge')

    def test_comment_review_does_not_erase_decisive_approval(self):
        p, pr = fixture()
        pr['author'] = pr['comments'][0]['user'] = 'reviewer'
        pr['reviews'].extend([dict(id=8,user='owner',state='APPROVED',commit_id=HEAD,submitted_at=NOW,body=''),
                              dict(id=9,user='owner',state='COMMENTED',commit_id=HEAD,submitted_at=NOW,body='')])
        self.assertEqual(evaluate(p,pr,NOW,NOW)['status'], 'success')

    def test_roster_permission_loss_blocks_owner_exemption(self):
        p, pr = fixture()
        pr['permissions']['reviewer'] = 'read'
        self.assertEqual(evaluate(p,pr,NOW,NOW)['state'], 'configuration-error')

    def test_ready_age_only_carries_on_same_head(self):
        p, pr = fixture()
        pr['author'] = pr['comments'][0]['user'] = 'reviewer'
        previous = '2026-09-11T11:30:00Z'
        pr['controller_state'] = dict(admitted_at=previous,head=HEAD,state='ready-for-human',ready_since=previous)
        self.assertEqual(evaluate(p,pr,NOW,NOW)['ready_since'], previous)
        pr['controller_state']['head'] = 'b'*40
        self.assertEqual(evaluate(p,pr,NOW,NOW)['ready_since'], NOW)

    def test_draft_releases_sticky_slot_and_retargeted_pr_is_excluded(self):
        p, pr = fixture()
        prs = [dict(copy.deepcopy(pr),number=n,controller_state={'state':'too-many-open-prs', 'ready_since': NOW, 'admitted_at': None}) for n in range(1,7)]
        prs[0]['draft'] = True
        prs[0]['controller_state'] = {'admitted_at':NOW}
        prs[0]['slot_observation'] = {'state': 'draft', 'admitted_at': None}
        self.assertEqual(set(admit(p,prs,NOW)), {2,3,4,5,6})
        prs[1]['base'] = 'another-branch'
        self.assertNotIn(2,admit(p,prs,NOW))

    def test_a_bot_completing_again_does_not_ask_for_another_attestation(self):
        # It reviewed the same code again. Its findings are in its threads;
        # the author's attestation of that code stands.
        p, pr = fixture()
        pr['threads'] = [dict(id=1, author='coderabbitai[bot]', is_resolved=True, created_at='2026-09-11T10:00:00Z')]
        pr['reviews'].append(dict(pr['reviews'][1],id=20,submitted_at=NOW))
        result = evaluate(p,pr,NOW,NOW)
        self.assertEqual((result['state'], result['bot_completed_at']), ('ready-to-merge', NOW))

    def test_controller_comment_creation_does_not_invalidate_evidence(self):
        _, pr = fixture()
        before = fingerprint(pr)
        pr['controller_comment_id'] = 55
        self.assertEqual(fingerprint(pr), before)

    def test_outside_area_writer_objection_blocks_owner_and_requests_rereview(self):
        p, pr = fixture()
        pr['permissions']['maintainer'] = 'write'
        pr['reviews'].append(dict(id=40,user='maintainer',state='CHANGES_REQUESTED',commit_id=HEAD,
                                 submitted_at='2026-09-11T10:30:00Z',body=''))
        result = evaluate(p,pr,NOW,NOW)
        self.assertEqual(result['state'], 'ready-for-human')
        self.assertEqual(result['reviewers'], ['maintainer'])

    def test_reopened_pr_does_not_retain_slot_from_previous_open_cycle(self):
        p, pr = fixture()
        prs = [dict(copy.deepcopy(pr),number=n,controller_state={'state':'too-many-open-prs', 'ready_since': NOW, 'admitted_at': None}) for n in range(1,7)]
        prs[-1]['controller_state'] = {'admitted_at':'2026-09-10T01:00:00Z'}
        prs[-1]['lifecycle_at'] = '2026-09-11T01:00:00Z'
        prs[-1]['slot_observation'] = {'state': 'too-many-open-prs', 'ready_since': NOW, 'admitted_at': None}
        self.assertEqual(set(admit(p,prs,NOW)),{1,2,3,4,5})

    def test_coderabbit_quoted_marker_text_is_not_a_completion_receipt(self):
        p, pr = fixture()
        pr['reviews'] = pr['reviews'][:1]
        marker = 'final_review_risk_coverage:{"kind":"reviewed","coveredCommitId":"'+HEAD+'"}'
        for body in [marker, 'Producer example: '+marker,
                     '> <!-- '+marker+' -->', '<!-- '+marker+' trailing garbage -->']:
            changed = copy.deepcopy(pr)
            changed['comments'].append(dict(id=8,user='coderabbitai[bot]',body=body,
                                           created_at='2026-09-11T10:00:00Z',updated_at='2026-09-11T10:00:00Z'))
            with self.subTest(body=body):
                self.assertEqual(evaluate(p,changed,NOW,NOW)['state'],'waiting-bots')


    def test_whole_repository_owner_covers_root_files_and_cross_directory_rename(self):
        policy, pr = fixture()
        policy['areas'][0]['paths'] = ['']
        validate_policy(policy)
        pr['files'] = [{'filename': 'README.md', 'previous_filename': 'nested/old.md'}]
        self.assertEqual(evaluate(policy, pr, NOW, NOW)['status'], 'success')
        self.assertEqual(evaluate(policy, pr, NOW, NOW)['areas'], ['drive'])
        self.assertEqual(rules(codeowners(policy)), [])

    def test_whole_repository_prefix_cannot_overlap_other_areas(self):
        policy, _ = fixture()
        policy['areas'].append(dict(id='whole', paths=[''], owners=['whole'], reviewers=[]))
        with self.assertRaisesRegex(ValueError, 'Overlapping'):
            validate_policy(policy)

    def test_named_area_without_owner_is_explicit_configuration_gap(self):
        policy, pr = fixture()
        policy['areas'][0].update(owners=[], unresolved=['Owner missing from source sheet'])
        validate_policy(policy)
        pr['author'] = pr['comments'][0]['user'] = 'fallback'
        result = evaluate(policy, pr, NOW, NOW)
        self.assertEqual(result['status'], 'error')
        self.assertIn('Unresolved identities in drive', result['blockers'])
        self.assertEqual(rules(codeowners(policy)), [])

    def test_empty_unresolved_area_never_emits_native_owner_suppression(self):
        policy, _ = fixture()
        policy['areas'][0].update(paths=[''], owners=[], reviewers=[], unresolved=['Owner missing'])
        validate_policy(policy)
        self.assertEqual(rules(codeowners(policy)), [])

    def test_empty_owner_without_explicit_gap_is_rejected(self):
        for unresolved in [None, [], [''], 'missing']:
            policy, _ = fixture()
            policy['areas'][0]['owners'] = []
            if unresolved is not None:
                policy['areas'][0]['unresolved'] = unresolved
            with self.subTest(unresolved=unresolved), self.assertRaises(ValueError):
                validate_policy(policy)


# Thread openings as the two review bots write them.
PASTA_SUGGESTION = ('<!-- thepastaclaw-review v1 finding=1ae5c0d05709 dedupe=823d079e92be8910 -->\n'
                    '**🟡 Suggestion: Add coverage for the ambiguous unpadded base64/base58 case**\n\n'
                    'The regression test uses a padded encoding, so it never reaches the ambiguous case.')
PASTA_BLOCKING = ('<!-- thepastaclaw-review v1\nfinding=86cd4cfc5f6d dedupe=eabaeb4163b84d5f -->\n'
                  '**🔴 Blocking: Do not require a live Tokio runtime for every later UI frame**\n\n'
                  '**Why:** `spawn_blocking` panics when no runtime is entered.')
PASTA_NITPICK = ('<!-- thepastaclaw-review v1 finding=1 dedupe=2 -->\n'
                 '**💬 Nitpick: Document why the probe stays synchronous**\n\nA sentence would do.')
RABBIT_MINOR = ('_🎯 Functional Correctness_ | _🟡 Minor_ | _⚡ Quick win_\n\n'
                '**Reject an empty identifier.**\n\n_Note: this mirrors the parser above._\n'
                '<!-- cr-comment:v1:1 -->')
RABBIT_MAJOR = ('_🗄️ Data Integrity & Integration_ | _🟠 Major_ | _🏗️ Heavy lift_\n\n'
                '**Support `ECDSA_HASH160` in the external signer before selecting it.**')
# CodeRabbit can open one thread with several findings; here the Minor one comes first.
RABBIT_MINOR_THEN_MAJOR = (RABBIT_MINOR + '\n\n---\n\n'
                           '_📐 Maintainability & Code Quality_ | _🟠 Major_ | _🏗️ Heavy lift_\n\n'
                           '**Move state-transition protocol interpretation to Rust.**\n<!-- cr-comment:v1:2 -->')
RABBIT_REFACTOR_MAJOR = '_🛠️ Refactor suggestion_ | _🟠 Major_\n\n**Extract the shared decoder.**'


def bot_thread(author, severities, **changes):
    """An unresolved thread a review bot opened, as the snapshot records it."""
    return dict(dict(id=7, author=author, is_resolved=False, created_at='2026-09-11T10:00:00Z',
                     severities=severities), **changes)


class BotFindingTests(unittest.TestCase):
    def test_a_bots_suggestion_does_not_hold_the_pull_request(self):
        # The author owns every area, the build is green, and they posted
        # /self-reviewed for the head. thepastaclaw then reviewed the same head
        # and left one 🟡 Suggestion. The pull request sat in waiting-author:
        # the suggestion held it, and the report that carried it threw the
        # attestation away. A suggestion is the author's to take or leave, and
        # the code they reviewed has not changed.
        p, pr = fixture()
        pr['head_seen_at'] = '2026-09-11T09:00:00Z'
        pr['comments'][0].update(body='/self-reviewed', created_at='2026-09-11T09:30:00Z',
                                 updated_at='2026-09-11T09:30:00Z')
        pr['threads'] = [bot_thread('thepastaclaw', ['🟡 Suggestion'])]
        result = evaluate(p, pr, NOW, NOW)
        self.assertEqual((result['state'], result['status']), ('ready-to-merge', 'success'), result['blockers'])

    def test_only_a_blocker_holds_it(self):
        # A suggestion is the author's to take or leave. A label that is not a
        # known suggestion — a blocker, a label this does not know, no label at
        # all — holds the pull request: a format the bots change must fail
        # closed.
        for author, severities, expected in [
                ('thepastaclaw', ['🟡 Suggestion'], 'ready-to-merge'),
                ('thepastaclaw', ['💬 Nitpick'], 'ready-to-merge'),
                ('coderabbitai[bot]', ['🟡 Minor'], 'ready-to-merge'),
                ('coderabbitai', ['🟡 Minor'], 'ready-to-merge'),
                ('coderabbitai', ['🟠 Major'], 'waiting-author'),
                ('thepastaclaw', ['🔴 Blocking'], 'waiting-author'),
                ('coderabbitai[bot]', ['🟠 Major'], 'waiting-author'),
                ('coderabbitai[bot]', ['🔴 Critical'], 'waiting-author'),
                ('coderabbitai[bot]', ['🟡 Minor', '🟠 Major'], 'waiting-author'),
                ('coderabbitai[bot]', ['🟢 Something new'], 'waiting-author'),
                ('thepastaclaw', [], 'waiting-author'),
                ('thepastaclaw', None, 'waiting-author')]:
            with self.subTest(author=author, severities=severities):
                p, pr = fixture()
                pr['threads'] = [bot_thread(author, severities)]
                if severities is None:
                    del pr['threads'][0]['severities']
                self.assertEqual(evaluate(p, pr, NOW, NOW)['state'], expected)

    def test_a_suggestion_is_not_a_report_on_a_head_the_bot_has_not_reviewed(self):
        # Threads outlive the head they were written on. A suggestion left on
        # an earlier commit says nothing about this one: the bot is still owed
        # a review, and it is still asked for one.
        p, pr = fixture()
        p['bot_timeouts'] = {'nudge_after_hours': 1, 'waive_after_hours': 100}
        pr['head_seen_at'] = '2026-09-11T09:00:00Z'
        pr['reviews'] = [r for r in pr['reviews'] if r['user'] != 'thepastaclaw']
        pr['threads'] = [bot_thread('thepastaclaw', ['🟡 Suggestion'])]
        result = evaluate(p, pr, NOW, NOW)
        self.assertEqual(result['state'], 'waiting-bots')
        self.assertEqual(result['nudge'], ['thepastaclaw'])

    def test_an_answer_under_a_bot_suggestion_is_not_an_objection(self):
        # Across the governed repositories the replies under a bot's findings
        # from someone other than the author are the people finishing the
        # pull request answering them — "Fixed in b4b73669a8", "Not applicable
        # to Dash" — from colleagues, agents and automation alike. Read as
        # objections they would hold exactly the pull requests being finished.
        p, pr = fixture()
        for who in ('reviewer', 'github-actions', 'stranger'):
            with self.subTest(who=who):
                pr['threads'] = [bot_thread('thepastaclaw', ['🟡 Suggestion'], voices=[
                    dict(user='thepastaclaw', created_at='2026-09-11T10:00:00Z'),
                    dict(user=who, created_at='2026-09-11T12:00:00Z')])]
                result = evaluate(p, pr, NOW, NOW)
                self.assertEqual(result['state'], 'ready-to-merge', result['blockers'])
                self.assertEqual(result['objections'], [])

    def test_a_bots_changes_request_holds_whatever_its_threads_say(self):
        # Where CodeRabbit is set to request changes, it does so sometimes over
        # Minor threads alone. A changes request is an explicit objection, and
        # there it is the only gate on findings outside the diff: dismiss or push.
        p, pr = fixture()
        pr['reviews'][1].update(state='CHANGES_REQUESTED')
        pr['threads'] = [bot_thread('coderabbitai[bot]', ['🟡 Minor'])]
        result = evaluate(p, pr, NOW, NOW)
        self.assertEqual(result['state'], 'waiting-author')
        self.assertIn('coderabbitai requested changes on this head; dismiss the review or push a fix',
                      result['blockers'])

    def test_a_self_review_is_reset_by_code_not_by_a_bot_reporting(self):
        # An attestation says the author read this code. A bot reporting on
        # the same code afterwards does not unread it — what the bot said is
        # answered in its own threads — and only a push that changes the diff
        # puts something in front of the author they have not read.
        p, pr = fixture()
        pr['head_seen_at'] = '2026-09-11T09:00:00Z'
        for body in ('/self-reviewed', f'/self-reviewed {HEAD}'):
            with self.subTest(body=body):
                pr['comments'][0].update(body=body, created_at='2026-09-11T09:30:00Z',
                                         updated_at='2026-09-11T09:30:00Z')
                self.assertEqual(evaluate(p, pr, NOW, NOW)['state'], 'ready-to-merge',
                                 'both bots reported at 10:00, after it')
        pr['head_seen_at'] = '2026-09-11T10:30:00Z'
        pr['comments'][0]['body'] = '/self-reviewed'
        self.assertEqual(evaluate(p, pr, NOW, NOW)['state'], 'waiting-self-review', 'written before this diff')

    def test_every_finding_in_an_opening_is_read(self):
        # CodeRabbit can open one thread with two findings, a Minor and then a
        # Major. Reading the first heading alone lets the Major sit behind the
        # Minor.
        from pr_review.policy import finding_severities
        self.assertEqual(finding_severities('coderabbitai', RABBIT_MINOR_THEN_MAJOR), ['🟡 Minor', '🟠 Major'])
        # The same holds for thepastaclaw should it ever group findings.
        grouped = PASTA_SUGGESTION + '\n\n' + PASTA_BLOCKING
        self.assertEqual(finding_severities('thepastaclaw', grouped), ['🟡 Suggestion', '🔴 Blocking'])
        # A later finding under a label nobody knows holds the thread too.
        from pr_review.policy import finding_blocks
        for author, body in [('thepastaclaw', PASTA_SUGGESTION + '\n\n**🟣 Urgent: Something new**'),
                             ('coderabbitai', RABBIT_MINOR + '\n\n---\n\n_🎯 Functional Correctness_ | _🟣 Urgent_\n')]:
            with self.subTest(author=author):
                self.assertTrue(finding_blocks(bot_thread(author, finding_severities(author, body))))

    def test_each_bot_is_read_in_its_own_heading_shape(self):
        from pr_review.policy import finding_severities
        for author, body, expected in [
                ('thepastaclaw', PASTA_SUGGESTION, ['🟡 Suggestion']),
                ('thepastaclaw', PASTA_NITPICK, ['💬 Nitpick']),
                # A bold "Why:" in the text is not a heading, and a marker
                # spanning lines is not text.
                ('thepastaclaw', PASTA_BLOCKING, ['🔴 Blocking']),
                # An italic line in the text is not a heading either.
                ('coderabbitai', RABBIT_MINOR, ['🟡 Minor']),
                ('coderabbitai[bot]', RABBIT_MAJOR, ['🟠 Major']),
                # "suggestion" in a CodeRabbit category is not a severity.
                ('coderabbitai', RABBIT_REFACTOR_MAJOR, ['🟠 Major'])]:
            with self.subTest(author=author, body=body[:40]):
                self.assertEqual(finding_severities(author, body), expected)

    def test_a_label_outside_a_heading_is_not_a_severity(self):
        # A finding quoting another one, or a heading inside a hidden marker,
        # must not lend its label to the thread.
        from pr_review.policy import finding_severities
        quoted = RABBIT_MAJOR + '\n\n> _🎯 Functional Correctness_ | _🟡 Minor_\n\nThe 🟡 Minor note above is stale.'
        self.assertEqual(finding_severities('coderabbitai', quoted), ['🟠 Major'])
        hidden = '<!--\n_🎯 Functional Correctness_ | _🟡 Minor_\n-->\n' + RABBIT_MAJOR
        self.assertEqual(finding_severities('coderabbitai', hidden), ['🟠 Major'])
        prose = '<!-- thepastaclaw-review v1 -->\nThis reads like a 🟡 Suggestion but has no heading.'
        self.assertEqual(finding_severities('thepastaclaw', prose), [])

    def test_the_severity_is_read_not_the_kind_of_finding(self):
        # 🧹 Nitpick is the kind of finding in CodeRabbit's heading, beside its
        # severity. Taking it for the severity made a Major read as optional,
        # and an unknown severity beside it read as optional too.
        from pr_review.policy import finding_blocks, finding_severities
        for heading, blocks in [('_🧹 Nitpick_ | _🔵 Trivial_', False),
                                ('_🧹 Nitpick_ | _🟠 Major_', True),
                                ('_🧹 Nitpick_ | _🟣 Something new_', True)]:
            with self.subTest(heading=heading):
                labels = finding_severities('coderabbitai', heading + '\n\n**Rename it.**')
                self.assertEqual(finding_blocks(bot_thread('coderabbitai', labels)), blocks, labels)

    def test_a_blocker_this_cannot_parse_still_holds_the_thread(self):
        # One heading parsed is not every heading parsed. A blocker written in
        # a shape the parser does not know, beside a Minor it does, must not be
        # read as the Minor alone.
        from pr_review.policy import finding_blocks, finding_severities
        for second in (' _🎯 Functional Correctness_ | _🟠 Major_',
                       '_⚠️ Potential issue_ | **🟠 Major**',
                       '> _🎯 Functional Correctness_ | _🟠 Major_',
                       '_🟡 Minor_ | _🟠 Major_',
                       '`<!--` opens a comment in the sample.\n\n_🎯 Functional Correctness_ | _🟠 Major_'):
            with self.subTest(second=second):
                body = RABBIT_MINOR + '\n\n---\n\n' + second + '\n\n**Fix the decoder.**\n<!-- cr-comment:v1:2 -->'
                labels = finding_severities('coderabbitai', body)
                self.assertTrue(finding_blocks(bot_thread('coderabbitai', labels)), labels)
        body = PASTA_SUGGESTION + '\n\n### 🔴 Blocking: the fence hides the heading'
        self.assertTrue(finding_blocks(bot_thread('thepastaclaw', finding_severities('thepastaclaw', body))))

    def test_each_bot_is_held_to_its_own_labels(self):
        # A label one bot uses is unknown in the other's heading, and unknown
        # holds the thread.
        from pr_review.policy import finding_blocks, finding_severities
        pasta = '<!-- thepastaclaw-review v1 -->\n**🟡 Minor: Rename it**'
        rabbit = '_🎯 Functional Correctness_ | _🟡 Suggestion_\n\n**Rename it.**'
        self.assertTrue(finding_blocks(bot_thread('thepastaclaw', finding_severities('thepastaclaw', pasta))))
        self.assertTrue(finding_blocks(bot_thread('coderabbitai', finding_severities('coderabbitai', rabbit))))

    def test_a_heading_with_windows_line_endings_is_still_a_heading(self):
        from pr_review.policy import finding_severities
        self.assertEqual(finding_severities('coderabbitai', RABBIT_MINOR.replace('\n', '\r\n')), ['🟡 Minor'])

    def test_a_heading_without_a_known_severity_is_kept_so_it_blocks(self):
        from pr_review.policy import finding_severities
        labels = finding_severities('coderabbitai', '_🎯 Functional Correctness_ | _⚡ Quick win_\n\n**Fix it.**')
        self.assertEqual(len(labels), 1)
        p, pr = fixture()
        pr['threads'] = [bot_thread('coderabbitai[bot]', labels)]
        self.assertEqual(evaluate(p, pr, NOW, NOW)['state'], 'waiting-author')

    def test_a_person_has_no_severity(self):
        from pr_review.policy import finding_severities
        self.assertEqual(finding_severities('reviewer', PASTA_SUGGESTION), [])



def area_file(path, content, **changes):
    """A changed file as the snapshot reads it: what it holds and the patch that made it."""
    return dict(dict(filename=path, status='modified', content=content * 40, shape=content * 64), **changes)


class AreaApprovalTests(unittest.TestCase):
    """platform#5951: a push that changed one area's files took every area's approval with it."""

    def setUp(self):
        self.policy = dict(version=1, repository='dashpay/platform', max_active_prs=5,
                           target_branches=['v4.2-dev'], fallback={'owners': ['fallback'], 'reviewers': []},
                           areas=[dict(id=x, paths=[f'packages/{x}/'], owners=[f'own{x}'], reviewers=[])
                                  for x in ('a', 'b', 'c')])
        self.before = [area_file('packages/a/x.rs', '1'), area_file('packages/b/y.rs', '2'),
                       area_file('packages/c/z.rs', '3'), area_file('packages/b/w.rs', '5')]

    def pr(self, files, record=True):
        """On a new head, with each area approved on the head before it, and the record that head left."""
        _, pr = fixture()
        old = dict(pr, head=OLD_HEAD, files=self.before, controller_diff=None)
        previous = evaluate(self.policy, old, NOW, NOW)
        from pr_review import main
        pr.update(author='author', files=files, head_seen_at='2026-09-11T13:00:00Z',
                  controller_diff=main.diff_record(old, previous) if record else None,
                  permissions={f'own{x}': 'write' for x in 'abc'} | {'author': 'write'})
        pr['reviews'] += [dict(id=10 + n, user=f'own{x}', state='APPROVED', commit_id=OLD_HEAD,
                               submitted_at='2026-09-11T10:30:00Z', body='') for n, x in enumerate('abc')]
        return pr

    def approved(self, pr):
        result = evaluate(self.policy, pr, NOW, NOW)
        areas = next(i for i in result['checklist'] if i['item'] == 'approvals')['areas']
        return {area['area']: bool(area['approved_by']) for area in areas}

    def test_a_push_that_changes_only_one_areas_files_keeps_the_other_areas_approvals(self):
        pr = self.pr([area_file('packages/a/x.rs', '9')] + self.before[1:])
        self.assertEqual(self.approved(pr), {'a': False, 'b': True, 'c': True})

    def test_a_change_in_an_areas_own_files_resets_it(self):
        for files in ([self.before[0], area_file('packages/b/y.rs', '9'), *self.before[2:]],
                      # The same content reached by another patch: a conflict
                      # resolved on the author's side.
                      [self.before[0], area_file('packages/b/y.rs', '2', shape='9' * 64), *self.before[2:]],
                      self.before[:1] + self.before[2:],
                      self.before + [area_file('packages/b/new.rs', '4', status='added')]):
            with self.subTest(files=[f['filename'] for f in files]):
                self.assertEqual(self.approved(self.pr(files)), {'a': True, 'b': False, 'c': True})

    def test_a_file_moving_into_or_out_of_an_area_resets_both(self):
        moved = [area_file('packages/b/x.rs', '1', status='renamed', previous_filename='packages/a/x.rs')]
        self.assertEqual(self.approved(self.pr(moved + self.before[1:])), {'a': False, 'b': False, 'c': True})

    def test_an_area_whose_files_cannot_be_printed_is_carried_by_the_whole_diff_alone(self):
        unreadable = [self.before[0], dict(self.before[1], shape=None), area_file('packages/c/z.rs', '9'),
                      self.before[3]]
        self.assertEqual(self.approved(self.pr(unreadable)), {'a': True, 'b': False, 'c': False})

    def test_an_old_record_without_areas_carries_only_the_whole_diff(self):
        pr = self.pr([area_file('packages/a/x.rs', '9')] + self.before[1:])
        pr['controller_diff'].pop('areas')
        self.assertEqual(self.approved(pr), {'a': False, 'b': False, 'c': False})
        pr = self.pr(self.before)
        pr['controller_diff'].pop('areas')
        self.assertEqual(self.approved(pr), {'a': True, 'b': True, 'c': True}, 'an unchanged diff carries all')

    def test_a_verdict_that_stops_before_the_areas_keeps_them(self):
        # Marked draft and back: the draft verdict stops before any area is
        # read, and forgetting them there took every area's approval with it.
        from pr_review import main
        pr = self.pr(self.before)
        draft = dict(pr, draft=True)
        record = main.diff_record(draft, evaluate(self.policy, draft, NOW, NOW))
        self.assertEqual(record['areas'], pr['controller_diff']['areas'])
        changed = dict(pr, files=[area_file('packages/a/x.rs', '9')] + self.before[1:], controller_diff=record)
        self.assertEqual(self.approved(changed), {'a': False, 'b': True, 'c': True})

    def test_the_bots_and_the_self_review_still_start_over_on_any_change(self):
        pr = self.pr([area_file('packages/a/x.rs', '9')] + self.before[1:])
        for review in pr['reviews'][:2]:
            review['commit_id'] = OLD_HEAD
            review['body'] = review['body'].replace(HEAD, OLD_HEAD)
        pr['comments'] = [dict(id=3, user='author', body=f'/self-reviewed {OLD_HEAD}',
                               created_at='2026-09-11T11:00:00Z', updated_at='2026-09-11T11:00:00Z')]
        result = evaluate(self.policy, pr, NOW, NOW)
        self.assertEqual(result['reviewed_heads'], [HEAD])
        self.assertEqual(result['state'], 'waiting-bots')
        self.assertFalse(next(i for i in result['checklist'] if i['item'] == 'self_review')['done'])

    def test_the_carried_area_is_written_down_and_read_back(self):
        from pr_review import main
        from pr_review.github import GitHub, GitHubError, parse_controller_diff
        pr = self.pr([area_file('packages/a/x.rs', '9')] + self.before[1:])
        record = main.diff_record(pr, evaluate(self.policy, pr, NOW, NOW))
        self.assertEqual(record['areas']['a']['heads'], [HEAD])
        self.assertEqual(record['areas']['b']['heads'], [OLD_HEAD, HEAD])
        again = dict(pr, controller_diff=record)
        self.assertEqual(main.diff_record(again, evaluate(self.policy, again, NOW, NOW)), record,
                         'the next run on the same head rewrites nothing')
        state = {'version': 1, 'number': 1, 'head': HEAD, 'admitted_at': None, 'ready_since': None,
                 'state': 'ready-for-human', 'evidence': 'c' * 64, 'context': 'd' * 64}
        comment = dict(id=1, user='github-actions[bot]', created_at=NOW, updated_at=NOW,
                       body=GitHub.state_comment_body(state, 'text', record))
        self.assertEqual(parse_controller_diff([comment], 1), record)
        # Malformed, it is refused like any other malformed record: the pull
        # request starts over rather than carrying something unreadable.
        for areas in ({'b': {'print': 'x', 'heads': [HEAD]}}, {'b': {'print': 'a' * 64, 'heads': []}},
                      {'b': {'print': 'a' * 64, 'heads': [HEAD] * 21}}, {'b': {'print': 'a' * 64}},
                      {'b': {'print': 'a' * 64, 'heads': [HEAD], 'extra': 1}}, {'B!': {'print': 'a' * 64, 'heads': [HEAD]}},
                      [], {f'a{n}': {'print': 'a' * 64, 'heads': [HEAD]} for n in range(33)}):
            with self.subTest(areas=str(areas)[:60]):
                with self.assertRaises(GitHubError):
                    GitHub.state_comment_body(state, 'text', dict(record, areas=areas))
                forged = dict(comment, body=comment['body'].replace(
                    json.dumps(record['areas'], separators=(',', ':'), sort_keys=True),
                    json.dumps(areas, separators=(',', ':'), sort_keys=True)))
                self.assertIsNone(parse_controller_diff([forged], 1))


if __name__ == '__main__':
    unittest.main()
