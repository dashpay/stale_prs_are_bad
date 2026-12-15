"""The checklist in the description, the move comments, and what the fast path compares."""

import copy
import io
import os
import re
import subprocess
import sys
import unittest
from contextlib import nullcontext
from unittest.mock import Mock, patch

from pr_review import main
from pr_review.github import GitHub, current_checklist
from pr_review.policy import CHECKLIST_END, CHECKLIST_START, MOVE_MARKER, SELF_REVIEW_BOX, evaluate
from pr_review.tests.test_policy import HEAD, NOW, fixture, platform_policy

LATER = '2026-09-11T14:00:00Z'


def bartek():
    """dashpay/platform#4818: an approval in hand that covered nothing it needed."""
    policy = platform_policy()
    _, pr = fixture()
    pr.update(author='llbartekll', base='v4.2-dev', build='green', head_seen_at='2026-09-11T09:00:00Z', body='',
              files=[{'filename': 'packages/swift-sdk/Sources/a.swift'}] + [{'filename': f} for f in (
                  '.editorconfig', '.github/workflows/swift-sdk-build.yml', '.github/workflows/tests.yml', 'AGENTS.md')],
              comments=[dict(id=1, user='llbartekll', body='/skip-bots', created_at='2026-09-11T10:00:00Z',
                             updated_at='2026-09-11T10:00:00Z')],
              reviews=[dict(id=5, user='romchornyi', state='APPROVED', commit_id=HEAD, submitted_at='2026-09-11T10:30:00Z', body='')],
              threads=[], labels=[], requested_reviewers=[],
              permissions={'llbartekll': 'write', 'romchornyi': 'write', 'QuantumExplorer': 'admin', 'shumkov': 'admin',
                           'ktechmidas': 'admin'})
    return policy, pr


def first_unchecked(block):
    for line in block.splitlines():
        if line.lstrip().startswith('- [ ]'):
            return line.strip()
    return None


class ChecklistTests(unittest.TestCase):
    def test_every_merge_requirement_is_shown_with_self_review_first(self):
        policy, pr = bartek()
        result = evaluate(policy, pr, NOW, LATER)
        block = main.checklist_block(result)
        self.assertEqual(result['state'], 'waiting-self-review')
        self.assertTrue(block.startswith(CHECKLIST_START) and block.endswith(CHECKLIST_END))
        # A top-level heading: GitHub rules a line under it, which sets the
        # checklist apart from the author's own description above it.
        self.assertIn(f'\n# PR Hygiene · `{HEAD[:7]}`\n', block)
        self.assertIn('- [x] Bots — coderabbitai skipped by llbartekll · thepastaclaw skipped by llbartekll', block)
        self.assertIn('- [x] Build green', block)
        self.assertIn('- [ ] Self-review — tick this box or post `/self-reviewed`', block)
        self.assertIn('Bots are done — your move: tick Self-review or post `/self-reviewed`.', main.move_text(result))
        self.assertIn('  - [x] `swift-sdk` — you own it', block)
        self.assertIn('  - [ ] files with no dedicated owner (`.editorconfig`, `AGENTS.md`) — QuantumExplorer or shumkov', block)
        self.assertIn('  - [ ] `github` (`.github/workflows/swift-sdk-build.yml`, `.github/workflows/tests.yml`) '
                      '— ktechmidas or shumkov', block)
        self.assertNotIn('Within your 5 open PRs', block)
        self.assertTrue(first_unchecked(block).startswith('- [ ] Self-review'), 'the state is the first unchecked line')
        self.assertNotIn('@', block, 'a mention from this bot notifies')
        self.assertNotIn('\n- [ ] Approvals', block, 'a task parent would double-count beside its children')

    def test_after_the_attestation_only_the_uncovered_files_are_left(self):
        policy, pr = bartek()
        pr['comments'].append(dict(id=2, user='llbartekll', body='/self-reviewed', created_at='2026-09-11T11:00:00Z',
                                   updated_at='2026-09-11T11:00:00Z'))
        result = evaluate(policy, pr, NOW, LATER)
        self.assertEqual(result['state'], 'ready-for-human')
        block = main.checklist_block(result)
        self.assertIn('- [x] Self-review — done; again after any push', block)
        self.assertTrue(first_unchecked(block).startswith('- [ ] files with no dedicated owner'))
        # Area by area, and only what is still missing: the author co-owns
        # swift-sdk, so nobody is asked for it.
        self.assertEqual(main.move_text(result).splitlines()[1],
                         'Ready for review — files with no dedicated owner: QuantumExplorer or shumkov · '
                         '`github`: ktechmidas or shumkov.')

    def test_each_reviewer_is_told_which_areas_are_theirs(self):
        # A reviewer asked by name with no area does not know what to read,
        # nor that one approval from the other person listed is enough.
        policy, pr = bartek()
        pr['comments'].append(dict(id=2, user='llbartekll', body='/self-reviewed', created_at='2026-09-11T11:00:00Z',
                                   updated_at='2026-09-11T11:00:00Z'))
        result = evaluate(policy, pr, NOW, LATER)
        self.assertEqual(main.your_part(result, ['shumkov']),
                         'files with no dedicated owner (you or QuantumExplorer) · `github` (you or ktechmidas)')
        self.assertEqual(main.your_part(result, ['KTECHMIDAS']), '`github` (you or shumkov)')
        self.assertEqual(main.your_part(result, ['romchornyi']), '', 'swift-sdk is owned by the author; nothing is asked')
        self.assertEqual(main.your_part(result, ['shumkov'], code=False),
                         'files with no dedicated owner (you or QuantumExplorer) · github (you or ktechmidas)')
        # An approval on the current head takes the area off everyone's list.
        pr['reviews'].append(dict(id=6, user='ktechmidas', state='APPROVED', commit_id=HEAD,
                                  submitted_at='2026-09-11T11:30:00Z', body=''))
        result = evaluate(policy, pr, NOW, LATER)
        self.assertEqual(main.your_part(result, ['ktechmidas']), '')
        self.assertEqual(main.your_part(result, ['shumkov']), 'files with no dedicated owner (you or QuantumExplorer)')
        self.assertEqual(main.move_text(result).splitlines()[1],
                         'Ready for review — files with no dedicated owner: QuantumExplorer or shumkov.')

    def test_the_ask_reads_the_same_on_every_run(self):
        # The move comment is compared with the one already posted. A file
        # renamed from one area into another used to be read through a set,
        # whose order follows the per-process string hash: the areas came out
        # in a different order on alternate runs and the comment was rewritten
        # each time.
        script = ("import json\n"
                  "from pr_review import main\n"
                  "from pr_review.policy import evaluate\n"
                  "from pr_review.tests.test_checklist import bartek, NOW, LATER\n"
                  "policy, pr = bartek()\n"
                  "pr['files'].insert(0, {'filename': 'AGENTS.md', 'previous_filename': '.github/old.yml'})\n"
                  "pr['comments'].append(dict(id=2, user='llbartekll', body='/self-reviewed',"
                  " created_at='2026-09-11T11:00:00Z', updated_at='2026-09-11T11:00:00Z'))\n"
                  "result = evaluate(policy, pr, NOW, LATER)\n"
                  "print(main.move_text(result))\n"
                  "print(json.dumps([a['area'] for a in result['approvals']]))\n")
        outputs = {subprocess.run([sys.executable, '-c', script], env=dict(os.environ, PYTHONHASHSEED=str(seed)),
                                  capture_output=True, text=True, check=True).stdout for seed in range(8)}
        self.assertEqual(len(outputs), 1, outputs)

    def test_an_objector_is_asked_to_re_review_by_name(self):
        policy, pr = fixture()
        pr['author'] = pr['comments'][0]['user'] = 'reviewer'
        pr['reviews'].append(dict(id=4, user='owner', state='CHANGES_REQUESTED', commit_id=HEAD,
                                  submitted_at='2026-09-11T09:30:00Z', body=''))
        result = evaluate(policy, pr, NOW, NOW)
        self.assertEqual(result['state'], 'ready-for-human')
        self.assertEqual(result['objectors'], ['owner'])
        self.assertIn(' · re-review or resolve: owner.', main.move_text(result))
        self.assertTrue(main.your_part(result, ['Owner']).endswith('re-review or resolve your objection'))
        self.assertNotIn('re-review', main.your_part(result, ['stranger']), 'only the objector owes it')
        self.assertIn('  - [ ] owner requested changes — waiting for them to re-review or dismiss',
                      main.checklist_block(result))

    def test_a_reviewer_who_approved_is_not_asked_to_re_review_their_open_thread(self):
        # A reviewer left a thread, the author answered in it without
        # resolving it, the reviewer approved and the author attested. The
        # open thread still holds the pull request, which is the rule; asking
        # the reviewer to re-review read as though their approval was lost.
        policy, pr = fixture()
        pr['author'] = pr['comments'][0]['user'] = 'reviewer'
        pr['threads'] = [dict(id=9, author='owner', is_resolved=False, created_at='2026-09-11T07:57:00Z',
                              voices=[dict(user='owner', created_at='2026-09-11T07:57:00Z'),
                                      dict(user='reviewer', created_at='2026-09-11T09:00:00Z')])]
        pr['reviews'].append(dict(id=4, user='owner', state='APPROVED', commit_id=HEAD,
                                  submitted_at='2026-09-11T10:51:00Z', body=''))
        pr['comments'][0].update(created_at='2026-09-11T10:52:00Z', updated_at='2026-09-11T10:52:00Z')
        result = evaluate(policy, pr, NOW, NOW)
        self.assertEqual((result['state'], result['objectors']), ('ready-for-human', ['owner']))
        self.assertEqual(main.move_text(result).splitlines()[1],
                         'Ready for review — resolve every review thread owner left open (their approval counts).')
        self.assertEqual(main.status_description(result),
                         'ready-for-human: Ready for review - resolve every review thread owner left open '
                         '(their approval counts).')
        self.assertEqual(main.your_part(result, ['owner']), 'resolve every review thread you left open (your approval counts)')
        block = main.checklist_block(result)
        self.assertIn('  - [x] `drive` (`packages/drive/a.rs`) — approved by owner', block)
        self.assertIn('  - [ ] owner left a review thread unresolved — resolve every thread they left open '
                      '(their approval counts)', block)
        for said in (main.move_text(result), main.status_description(result), main.your_part(result, ['owner']), block):
            self.assertNotIn('re-review', said)

    def test_an_open_thread_is_asked_to_be_resolved_not_re_reviewed(self):
        # Anybody who may resolve the thread can: the author can, on their
        # own pull request. A reviewer who has not approved is still asked
        # for the area as well, and no approval is claimed for them.
        policy, pr = fixture()
        pr['author'] = pr['comments'][0]['user'] = 'reviewer'
        pr['threads'] = [dict(id=9, author='owner', is_resolved=False, created_at='2026-09-11T09:30:00Z',
                              voices=[dict(user='owner', created_at='2026-09-11T09:30:00Z')])]
        result = evaluate(policy, pr, NOW, NOW)
        self.assertEqual(result['state'], 'ready-for-human')
        self.assertEqual(main.move_text(result).splitlines()[1],
                         'Ready for review — `drive`: owner · resolve every review thread owner left open.')
        self.assertEqual(main.your_part(result, ['Owner']), '`drive` · resolve every review thread you left open')
        self.assertIn('  - [ ] owner left a review thread unresolved — resolve every thread they left open',
                      main.checklist_block(result))
        self.assertNotIn('approved', main.move_text(result))

    def test_the_wording_reads_the_objection_lines_evaluate_writes(self):
        # What an objector is asked for is told from the line `evaluate`
        # wrote for them, so the two phrases are pinned here: rewording
        # either in the policy must fail this, not quietly ask every thread
        # to be re-reviewed.
        policy, pr = fixture()
        pr['author'] = pr['comments'][0]['user'] = 'reviewer'
        pr['reviews'].append(dict(id=4, user='owner', state='CHANGES_REQUESTED', commit_id=HEAD,
                                  submitted_at='2026-09-11T09:30:00Z', body=''))
        pr['threads'] = [dict(id=9, author='Fallback', is_resolved=False, created_at='2026-09-11T09:30:00Z')]
        result = evaluate(policy, pr, NOW, NOW)
        self.assertEqual(result['objections'], ['owner requested changes', 'Fallback left a review thread unresolved'])
        self.assertEqual(main.THREAD_LEFT_OPEN, ' left a review thread unresolved')
        self.assertEqual(result['objectors'], ['fallback', 'owner'])
        self.assertEqual(main.asks(result), ['`drive`: owner', 're-review or resolve: owner',
                                             'resolve every review thread fallback left open'])
        self.assertEqual(main.your_part(result, ['fallback']), 'resolve every review thread you left open')
        self.assertEqual(main.your_part(result, ['owner']), '`drive` · re-review or resolve your objection')

    def test_an_objection_worded_otherwise_keeps_the_old_ask(self):
        # Whatever the line, the objector is still named and still asked,
        # and nobody is said to have approved on the strength of a line the
        # wording does not know.
        policy, pr = fixture()
        pr['author'] = pr['comments'][0]['user'] = 'reviewer'
        pr['threads'] = [dict(id=9, author='owner', is_resolved=False, created_at='2026-09-11T07:57:00Z')]
        pr['reviews'].append(dict(id=4, user='owner', state='APPROVED', commit_id=HEAD,
                                  submitted_at='2026-09-11T10:51:00Z', body=''))
        result = evaluate(policy, pr, NOW, NOW)
        reworded = copy.deepcopy(result)
        reworded['objections'] = ['owner left a thread open']
        for item in reworded['checklist']:
            if item['item'] == 'approvals':
                item['awaiting'] = ['owner left a thread open']
        self.assertEqual(main.asks(reworded), ['re-review or resolve: owner'])
        self.assertEqual(main.your_part(reworded, ['owner']), 're-review or resolve your objection')
        self.assertIn('  - [ ] owner left a thread open — waiting for them to re-review or dismiss',
                      main.checklist_block(reworded))
        self.assertNotIn('approval counts', main.move_text(reworded))

    def test_an_area_nobody_may_approve_is_said_so(self):
        # Everyone who could approve it attested instead. An empty ask must not
        # read as a met one, on any surface.
        policy, pr = fixture()
        policy['areas'] = [dict(id='drive', paths=['packages/drive/'], owners=['owner'], reviewers=[])]
        pr.update(author='stranger', assignees=['owner'], permissions=dict(pr['permissions'], stranger='write'),
                  comments=[dict(id=3, user='owner', body=f'/self-reviewed {HEAD}',
                                 created_at='2026-09-11T11:00:00Z', updated_at='2026-09-11T11:00:00Z')])
        result = evaluate(policy, pr, NOW, NOW)
        self.assertEqual(result['state'], 'ready-for-human')
        self.assertIn('`drive`: nobody may approve', main.move_text(result))
        self.assertIn('— nobody may approve: everyone who could attested to it', main.checklist_block(result))

    def test_an_owner_sees_no_approvals_needed_and_a_red_build_named(self):
        policy, pr = fixture()
        pr['build'] = 'failed'
        result = evaluate(policy, pr, NOW, NOW)
        block = main.checklist_block(result)
        self.assertEqual(result['state'], 'waiting-build')
        self.assertIn('- [ ] Build failed', block)
        self.assertIn('- [x] Approvals — you own every area touched; none needed', block)
        self.assertTrue(first_unchecked(block).startswith('- [ ] Build'))

    def test_an_objection_before_the_attestation_is_the_authors_to_address(self):
        policy, pr = fixture()
        pr['author'] = pr['comments'][0]['user'] = 'reviewer'
        pr['threads'] = [dict(id=9, author='owner', is_resolved=False, created_at='2026-09-11T12:30:00Z',
                              voices=[dict(user='owner', created_at='2026-09-11T12:30:00Z')])]
        result = evaluate(policy, pr, NOW, '2026-09-11T13:00:00Z')
        self.assertEqual(result['state'], 'waiting-author')
        block = main.checklist_block(result)
        self.assertIn('- [ ] Self-review — address owner left a review thread unresolved, then tick this box or post `/self-reviewed`', block)
        self.assertIn('your move: address owner left a review thread unresolved, then tick Self-review or post '
                      '`/self-reviewed`', main.move_text(result))
        # The status carries the whole instruction, not one cut off mid-way.
        self.assertTrue(main.status_description(result).endswith('then tick Self-review or post /self-reviewed.'))

    def test_an_answered_objection_waits_on_the_objector_under_approvals(self):
        policy, pr = fixture()
        pr['author'] = pr['comments'][0]['user'] = 'reviewer'
        pr['threads'] = [dict(id=9, author='owner', is_resolved=False, created_at='2026-09-11T09:30:00Z',
                              voices=[dict(user='owner', created_at='2026-09-11T09:30:00Z')])]
        result = evaluate(policy, pr, NOW, NOW)
        self.assertEqual(result['state'], 'ready-for-human')
        block = main.checklist_block(result)
        self.assertIn('  - [ ] owner left a review thread unresolved — resolve every thread they left open', block)
        self.assertIn('- [x] Self-review — done', block)

    def test_review_slot_is_information_while_missing_approval_blocks_merging(self):
        policy, pr = fixture()
        pr['author'] = pr['comments'][0]['user'] = 'reviewer'
        result = evaluate(policy, pr, None, NOW)
        self.assertEqual(result['state'], 'too-many-open-prs')
        block = main.checklist_block(result)
        self.assertIn('- Reviewer requests paused', block)
        self.assertNotIn('Within your', block)
        self.assertTrue(first_unchecked(block).startswith('- [ ] `drive`'))
        self.assertIn('Reviewer limits do not block merging', block)
        self.assertNotIn('waits until one merges', str(result['blockers']))

    def test_the_skip_is_offered_only_while_a_bot_is_still_owed(self):
        policy, pr = bartek()
        pr['comments'] = []
        result = evaluate(policy, pr, NOW, LATER)
        self.assertEqual(result['state'], 'waiting-bots')
        block = main.checklist_block(result)
        self.assertIn('coderabbitai not yet · thepastaclaw not yet — `/skip-bots` proceeds without the ones not yet reported', block)
        # It covers the code whenever it is written; nothing about it waits on the bots.
        self.assertIn('- [ ] Self-review — tick this box or post `/self-reviewed`\n', block)
        self.assertNotIn('once the bots are done', block)
        self.assertIn('Waiting for bot review', main.move_text(result))
        self.assertIn('coderabbitai not yet', main.move_text(result))
        self.assertIn('/skip-bots', main.move_text(result))

    def test_the_skip_is_not_offered_once_every_missing_bot_is_already_waived(self):
        policy, pr = bartek()
        pr['comments'] = []
        pr['head_seen_at'] = '2026-09-09T00:00:00Z'      # the window has long run out
        result = evaluate(policy, pr, NOW, LATER)
        self.assertEqual(result['waived'], ['coderabbitai', 'thepastaclaw'])
        self.assertNotIn('/skip-bots', main.checklist_block(result))

    def test_a_bot_that_reported_and_still_objects_says_both(self):
        # dashpay/platform#4392: thepastaclaw left its final receipt and two
        # threads unresolved. "thepastaclaw ✓" beside an open box explained
        # nothing.
        policy, pr = bartek()
        pr['comments'] = []
        pr['head_seen_at'] = '2026-09-09T00:00:00Z'
        pr['threads'] = [dict(id=i, author='thepastaclaw', is_resolved=False, created_at=NOW,
                              voices=[dict(user='thepastaclaw', created_at=NOW)]) for i in (1, 2)]
        pr['reviews'].append(dict(id=7, user='thepastaclaw', state='COMMENTED', commit_id=HEAD, submitted_at=NOW,
                                  body=f'<!-- thepastaclaw-review-phase v1 phase=final sha={HEAD} -->'))
        result = evaluate(policy, pr, NOW, LATER)
        self.assertEqual(result['state'], 'waiting-author')
        block = main.checklist_block(result)
        self.assertIn('- [ ] Bots — coderabbitai skipped after the window · thepastaclaw ✓, 2 threads unresolved — resolve them', block)
        pr['threads'] = []
        pr['reviews'].append(dict(id=8, user='thepastaclaw', state='CHANGES_REQUESTED', commit_id=HEAD, submitted_at=LATER, body='no'))
        block = main.checklist_block(evaluate(policy, pr, NOW, LATER))
        self.assertIn('thepastaclaw ✓, requested changes — dismiss the review or push a fix', block)

    def test_a_colleagues_attestation_is_named_rather_than_ignored(self):
        # platform#4702 and dash-evo-tool#987: somebody other than the author
        # posted the phrase, nothing happened, and both pull requests sat
        # until a person went looking. It still cannot count.
        policy, pr = bartek()
        pr['comments'] = pr['comments'] + [dict(id=9, user='ktechmidas', body='/self-reviewed',
                                                created_at='2026-09-11T12:00:00Z', updated_at='2026-09-11T12:00:00Z')]
        result = evaluate(policy, pr, NOW, LATER)
        self.assertEqual(result['state'], 'waiting-self-review')
        line = first_unchecked(main.checklist_block(result))
        self.assertIn('@ktechmidas attested to it', line)
        # And what to do about it: they have read the diff, they are just not
        # holding the pull request yet.
        self.assertIn('assign it to yourself and that counts', line)
        # Ticking the box instead is named the same way.
        policy, pr = bartek()
        pr['self_review_clicks'] = [dict(user='ktechmidas', at='2026-09-11T12:00:00Z', head=HEAD, ticked=True)]
        result = evaluate(policy, pr, NOW, LATER)
        self.assertEqual(result['state'], 'waiting-self-review')
        self.assertIn('@ktechmidas attested to it', first_unchecked(main.checklist_block(result)))

    def test_ticking_the_box_counts_as_posting_it_for_the_head_the_box_names(self):
        policy, pr = bartek()
        tick = dict(user='llbartekll', at='2026-09-11T11:00:00Z', head=HEAD, ticked=True)
        pr['self_review_clicks'] = [tick]
        result = evaluate(policy, pr, NOW, LATER)
        self.assertEqual(result['state'], 'ready-for-human')
        self.assertEqual(result['self_reviewed_at'], '2026-09-11T11:00:00Z')
        self.assertIn('- [x] Self-review — done; again after any push', main.checklist_block(result))
        # Unticking it takes the attestation back, and ticking it again gives it.
        untick = dict(tick, at='2026-09-11T11:10:00Z', ticked=False)
        pr['self_review_clicks'] = [tick, untick]
        result = evaluate(policy, pr, NOW, LATER)
        self.assertEqual(result['state'], 'waiting-self-review')
        self.assertIn('- [ ] Self-review — tick this box', main.checklist_block(result))
        pr['self_review_clicks'] = [tick, untick, dict(tick, at='2026-09-11T11:20:00Z')]
        self.assertEqual(evaluate(policy, pr, NOW, LATER)['self_reviewed_at'], '2026-09-11T11:20:00Z')
        # A box ticked on an earlier head attests to that head, not this one,
        # and unticking it there takes nothing back here.
        pr['self_review_clicks'] = [tick, dict(untick, head='b' * 40)]
        self.assertEqual(evaluate(policy, pr, NOW, LATER)['state'], 'ready-for-human')
        pr['self_review_clicks'] = [dict(tick, head='b' * 40)]
        self.assertEqual(evaluate(policy, pr, NOW, LATER)['state'], 'waiting-self-review')
        # Unticking a box that shows a comment's attestation takes nothing back.
        pr['comments'].append(dict(id=2, user='llbartekll', body='/self-reviewed ' + HEAD,
                                   created_at='2026-09-11T10:30:00Z', updated_at='2026-09-11T10:30:00Z'))
        pr['self_review_clicks'] = [dict(untick, at='2026-09-11T11:00:00Z')]
        self.assertEqual(evaluate(policy, pr, NOW, LATER)['state'], 'ready-for-human')

    def test_a_bot_author_is_not_told_to_post_it_itself(self):
        # The line already says the attestation is not asked of it. Appending
        # "and it has to be the author" instructs an author that is not there.
        policy, pr = bartek()
        policy = dict(policy, bot_authors=['infraclaw-dash'])
        pr['author'] = 'infraclaw-dash'
        pr['permissions'] = dict(pr['permissions'], **{'infraclaw-dash': 'write'})
        pr['reviews'] = pr['reviews'] + [dict(id=8, user='romchornyi', state='CHANGES_REQUESTED',
                                              commit_id=HEAD, submitted_at='2026-09-11T13:00:00Z', body='')]
        pr['comments'] = pr['comments'] + [dict(id=9, user='ktechmidas', body='/self-reviewed',
                                                created_at='2026-09-11T12:00:00Z', updated_at='2026-09-11T12:00:00Z')]
        result = evaluate(policy, pr, NOW, LATER)
        items = {i['item']: i for i in result['checklist']}
        self.assertTrue(items['self_review']['bot_author'])
        self.assertTrue(items['self_review']['on_their_behalf'])
        block = main.checklist_block(result)
        self.assertNotIn('has to be the author', block)
        # Nothing is asked of it, so there is no box for a reviewer to click and attest with.
        self.assertIn('\n- Self-review — not asked of a bot author\n', block)
        self.assertFalse(any(SELF_REVIEW_BOX.fullmatch(line) for line in block.splitlines()))

    def test_the_self_review_line_never_says_post_it_while_checked(self):
        policy, pr = bartek()
        pr['comments'].append(dict(id=2, user='llbartekll', body='/self-reviewed',
                                   created_at='2026-09-11T10:30:00Z', updated_at='2026-09-11T10:30:00Z'))
        pr['threads'] = [dict(id=1, author='coderabbitai[bot]', is_resolved=False, created_at='2026-09-11T11:00:00Z',
                              voices=[dict(user='coderabbitai[bot]', created_at='2026-09-11T11:00:00Z')])]
        block = main.checklist_block(evaluate(policy, pr, NOW, LATER))
        line = next(l for l in block.splitlines() if 'Self-review' in l)
        self.assertNotIn('post `/self-reviewed` once', line, 'checked and told to post it is two answers')

    def test_a_path_is_never_quoted_unsafely(self):
        policy, pr = bartek()
        pr['files'].append({'filename': 'x/<!-- pr-hygiene:end -->.rs'})
        pr['files'].append({'filename': 'y/`z`.rs'})
        block = main.checklist_block(evaluate(policy, pr, NOW, LATER))
        self.assertEqual(block.count(CHECKLIST_END), 1)
        self.assertNotIn('`z`', block)

    def test_a_draft_gets_no_block(self):
        policy, pr = fixture()
        pr['draft'] = True
        self.assertIsNone(main.checklist_block(evaluate(policy, pr, NOW, NOW)))


class DescriptionWriteTests(unittest.TestCase):
    def test_only_the_block_is_written_and_the_authors_text_is_kept_byte_for_byte(self):
        api = GitHub('dashpay/platform')
        author = "## Why\r\n\r\nBecause.\r\n\r\n- [ ] I have performed a self-review of my own code\r\n"
        old_block = f"{CHECKLIST_START}\nstale\n{CHECKLIST_END}"
        writes = []
        with patch.object(api, 'request', side_effect=lambda m, p, payload=None: (
                {'body': author + '\n' + old_block + '\n<!-- coderabbit -->\ntrailing'} if m == 'GET' else writes.append(payload))):
            api.set_checklist(1, f"{CHECKLIST_START}\nfresh\n{CHECKLIST_END}")
        body = writes[0]['body']
        self.assertTrue(body.startswith(author.rstrip()), 'the author\'s text, CRLF and all, untouched')
        self.assertIn('fresh', body)
        self.assertNotIn('stale', body)
        self.assertEqual(body.count(CHECKLIST_START), 1)
        self.assertTrue(body.endswith('\n<!-- coderabbit -->\ntrailing'), 'what follows the block is someone else\'s and stays')

    def test_an_identical_block_is_not_rewritten_even_when_line_endings_differ(self):
        api = GitHub('dashpay/platform')
        block = f"{CHECKLIST_START}\nsame\n{CHECKLIST_END}"
        with patch.object(api, 'request', return_value={'body': 'text\r\n\r\n' + block.replace('\n', '\r\n')}) as request:
            self.assertFalse(api.set_checklist(1, block))
        self.assertEqual([c.args[0] for c in request.call_args_list], ['GET'])

    def test_a_block_that_would_not_fit_is_refused_not_truncated(self):
        api = GitHub('dashpay/platform')
        with patch.object(api, 'request', return_value={'body': 'x' * 65000}):
            with self.assertRaises(main.GitHubError):
                api.set_checklist(1, f"{CHECKLIST_START}\n{'y' * 1000}\n{CHECKLIST_END}")

    def test_the_last_marker_pair_is_the_engines(self):
        quoted = f"```\n{CHECKLIST_START}\nexample\n{CHECKLIST_END}\n```"
        real = f"{CHECKLIST_START}\nreal\n{CHECKLIST_END}"
        self.assertEqual(current_checklist(quoted + '\n\n' + real), real)
        self.assertIsNone(current_checklist(f"{CHECKLIST_START}\nno end"))


class PublishTests(unittest.TestCase):
    """What publish writes, and what it leaves alone."""

    def reconcile(self, pr, interrupted=False, cleanup_failed=False, admitted_at=NOW):
        result = evaluate(self.policy, pr, admitted_at, LATER)
        api = Mock()
        if interrupted:
            api.post_status.side_effect = lambda head, status, text: (
                None if text == 'Evaluating current review policy' else (_ for _ in ()).throw(InterruptedError()))
        if cleanup_failed:
            api.delete_comment.side_effect = main.GitHubError('temporary failure')
        try:
            with patch.object(main, 'admit', return_value={}) if admitted_at is None else nullcontext():
                self.run_publish(pr, result, api)
            self.assertFalse(interrupted, 'the final status was never attempted')
        except InterruptedError:
            self.assertTrue(interrupted)
        for call in api.upsert_state.call_args_list:
            _, record, text, comment_id, diff = call.args
            previous = next((c for c in pr['comments'] if c['id'] == comment_id), None)
            comment_id = comment_id or max([c['id'] for c in pr['comments']] + [50]) + 1
            pr['comments'] = [c for c in pr['comments'] if c['id'] != comment_id] + [dict(
                id=comment_id, user='github-actions[bot]', created_at=previous['created_at'] if previous else LATER,
                updated_at=LATER, edited_at=LATER, edited_by='github-actions[bot]',
                body=GitHub.state_comment_body(record, text, diff))]
        deleted = set() if cleanup_failed else {call.args[0] for call in api.delete_comment.call_args_list}
        pr['comments'] = [c for c in pr['comments'] if c['id'] not in deleted]
        pr['controller_state'], pr['controller_comment_id'] = main.parse_controller_state(pr['comments'])
        pr['controller_diff'] = main.parse_controller_diff(pr['comments'], pr['number'])
        pr['body'] = main.checklist_block(result) or ''
        pr['labels'] = ([main.LABEL_FOR_STATE[result['state']]] if result['state'] in main.LABEL_FOR_STATE else []) + (
            ['bot-review-skipped'] if result.get('waived') else [])
        return api

    def assert_converged(self, pr):
        api = self.reconcile(pr)
        api.upsert_state.assert_not_called()
        api.delete_comment.assert_not_called()
        self.assertFalse(any(c.args[2] == 'Evaluating current review policy' for c in api.post_status.call_args_list))
        return api

    def test_old_objections_after_a_push_need_an_author_handoff(self):
        # The diff was first seen at 09:00. A review on this head already notified the author, whenever it came.
        earlier = 'b' * 40
        for stamp, commit, seen, announce in [('2026-09-11T08:00:00Z', earlier, '2026-09-11T09:00:00Z', True),
                                              ('2026-09-11T08:00:00Z', HEAD, '2026-09-11T09:00:00Z', False),
                                              ('2026-09-11T09:00:00Z', earlier, '2026-09-11T09:00:00Z', False),
                                              ('2026-09-11T11:00:00Z', HEAD, '2026-09-11T09:00:00Z', False)]:
            with self.subTest(stamp=stamp, commit=commit, seen=seen):
                pr = copy.deepcopy(self.pr)
                pr['head_seen_at'] = seen
                pr['reviews'].append(dict(id=9, user='QuantumExplorer', state='CHANGES_REQUESTED',
                                          commit_id=commit, submitted_at=stamp, body=''))
                api = self.reconcile(pr)
                text = api.upsert_state.call_args.args[2]
                self.assertEqual('address QuantumExplorer' in text, announce)
                self.assert_converged(pr)

    def test_unchanged_diff_push_does_not_repeat_the_prompt(self):
        pr = copy.deepcopy(self.pr)
        pr['files'] = [dict(filename='packages/swift-sdk/Sources/a.swift', status='modified',
                            content='c' * 40, shape='a' * 64)]
        self.reconcile(pr)
        pr['head'] = 'b' * 40
        api = self.reconcile(pr)
        self.assertEqual(api.upsert_state.call_args.args[3], pr['controller_comment_id'])
        self.assert_converged(pr)

    def test_latched_review_with_running_ci_announces_when_approval_and_ci_finish_together(self):
        self.policy, pr = fixture()
        pr['author'] = pr['comments'][0]['user'] = 'reviewer'
        pr.update(ready_published=True, build='running')
        self.reconcile(pr)
        pr['reviews'].append(dict(id=9, user='owner', state='APPROVED', commit_id=HEAD,
                                  submitted_at=LATER, body=''))
        pr['build'] = 'green'
        api = self.reconcile(pr)
        self.assertIn('state=ready-to-merge', api.upsert_state.call_args.args[2])
        self.assertIsNone(api.upsert_state.call_args.args[3])
        self.assert_converged(pr)

    def test_comment_order_uses_the_parsers_edit_clock(self):
        result = evaluate(self.policy, self.pr, NOW, LATER)
        record = main.state_record(self.pr, result, 'c' * 64)
        body = GitHub.state_comment_body(record, main.POINTER)
        comments = [dict(id=50, user='github-actions[bot]', body=body, created_at=NOW,
                         edited_at=NOW, edited_by='github-actions[bot]', updated_at='2026-09-12T00:00:00Z'),
                    dict(id=51, user='github-actions[bot]', body=body, created_at=LATER,
                         edited_at=LATER, edited_by='github-actions[bot]', updated_at=LATER)]
        self.assertEqual(main.bot_comments(dict(self.pr, comments=comments), main.STATE_MARKER)[-1]['id'],
                         main.parse_controller_state(comments)[1])

    def test_selected_carrier_is_persisted_before_the_fast_path(self):
        self.policy, pr = fixture()
        pr['author'] = pr['comments'][0]['user'] = 'reviewer'
        self.reconcile(pr)
        self.reconcile(pr)
        result = evaluate(self.policy, pr, NOW, LATER)
        record = main.state_record(pr, result, 'c' * 64)
        pr['comments'] = [c for c in pr['comments'] if c['user'] != 'github-actions[bot]'] + [
            dict(id=50, user='github-actions[bot]', created_at=NOW, updated_at=NOW,
                 body=GitHub.state_comment_body(record, main.move_text(result))),
            dict(id=60, user='github-actions[bot]', created_at=LATER, updated_at=LATER,
                 body=GitHub.state_comment_body(record, main.move_text(dict(result, state='ready-to-merge'))))]
        pr.update(controller_state=record, controller_comment_id=60, requested_reviewers=result['reviewers'])
        api = self.reconcile(pr)
        api.upsert_state.assert_called_once()
        self.assertEqual(api.upsert_state.call_args.args[2:4], (main.POINTER, 60))
        self.assert_converged(pr)

    def test_ci_releases_green_once_and_repairs_stale_holder_on_push(self):
        self.policy, pr = fixture()
        pr['build'] = 'running'
        self.reconcile(pr)
        pr['build'] = 'green'
        api = self.reconcile(pr)
        self.assertIn('ready-to-merge', api.upsert_state.call_args.args[2])
        self.assertIsNone(api.upsert_state.call_args.args[3])
        self.assert_converged(pr)
        # A check re-run walks ready-to-merge, waiting-build, ready-to-merge
        # without anybody doing anything: the merge is announced only once.
        pr['build'] = 'running'
        self.reconcile(pr)
        pr['build'] = 'green'
        api = self.reconcile(pr)
        self.assertIn('ready-to-merge', api.upsert_state.call_args.args[2])
        self.assertEqual(api.upsert_state.call_args.args[3], pr['controller_comment_id'])
        self.assert_converged(pr)
        pr.update(head='b' * 40, head_seen_at=LATER)
        self.reconcile(pr)
        holder = next(c for c in pr['comments'] if c['id'] == pr['controller_comment_id'])
        self.assertEqual(main._visible(holder['body']), main.POINTER)
        self.assert_converged(pr)

    def test_neutral_holder_beside_an_older_announcement_converges(self):
        pr = copy.deepcopy(self.pr)
        self.reconcile(pr)
        pr['comments'] = [c for c in pr['comments'] if c['user'] != 'llbartekll']
        result = evaluate(self.policy, pr, NOW, LATER)
        record = main.state_record(pr, result, 'c' * 64)
        pr['comments'].append(dict(id=70, user='github-actions[bot]', created_at=LATER, updated_at=LATER,
                                   body=GitHub.state_comment_body(record, main.POINTER)))
        pr.update(controller_state=record, controller_comment_id=70)
        pr.update(body=main.checklist_block(result), labels=['waiting-bots'])
        self.assert_converged(pr)

    def test_a_push_clears_the_current_holders_stale_merge_claim(self):
        pr = copy.deepcopy(self.pr)
        pr['comments'] = []
        result = evaluate(self.policy, pr, NOW, LATER)
        record = main.state_record(pr, dict(result, state='ready-to-merge', head='b' * 40), 'c' * 64)
        text = main.move_text(dict(result, state='ready-to-merge', head='b' * 40))
        pr['comments'].append(dict(id=50, user='github-actions[bot]', created_at=NOW, updated_at=NOW,
                                   body=GitHub.state_comment_body(record, text)))
        pr.update(controller_state=record, controller_comment_id=50)
        api = self.reconcile(pr)
        self.assertEqual(api.upsert_state.call_args.args[2:4], (main.POINTER, 50))
        self.assert_converged(pr)

    def test_only_a_new_counted_approval_suppresses_green(self):
        self.policy, pr = fixture()
        pr['author'] = pr['comments'][0]['user'] = 'reviewer'
        pr['ready_published'] = False
        self.reconcile(pr)
        # The ready-for-human status that run posted is read back as published.
        pr['ready_published'] = True
        waiting = copy.deepcopy(pr)
        pr['reviews'].append(dict(id=9, user='owner', state='APPROVED', commit_id=HEAD,
                                  submitted_at=LATER, body=''))
        api = self.reconcile(pr)
        self.assertFalse(any('state=ready-to-merge' in c.args[2] for c in api.upsert_state.call_args_list))
        self.assert_converged(pr)

        pr['build'] = 'running'
        self.reconcile(pr)
        pr['build'] = 'green'
        api = self.reconcile(pr)
        self.assertIn('state=ready-to-merge', api.upsert_state.call_args.args[2])
        self.assert_converged(pr)

        # A discussion comment meets no requirement, so nothing is rewritten for it.
        waiting['requested_reviewers'] = evaluate(self.policy, waiting, NOW, LATER)['reviewers']
        self.reconcile(waiting)
        waiting['comments'].append(dict(id=91, user='owner', body='Why this approach?',
                                        created_at=LATER, updated_at=LATER))
        self.assert_converged(waiting)
        waiting['reviews'].append(dict(id=9, user='owner', state='APPROVED', commit_id=HEAD,
                                       submitted_at=LATER, body=''))
        api = self.reconcile(waiting)
        self.assertFalse(any('state=ready-to-merge' in c.args[2] for c in api.upsert_state.call_args_list))

    def test_first_controller_status_does_not_make_an_approval_announce_green(self):
        self.policy, pr = fixture()
        pr['author'] = pr['comments'][0]['user'] = 'reviewer'
        pr['head_seen_at'] = None
        self.reconcile(pr)
        self.assertEqual(pr['controller_state']['state'], 'ready-for-human')
        # The controller's first pending status supplies this on the next read.
        pr.update(head_seen_at=LATER, ready_published=True)
        pr['reviews'].append(dict(id=9, user='owner', state='APPROVED', commit_id=HEAD,
                                  submitted_at='2026-09-11T14:01:00Z', body=''))
        api = self.reconcile(pr)
        self.assertFalse(any('state=ready-to-merge' in c.args[2] for c in api.upsert_state.call_args_list))
        self.assert_converged(pr)

    def test_multiple_approvals_only_are_quiet_but_other_changes_still_announce_green(self):
        quiet_events = ('approvals', 'existing-approval', 'record-second-approval', 'repeated-approval',
                        'same-second-approvals', 'before-record-write')
        for event in quiet_events + ('build', 'waiver', 'discussion', 'thread'):
            for interrupted in (False, True):
                with self.subTest(event=event, interrupted=interrupted):
                    self.policy, pr = fixture()
                    pr['author'] = pr['comments'][0]['user'] = 'reviewer'
                    pr['head_seen_at'] = '2026-09-11T09:00:00Z'
                    self.policy['areas'] += [dict(id='other', paths=['other/'], owners=['fallback'], reviewers=[])]
                    pr['files'] += [dict(filename='other/a.rs')]
                    approvals = [dict(id=i, user=user, state='APPROVED', commit_id=HEAD,
                                      submitted_at='2026-09-11T14:01:00Z', body='')
                                 for i, user in ((9, 'owner'), (10, 'fallback'))]
                    if event in ('existing-approval', 'record-second-approval'):
                        pr['reviews'].append(dict(approvals.pop(0), submitted_at=(
                            NOW if event == 'existing-approval' else LATER)))
                    if event == 'repeated-approval':
                        approvals.append(dict(approvals[0], id=11, submitted_at='2026-09-11T14:02:00Z'))
                    if event in ('same-second-approvals', 'before-record-write'):
                        for approval in approvals:
                            approval['submitted_at'] = (LATER if event == 'same-second-approvals'
                                                        else '2026-09-11T13:59:00Z')
                    if event == 'build':
                        pr.update(ready_published=True, build='running')
                    if event == 'waiver':
                        pr['reviews'] = [r for r in pr['reviews'] if r['user'] != 'coderabbitai[bot]']
                    if event == 'thread':
                        pr['threads'] = [dict(id=20, author='owner', is_resolved=False, created_at=NOW)]
                    self.reconcile(pr)
                    if event == 'build':
                        pr['build'] = 'green'
                    if event == 'waiver':
                        pr['comments'].append(dict(id=90, user='reviewer', body='/skip-bots',
                                                   created_at=LATER, updated_at=LATER))
                    if event == 'discussion':
                        pr['reviews'].append(dict(id=11, user='owner', state='COMMENTED', commit_id=HEAD,
                                                  submitted_at='2026-09-11T14:01:00Z', body='Looks good overall'))
                    if event == 'thread':
                        pr['threads'] = []
                    pr['reviews'] += approvals
                    self.assertEqual(evaluate(self.policy, pr, NOW, LATER)['state'], 'ready-to-merge')
                    api = self.reconcile(pr, interrupted=interrupted)
                    announced = any('state=ready-to-merge' in c.args[2] for c in api.upsert_state.call_args_list)
                    self.assertEqual(announced, event not in quiet_events)
                    self.assertEqual(self.assert_converged(pr).post_status.call_args.args[1], 'success')
                    self.assert_converged(pr)

    def test_legacy_finding_notice_does_not_replace_the_first_attestation_prompt(self):
        for marked in (False, True):
            for prompted in (False, True):
                with self.subTest(marked=marked, prompted=prompted):
                    pr = copy.deepcopy(self.pr)
                    result = evaluate(self.policy, pr, NOW, LATER)
                    record = main.state_record(pr, dict(result, state=result['state'] if prompted else 'waiting-author'), 'c' * 64)
                    text = ('Bots are done — your move: tick Self-review or post `/self-reviewed`.' if prompted
                            else 'Your move: coderabbitai left review threads unresolved; resolve them.')
                    if marked:
                        text = f'{MOVE_MARKER} state=waiting-self-review sha={HEAD} -->\n' + text
                    pr['comments'].append(dict(id=50, user='github-actions[bot]', created_at=NOW, updated_at=NOW,
                                               body=GitHub.state_comment_body(record, text)))
                    pr.update(controller_state=record, controller_comment_id=50)
                    api = self.reconcile(pr)
                    self.assertIn('Bots are done', api.upsert_state.call_args.args[2])
                    self.assertEqual(api.upsert_state.call_args.args[3], 50 if prompted else None)
                    self.assert_converged(pr)

    def test_empty_diff_notice_still_converges_without_an_attestation_prompt(self):
        pr = copy.deepcopy(self.pr)
        pr['files'] = []
        self.reconcile(pr)
        self.assert_converged(pr)

    def test_green_decision_survives_interrupted_status_for_each_final_event(self):
        for event in ('approval', 'build', 'waiver', 'thread'):
            with self.subTest(event=event):
                self.policy, pr = fixture()
                pr['author'] = pr['comments'][0]['user'] = 'reviewer'
                pr['permissions']['reviewer'] = 'write'
                pr['head_seen_at'] = '2026-09-11T09:00:00Z'
                approval = dict(id=9, user='owner', state='APPROVED', commit_id=HEAD,
                                submitted_at=LATER, body='')
                if event != 'approval':
                    pr['reviews'].append(approval)
                if event == 'build':
                    pr['build'] = 'running'
                if event == 'waiver':
                    pr['reviews'] = [r for r in pr['reviews'] if r['user'] != 'coderabbitai[bot]']
                if event == 'thread':
                    pr['threads'] = [dict(id=7, author='owner', is_resolved=False,
                                          created_at='2026-09-11T08:00:00Z')]
                self.reconcile(pr)
                if event == 'approval':
                    pr['reviews'].append(approval)
                elif event == 'build':
                    pr['build'] = 'green'
                elif event == 'waiver':
                    pr['comments'].append(dict(id=90, user='reviewer', body=f'/skip-bots',
                                               created_at=LATER, updated_at=LATER))
                else:
                    pr['threads'] = []
                self.assertEqual(evaluate(self.policy, pr, NOW, LATER)['state'], 'ready-to-merge')
                api = self.reconcile(pr, interrupted=True)
                announced = any('state=ready-to-merge' in c.args[2] for c in api.upsert_state.call_args_list)
                self.assertEqual(announced, event != 'approval')
                self.assertEqual(self.assert_converged(pr).post_status.call_args.args[1], 'success')
                self.assert_converged(pr)

    def test_failed_legacy_cleanup_retries_without_reposting(self):
        pr = copy.deepcopy(self.pr)
        result = evaluate(self.policy, pr, NOW, LATER)
        record = main.state_record(pr, dict(result, state='waiting-bots'), 'c' * 64)
        pr['comments'].append(dict(id=50, user='github-actions[bot]', created_at=NOW, updated_at=NOW,
                                   body=GitHub.state_comment_body(record, main.POINTER)))
        pr.update(controller_state=record, controller_comment_id=50)
        self.reconcile(pr, cleanup_failed=True)
        api = self.reconcile(pr)
        api.upsert_state.assert_not_called()
        api.delete_comment.assert_called_once_with(50)
        self.assert_converged(pr)

    def test_mixed_objections_do_not_duplicate_a_fresh_review(self):
        pr = copy.deepcopy(self.pr)
        pr['threads'] = [dict(id=i, author=user, is_resolved=False, created_at=stamp) for i, user, stamp in (
            (1, 'QuantumExplorer', '2026-09-11T08:00:00Z'), (2, 'ktechmidas', LATER))]
        api = self.reconcile(pr)
        self.assertEqual(api.upsert_state.call_args.args[2], main.POINTER)
        self.assert_converged(pr)

    def run_publish(self, pr, result, api=None):
        api = api or Mock()
        api.state_comment_body.side_effect = GitHub.state_comment_body
        api.snapshot.return_value = copy.deepcopy(pr)
        api.pull.return_value = copy.deepcopy(pr)
        api.open_prs.return_value = [copy.deepcopy(pr)]
        api.histories.side_effect = lambda numbers: {n: {'comments': pr.get('comments', []), 'lifecycle_at': None} for n in numbers}
        with patch.object(main, 'load_histories', side_effect=lambda a, s: [copy.deepcopy(pr)]):
            main.publish(api, self.policy, pr, result, [pr], apply=True)
        return api

    def setUp(self):
        self.policy, self.pr = bartek()
        self.pr['controller_state'] = None

    def test_platform_5228_reports_missing_swift_approval_without_requesting_reviewers(self):
        self.policy = platform_policy()
        _, pr = fixture()
        for area in self.policy['areas']:
            if area['id'] == 'rs-drive-abci':
                area.update(owners=['QuantumExplorer', 'shumkov'], reviewers=[])
        pr.update(author='shumkov', base='v5.0-dev', head_seen_at='2026-09-11T09:00:00Z',
                  files=[{'filename': path} for path in (
                      'packages/rs-drive-abci/src/execution/platform_events/core_based_updates/update_masternode_list/mod.rs',
                      'packages/rs-sdk/tests/vectors/test_identity_read_v1/identity.bin',
                      'packages/swift-sdk/SwiftTests/SwiftDashSDKTests/DashModelMigrationTests.swift',
                      'packages/swift-sdk/SwiftTests/SwiftDashSDKTests/SDKMethodTests.swift')],
                  comments=[dict(id=1, user='shumkov', body='/skip-bots', created_at='2026-09-11T10:00:00Z',
                                 updated_at='2026-09-11T10:00:00Z'),
                            dict(id=2, user='shumkov', body='/self-reviewed', created_at='2026-09-11T11:00:00Z',
                                 updated_at='2026-09-11T11:00:00Z')],
                  reviews=[], permissions={login: 'write' for login in
                      ('QuantumExplorer', 'shumkov', 'lklimek', 'llbartekll', 'romchornyi')})
        result = evaluate(self.policy, pr, None, NOW)
        self.assertEqual(result['state'], 'too-many-open-prs')
        self.assertEqual(result['reviewers'], [])
        self.assertEqual(main.selected_rows([dict(result, author='shumkov')], 'romchornyi'), [])
        api = self.run_publish(pr, result)
        self.assertEqual(api.post_status.call_args.args[1:], ('pending', 'Missing human approval'))
        api.request_reviewers.assert_not_called()
        block = main.checklist_block(result)
        self.assertTrue(first_unchecked(block).startswith('- [ ] `swift-sdk`'))
        self.assertNotIn('Within your', block)

    def test_queued_status_is_refreshed_even_when_other_surfaces_are_current(self):
        self.policy, pr = fixture()
        pr['author'] = pr['comments'][0]['user'] = 'reviewer'
        result = evaluate(self.policy, pr, None, NOW)
        record = main.state_record(pr, result, 'c' * 64)
        pr.update(body=main.checklist_block(result), labels=['too-many-open-prs'],
                  controller_state=record, controller_comment_id=50)
        pr['comments'].append(dict(id=50, user='github-actions[bot]', created_at=NOW, updated_at=NOW,
            body=GitHub.state_comment_body(record, main.move_text(result))))
        api = self.run_publish(pr, result)
        api.upsert_state.assert_not_called()
        api.request_reviewers.assert_not_called()
        self.assertEqual(api.post_status.call_args.args[1:], ('pending', 'Missing human approval'))
        pr['comments'][-1]['body'] = GitHub.state_comment_body(record,
            f'{MOVE_MARKER} state=too-many-open-prs sha={HEAD} -->\nWaiting for an active PR slot.')
        api = self.run_publish(pr, result)
        self.assertEqual(api.upsert_state.call_args.args[3], 50)
        self.assertIn('Missing human approval', api.upsert_state.call_args.args[2])
        api.request_reviewers.assert_not_called()

    def test_a_state_with_no_next_step_keeps_its_bare_name(self):
        # A draft, a build and a configuration error have no move line to
        # carry; a green check is not bypassed, and "this can merge" would
        # claim more than was checked.
        for state in ('draft', 'waiting-build', 'configuration-error', 'ready-to-merge'):
            with self.subTest(state=state):
                self.assertEqual(main.status_description({'state': state}), state)
        self.policy, pr = fixture()
        result = evaluate(self.policy, pr, None, NOW)
        self.assertEqual((result['state'], main.status_description(result)), ('ready-to-merge', 'ready-to-merge'))

    def test_author_response_check_uses_the_self_review_name(self):
        self.policy, pr = fixture()
        pr['reviews'][-1]['state'] = 'CHANGES_REQUESTED'
        result = evaluate(self.policy, pr, None, NOW)
        self.assertEqual(result['state'], 'waiting-author')
        said = ('waiting-self-review: Your move: coderabbitai requested changes on this head; '
                'dismiss the review or push a fix.')
        self.assertEqual(main.status_description(result), said)
        self.assertEqual(said.split(': ', 1)[0], 'waiting-self-review', 'the state is the text before the first ": "')
        api = self.run_publish(pr, result)
        self.assertEqual(api.post_status.call_args.args[1:], ('pending', said))

    def test_status_names_the_bot_finding_the_author_owes(self):
        # The author has attested and a bot's threads are open. A status that
        # names only the self-review step reads as a step not yet taken, and
        # the PR looks stuck; what is owed is in the move comment's line.
        self.policy, pr = fixture()
        pr['threads'] = [dict(id=7, author='coderabbitai', is_resolved=False, created_at=NOW, severities=[])]
        result = evaluate(self.policy, pr, None, NOW)
        self.assertEqual(result['state'], 'waiting-author')
        said = 'waiting-self-review: Your move: coderabbitai left review threads unresolved; resolve them.'
        self.assertEqual(main.status_description(result), said)
        api = self.run_publish(pr, result)
        self.assertEqual(api.post_status.call_args.args[1:], ('pending', said))

    def test_status_names_which_bots_are_missing(self):
        # A bare waiting-bots does not say which bot the head waits for.
        self.policy, pr = fixture()
        pr['reviews'] = [review for review in pr['reviews'] if review['user'] != 'coderabbitai[bot]']
        result = evaluate(self.policy, pr, None, NOW)
        self.assertEqual(result['state'], 'waiting-bots')
        self.assertTrue(main.status_description(result).startswith(
            'waiting-bots: Waiting for bot review - coderabbitai not yet | thepastaclaw done.'),
            main.status_description(result))

    def test_status_is_the_move_line_shortened(self):
        # The status is plain text GitHub refuses past 140 characters, and a
        # refused status turns the pull request red. What it says after the
        # state is the move comment's own line, folded to ASCII, cut at a word.
        def fold(line):
            return line.replace('`', '').replace('—', '-').replace('·', '|').replace('✓', 'done')

        attested = dict(id=2, user='llbartekll', body='/self-reviewed', created_at='2026-09-11T11:00:00Z',
                        updated_at='2026-09-11T11:00:00Z')
        unskipped = bartek()
        unskipped[1]['comments'] = []
        two_threads = bartek()
        two_threads[1]['threads'] = [
            dict(id=1, author='romchornyi', is_resolved=False, created_at='2026-09-11T10:40:00Z'),
            dict(id=2, author='shumkov', is_resolved=False, created_at='2026-09-11T10:41:00Z')]
        bot_objects = fixture()
        bot_objects[1]['reviews'][0]['state'] = 'CHANGES_REQUESTED'
        bot_objects[1]['threads'] = [dict(id=7, author='thepastaclaw', is_resolved=False, created_at=NOW, severities=[])]
        six_areas = bartek()
        six_areas[1]['files'] += [{'filename': f} for f in (
            'packages/rs-drive/a.rs', 'packages/rs-drive-abci/a.rs', 'packages/rs-dpp/a.rs',
            'packages/dashmate/a.js', 'packages/rs-dapi/a.rs')]
        six_areas[1]['permissions']['lklimek'] = 'write'
        six_areas[1]['comments'].append(attested)
        cut = []
        for (policy, pr), state in ((unskipped, 'waiting-bots'), (two_threads, 'waiting-self-review'),
                                    (bot_objects, 'waiting-author'), (six_areas, 'ready-for-human')):
            with self.subTest(state=state):
                result = evaluate(policy, pr, NOW, LATER)
                self.assertEqual(result['state'], state)
                token = main.MOVE_STATES[state]
                whole = f"{token}: {fold(main.move_text(result).splitlines()[1])}"
                said = main.status_description(result)
                self.assertLessEqual(len(said), 140)
                self.assertTrue(said.isascii(), said)
                self.assertNotIn('@', said)
                self.assertEqual(said.split(': ', 1)[0], token)
                if said == whole:
                    self.assertLessEqual(len(whole), 140, 'only a text too long is cut')
                    continue
                cut.append(state)
                self.assertTrue(said.endswith('...'), said)
                kept = said[:-3]
                self.assertTrue(whole.startswith(kept), (said, whole))
                self.assertEqual(whole[len(kept)], ' ', f'cut at a word: {said}')
        self.assertEqual(cut, ['waiting-bots', 'waiting-self-review', 'waiting-author', 'ready-for-human'])

    def test_a_status_that_would_not_be_plain_text_says_the_state_alone(self):
        # The fold knows the characters a move line holds today. Whatever a
        # line might hold tomorrow, a character GitHub could refuse, a line
        # break or a mention is never sent: the state alone is.
        self.policy, pr = fixture()
        pr['reviews'] = [review for review in pr['reviews'] if review['user'] != 'coderabbitai[bot]']
        result = evaluate(self.policy, pr, None, NOW)
        self.assertTrue(main.status_description(result).startswith('waiting-bots: '))
        for line in ('coderabbitai not yet → soon', 'coderabbitai not yet\nthepastaclaw', 'coderabbitai asked @shumkov'):
            with self.subTest(line=line):
                changed = copy.deepcopy(result)
                next(item for item in changed['checklist'] if item['item'] == 'bots')['lines'] = [line]
                self.assertEqual(main.status_description(changed), 'waiting-bots')

    def test_queued_status_distinguishes_objections_from_missing_area_approval(self):
        self.policy, pr = fixture()
        pr['threads'] = [dict(id=9, author='reviewer', is_resolved=False,
                              created_at='2026-09-11T09:30:00Z')]
        for author in ('owner', 'reviewer'):
            with self.subTest(author=author):
                pr['author'] = pr['comments'][0]['user'] = author
                pr['threads'][0]['author'] = 'reviewer' if author == 'owner' else 'owner'
                result = evaluate(self.policy, pr, None, NOW)
                self.assertEqual(result['state'], 'too-many-open-prs')
                self.assertEqual(result['objectors'], [])
                self.assertEqual(main.status_description(result), 'Human review unresolved')
                self.assertEqual(self.run_publish(pr, result).post_status.call_args.args[1:],
                                 ('pending', 'Human review unresolved'))

    def test_approval_allows_success_without_a_review_slot(self):
        self.policy, pr = fixture()
        pr['author'] = pr['comments'][0]['user'] = 'reviewer'
        self.reconcile(pr, admitted_at=None)
        self.assertEqual(pr['controller_state']['state'], 'too-many-open-prs')
        pr['reviews'].append(dict(id=4, user='owner', state='APPROVED', commit_id=HEAD,
                                  submitted_at=NOW, body=''))
        result = evaluate(self.policy, pr, None, NOW)
        self.assertEqual((result['state'], result['status']), ('ready-to-merge', 'success'))
        self.assertEqual(main.status_description(result), 'ready-to-merge')
        # The approval notified the author, so leaving the slot wait for green is not announced.
        api = self.reconcile(pr, admitted_at=None)
        self.assertEqual(pr['controller_state']['state'], 'ready-to-merge')
        self.assertFalse(any('state=ready-to-merge' in c.args[2] for c in api.upsert_state.call_args_list))
        result = evaluate(self.policy, fixture()[1], None, NOW)
        self.assertEqual(main.status_description(result), 'ready-to-merge')

    def test_approval_is_quiet_when_another_pull_request_also_frees_a_slot(self):
        for build_changed in (False, True):
            with self.subTest(build_changed=build_changed):
                self.policy, pr = fixture()
                pr['author'] = pr['comments'][0]['user'] = 'reviewer'
                self.reconcile(pr, admitted_at=None)
                self.assertEqual(pr['controller_state']['state'], 'too-many-open-prs')
                if build_changed:
                    pr['build'] = 'running'
                    self.reconcile(pr, admitted_at=None)
                    self.assertEqual(pr['controller_state']['state'], 'waiting-build')
                pr['reviews'].append(dict(id=9, user='owner', state='APPROVED', commit_id=HEAD,
                                          submitted_at=LATER, body=''))
                pr['build'] = 'green'
                api = self.reconcile(pr, admitted_at=NOW)
                announced = any('state=ready-to-merge' in c.args[2] for c in api.upsert_state.call_args_list)
                self.assertEqual(announced, build_changed)
                self.assert_converged(pr)

    def test_a_temporary_bot_finding_does_not_erase_the_same_diff_author_prompt(self):
        for objection, push in ((objection, push) for objection in (False, True)
                                for push in ('none', 'same-diff', 'new-diff')):
            with self.subTest(objection=objection, push=push):
                pr = copy.deepcopy(self.pr)
                pr['files'] = [dict(f, content='c' * 40, shape='a' * 64) for f in pr['files']]
                if objection:
                    pr['reviews'].append(dict(id=9, user='QuantumExplorer', state='CHANGES_REQUESTED',
                                              commit_id='d' * 40, submitted_at='2026-09-11T08:00:00Z', body=''))
                self.reconcile(pr)
                holder = pr['controller_comment_id']
                pr['threads'] = [dict(id=20, author='coderabbitai[bot]', is_resolved=False,
                                      created_at=NOW, severities=['🟠 Major'])]
                api = self.reconcile(pr)
                self.assertFalse(any(c.args[3] is None for c in api.upsert_state.call_args_list))
                self.assert_converged(pr)
                if push != 'none':
                    pr.update(head='b' * 40, head_seen_at='2026-09-11T13:00:00Z')
                    if push == 'new-diff':
                        pr['files'][0]['content'] = 'd' * 40
                        pr['comments'].append(dict(id=90, user=pr['author'], body='/skip-bots',
                                                   created_at=LATER, updated_at=LATER))
                    self.reconcile(pr)
                pr['threads'] = []
                api = self.reconcile(pr)
                self.assertEqual(api.upsert_state.call_args.args[3], None if push == 'new-diff' else holder)
                self.assertIn('Bots are done', api.upsert_state.call_args.args[2])
                self.assert_converged(pr)

    def test_a_current_diff_thread_or_reply_before_first_status_is_not_an_old_objection(self):
        for commit, seen, reply, announce in ((HEAD, '2026-09-11T09:00:00Z', False, False),
                                             (HEAD, '2026-09-11T09:00:00Z', True, False),
                                             ('b' * 40, '2026-09-11T09:00:00Z', False, True),
                                             (None, '2026-09-11T09:00:00Z', False, True),
                                             (None, None, False, False)):
            with self.subTest(commit=commit, seen=seen, reply=reply):
                pr = copy.deepcopy(self.pr)
                pr['head_seen_at'] = seen
                voices = [dict(user='QuantumExplorer', created_at='2026-09-11T08:00:00Z', commit_id=commit)]
                if reply:
                    voices.insert(0, dict(user=pr['author'], created_at='2026-09-11T07:00:00Z', commit_id='b' * 40))
                pr['threads'] = [dict(id=20, author=voices[0]['user'], is_resolved=False,
                                      created_at=voices[0]['created_at'], voices=voices)]
                api = self.reconcile(pr)
                self.assertEqual('Bots are done' in api.upsert_state.call_args.args[2], announce)
                self.assert_converged(pr)

    def test_bot_author_ci_releases_green_after_the_counted_approval(self):
        self.policy, pr = fixture()
        pr.update(author='Copilot', author_is_bot=True, comments=[])
        self.reconcile(pr)
        self.assertEqual(pr['controller_state']['state'], 'ready-for-human')
        pr.update(build='running', ready_published=True)
        pr['reviews'].append(dict(id=9, user='owner', state='APPROVED', commit_id=HEAD,
                                  submitted_at=LATER, body=''))
        self.reconcile(pr)
        self.assertEqual(pr['controller_state']['state'], 'waiting-build')
        pr['build'] = 'green'
        api = self.reconcile(pr)
        self.assertEqual(api.upsert_state.call_args.args[2:4], (main.move_text(evaluate(
            self.policy, pr, NOW, LATER)), None))
        self.assert_converged(pr)

    def test_an_answered_thread_does_not_trigger_an_author_handoff(self):
        pr = copy.deepcopy(self.pr)
        pr['threads'] = [dict(id=20, author='QuantumExplorer', is_resolved=False,
                              created_at='2026-09-11T08:00:00Z', voices=[dict(
                                  user='QuantumExplorer', created_at='2026-09-11T08:00:00Z', commit_id=HEAD)])]
        pr['comments'].append(dict(id=90, user=pr['author'], body=f'/self-reviewed {HEAD}',
                                   created_at=NOW, updated_at=NOW))
        result = evaluate(self.policy, pr, NOW, LATER)
        self.assertFalse(main._items(result)['self_review']['address'])
        self.assertEqual(result['state'], 'ready-for-human')
        api = self.reconcile(pr)
        self.assertEqual(api.upsert_state.call_args.args[2], main.POINTER)
        pr['requested_reviewers'] = result['reviewers']
        self.reconcile(pr)
        self.assert_converged(pr)

    def test_an_author_reply_on_this_diff_does_not_make_an_older_human_objection_fresh(self):
        pr = copy.deepcopy(self.pr)
        pr['threads'] = [dict(id=20, author='QuantumExplorer', is_resolved=False,
                              created_at='2026-09-11T07:00:00Z', voices=[
                                  dict(user='QuantumExplorer', created_at='2026-09-11T07:00:00Z', commit_id='b' * 40),
                                  dict(user=pr['author'], created_at='2026-09-11T08:00:00Z', commit_id=HEAD)])]
        api = self.reconcile(pr)
        self.assertIn('Bots are done', api.upsert_state.call_args.args[2])
        self.assert_converged(pr)

    def test_bot_author_final_approval_updates_the_record_without_notifying(self):
        self.policy, pr = fixture()
        pr.update(author='Copilot', author_is_bot=True, comments=[])
        self.reconcile(pr)
        self.assertEqual(pr['controller_state']['state'], 'ready-for-human')
        holder = pr['controller_comment_id']
        pr['reviews'].append(dict(id=9, user='owner', state='APPROVED', commit_id=HEAD,
                                  submitted_at=LATER, body=''))
        api = self.reconcile(pr)
        self.assertEqual(api.upsert_state.call_args.args[2:4], (main.POINTER, holder))
        self.assert_converged(pr)

    def test_an_author_prompt_returns_after_a_real_handoff_to_human_review(self):
        pr = copy.deepcopy(self.pr)
        self.reconcile(pr)
        pr['comments'].append(dict(id=90, user=pr['author'], body=f'/self-reviewed {HEAD}',
                                   created_at=LATER, updated_at=LATER))
        self.reconcile(pr)
        self.assertEqual(pr['controller_state']['state'], 'ready-for-human')
        pr['comments'] = [c for c in pr['comments'] if c['id'] != 90]
        api = self.reconcile(pr)
        self.assertIsNone(api.upsert_state.call_args.args[3])
        self.assertIn('Bots are done', api.upsert_state.call_args.args[2])
        self.assert_converged(pr)

    def test_queued_ci_still_has_to_pass_after_approval(self):
        self.policy, pr = fixture()
        pr['author'] = pr['comments'][0]['user'] = 'reviewer'
        for build in ('failed', 'running'):
            with self.subTest(build=build):
                pr['build'] = build
                result = evaluate(self.policy, pr, None, NOW)
                self.assertEqual(main.status_description(result), 'waiting-build')
                self.assertIn('- [ ] Build ' + build, main.checklist_block(result))
                approved = copy.deepcopy(pr)
                approved['reviews'].append(dict(id=4, user='owner', state='APPROVED', commit_id=HEAD,
                                                submitted_at=NOW, body=''))
                self.assertEqual(evaluate(self.policy, approved, None, NOW)['state'], 'waiting-build')

    def test_a_wait_for_the_bots_is_not_announced_even_after_a_push(self):
        # The wait is in the status and the checklist, and a comment for it
        # was posted again after every push. The record moves silently under
        # the words of the comment holding it.
        old = evaluate(self.policy, self.pr, NOW, LATER)
        for head in (HEAD, 'b' * 40):
            with self.subTest(head=head):
                record = main.state_record(self.pr, dict(old, head=head), 'c' * 64)
                told = GitHub.state_comment_body(record, main.move_text(dict(old, head=head)))
                pr = dict(self.pr, comments=[dict(id=50, user='github-actions[bot]', created_at=NOW,
                          updated_at=NOW, body=told)], controller_state=record, controller_comment_id=50)
                result = evaluate(self.policy, pr, NOW, LATER)
                self.assertEqual(result['state'], 'waiting-bots')
                api = self.run_publish(pr, result)
                api.upsert_state.assert_called_once()
                written, text, comment_id = api.upsert_state.call_args.args[1:4]
                self.assertEqual((written['state'], written['head'], comment_id), ('waiting-bots', HEAD, 50))
                self.assertNotIn('Waiting for bot review', text)
                self.assertTrue(api.post_status.call_args.args[2].startswith('waiting-bots: Waiting for bot review'))
        # A pull request just opened has no comment to hold its record: only a pointer is posted.
        opened = dict(self.pr, comments=[])
        api = self.run_publish(opened, evaluate(self.policy, opened, NOW, LATER))
        self.assertEqual(api.upsert_state.call_args.args[2:4], (main.POINTER, None))

    def test_admission_wait_explains_how_to_free_a_slot(self):
        policy, pr = fixture()
        pr['author'] = pr['comments'][0]['user'] = 'reviewer'
        result = evaluate(policy, pr, None, NOW)
        self.assertEqual(result['state'], 'too-many-open-prs')
        self.assertIn('active PR', main.move_text(result))
        self.assertIn('draft', main.move_text(result))

    def test_waiting_announcements_are_quiet_until_the_details_change(self):
        for state in ('waiting-bots', 'too-many-open-prs'):
            with self.subTest(state=state):
                policy, pr = fixture()
                pr['author'] = pr['comments'][0]['user'] = 'reviewer'
                if state == 'waiting-bots':
                    pr['reviews'] = []
                self.policy = policy
                result = evaluate(policy, pr, None, NOW)
                self.assertEqual(result['state'], state)
                record = main.state_record(pr, result, 'c' * 64)
                pr.update(body=main.checklist_block(result), labels=[state], controller_state=record,
                          controller_comment_id=50)
                pr['comments'].append(dict(id=50, user='github-actions[bot]', created_at=NOW, updated_at=NOW,
                                           body=GitHub.state_comment_body(record, main.move_text(result))))
                self.run_publish(pr, result).upsert_state.assert_not_called()
                if state == 'waiting-bots':
                    pr['reviews'] = fixture()[1]['reviews'][:1]
                    changed = evaluate(policy, pr, None, NOW)
                    api = self.run_publish(pr, changed)
                    self.assertEqual(api.upsert_state.call_args.args[3], 50)
                    self.assertIn('thepastaclaw ✓', api.upsert_state.call_args.args[2])

    def test_a_superseded_rate_limit_refuses_stale_ready_publication(self):
        policy, pr = fixture()
        policy['bot_timeouts'] = {'nudge_after_hours': 6, 'waive_after_hours': 16}
        pr.update(head_seen_at='2026-09-11T09:00:00Z', coderabbit_rate_limited_at='2026-09-11T09:00:00Z')
        pr['reviews'] = pr['reviews'][:1]
        result = evaluate(policy, pr, NOW, NOW)
        self.assertEqual(result['state'], 'ready-to-merge')
        self.policy = policy
        api = Mock()
        api.pull.return_value = pr
        api.open_prs.return_value = [pr]
        after = {k: v for k, v in pr.items() if k != 'coderabbit_rate_limited_at'}
        api.snapshot.side_effect = [copy.deepcopy(pr), after]
        with patch.object(main, 'load_histories', return_value=[pr]):
            main.publish(api, policy, pr, result, [pr], apply=True)
        self.assertEqual(api.post_status.call_args.args[1:],
                         ('pending', 'Review evidence changed; reconciliation required'))
        self.assertNotIn('success', [c.args[1] for c in api.post_status.call_args_list])

    def test_a_move_is_announced_once_with_the_record_and_the_block_written(self):
        result = evaluate(self.policy, self.pr, NOW, LATER)
        api = self.run_publish(self.pr, result)
        api.set_checklist.assert_called_once()
        self.assertEqual(api.set_checklist.call_args.args[1], main.checklist_block(result))
        api.upsert_state.assert_called_once()
        record, body, comment_id = api.upsert_state.call_args.args[1:4]
        self.assertEqual(record['state'], 'waiting-self-review')
        self.assertTrue(body.startswith(f'{MOVE_MARKER} state=waiting-self-review sha={HEAD} -->'))
        self.assertIsNone(comment_id, 'a new comment: that is what notifies')

    def test_the_diff_is_written_beside_the_record_not_inside_it(self):
        # The next run reads it to tell a push that only moved the base from
        # one that changed the work. It rides in its own marker because the
        # record's schema is an exact set of keys: an engine that predates
        # this would refuse a record carrying more and report a configuration
        # error on every pull request in its repository until it is re-pinned.
        pr = dict(self.pr, files=[{'filename': 'packages/swift-sdk/Sources/a.swift',
                                   'status': 'modified', 'content': 'c' * 40, 'shape': 'a' * 64}])
        result = evaluate(self.policy, pr, NOW, LATER)
        api = self.run_publish(pr, result)
        api.upsert_state.assert_called_once()
        record, _, _, diff = api.upsert_state.call_args.args[1:5]
        self.assertNotIn('diff', record, 'the record schema is exact')
        self.assertEqual(diff['diff_heads'], [pr['head']])
        self.assertEqual(diff['number'], pr['number'])
        body = GitHub.state_comment_body(record, 'text', diff)
        self.assertIn(main.STATE_MARKER, body)
        self.assertIn('pr-hygiene-diff-v1', body)
        from pr_review.github import parse_controller_state, parse_controller_diff
        comments = [dict(id=1, user='github-actions[bot]', body=body, created_at=NOW, updated_at=NOW)]
        self.assertEqual(parse_controller_state(comments)[0], record, 'an older engine still reads the record')
        self.assertEqual(parse_controller_diff(comments, pr['number']), diff)
        self.assertNotIn('receipts', diff)
        # An earlier engine wrote what each bot said beside it. That record
        # still parses, and the receipts in it are not read.
        old = dict(diff, receipts={'e' * 64: '2026-09-11T09:00:00Z'})
        comments[0]['body'] = GitHub.state_comment_body(record, 'text', old)
        self.assertEqual(parse_controller_diff(comments, pr['number']), old)
        self.assertEqual(evaluate(self.policy, dict(pr, controller_diff=old), NOW, LATER)['reviewed_heads'], [pr['head']])

    def test_a_comment_carrying_both_records_is_left_alone_when_it_agrees(self):
        # The words are read back with the records stripped off. Stripping
        # only the first left the second in the text, so the words never
        # matched what this run would write: the comment was rewritten on
        # every run, and where the record had to be refreshed under a state
        # that posts no words, writing it back raised and the pull request
        # took an error status it could not leave.
        pr = dict(self.pr, files=[{'filename': 'packages/swift-sdk/Sources/a.swift',
                                   'status': 'modified', 'content': 'c' * 40, 'shape': 'a' * 64}])
        result = evaluate(self.policy, pr, NOW, LATER)
        record = main.state_record(pr, result, main.context_fingerprint([pr], pr['author']))
        body = GitHub.state_comment_body(record, main.move_text(result), main.diff_record(pr, result))
        self.assertEqual(main._visible(body), main.move_text(result))
        pr = dict(pr, body='text\n\n' + main.checklist_block(result),
                  labels=['waiting-self-review', 'bot-review-skipped'], controller_state=record,
                  controller_diff=main.diff_record(pr, result))
        pr['comments'] = pr['comments'] + [dict(id=50, user='github-actions[bot]', created_at=NOW,
                                                updated_at=NOW, body=body)]
        api = self.run_publish(pr, evaluate(self.policy, pr, NOW, LATER))
        api.upsert_state.assert_not_called()
        api.set_checklist.assert_not_called()

    def test_words_that_cannot_be_written_back_are_replaced_not_refused(self):
        # A marker anywhere in the words is refused by the writer, and the
        # write that would repair the comment is the write that fails — so
        # the pull request keeps an error it cannot leave. The pointer at the
        # description says less, and says it.
        pr = copy.deepcopy(self.pr)
        pr['comments'].append(dict(id=2, user='llbartekll', body=f'/self-reviewed {HEAD}',
                                  created_at=LATER, updated_at=LATER))
        pr['build'] = 'running'
        announced = evaluate(self.policy, self.pr, NOW, LATER)
        record = main.state_record(pr, announced, 'c' * 64)
        tampered = GitHub.state_comment_body(record, main.move_text(announced)) + (
            '\n<!-- pr-hygiene-diff-v1 {"number":1} -->')
        self.assertIn('pr-hygiene-diff-v1', main._visible(tampered))
        pr['comments'] = pr['comments'] + [dict(id=50, user='github-actions[bot]', body=tampered,
                                                created_at=NOW, updated_at=NOW)]
        pr['controller_state'], pr['controller_comment_id'] = main.parse_controller_state(pr['comments'])
        api = self.run_publish(pr, evaluate(self.policy, pr, NOW, LATER))
        api.upsert_state.assert_called_once()
        marker = main.move_text(announced).split('\n')[0]
        self.assertEqual(api.upsert_state.call_args.args[2], f'{marker}\n{main.SELF_REVIEW_PROMPT}\n{main.POINTER}')

    def test_a_record_line_somebody_truncated_does_not_wedge_the_pull_request(self):
        # Four characters deleted from the bot's own comment, on a pull
        # request whose state posts no words: the words read back carried the
        # broken line, the write that carries a marker is refused, and the
        # write that would have repaired the comment is the one that failed —
        # so the required check never moved again.
        pr = copy.deepcopy(self.pr)
        pr['comments'] = [c for c in pr['comments'] if c['user'] != 'llbartekll']
        result = evaluate(self.policy, pr, NOW, LATER)
        self.assertEqual(result['state'], 'waiting-bots', 'a state that posts no words')
        # The comment as it was written when the move was announced.
        announced = evaluate(self.policy, self.pr, NOW, LATER)
        record = main.state_record(pr, announced, 'c' * 64)
        body = GitHub.state_comment_body(record, main.move_text(announced))
        self.assertIn(main.MOVE_MARKER, body)
        broken = body.replace('\n\n', '\n<!-- pr-hygiene-diff-v1 {"number":' + str(pr['number']) + '} \n\n', 1)
        pr['comments'] = pr['comments'] + [dict(id=50, user='github-actions[bot]', body=broken,
                                                created_at=NOW, updated_at=NOW)]
        pr['controller_state'], pr['controller_comment_id'] = main.parse_controller_state(pr['comments'])
        api = self.run_publish(pr, evaluate(self.policy, pr, NOW, LATER))
        api.upsert_state.assert_called_once()
        written = api.upsert_state.call_args.args[2]
        self.assertNotIn('pr-hygiene-diff-v1', written)
        self.assertNotIn(main.STATE_MARKER, written)

    def test_a_record_line_somebody_truncated_does_not_spin(self):
        # Deleting four characters from the bot's own comment is enough, and
        # the reader is a loop: it never returned, so the run hung until the
        # job timed out and every pull request after it got no status.
        import signal

        def stop(*_):
            raise TimeoutError('the reader did not return')
        signal.signal(signal.SIGALRM, stop); signal.alarm(2)
        try:
            for body in ('<!-- pr-hygiene-diff-v1 {"number":1} \nwords',
                         '<!-- platform-pr-review-state-v1 {"number":1} \nwords',
                         '<!-- pr-hygiene-diff-v1'):
                words = main._visible(body)
                # And nothing of the line is left in them: the words are
                # written back, and a write that carries a marker is refused.
                self.assertNotIn('pr-hygiene-diff-v1', words)
                self.assertNotIn(main.STATE_MARKER, words)
        finally:
            signal.alarm(0)

    def test_the_second_verdict_sees_the_same_rate_limit_notice(self):
        # The notice counts only as the bot's own word, and who edited it
        # comes from one of the two reads. When the second read could not say,
        # the verdict flipped between them: the pull request was written as
        # ready and the required check was then held pending for sixteen
        # hours — the wait the notice exists to cut short.
        pr = copy.deepcopy(self.pr)
        pr['head_seen_at'] = '2026-09-11T09:00:00Z'
        pr['comments'] = [c for c in pr['comments'] if c['user'] != 'llbartekll'] + [
            dict(id=11, user='coderabbitai[bot]', created_at='2026-09-11T09:30:00Z',
                 updated_at='2026-09-11T10:00:00Z', edited_by='coderabbitai',
                 body='<!-- This is an auto-generated comment: rate limited by coderabbit.ai -->\n'
                      'Review limit reached\n'
                      '<!-- end of auto-generated comment: rate limited by coderabbit.ai -->'),
            dict(id=12, user='llbartekll', body=f'/self-reviewed {HEAD}',
                 created_at='2026-09-11T13:00:00Z', updated_at='2026-09-11T13:00:00Z')]
        result = evaluate(self.policy, pr, NOW, LATER)
        self.assertIn('coderabbitai', result['waived'])
        api = self.run_publish(pr, result)
        held = [c.args for c in api.post_status.call_args_list if 'reconciliation required' in str(c.args)]
        self.assertFalse(held, held)

    def test_the_second_verdict_sees_the_same_carried_review(self):
        # The write is checked by reading the pull request again, and that
        # read has no editor to check the marker against. Reading it there
        # dropped the carry, so the second verdict differed from the first —
        # and the check was held pending on exactly the pull requests the
        # carry exists to unblock.
        from pr_review.policy import diff_print
        old_head = 'd' * 40
        pr = copy.deepcopy(self.pr)
        pr['files'] = [{'filename': 'packages/swift-sdk/Sources/a.swift', 'status': 'modified',
                        'content': 'c' * 40, 'shape': 'a' * 64}]
        # Everything this pull request has was said about the commit before
        # it, and only the carried marker says those still count.
        for review in pr['reviews']:
            review['commit_id'] = old_head
        pr['comments'] = pr['comments'] + [dict(id=9, user='llbartekll', body=f'/self-reviewed {old_head}',
                                                created_at='2026-09-11T11:00:00Z', updated_at='2026-09-11T11:00:00Z')]
        pr['controller_diff'] = {'number': pr['number'], 'diff': diff_print(pr),
                                 'diff_heads': [old_head], 'diff_seen': '2026-09-11T09:00:00Z'}
        result = evaluate(self.policy, pr, NOW, LATER)
        self.assertEqual(result['status'], 'success', result['blockers'])
        # The slot this pull request already holds, so the write's own
        # admission check reads the same answer the verdict did.
        pr['controller_state'] = main.state_record(pr, result, 'c' * 64)
        api = Mock()
        api.state_comment_body.side_effect = GitHub.state_comment_body
        # What the second read gives back: the same pull request, read the
        # same way — the whole point, since a read that lost the marker or
        # the editors gave a different verdict from the first.
        api.snapshot.return_value = copy.deepcopy(pr)
        api.pull.return_value = copy.deepcopy(pr)
        api.open_prs.return_value = [copy.deepcopy(pr)]
        api.histories.side_effect = lambda numbers: {n: {'comments': pr.get('comments', []), 'lifecycle_at': None} for n in numbers}
        with patch.object(main, 'load_histories', side_effect=lambda a, s: [copy.deepcopy(pr)]):
            main.publish(api, self.policy, pr, result, [pr], apply=True)
        pending = [c.args for c in api.post_status.call_args_list if 'reconciliation required' in str(c.args)]
        self.assertFalse(pending, pending)

    def test_nothing_is_rewritten_when_description_labels_and_comment_already_agree(self):
        result = evaluate(self.policy, self.pr, NOW, LATER)
        record = main.state_record(self.pr, result, main.context_fingerprint([self.pr], self.pr['author']))
        pr = dict(self.pr, body='text\n\n' + main.checklist_block(result), labels=['waiting-self-review', 'bot-review-skipped'])
        pr['comments'] = pr['comments'] + [dict(id=50, user='github-actions[bot]', created_at=NOW, updated_at=NOW,
                                                 body=GitHub.state_comment_body(record, main.move_text(result)))]
        pr['controller_state'] = record
        api = self.run_publish(pr, evaluate(self.policy, pr, NOW, LATER))
        api.set_checklist.assert_not_called()
        api.upsert_state.assert_not_called()
        api.set_state_label.assert_not_called()

    def test_a_hand_ticked_box_or_a_wiped_block_is_repaired(self):
        result = evaluate(self.policy, self.pr, NOW, LATER)
        ticked = main.checklist_block(result).replace('- [ ] Self-review', '- [x] Self-review')
        pr = dict(self.pr, body='text\n\n' + ticked, labels=['waiting-self-review', 'bot-review-skipped'])
        api = self.run_publish(pr, evaluate(self.policy, pr, NOW, LATER))
        api.set_checklist.assert_called_once()
        wiped = dict(self.pr, body='text only, block gone', labels=['waiting-self-review', 'bot-review-skipped'])
        api = self.run_publish(wiped, evaluate(self.policy, wiped, NOW, LATER))
        api.set_checklist.assert_called_once()

    def test_the_same_move_on_the_same_head_is_kept_current_in_place(self):
        # Announced already for this head: the words are kept current without
        # notifying again.
        result = evaluate(self.policy, self.pr, NOW, LATER)
        record = main.state_record(self.pr, result, 'c' * 64)
        stale = GitHub.state_comment_body(record, main.move_text(result).replace('post `/self-reviewed`', 'do something else'))
        pr = dict(self.pr, body='text\n\n' + main.checklist_block(result), labels=['waiting-self-review', 'bot-review-skipped'])
        pr['comments'] = pr['comments'] + [dict(id=50, user='github-actions[bot]', created_at=NOW, updated_at=NOW, body=stale)]
        pr['controller_state'] = record
        api = self.run_publish(pr, evaluate(self.policy, pr, NOW, LATER))
        api.upsert_state.assert_called_once()
        self.assertEqual(api.upsert_state.call_args.args[3], 50, 'edited, so nobody is notified twice')

    def test_a_new_head_is_announced_afresh_so_the_author_is_told_again(self):
        # tenderdash#1489: the announcement for the new head was edited into
        # the old one — which notifies nobody. Three of four pull requests on that
        # repository in one day went quiet the same way.
        result = evaluate(self.policy, self.pr, NOW, LATER)
        record = main.state_record(self.pr, result, 'c' * 64)
        older_head = GitHub.state_comment_body(dict(record, head='b' * 40),
                                               main.move_text(result).replace(HEAD, 'b' * 40))
        pr = dict(self.pr, body='text\n\n' + main.checklist_block(result), labels=['waiting-self-review', 'bot-review-skipped'])
        pr['comments'] = pr['comments'] + [dict(id=50, user='github-actions[bot]', created_at=NOW, updated_at=NOW, body=older_head)]
        api = self.run_publish(pr, evaluate(self.policy, pr, NOW, LATER))
        api.upsert_state.assert_called_once()
        self.assertIsNone(api.upsert_state.call_args.args[3], 'a new comment: that is the notification')
        self.assertIn(f'sha={HEAD}', api.upsert_state.call_args.args[2])
    def test_the_old_standing_comment_points_at_the_description_then_goes(self):
        result = evaluate(self.policy, self.pr, NOW, LATER)
        old_record = main.state_record(self.pr, dict(result, state='waiting-bots'), 'c' * 64)
        standing = dict(id=7, user='github-actions[bot]', created_at='2026-09-10T00:00:00Z', updated_at='2026-09-10T00:00:00Z',
                        body=GitHub.state_comment_body(old_record, '### PR Hygiene\nState: **waiting-bots**'))
        # A legacy record for a wait nobody is told about points at the description.
        quiet = dict(self.pr, comments=[standing], controller_state=old_record, controller_comment_id=7)
        quiet_result = evaluate(self.policy, quiet, NOW, LATER)
        self.assertEqual(quiet_result['state'], 'waiting-bots')
        api = self.run_publish(quiet, quiet_result)
        api.upsert_state.assert_called_once()
        self.assertEqual(api.upsert_state.call_args.args[2:4], (main.POINTER, 7))
        api.delete_comment.assert_not_called()
        # A move: the announcement carries the record, the old comment is removed.
        moving = dict(self.pr); moving['comments'] = self.pr['comments'] + [standing]
        api = self.run_publish(moving, evaluate(self.policy, moving, NOW, LATER))
        self.assertIsNone(api.upsert_state.call_args.args[3])
        api.delete_comment.assert_called_once_with(7)

    def test_a_bot_reporting_with_nothing_to_answer_is_not_announced_again(self):
        # tenderdash#1489: a bot finished after the author was told their
        # move, and the state passed through the build on the way back. A
        # report takes nothing back: the move is the same one, kept current in
        # place, and a repost would notify the author for nothing.
        for attested in (False, True):
            with self.subTest(attested=attested):
                policy, pr = self.policy, copy.deepcopy(self.pr)
                if attested:
                    pr['comments'] = pr['comments'] + [dict(
                        id=9, user='llbartekll', body=f'/self-reviewed {HEAD}',
                        created_at='2026-09-11T09:20:00Z', updated_at='2026-09-11T09:20:00Z')]
                result = evaluate(policy, pr, NOW, LATER)
                self.assertEqual(result['state'], 'ready-for-human' if attested else 'waiting-self-review')
                told = GitHub.state_comment_body(main.state_record(pr, result, 'c' * 64), main.move_text(result))
                pr['comments'] = pr['comments'] + [dict(id=50, user='github-actions[bot]', body=told,
                                                        created_at='2026-09-11T09:30:00Z',
                                                        updated_at='2026-09-11T09:30:00Z')]
                pr['controller_state'] = main.state_record(pr, dict(result, state='waiting-build'), 'c' * 64)
                again = evaluate(policy, pr, NOW, LATER)
                api = self.run_publish(pr, again)
                api.upsert_state.assert_called_once()
                self.assertEqual(api.upsert_state.call_args.args[3], 50, 'edited in place')

    def test_an_objection_to_address_is_not_announced_and_its_answer_is(self):
        # With the bots done, what the author has to address is a person's
        # objection, and that person's review told them. A bot reporting
        # meanwhile tells nobody anything either. Once the objection is
        # answered on the same head, the plain prompt to attest is news.
        older = 'b' * 40
        prompt = evaluate(self.policy, self.pr, NOW, LATER)
        for held in (True, False):
            with self.subTest(held=held):
                pr = copy.deepcopy(self.pr)
                if held:
                    record = main.state_record(pr, dict(prompt, head=older), 'c' * 64)
                    pr['comments'].append(dict(id=50, user='github-actions[bot]', created_at=NOW, updated_at=NOW,
                                               body=GitHub.state_comment_body(record, main.move_text(dict(prompt, head=older)))))
                    pr.update(controller_state=record, controller_comment_id=50)

                def run(at):
                    api = self.run_publish(pr, evaluate(self.policy, pr, NOW, LATER))
                    if api.upsert_state.called:
                        _, record, text, comment_id, diff = api.upsert_state.call_args.args
                        comment_id = comment_id or 60
                        body = GitHub.state_comment_body(record, text, diff)
                        pr['comments'] = [c for c in pr['comments'] if c['id'] != comment_id] + [dict(
                            id=comment_id, user='github-actions[bot]', created_at=at, updated_at=at, body=body)]
                        pr.update(controller_state=record, controller_comment_id=comment_id, controller_diff=diff)
                    return api
                pr['reviews'] = pr['reviews'] + [dict(id=9, user='romchornyi', state='CHANGES_REQUESTED', commit_id=HEAD,
                                                      submitted_at='2026-09-11T11:00:00Z', body='')]
                objected = evaluate(self.policy, pr, NOW, LATER)
                self.assertEqual(objected['state'], 'waiting-self-review')
                api = run('2026-09-11T11:30:00Z')
                api.upsert_state.assert_called_once()
                self.assertEqual(api.upsert_state.call_args.args[2:4],
                                 (main._visible(pr['comments'][-1]['body']), 50) if held else (main.POINTER, None))
                self.assertIn('address romchornyi requested changes', api.post_status.call_args.args[2])
                receipt = '<!-- final_review_risk_coverage:{"kind":"reviewed","coveredCommitId":"' + HEAD + '"} -->\n'
                pr['comments'].append(dict(id=21, user='coderabbitai[bot]', body=receipt,
                                           created_at='2026-09-11T12:00:00Z', updated_at='2026-09-11T12:00:00Z'))
                api = run('2026-09-11T12:30:00Z')
                self.assertNotIn(None, [c.args[3] for c in api.upsert_state.call_args_list], 'a report posts nothing')
                pr['reviews'] = pr['reviews'][:-1]
                api = run(LATER)
                api.upsert_state.assert_called_once()
                text, comment_id = api.upsert_state.call_args.args[2:4]
                self.assertIsNone(comment_id, 'a new comment: that is the notification')
                self.assertIn('Bots are done', text)
                self.assertNotIn('address', text)
                self.assertEqual([c.args[0] for c in api.delete_comment.call_args_list], [50] if held else [60])

    def test_a_human_objection_does_not_make_the_bots_done(self):
        # An objection to answer and a bot finding open at once. The objection
        # is the wording's usual trigger, so "Bots are done — address …, then
        # post `/self-reviewed`" went out while a bot was still waited on and
        # its finding went unsaid.
        policy, pr = self.policy, copy.deepcopy(self.pr)
        pr['threads'] = [dict(author='coderabbitai[bot]', is_resolved=False, created_at='2026-09-11T10:00:00Z',
                              severities=['🟠 Major'])]
        pr['comments'] = pr['comments'] + [dict(id=9, user='llbartekll', body=f'/self-reviewed {HEAD}',
                                                created_at='2026-09-11T12:00:00Z', updated_at='2026-09-11T12:00:00Z')]
        pr['reviews'] = pr['reviews'] + [dict(id=7, user='romchornyi', state='CHANGES_REQUESTED',
                                              commit_id=HEAD, submitted_at='2026-09-11T13:00:00Z', body='')]
        result = evaluate(policy, pr, NOW, LATER)
        items = {i['item']: i for i in result['checklist']}
        self.assertFalse(items['bots']['done'])
        self.assertTrue(items['self_review']['address'], 'the objection is there too')
        text = main.move_text(result)
        self.assertNotIn('Bots are done', text)
        self.assertIn('coderabbitai', text)

    def test_a_second_bot_speaking_after_the_author_was_told_is_not_announced(self):
        # The author was told to answer one bot's finding; a second bot then
        # opened a thread. Its own review notified them, so nothing is posted.
        policy, pr = self.policy, copy.deepcopy(self.pr)
        pr['threads'] = [dict(author='coderabbitai[bot]', is_resolved=False, created_at='2026-09-11T10:00:00Z',
                              severities=['🟠 Major'])]
        pr['comments'] = pr['comments'] + [dict(id=9, user='llbartekll', body=f'/self-reviewed {HEAD}',
                                                created_at='2026-09-11T12:00:00Z', updated_at='2026-09-11T12:00:00Z')]
        result = evaluate(policy, pr, NOW, LATER)
        self.assertEqual(result['state'], 'waiting-author')
        told = GitHub.state_comment_body(main.state_record(pr, result, 'c' * 64), main.move_text(result))
        pr['comments'] = pr['comments'] + [dict(id=50, user='github-actions[bot]', body=told,
                                                created_at='2026-09-11T09:00:00Z', updated_at='2026-09-11T09:00:00Z')]
        pr['controller_state'] = main.state_record(pr, result, 'c' * 64)
        pr['threads'] = pr['threads'] + [dict(author='thepastaclaw', is_resolved=False,
                                              created_at='2026-09-11T13:00:00Z', severities=['🔴 Blocking'])]
        again = evaluate(policy, pr, NOW, LATER)
        self.assertIn('thepastaclaw left review threads unresolved; resolve them', again['blockers'])
        api = self.run_publish(pr, again)
        self.assertNotIn(None, [c.args[3] for c in api.upsert_state.call_args_list], 'no new comment')

    def test_a_finding_is_the_move_it_names_not_post_slash_self_reviewed(self):
        # The bots are done and one of them asked for a change. "Bots are done
        # — your move: post `/self-reviewed`" is wrong three ways there: the
        # author already attested, posting it again changes nothing, and the
        # thing actually owed goes unsaid.
        policy, pr = self.policy, copy.deepcopy(self.pr)
        pr['threads'] = [dict(author='coderabbitai[bot]', is_resolved=False, created_at='2026-09-11T10:00:00Z',
                              severities=['🟠 Major'])]
        pr['comments'] = pr['comments'] + [dict(id=9, user='llbartekll', body=f'/self-reviewed {HEAD}',
                                                created_at='2026-09-11T12:00:00Z', updated_at='2026-09-11T12:00:00Z')]
        result = evaluate(policy, pr, NOW, LATER)
        self.assertEqual(result['state'], 'waiting-author')
        text = main.move_text(result)
        self.assertIn('coderabbitai', text)
        self.assertNotIn('/self-reviewed', text)

    def test_a_bots_finding_is_not_announced_and_its_record_rides_along(self):
        # The bot's own review notified the author and carries the findings,
        # and so did any person's review beside it. A comment repeating them,
        # again after every push, is noise. The status
        # still names the move, and the record still reaches the comment that
        # holds it, under that comment's own words.
        older = 'b' * 40
        waiting = f'{MOVE_MARKER} state=waiting-bots sha={older} -->\nWaiting for bot review — coderabbitai not yet.'
        findings = {
            'changes requested on this head': dict(reviews=self.pr['reviews'] + [dict(
                id=8, user='coderabbitai[bot]', state='CHANGES_REQUESTED', commit_id=HEAD,
                submitted_at='2026-09-11T11:00:00Z', body='')]),
            'threads left open across a push': dict(threads=[dict(
                author='coderabbitai[bot]', is_resolved=False, created_at='2026-09-11T08:00:00Z',
                severities=['🟠 Major'])]),
            'beside a reviewer who requested changes': dict(reviews=self.pr['reviews'] + [dict(
                id=8, user='coderabbitai[bot]', state='CHANGES_REQUESTED', commit_id=HEAD,
                submitted_at='2026-09-11T11:00:00Z', body=''), dict(
                id=9, user='romchornyi', state='CHANGES_REQUESTED', commit_id=HEAD,
                submitted_at='2026-09-11T11:00:00Z', body='')]),
        }
        for name, finding in findings.items():
            with self.subTest(name):
                pr = dict(copy.deepcopy(self.pr), **copy.deepcopy(finding))
                result = evaluate(self.policy, pr, NOW, LATER)
                self.assertEqual(result['state'], 'waiting-author')
                record = main.state_record(pr, dict(result, state='waiting-bots', head=older), 'c' * 64)
                pr['comments'] = pr['comments'] + [dict(id=50, user='github-actions[bot]', created_at=NOW, updated_at=NOW,
                                                        body=GitHub.state_comment_body(record, waiting))]
                pr['controller_state'], pr['controller_comment_id'] = record, 50
                api = self.run_publish(pr, result)
                api.upsert_state.assert_called_once()
                _, written, text, comment_id, diff = api.upsert_state.call_args.args
                self.assertEqual(comment_id, 50, 'edited in place: nobody is notified')
                self.assertEqual(text, main.POINTER, "the current holder must not show stale instructions")
                self.assertEqual((written['state'], written['head']), ('waiting-author', HEAD))
                said = api.post_status.call_args.args[1:]
                self.assertEqual(said, ('pending', main.status_description(result)))
                self.assertTrue(said[1].startswith('waiting-self-review: Your move: coderabbitai'), said)
                # Answered on this head: the self-review prompt is still news.
                pr['comments'][-1] = dict(pr['comments'][-1], updated_at=LATER,
                                          body=GitHub.state_comment_body(written, text, diff))
                pr['controller_state'] = written
                pr.update(reviews=self.pr['reviews'], threads=[])
                done = evaluate(self.policy, pr, NOW, LATER)
                self.assertEqual(done['state'], 'waiting-self-review')
                api = self.run_publish(pr, done)
                self.assertIsNone(api.upsert_state.call_args.args[3], 'a new comment: that is the notification')
                self.assertIn('Bots are done', api.upsert_state.call_args.args[2])
        # With no comment of this controller's yet, the record needs a home,
        # and only a pointer is posted for it.
        pr = dict(copy.deepcopy(self.pr), **copy.deepcopy(findings['changes requested on this head']))
        api = self.run_publish(pr, evaluate(self.policy, pr, NOW, LATER))
        api.upsert_state.assert_called_once()
        _, written, text, comment_id, _ = api.upsert_state.call_args.args
        self.assertEqual((text, comment_id, written['state']), (main.POINTER, None, 'waiting-author'))

    def test_a_bot_author_is_not_told_its_move(self):
        pr = dict(self.pr, author_is_bot=True, comments=[])
        result = evaluate(self.policy, pr, NOW, LATER)
        self.assertEqual(result['state'], 'waiting-bots')
        pr['comments'] = [dict(id=1, user='llbartekll', body='/skip-bots', created_at='2026-09-11T10:00:00Z', updated_at='2026-09-11T10:00:00Z')]
        result = evaluate(self.policy, pr, NOW, LATER)
        self.assertEqual(result['state'], 'ready-for-human', 'a bot author skips the attestation')
        api = self.run_publish(pr, result)
        api.request_reviewers.assert_called_once()
        self.assertTrue(api.upsert_state.called, 'the record is kept for the reviewers')

    def test_a_named_machine_author_is_not_told_its_move(self):
        policy, pr = self.policy, copy.deepcopy(self.pr)
        pr['author'] = 'infraclaw-dash'
        pr['permissions'] = dict(pr['permissions'], **{'infraclaw-dash': 'write'})
        policy = dict(policy, bot_authors=['infraclaw-dash'])
        # A bot left a finding, so the move is the author's — and there is no
        # author to take it.
        pr['threads'] = [dict(author='coderabbitai[bot]', is_resolved=False, created_at='2026-09-11T10:00:00Z',
                              severities=['🟠 Major'])]
        result = evaluate(policy, pr, NOW, LATER)
        self.assertEqual(result['state'], 'waiting-author')
        self.assertEqual(main.MOVE_STATES.get(result['state']), 'waiting-self-review')
        api = Mock()
        api.state_comment_body.side_effect = GitHub.state_comment_body
        api.snapshot.return_value = copy.deepcopy(pr)
        api.pull.return_value = copy.deepcopy(pr)
        api.open_prs.return_value = [copy.deepcopy(pr)]
        api.histories.side_effect = lambda numbers: {n: {'comments': pr.get('comments', []), 'lifecycle_at': None} for n in numbers}
        with patch.object(main, 'load_histories', side_effect=lambda a, s: [copy.deepcopy(pr)]):
            main.publish(api, policy, pr, result, [pr], apply=True)
        posted = [c.args[2] for c in api.upsert_state.call_args_list]
        self.assertFalse([body for body in posted if 'your move' in body.lower()], posted)
        # Nor by the status: it says what the comment would have, and there
        # is no comment.
        self.assertEqual(main.status_description(result), 'waiting-self-review')
        self.assertEqual(api.post_status.call_args.args[1:], ('pending', 'waiting-self-review'))
        # The verdict is unaffected: what it is owed is still owed.
        self.assertIn('coderabbitai', ' '.join(result['blockers']))

    def test_a_description_too_long_is_a_warning_not_an_error(self):
        result = evaluate(self.policy, self.pr, NOW, LATER)
        api = Mock()
        api.set_checklist.side_effect = main.GitHubError('Description too long for the checklist')
        with patch('sys.stderr'):
            api = self.run_publish(self.pr, result, api)
        self.assertFalse(any(c.args[1] == 'error' for c in api.post_status.call_args_list))
        api.upsert_state.assert_called_once()


class RecordTests(unittest.TestCase):
    """The record is refreshed silently; a comment is posted only for news."""

    def setUp(self):
        self.policy, self.pr = bartek()
        self.pr['controller_state'] = None

    def publish(self, pr, result, now=LATER, api=None):
        api = api or Mock()
        api.state_comment_body.side_effect = GitHub.state_comment_body
        api.snapshot.return_value = copy.deepcopy(pr)
        api.pull.return_value = copy.deepcopy(pr)
        api.open_prs.return_value = [copy.deepcopy(pr)]
        current = copy.deepcopy(pr)
        api.upsert_state.side_effect = lambda number, state, *args: current.update(controller_state=state)
        with patch.object(main, 'load_histories', side_effect=lambda a, s: [copy.deepcopy(current)]), \
             patch.object(main, 'utc_now', return_value=now):
            main.publish(api, self.policy, pr, result, [pr], apply=True)
        return api

    def settled(self, pr, result, move_comment_id=50, created_at=NOW):
        """A pull request whose description, labels and announcement already match `result`."""
        record = main.state_record(pr, result, main.context_fingerprint([pr], pr['author']))
        settled = dict(pr, body='text\n\n' + main.checklist_block(result),
                       labels=[main.LABEL_FOR_STATE.get(result['state'])] + (['bot-review-skipped'] if result.get('waived') else []),
                       requested_reviewers=list(result.get('reviewers') or []))
        settled['labels'] = [l for l in settled['labels'] if l]
        settled['comments'] = pr['comments'] + [dict(id=move_comment_id, user='github-actions[bot]', created_at=created_at,
                                                     updated_at=created_at,
                                                     body=GitHub.state_comment_body(record, main.move_text(result)))]
        settled['controller_state'] = record
        settled['controller_comment_id'] = move_comment_id
        return settled

    def test_a_stale_request_is_withdrawn_without_unsettling_the_published_verdict(self):
        # Waiting on its author, with an owner of a touched area still asked:
        # the request goes, and the verdict already on the head is not
        # flipped to pending and back to do it.
        result = evaluate(self.policy, self.pr, NOW, LATER)
        pr = dict(self.settled(self.pr, result), requested_reviewers=['romchornyi'])
        api = Mock()
        api.review_requesters.return_value = {'romchornyi': 'github-actions[bot]'}
        self.publish(pr, result, api=api)
        api.withdraw_reviewers.assert_called_once_with(pr['number'], ['romchornyi'])
        self.assertFalse(any(c.args[1] == 'pending' and 'Evaluating' in c.args[2] for c in api.post_status.call_args_list))
        self.assertEqual(api.post_status.call_args.args[1], result['status'])

    def test_a_refused_withdrawal_still_publishes_the_verdict(self):
        result = evaluate(self.policy, self.pr, NOW, LATER)
        pr = dict(self.settled(self.pr, result), requested_reviewers=['romchornyi'])
        api = Mock()
        api.review_requesters.return_value = {'romchornyi': 'github-actions[bot]'}
        api.withdraw_reviewers.side_effect = main.GitHubError('refused')
        with patch('sys.stderr', new_callable=io.StringIO) as err:
            self.publish(pr, result, api=api)
        self.assertEqual(api.post_status.call_args.args[1], result['status'])
        self.assertIn('review requests left as they are (refused)', err.getvalue())

    def test_a_request_somebody_made_themselves_stays(self):
        # rust-dashcore's authors ask their reviewer the day a pull request
        # opens. Taking that back while the author is still self-reviewing
        # would leave the reviewer without it until this controller asks.
        result = evaluate(self.policy, self.pr, NOW, LATER)
        pr = dict(self.settled(self.pr, result), requested_reviewers=['romchornyi'])
        api = Mock()
        api.review_requesters.return_value = {'romchornyi': 'llbartekll'}
        self.publish(pr, result, api=api)
        api.withdraw_reviewers.assert_not_called()

    def test_who_asked_is_read_only_when_somebody_is_not_wanted(self):
        result = evaluate(self.policy, self.pr, NOW, LATER)
        api = self.publish(self.settled(self.pr, result), result)
        api.review_requesters.assert_not_called()

    def test_an_unreadable_requester_leaves_the_requests_and_publishes_the_verdict(self):
        result = evaluate(self.policy, self.pr, NOW, LATER)
        pr = dict(self.settled(self.pr, result), requested_reviewers=['romchornyi'])
        api = Mock()
        api.review_requesters.side_effect = main.GitHubError('Incomplete review request timeline')
        with patch('sys.stderr', new_callable=io.StringIO):
            self.publish(pr, result, api=api)
        api.withdraw_reviewers.assert_not_called()
        self.assertEqual(api.post_status.call_args.args[1], result['status'])

    def test_an_evidence_only_change_refreshes_the_record_in_place_and_posts_nothing(self):
        result = evaluate(self.policy, self.pr, NOW, LATER)
        pr = self.settled(self.pr, result)
        # A reviewer's plain comment: evidence changed, nothing else did.
        pr['comments'].append(dict(id=60, user='romchornyi', body='looks fine', created_at=LATER, updated_at=LATER))
        again = evaluate(self.policy, pr, NOW, LATER)
        api = self.publish(pr, again)
        api.upsert_state.assert_not_called()
        self.assertFalse(any(c.args[1] == 'pending' and 'Evaluating' in c.args[2] for c in api.post_status.call_args_list),
                         'the fast path: the record holds only what matters, not the evidence fingerprint')

    def test_a_forged_newest_record_is_written_over_once_and_then_read(self):
        # Nothing is read from a newest record somebody else edited, and
        # nothing older stands in for it. The run writes this controller's own
        # record over it, in place; the next run reads that back as the newest
        # and has nothing left to write, so the forgery costs one run.
        result = evaluate(self.policy, self.pr, NOW, LATER)
        pr = self.settled(self.pr, result)

        def read(pr):
            pr['controller_state'], pr['controller_comment_id'] = main.parse_controller_state(pr['comments'])
            pr['controller_diff'] = main.parse_controller_diff(pr['comments'], pr['number'])
            return pr
        forged = dict(pr['comments'][-1], updated_at='2026-09-11T13:00:00Z', edited_at='2026-09-11T13:00:00Z',
                      edited_by='llbartekll', body=GitHub.state_comment_body(
                          dict(pr['controller_state'], admitted_at='2020-01-01T00:00:00Z'), main.move_text(result)))
        pr['comments'][-1] = forged
        self.assertIsNone(read(pr)['controller_state'])
        api = self.publish(pr, evaluate(self.policy, pr, NOW, LATER))
        api.upsert_state.assert_called_once()
        _, record, text, comment_id, diff = api.upsert_state.call_args.args
        self.assertEqual(comment_id, 50, 'written over in place, not posted anew')
        pr['comments'][-1] = dict(forged, updated_at=LATER, edited_at=LATER, edited_by='github-actions[bot]',
                                  body=GitHub.state_comment_body(record, text, diff))
        self.assertEqual(read(pr)['controller_comment_id'], 50)
        self.assertIsNone(pr['controller_state']['admitted_at'])
        api = self.publish(pr, evaluate(self.policy, pr, NOW, LATER))
        api.upsert_state.assert_not_called()

    def test_a_state_change_that_is_not_a_move_refreshes_the_record_silently(self):
        # The build scan selects on the recorded state. waiting-build is not a
        # move, so it must still reach the record — by editing the newest
        # holder, never by a new comment.
        result = evaluate(self.policy, self.pr, NOW, LATER)
        pr = self.settled(self.pr, result)
        pr['comments'].append(dict(id=2, user='llbartekll', body='/self-reviewed', created_at=LATER, updated_at=LATER))
        pr['build'] = 'running'
        later = evaluate(self.policy, pr, NOW, '2026-09-11T15:00:00Z')
        self.assertEqual(later['state'], 'waiting-build')
        api = self.publish(pr, later, now='2026-09-11T15:00:00Z')
        api.upsert_state.assert_called_once()
        record, text, comment_id = api.upsert_state.call_args.args[1:4]
        self.assertEqual(record['state'], 'waiting-build')
        self.assertEqual(comment_id, 50, 'the newest holder, edited')
        marker = main.move_text(result).split('\n')[0]
        self.assertEqual(text, f'{marker}\n{main.SELF_REVIEW_PROMPT}\n{main.POINTER}',
                         'the announcement of this head is kept')

    def test_the_first_pass_converts_a_standing_record_of_this_move_rather_than_announcing_it(self):
        pr = dict(self.pr)
        result = evaluate(self.policy, pr, NOW, '2026-09-11T15:00:00Z')
        self.assertEqual(result['state'], 'waiting-self-review')
        record = main.state_record(pr, result, 'c' * 64)
        standing = dict(id=7, user='github-actions[bot]', created_at='2026-09-10T00:00:00Z', updated_at='2026-09-10T00:00:00Z',
                        body=GitHub.state_comment_body(record, '### PR Hygiene\nState: **waiting-self-review**'))
        pr['comments'] = pr['comments'] + [standing]
        pr['controller_state'] = record
        api = self.publish(pr, evaluate(self.policy, pr, NOW, '2026-09-11T15:00:00Z'), now='2026-09-11T15:00:00Z')
        api.upsert_state.assert_called_once()
        self.assertEqual(api.upsert_state.call_args.args[3], 7, 'the standing comment becomes the announcement in place')
        self.assertIn('Bots are done', api.upsert_state.call_args.args[2])
        api.delete_comment.assert_not_called()

    def test_ready_is_not_announced_and_ready_since_does_not_drift(self):
        # The review requests tell each reviewer, so nothing is posted. The
        # record goes into the comment holding it, and the next run reads the
        # same ready_since back.
        result = evaluate(self.policy, self.pr, NOW, LATER)
        pr = self.settled(self.pr, result)                                 # waiting-self-review, id 50
        pr['comments'].append(dict(id=2, user='llbartekll', body='/self-reviewed', created_at=LATER, updated_at=LATER))
        ready = evaluate(self.policy, pr, NOW, '2026-09-11T15:00:00Z')
        self.assertEqual(ready['state'], 'ready-for-human')
        api = self.publish(pr, ready, now='2026-09-11T15:00:00Z')
        api.upsert_state.assert_called_once()
        _, record, text, comment_id, diff = api.upsert_state.call_args.args
        self.assertEqual((record['state'], record['ready_since'], comment_id), ('ready-for-human', '2026-09-11T15:00:00Z', 50))
        self.assertEqual(text, main.POINTER)
        api.request_reviewers.assert_called_once_with(pr['number'], ready['reviewers'])
        self.assertTrue(api.post_status.call_args.args[2].startswith('ready-for-human: Ready for review'))
        pr['comments'][-2] = dict(pr['comments'][-2], updated_at='2026-09-11T15:00:00Z',
                                  body=GitHub.state_comment_body(record, text, diff))
        parsed, holder = main.parse_controller_state(pr['comments'])
        self.assertEqual((parsed['ready_since'], holder), ('2026-09-11T15:00:00Z', 50))
        pr['controller_state'] = parsed
        pr['controller_diff'] = main.parse_controller_diff(pr['comments'], pr['number'])
        pr['body'] = 'text\n\n' + main.checklist_block(ready); pr['labels'] = ['ready-for-human', 'bot-review-skipped']
        pr['requested_reviewers'] = ready['reviewers']
        api = self.publish(pr, evaluate(self.policy, pr, NOW, '2026-09-11T16:00:00Z'), now='2026-09-11T16:00:00Z')
        api.upsert_state.assert_not_called()

    def test_two_standing_comments_converge_to_one(self):
        quiet = dict(self.pr, comments=[])
        result = evaluate(self.policy, quiet, NOW, LATER)
        record = main.state_record(quiet, result, 'c' * 64)
        two = [dict(id=i, user='github-actions[bot]', created_at=f'2026-09-1{i}T00:00:00Z', updated_at=f'2026-09-1{i}T00:00:00Z',
                    body=GitHub.state_comment_body(record, main.POINTER if i == 1 else 'old text')) for i in (0, 1)]
        quiet['comments'] = two
        quiet['controller_state'] = record
        api = self.publish(quiet, evaluate(self.policy, quiet, NOW, LATER))
        self.assertEqual([c.args[0] for c in api.delete_comment.call_args_list], [0], 'all but the record holder go')

    def test_a_description_with_no_room_is_left_alone_on_the_fast_path(self):
        result = evaluate(self.policy, self.pr, NOW, LATER)
        pr = self.settled(self.pr, result)
        pr['body'] = 'x' * 65000
        api = self.publish(pr, evaluate(self.policy, pr, NOW, LATER))
        api.set_checklist.assert_not_called()
        self.assertFalse(any('Evaluating' in c.args[2] for c in api.post_status.call_args_list))

    def test_a_configuration_error_writes_no_block_and_no_announcement(self):
        pr = dict(self.pr, complete=False)
        result = evaluate(self.policy, pr, NOW, LATER)
        self.assertEqual(result['state'], 'configuration-error')
        api = self.publish(pr, result)
        api.set_checklist.assert_not_called()
        api.upsert_state.assert_not_called()


    def test_a_pull_request_with_no_changed_files_is_told_to_close_or_push(self):
        # Nothing to review: no checklist, and an earlier one is taken away;
        # the move comment and the status say what the author can do.
        pr = dict(self.pr, files=[], body='text\n\n' + main.checklist_block(evaluate(self.policy, self.pr, NOW, LATER)))
        result = evaluate(self.policy, pr, NOW, LATER)
        line = 'Your move: No changes against the base branch: close this pull request or push changes.'
        self.assertEqual(main.move_line(result), line)
        self.assertEqual(main.status_description(result), f'waiting-self-review: {line}')
        self.assertIsNone(main.checklist_block(result))
        api = self.publish(pr, result)
        api.remove_checklist.assert_called_once()
        api.set_checklist.assert_not_called()
        self.assertIn(line, api.upsert_state.call_args.args[2])
        self.assertNotIn('Full checklist', main.move_text(result), 'there is no checklist to point at')
        self.assertEqual(api.post_status.call_args.args[1:], ('pending', f'waiting-self-review: {line}'))


class SecondReviewTests(unittest.TestCase):
    """What the cross-model review found."""

    def setUp(self):
        self.policy, self.pr = bartek()
        self.pr['controller_state'] = None

    def publish(self, pr, result, now=LATER, api=None):
        api = api or Mock()
        api.state_comment_body.side_effect = GitHub.state_comment_body
        api.snapshot.return_value = copy.deepcopy(pr)
        api.pull.return_value = copy.deepcopy(pr)
        api.open_prs.return_value = [copy.deepcopy(pr)]
        current = copy.deepcopy(pr)
        api.upsert_state.side_effect = lambda number, state, *args: current.update(controller_state=state)
        with patch.object(main, 'load_histories', side_effect=lambda a, s: [copy.deepcopy(current)]), \
             patch.object(main, 'utc_now', return_value=now):
            main.publish(api, self.policy, pr, result, [pr], apply=True)
        return api

    def test_a_bot_author_final_approval_is_quiet_only_with_a_recorded_review_wait(self):
        for held in (True, False):
            with self.subTest(held=held):
                pr = dict(copy.deepcopy(self.pr), author_is_bot=True)
                if held:
                    told = evaluate(self.policy, pr, NOW, LATER)
                    self.assertEqual(told['state'], 'ready-for-human')
                    record = main.state_record(pr, told, 'c' * 64)
                    holder = dict(id=50, user='github-actions[bot]', created_at=NOW, updated_at=NOW,
                                  body=GitHub.state_comment_body(record, main.POINTER))
                    pr.update(comments=pr['comments'] + [holder], controller_state=record, controller_comment_id=50)
                pr['reviews'].append(dict(id=6, user='shumkov', state='APPROVED', commit_id=HEAD, submitted_at=LATER, body=''))
                result = evaluate(self.policy, pr, NOW, LATER)
                self.assertEqual(result['state'], 'ready-to-merge')
                api = self.publish(pr, result)
                api.upsert_state.assert_called_once()
                written, text, comment_id = api.upsert_state.call_args.args[1:4]
                self.assertEqual(written['state'], 'ready-to-merge')
                self.assertEqual((text, comment_id), (main.POINTER, 50) if held else (main.move_text(result), None))

    def test_a_first_waiting_build_with_no_comment_is_found_by_the_scan_through_its_status(self):
        # An attestation naming the commit, posted before the bots finish,
        # skips waiting-self-review: no move, no comment, no record. The scan
        # asks the head's own last status instead.
        pr = dict(self.pr, build='running')
        pr['comments'] = pr['comments'] + [dict(id=2, user='llbartekll', body=f'/self-reviewed {HEAD}',
                                                created_at='2026-09-11T10:30:00Z', updated_at='2026-09-11T10:30:00Z')]
        result = evaluate(self.policy, pr, NOW, LATER)
        self.assertEqual(result['state'], 'waiting-build')
        api = self.publish(pr, result)
        api.upsert_state.assert_not_called()
        api = Mock()
        api.open_prs.return_value = [dict(pr, controller_state=None)]
        api.histories.side_effect = lambda numbers: {n: {'comments': [], 'lifecycle_at': None} for n in numbers}
        api.policy_statuses.return_value = {pr['head']: ('pending', 'waiting-build')}
        with patch.object(main, 'load_histories', side_effect=lambda a, s: [
                dict(p, controller_state=None, controller_comment_id=None, comments=[], lifecycle_at=None) for p in s]):
            main.collect(api, self.policy, waiting_on_build=True)
        self.assertEqual([c.args[0] for c in api.snapshot.call_args_list], [pr['number']])
        api.policy_statuses.assert_called_once_with([pr['head']])

    def test_the_holder_is_the_comment_the_record_was_read_from(self):
        # Two record comments; the older one was written last. The record was
        # read from it, and it is the one edited and kept.
        result = evaluate(self.policy, self.pr, NOW, LATER)
        record = main.state_record(self.pr, dict(result, state='waiting-bots'), 'c' * 64)
        older_written_last = dict(id=1, user='github-actions[bot]', created_at='2026-09-10T00:00:00Z', updated_at='2026-09-11T11:00:00Z',
                                  edited_at='2026-09-11T11:00:00Z', edited_by='github-actions[bot]',
                                  body=GitHub.state_comment_body(record, 'old text'))
        newer = dict(id=2, user='github-actions[bot]', created_at='2026-09-10T12:00:00Z', updated_at='2026-09-10T12:00:00Z',
                     body=GitHub.state_comment_body(dict(record, ready_since='2026-09-10T12:00:00Z'), 'other text'))
        parsed, holder_id = main.parse_controller_state([newer, older_written_last])
        self.assertEqual(holder_id, 1)
        quiet = dict(self.pr, comments=[older_written_last, newer], controller_state=parsed, controller_comment_id=holder_id)
        api = self.publish(quiet, evaluate(self.policy, quiet, NOW, LATER))
        self.assertEqual(api.upsert_state.call_args.args[3], 1)
        self.assertEqual([c.args[0] for c in api.delete_comment.call_args_list], [2])

    def test_a_foreign_bot_comment_quoting_the_marker_is_left_alone(self):
        result = evaluate(self.policy, self.pr, NOW, LATER)
        record = main.state_record(self.pr, result, 'c' * 64)
        foreign = dict(id=9, user='github-actions[bot]', created_at=NOW, updated_at=NOW,
                       body=GitHub.state_comment_body(dict(record, number=999), 'another workflow, another pull request'))
        pr = dict(self.pr, comments=self.pr['comments'] + [foreign])
        api = self.publish(pr, evaluate(self.policy, pr, NOW, LATER))
        api.delete_comment.assert_not_called()
        self.assertIsNone(api.upsert_state.call_args.args[3], 'a new comment; the foreign one is not edited')

    def test_the_move_coming_back_to_the_author_is_announced_again(self):
        # A → B → A on one head — the author attested, it went out for review,
        # a reviewer objected. Editing A's
        # old announcement leaves the author with nothing in their inbox and
        # a pull request that never moves again, which is how three of four
        # pull requests on one repository went quiet in a day.
        result = evaluate(self.policy, self.pr, NOW, LATER)
        a_record = main.state_record(self.pr, result, 'c' * 64)
        a = dict(id=50, user='github-actions[bot]', created_at='2026-09-11T10:00:00Z', updated_at='2026-09-11T10:00:00Z',
                 body=GitHub.state_comment_body(a_record, main.move_text(result)))
        b_text = f'{MOVE_MARKER} state=ready-for-human sha={HEAD} -->\nReady for review — needs QuantumExplorer or shumkov.\nFull checklist in the description.'
        b = dict(id=51, user='github-actions[bot]', created_at='2026-09-11T11:00:00Z', updated_at='2026-09-11T11:00:00Z',
                 body=GitHub.state_comment_body(dict(a_record, state='ready-for-human'), b_text))
        pr = dict(self.pr, comments=self.pr['comments'] + [a, b], body='text\n\n' + main.checklist_block(result),
                  labels=['waiting-self-review', 'bot-review-skipped'])
        pr['controller_state'], pr['controller_comment_id'] = main.parse_controller_state(pr['comments'])
        self.assertEqual(pr['controller_comment_id'], 51)
        again = evaluate(self.policy, pr, NOW, LATER)
        self.assertEqual(again['state'], 'waiting-self-review')
        api = self.publish(pr, again)
        api.upsert_state.assert_called_once()
        record, text, comment_id = api.upsert_state.call_args.args[1:4]
        self.assertIsNone(comment_id, 'a new comment: that is the notification')
        self.assertIn('state=waiting-self-review', text)
        self.assertEqual(record['state'], 'waiting-self-review')

    def test_a_pull_request_back_in_draft_loses_the_stale_block(self):
        result = evaluate(self.policy, self.pr, NOW, LATER)
        pr = dict(self.pr, draft=True, body='text\n\n' + main.checklist_block(result))
        api = self.publish(pr, evaluate(self.policy, pr, NOW, LATER))
        api.remove_checklist.assert_called_once_with(pr['number'])
        api.set_checklist.assert_not_called()

    def test_the_status_never_depends_on_the_description_or_the_labels(self):
        # At capacity, labels refused, description refused: the check is still
        # what the evidence says.
        pr = dict(self.pr)
        pr['comments'] = pr['comments'] + [dict(id=2, user='llbartekll', body='/self-reviewed', created_at='2026-09-11T11:00:00Z', updated_at='2026-09-11T11:00:00Z')]
        pr['reviews'] = pr['reviews'] + [dict(id=6, user='shumkov', state='APPROVED', commit_id=HEAD, submitted_at='2026-09-11T11:30:00Z', body='')]
        pr['body'] = 'x' * 65500
        pr['labels'] = ['waiting-bots', 'ready-to-merge', 'nonsense']
        # The admission is already on record, as it would be once a human was involved.
        pr['controller_state'] = dict(admitted_at=NOW, head=HEAD, state='waiting-bots', ready_since=None)
        result = evaluate(self.policy, pr, NOW, LATER)
        self.assertEqual(result['state'], 'ready-to-merge')
        api = Mock()
        api.set_state_label.side_effect = main.GitHubError('no')
        api.set_label.side_effect = main.GitHubError('no')
        api.set_checklist.side_effect = main.GitHubError('no')
        with patch('sys.stderr'):
            api = self.publish(pr, result, api=api)
        self.assertEqual(api.post_status.call_args.args[1:], ('success', 'ready-to-merge'))


class StaleMarkTests(unittest.TestCase):
    """A pull request that left the governed set keeps no verdict of ours — but keeps its record."""

    def setUp(self):
        self.policy, _ = bartek()

    def pr(self, base, labels, body=''):
        return {'number': 4660, 'state': 'open', 'base': base, 'labels': labels, 'body': body}

    @staticmethod
    def history(*comments):
        # What the history read answers: the comments, each with who last edited it.
        return {4660: {'comments': list(comments), 'lifecycle_at': None}}

    def test_a_pull_request_joining_a_governed_stack_keeps_its_marks(self):
        pr = self.pr('feature', ['waiting-bots'])
        api = Mock()
        api.pull.return_value = dict(pr, stack_base='v4.2-dev')
        api.histories.return_value = self.history()
        main.clear_marks(api, self.policy, [pr], apply=True)
        api.pull.assert_called_once_with(pr["number"])
        api.set_label.assert_not_called()

    def clear_marks(self, api, prs, apply=True):
        by_number = {pr["number"]: pr for pr in prs}
        api.pull.side_effect = by_number.__getitem__
        main.clear_marks(api, self.policy, prs, apply=apply)

    def test_a_pull_request_mid_stack_keeps_its_marks(self):
        # It targets a feature branch, but its stack's base is governed: the
        # marks are this controller's current verdict, and clearing them would
        # undo every run's labels on the next sweep.
        pr = dict(self.pr('chore/gitleaks-clean-tree', ['waiting-bots'], f'{CHECKLIST_START}\nx\n{CHECKLIST_END}'),
                  stack_base='v4.2-dev')
        record = main.state_record({}, {'number': 4660, 'head': 'a' * 40, 'state': 'waiting-bots', 'admitted_at': None, 'ready_since': None}, 'c' * 64)
        api = Mock()
        api.histories.return_value = self.history(dict(id=7, user='github-actions[bot]', created_at=NOW, updated_at=NOW,
                                                       body=GitHub.state_comment_body(record, main.POINTER)))
        self.clear_marks(api, [pr], apply=True)
        api.set_label.assert_not_called()
        api.remove_checklist.assert_not_called()

    def test_labels_and_block_are_cleared_when_the_base_leaves_the_policy(self):
        # dashpay/platform#4660: rebased onto a feature branch, and two days
        # later still wearing `waiting-bots` and `bot-review-skipped` from the
        # day it left — which reads as a verdict and is not one.
        block = f'{CHECKLIST_START}\nstale\n{CHECKLIST_END}'
        pr = self.pr('keep-history-lifecycle', ['waiting-bots', 'bot-review-skipped', 'enhancement'], 'text\n\n' + block)
        record = main.state_record({}, {'number': 4660, 'head': 'a' * 40, 'state': 'waiting-bots', 'admitted_at': None, 'ready_since': None}, 'c' * 64)
        api = Mock()
        api.histories.return_value = self.history(dict(id=7, user='github-actions[bot]', created_at=NOW, updated_at=NOW,
                                                       body=GitHub.state_comment_body(record, main.POINTER)))
        with patch('sys.stderr', new_callable=io.StringIO) as err:
            self.clear_marks(api, [pr], apply=True)
        self.assertEqual(sorted(c.args[1] for c in api.set_label.call_args_list), ['bot-review-skipped', 'waiting-bots'])
        self.assertTrue(all(c.args[2] is False for c in api.set_label.call_args_list), 'removed, never added')
        api.remove_checklist.assert_called_once_with(4660)
        self.assertIn('no longer governed', err.getvalue())
        # The record is the pull request's memory — its admission, what was
        # said about each diff — and stays; only its words, which pointed at
        # the checklist just removed, change.
        api.delete_comment.assert_not_called()
        api.edit_comment.assert_called_once()
        comment_id, body = api.edit_comment.call_args.args
        self.assertEqual(comment_id, 7)
        self.assertIn('keep-history-lifecycle', body)
        self.assertNotIn(main.POINTER, body)

    def held(self, state='ready-for-human', comment_id=7, updated=NOW, admitted='2026-09-01T10:00:00Z',
             display='Ready for review — `dpp`: shumkov.\nFull checklist in the description.'):
        record = main.state_record({}, {'number': 4660, 'head': 'a' * 40, 'state': state,
                                        'admitted_at': admitted, 'ready_since': '2026-09-02T10:00:00Z'}, 'c' * 64)
        diff = {'number': 4660, 'diff': 'd' * 64, 'diff_heads': ['a' * 40],
                'receipts': {'e' * 64: '2026-09-02T09:00:00Z'}}
        return dict(id=comment_id, user='github-actions[bot]', created_at=NOW, updated_at=updated,
                    edited_by='github-actions[bot]' if updated != NOW else None,
                    edited_at=updated if updated != NOW else None,
                    body=GitHub.state_comment_body(record, display, diff))

    def test_the_diff_history_is_kept_and_the_slot_given_up(self):
        # What the bots and the author said about each diff is kept byte for
        # byte, so none of it is asked again if the pull request comes back.
        # Its review slot and its review clock are not: it returns like a
        # draft made ready — queued again, waiting from its return — instead
        # of displacing whoever was admitted while it was away or counting
        # the time away as waiting for review.
        original = self.held()
        api = Mock()
        api.histories.return_value = self.history(original)
        with patch('sys.stderr', new_callable=io.StringIO):
            self.clear_marks(api, [self.pr('feature', ['ready-for-human'], 'x')], apply=True)
        comment_id, body = api.edit_comment.call_args.args
        diff_line = original['body'].split('\n\n', 1)[0].split('\n')[1]
        self.assertEqual(body.split('\n\n', 1)[0].split('\n')[1], diff_line, 'diff history byte for byte')
        rewritten = dict(original, body=body)
        state, held_id = main.parse_controller_state([rewritten])
        self.assertEqual(held_id, 7)
        self.assertEqual((state['admitted_at'], state['ready_since'], state['state']), (None, None, 'not-governed'))
        self.assertEqual(state['head'], 'a' * 40)
        self.assertIsNotNone(main.parse_controller_diff([rewritten], 4660))

    def test_only_the_current_record_is_rewritten(self):
        # The current record is the one written last. Rewriting an older
        # announcement as well could make it the newest, and the stale state
        # it carries the record.
        holder = self.held(comment_id=50, updated='2026-09-11T12:00:00Z')
        older = self.held(state='waiting-self-review', comment_id=51, updated='2026-09-11T11:00:00Z')
        api = Mock()
        api.histories.return_value = self.history(holder, older)
        with patch('sys.stderr', new_callable=io.StringIO):
            self.clear_marks(api, [self.pr('feature', ['ready-for-human'], 'x')], apply=True)
        self.assertEqual([c.args[0] for c in api.edit_comment.call_args_list], [50])

    def test_a_record_this_controller_refreshed_is_set_aside(self):
        # Records are rewritten in place, and an edited record is believed
        # only when this controller is who edited it. The comments listing
        # does not say who edited a comment, so the record reader refuses
        # what it read; read from there, the record would never be set aside,
        # and the pull request would come back holding its old slot and
        # review clock.
        held = self.held(updated='2026-09-11T13:00:00Z')
        bot = {'login': 'github-actions', '__typename': 'Bot'}
        node = {'databaseId': 7, 'body': held['body'], 'createdAt': held['created_at'],
                'updatedAt': held['updated_at'], 'lastEditedAt': held['updated_at'], 'author': bot, 'editor': bot}
        history = {'data': {'repository': {'pr4660': {
            'number': 4660, 'comments': {'totalCount': 1, 'nodes': [node]}, 'timelineItems': {'nodes': []}}}}}
        listed = [{'id': 7, 'user': {'login': 'github-actions[bot]'}, 'body': held['body'],
                   'created_at': held['created_at'], 'updated_at': held['updated_at']}]
        api = GitHub('dashpay/platform')
        with patch.object(api, 'request', side_effect=lambda method, path, payload=None:
                          history if path == 'graphql' else {'id': 7}) as request, \
                patch.object(api, 'pages', return_value=listed):
            self.assertTrue(main._set_aside_record(api, self.pr('feature', ['ready-for-human'], 'x')))
        written = [c.args for c in request.call_args_list if c.args[0] == 'PATCH']
        self.assertEqual([path for _, path, _ in written], ['repos/dashpay/platform/issues/comments/7'])
        self.assertIn('"state":"not-governed"', written[0][2]['body'])

    def test_the_record_is_set_aside_before_the_marks_go(self):
        # The labels are what bring a pull request back into the sweep. If
        # the record cannot be written they stay, and the next sweep tries
        # again — rather than leaving a record that still holds a slot on a
        # pull request nobody looks at.
        api = Mock()
        api.histories.return_value = self.history(self.held())
        api.edit_comment.side_effect = main.GitHubError('no')
        with patch('sys.stderr', new_callable=io.StringIO):
            self.clear_marks(api, [self.pr('feature', ['ready-for-human'], 'x')], apply=True)
        api.set_label.assert_not_called()
        api.remove_checklist.assert_not_called()
        api = Mock()
        api.histories.return_value = self.history(self.held())
        with patch('sys.stderr', new_callable=io.StringIO):
            self.clear_marks(api, [self.pr('feature', ['ready-for-human'], 'x')], apply=True)
        names = [c[0] for c in api.mock_calls if c[0] in ('edit_comment', 'set_label')]
        self.assertEqual(names[0], 'edit_comment')

    def test_a_record_already_set_aside_is_not_written_again(self):
        api = Mock()
        api.histories.return_value = self.history(self.held())
        with patch('sys.stderr', new_callable=io.StringIO):
            self.clear_marks(api, [self.pr('feature', ['ready-for-human'], 'x')], apply=True)
        done = dict(self.held(), body=api.edit_comment.call_args.args[1])
        api = Mock()
        api.histories.return_value = self.history(done)
        with patch('sys.stderr', new_callable=io.StringIO):
            self.clear_marks(api, [self.pr('feature', ['waiting-bots'], 'x')], apply=True)
        api.edit_comment.assert_not_called()
        api.set_label.assert_called_once()

    def test_the_record_comment_of_another_pull_request_is_not_touched(self):
        record = main.state_record({}, {'number': 4660, 'head': 'a' * 40, 'state': 'waiting-bots', 'admitted_at': None, 'ready_since': None}, 'c' * 64)
        api = Mock()
        api.histories.return_value = self.history(dict(id=9, user='github-actions[bot]', created_at=NOW, updated_at=NOW,
                                                       body=GitHub.state_comment_body(dict(record, number=999), main.POINTER)))
        with patch('sys.stderr', new_callable=io.StringIO):
            self.clear_marks(api, [self.pr('feature', ['waiting-bots'], 'x')], apply=True)
        api.delete_comment.assert_not_called()

    def test_a_governed_pull_request_is_never_touched(self):
        api = Mock()
        self.clear_marks(api, [self.pr('v4.2-dev', ['waiting-bots'], 'x')], apply=True)
        api.set_label.assert_not_called()
        api.remove_checklist.assert_not_called()

    def test_labels_that_are_not_ours_are_left_alone(self):
        api = Mock()
        with patch('sys.stderr', new_callable=io.StringIO):
            self.clear_marks(api, [self.pr('feature', ['enhancement', 'bug'], 'x')], apply=True)
        api.set_label.assert_not_called()
        api.remove_checklist.assert_not_called()

    def test_a_name_this_controller_no_longer_sets_is_left_alone(self):
        # `waiting-build` and `ready-to-merge` were retired here, which says
        # nothing about who else uses those words. Off a pull request this
        # controller does not govern, they are somebody else's labels.
        api = Mock(); api.comments.return_value = []
        with patch('sys.stderr', new_callable=io.StringIO):
            self.clear_marks(api, [self.pr('feature', ['waiting-build', 'ready-to-merge'], 'x')], apply=True)
        api.set_label.assert_not_called()

    def test_a_retired_name_goes_with_the_marks_beside_it(self):
        # The same name is this controller's where it left a mark of its own.
        # Taking the current label and leaving the retired one puts the pull
        # request back in the state this function exists to prevent: a label
        # with no checklist beside it, which reads as a verdict and is not one.
        api = Mock(); api.histories.return_value = self.history()
        with patch('sys.stderr', new_callable=io.StringIO):
            self.clear_marks(api, [self.pr('feature', ['waiting-bots', 'ready-to-merge'], 'x')], apply=True)
        self.assertEqual(sorted(c.args[1] for c in api.set_label.call_args_list), ['ready-to-merge', 'waiting-bots'])

    def test_a_retired_name_alone_is_swept_where_the_record_says_it_is_ours(self):
        # Marked `ready-to-merge` by an older engine, the checklist since
        # removed, then rebased away: the pull request wears what reads as a
        # merge verdict and nothing beside it says where that came from. The
        # record comment is what says it is ours, and it is read only for the
        # few pull requests still wearing such a name.
        record = main.state_record({}, {'number': 4660, 'head': 'a' * 40, 'state': 'ready-to-merge',
                                        'admitted_at': None, 'ready_since': None}, 'c' * 64)
        api = Mock()
        api.comments.return_value = [dict(id=7, user='github-actions[bot]', created_at=NOW, updated_at=NOW,
                                          body=GitHub.state_comment_body(record, main.POINTER))]
        api.histories.return_value = self.history(*api.comments.return_value)
        with patch('sys.stderr', new_callable=io.StringIO):
            self.clear_marks(api, [self.pr('feature', ['ready-to-merge'], 'x')], apply=True)
        self.assertEqual([c.args[1] for c in api.set_label.call_args_list], ['ready-to-merge'])
        api.delete_comment.assert_not_called()
        self.assertEqual(api.edit_comment.call_args.args[0], 7)

    def test_a_preview_run_says_what_it_would_clear_and_writes_nothing(self):
        api = Mock()
        with patch('sys.stderr', new_callable=io.StringIO) as err:
            self.clear_marks(api, [self.pr('feature', ['waiting-bots'], 'x')], apply=False)
        api.set_label.assert_not_called()
        self.assertIn('#4660', err.getvalue())


class MarkerParsingTests(unittest.TestCase):
    def test_an_extra_end_marker_after_the_block_is_the_authors_and_stays(self):
        real = f"{CHECKLIST_START}\nreal\n{CHECKLIST_END}"
        body = f"author\n\n{real}\nKEEP ME\n{CHECKLIST_END}"
        api = GitHub('dashpay/platform')
        writes = []
        with patch.object(api, 'request', side_effect=lambda m, p, payload=None: {'body': body} if m == 'GET' else writes.append(payload)):
            api.set_checklist(1, f"{CHECKLIST_START}\nfresh\n{CHECKLIST_END}")
        self.assertIn('KEEP ME', writes[0]['body'])
        self.assertEqual(writes[0]['body'].count('fresh'), 1)

    def test_a_fenced_example_below_the_block_is_not_the_block(self):
        real = f"{CHECKLIST_START}\nreal\n{CHECKLIST_END}"
        fenced = f"```\n{CHECKLIST_START}\nexample\n{CHECKLIST_END}\n```"
        self.assertEqual(current_checklist(f"{real}\n\n{fenced}"), real)
        self.assertIsNone(current_checklist(fenced), 'a fenced example alone is no block: the first write appends')
        self.assertIsNone(current_checklist(f"{CHECKLIST_END}\nreversed\n{CHECKLIST_START}"))
