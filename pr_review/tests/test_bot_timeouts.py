"""Nudging a silent review bot, and eventually proceeding without it."""

from datetime import datetime, timedelta
import unittest

from pr_review.policy import bot_schedule, evaluate, fingerprint
from pr_review.tests.test_policy import fixture, NOW


def ago(hours):
    """An ISO timestamp that many hours before the fixture's `now`."""
    moment = datetime.fromisoformat(NOW.replace('Z', '+00:00')) - timedelta(hours=hours)
    return moment.isoformat().replace('+00:00', 'Z')


def waiting(hours_since_seen=0, **overrides):
    """A PR whose awaited bot has not reported, first seen `hours_since_seen` ago."""
    policy, pr = fixture()
    policy['bot_timeouts'] = {'nudge_after_hours': 6, 'waive_after_hours': 16}
    pr['reviews'] = [r for r in pr['reviews'] if r['user'] != 'thepastaclaw']
    pr['head_seen_at'] = ago(hours_since_seen)
    pr.update(overrides)
    return policy, pr


class BotTimeoutTests(unittest.TestCase):
    def test_platform_8080_final_update_after_discussion_prevents_a_nudge(self):
        head = '6e10cdb9a76a9405806ac7830802a41c25314410'
        seen = '2026-12-29T16:24:42Z'
        policy, pr = waiting(number=8080, head=head, head_seen_at=seen, comments=[], author='shumkov')
        policy['required_bots'] = ['thepastaclaw']
        policy['areas'][0]['owners'] = [pr['author']]
        pr['permissions'][pr['author']] = 'write'
        objection = dict(id=6548476503, user='thepastaclaw', state='CHANGES_REQUESTED', commit_id=head,
                         submitted_at='2026-12-29T17:09:32Z',
                         body='<!-- thepastaclaw-review v1 -->\n'
                              f'<!-- thepastaclaw-review-phase v1 phase=final sha={head} policy=ab7f21bd48ccdeb3 -->')
        reply = dict(id=6548495702, user=pr['author'], state='COMMENTED', commit_id=head,
                     submitted_at='2026-12-29T17:11:09Z', body='')
        approval = dict(id=6548528149, user='thepastaclaw', state='APPROVED', commit_id=head,
                        submitted_at='2026-12-29T17:13:51Z',
                        body=f'<!-- thepastaclaw-review-update v1 phase=final sha={head} -->\n'
                             '## Re-review after discussion — commit 6e10cdb9')
        pr['reviews'] = [objection, reply]
        self.assertEqual(evaluate(policy, pr, seen, reply['submitted_at'])['state'], 'waiting-author')
        pr['reviews'].append(approval)
        after_approval = evaluate(policy, pr, seen, '2026-12-29T17:14:46Z')
        pr['comments'] = [dict(id=3, user=pr['author'], body='/self-reviewed',
                               created_at='2026-12-30T02:08:29Z', updated_at='2026-12-30T02:08:29Z')]
        result = evaluate(policy, pr, seen, '2026-12-30T02:10:18Z')
        self.assertEqual((result['state'], result['status'], result['nudge'], result['waived']),
                         ('ready-to-merge', 'success', [], []))
        self.assertEqual(after_approval['state'], 'waiting-self-review')
        pr['threads'] = [dict(id=1, author='thepastaclaw', is_resolved=False, created_at=objection['submitted_at'])]
        self.assertEqual(evaluate(policy, pr, seen, '2026-12-30T02:10:18Z')['state'], 'waiting-author')

    def test_final_update_respects_the_standing_review(self):
        policy, pr = waiting(9)
        head = pr['head']
        update = dict(id=5, user='thepastaclaw', commit_id=head, submitted_at=ago(7),
                      body=f'<!-- thepastaclaw-review-update v1 phase=final sha={head} -->')
        objection = dict(update, id=4, state='CHANGES_REQUESTED', submitted_at=ago(8))
        for prior, state, expected in [
                ([], 'COMMENTED', 'ready-to-merge'),
                ([objection], 'COMMENTED', 'waiting-author'),
                ([dict(objection, state='APPROVED')], 'CHANGES_REQUESTED', 'waiting-author'),
                ([dict(objection, commit_id='b' * 40)], 'APPROVED', 'ready-to-merge')]:
            with self.subTest(prior=prior, state=state):
                reviews = pr['reviews'] + [dict(update, state=state)] + prior
                result = evaluate(policy, dict(pr, reviews=reviews), NOW, NOW)
                self.assertEqual((result['state'], result['nudge'], result['waived']), (expected, [], []))

    def test_update_needs_a_final_receipt_on_the_current_diff(self):
        policy, pr = waiting(9)
        head, other = pr['head'], 'c' * 40
        for commit, sha, phase in [(head, head, 'preliminary'), (head, other, 'final'),
                                   (other, head, 'final'), (other, other, 'final')]:
            with self.subTest(commit=commit, sha=sha, phase=phase):
                update = dict(id=5, user='thepastaclaw', state='APPROVED', commit_id=commit, submitted_at=ago(7),
                              body=f'<!-- thepastaclaw-review-update v1 phase={phase} sha={sha} -->')
                result = evaluate(policy, dict(pr, reviews=pr['reviews'] + [update]), NOW, NOW)
                self.assertEqual((result['state'], result['nudge']), ('waiting-bots', ['thepastaclaw']))

    def test_platform_5014_status_only_rate_limit_after_pasta_approved(self):
        policy, pr = fixture()
        policy['bot_timeouts'] = {'nudge_after_hours': 6, 'waive_after_hours': 16}
        pr['reviews'] = [r for r in pr['reviews'] if r['user'] == 'thepastaclaw']
        pr['comments'] = []
        pr['head_seen_at'] = '2026-10-04T15:22:25Z'
        pr['coderabbit_rate_limited_at'] = '2026-10-04T15:21:11Z'
        result = evaluate(policy, pr, NOW, '2026-10-04T17:28:03Z')
        self.assertEqual(result['waived'], ['coderabbitai'])
        self.assertNotEqual(result['state'], 'waiting-bots')
        self.assertIn('rate limit', ' '.join(result['blockers']))

    def test_status_limit_waits_a_full_hour_and_does_not_waive_pasta(self):
        policy, pr = waiting(2, comments=[], coderabbit_rate_limited_at=ago(0.5))
        self.assertIsNone(bot_schedule(policy, pr, 'coderabbitai', NOW)['waived_at'])
        pr['coderabbit_rate_limited_at'] = ago(1)
        self.assertEqual(bot_schedule(policy, pr, 'coderabbitai', NOW)['waived_at'], NOW)
        self.assertIsNone(bot_schedule(policy, pr, 'thepastaclaw', NOW)['waived_at'])
        self.assertEqual(bot_schedule(policy, pr, 'coderabbitai', ago(-1))['waived_at'], NOW)

    def test_status_limit_is_evidence_and_does_not_override_blocking_threads(self):
        policy, pr = waiting(2, comments=[], coderabbit_rate_limited_at=ago(2))
        before = fingerprint(pr)
        self.assertNotEqual(before, fingerprint({k: v for k, v in pr.items() if k != 'coderabbit_rate_limited_at'}))
        pr['threads'] = [dict(id=1, author='coderabbitai', is_resolved=False, created_at=NOW,
                              voices=[dict(user='coderabbitai', created_at=NOW)])]
        self.assertNotIn('coderabbitai', evaluate(policy, pr, NOW, NOW)['waived'])

    def test_comment_and_status_limits_use_the_earliest_effective_notice(self):
        for comment_age, status_age in ((2, 1.5), (1.5, 2)):
            policy, pr = waiting(3, coderabbit_rate_limited_at=ago(status_age))
            pr['comments'] = [dict(user='coderabbitai[bot]', created_at=ago(comment_age),
                                   updated_at=ago(comment_age),
                                   body='<!-- This is an auto-generated comment: rate limited by coderabbit.ai -->')]
            self.assertEqual(bot_schedule(policy, pr, 'coderabbitai', NOW)['waived_at'], ago(1))
        policy, pr = waiting(20, comments=[], coderabbit_rate_limited_at=ago(0.5))
        self.assertEqual(bot_schedule(policy, pr, 'coderabbitai', NOW)['waived_reason'], 'window')

    def plan(self, hours, state=None, comments=None, bot='thepastaclaw'):
        policy, pr = waiting(hours)
        if comments is not None:
            pr['comments'] = comments
        return bot_schedule(policy, pr, bot, NOW, state)

    def test_nothing_happens_before_the_window(self):
        self.assertEqual(self.plan(2), {'nudge': False, 'waived_at': None, 'waived_reason': None})

    def test_an_unheard_of_head_is_nudged_once_the_window_passes(self):
        self.assertTrue(self.plan(7)['nudge'])

    def test_the_window_never_asks_or_drops_manki(self):
        # It ignores every comment a bot account posts, and its author can start it.
        for hours, state in [(7, None), (0, 'failed'), (17, None)]:
            self.assertEqual(self.plan(hours, state, bot='manki-review'),
                             {'nudge': False, 'waived_at': None, 'waived_reason': None})

    def test_a_failed_review_is_nudged_at_once(self):
        self.assertTrue(self.plan(0, 'failed')['nudge'])

    def test_a_running_or_queued_review_is_left_alone(self):
        for state in ('running', 'queued'):
            with self.subTest(state=state):
                self.assertFalse(self.plan(7, state)['nudge'])

    def test_a_bot_is_asked_only_once_for_a_head(self):
        policy, pr = waiting(7)
        plan = bot_schedule(policy, pr, 'thepastaclaw', NOW)
        self.assertTrue(plan['nudge'])
        pr['comments'] = [{'user': 'github-actions[bot]', 'created_at': NOW, 'updated_at': NOW,
                           'body': f"<!-- pr-hygiene-nudge v1 bot=thepastaclaw sha={pr['head']} -->\n@thepastaclaw review"}]
        self.assertFalse(bot_schedule(policy, pr, 'thepastaclaw', NOW)['nudge'])

    def test_a_nudge_for_another_head_does_not_count(self):
        policy, pr = waiting(7)
        pr['comments'] = [{'user': 'github-actions[bot]', 'created_at': NOW, 'updated_at': NOW,
                           'body': "<!-- pr-hygiene-nudge v1 bot=thepastaclaw sha=" + 'f' * 40 + " -->"}]
        self.assertTrue(bot_schedule(policy, pr, 'thepastaclaw', NOW)['nudge'])

    def test_coderabbit_announcing_its_own_limit_is_not_awaited_for_the_whole_window(self):
        # dash-evo-tool#987: CodeRabbit said it was rate limited, the pull
        # request sat on `waiting-bots` for the full sixteen hours, and its
        # author force-merged. A bot that has said it cannot review this head
        # is not a bot that has not answered yet.
        policy, pr = waiting(2)
        limited = {'user': 'coderabbitai[bot]', 'created_at': ago(1.5), 'updated_at': ago(1.5),
                   'body': '<!-- This is an auto-generated comment: rate limited by coderabbit.ai -->\nwait'}
        pr['comments'] = [limited]
        plan = bot_schedule(policy, pr, 'coderabbitai', NOW)
        self.assertEqual(plan['waived_reason'], 'rate-limit')
        self.assertLess(plan['waived_at'], NOW)
        self.assertFalse(plan['nudge'], 'proceeding without it is the answer, not another ask')
        # Within the hour it documents for its own retry, it is still awaited.
        pr['comments'] = [dict(limited, created_at=ago(0.2), updated_at=ago(0.2))]
        self.assertIsNone(bot_schedule(policy, pr, 'coderabbitai', NOW)['waived_at'])

    def test_coderabbit_is_not_nudged_within_the_hour_it_asked_for(self):
        # It documents an hour's retry after its own limit. Asking again inside
        # that hour only adds to the load it reported, however long ago the
        # head appeared: past the nudge window, the same head without the
        # notice is asked.
        policy, pr = waiting(7)
        self.assertTrue(bot_schedule(policy, pr, 'coderabbitai', NOW)['nudge'])
        pr['comments'] = [{'user': 'coderabbitai[bot]', 'created_at': ago(0.2), 'updated_at': ago(0.2),
                           'body': '<!-- This is an auto-generated comment: rate limited by coderabbit.ai -->\nwait'}]
        self.assertFalse(bot_schedule(policy, pr, 'coderabbitai', NOW)['nudge'])

    def test_the_limit_is_read_from_when_the_notice_was_written_not_first_posted(self):
        # CodeRabbit keeps one comment and edits it. Reading `created_at`
        # found a notice from the week the pull request opened — or, once the
        # head was newer than the comment, nothing at all, which is why
        # dash-evo-tool#987 waited the whole window.
        policy, pr = waiting(2)
        notice = {'user': 'coderabbitai[bot]', 'created_at': ago(200), 'updated_at': ago(1.5),
                  'edited_by': 'coderabbitai', 'body': '<!-- This is an auto-generated comment: rate limited by coderabbit.ai -->'}
        pr['comments'] = [notice]
        plan = bot_schedule(policy, pr, 'coderabbitai', NOW)
        self.assertEqual(plan['waived_reason'], 'rate-limit')
        # The instant is the head's, not the edit's: an hour after this head
        # appeared, so a later edit cannot raise it under a standing attestation.
        self.assertEqual(plan['waived_at'], ago(1))

    def test_a_notice_that_names_this_head_counts_even_if_it_came_first(self):
        # dash-evo-tool#1021: CodeRabbit refused the head four minutes before
        # this controller first reported on it, so "not older than the head"
        # threw the notice away and the pull request waited the whole window
        # for a review the bot had already said was not coming. The notice
        # names the commit it could not review; that is what binds it.
        policy, pr = waiting(2)
        head = pr['head']
        pr['comments'] = [{'user': 'coderabbitai[bot]', 'created_at': ago(2.1), 'updated_at': ago(2.1),
                           'body': ('<!-- This is an auto-generated comment: rate limited by coderabbit.ai -->\n'
                                    '> Review limit reached\n'
                                    f'> Reviewing files that changed between 4ab5161 and {head}.\n'
                                    '<!-- end of auto-generated comment: rate limited by coderabbit.ai -->')}]
        plan = bot_schedule(policy, pr, 'coderabbitai', NOW)
        self.assertEqual(plan['waived_reason'], 'rate-limit')
        self.assertEqual(plan['waived_at'], ago(1), 'an hour after the head, not after the whole window')

    def test_a_notice_naming_another_head_is_not_about_this_one(self):
        policy, pr = waiting(2)
        pr['comments'] = [{'user': 'coderabbitai[bot]', 'created_at': ago(50), 'updated_at': ago(50),
                           'body': ('<!-- This is an auto-generated comment: rate limited by coderabbit.ai -->\n'
                                    f'> Reviewing files that changed between 4ab5161 and {"e" * 40}.\n'
                                    '<!-- end of auto-generated comment: rate limited by coderabbit.ai -->')}]
        self.assertIsNone(bot_schedule(policy, pr, 'coderabbitai', NOW)['waived_at'])

    def test_a_bot_already_asked_about_this_work_is_not_asked_again(self):
        # A push that only moved the base is the same work, and the clock the
        # bot is waited on keeps running — so asking again because the commit
        # id changed is noise, and the controller could ask and then proceed
        # without it minutes later.
        policy, pr = waiting(7)
        old = 'f' * 40
        pr['comments'] = [{'user': 'github-actions[bot]', 'created_at': ago(1), 'updated_at': ago(1),
                           'body': f'<!-- pr-hygiene-nudge v1 bot=coderabbitai sha={old} -->'}]
        self.assertTrue(bot_schedule(policy, pr, 'coderabbitai', NOW)['nudge'], 'a commit never asked about')
        pr['reviewed_heads'] = [old, pr['head']]
        self.assertFalse(bot_schedule(policy, pr, 'coderabbitai', NOW)['nudge'])

    def test_a_notice_with_no_end_has_no_extent(self):
        # Reading to the end of the comment would let the walkthrough below
        # the notice speak for the limit.
        policy, pr = waiting(2)
        pr['comments'] = [{'user': 'coderabbitai[bot]', 'created_at': ago(50), 'updated_at': ago(50),
                           'body': ('<!-- This is an auto-generated comment: rate limited by coderabbit.ai -->\n'
                                    '> Review limit reached\n'
                                    f'Walkthrough of {pr["head"]} follows.')}]
        self.assertIsNone(bot_schedule(policy, pr, 'coderabbitai', NOW)['waived_at'])

    def test_the_head_named_outside_the_notice_does_not_count(self):
        # The same comment carries the walkthrough, which names the head as a
        # matter of course. Only the notice speaks to the limit.
        policy, pr = waiting(2)
        pr['comments'] = [{'user': 'coderabbitai[bot]', 'created_at': ago(50), 'updated_at': ago(50),
                           'body': ('<!-- This is an auto-generated comment: rate limited by coderabbit.ai -->\n'
                                    '> Review limit reached\n'
                                    '<!-- end of auto-generated comment: rate limited by coderabbit.ai -->\n'
                                    f'Walkthrough of {pr["head"]} follows.')}]
        self.assertIsNone(bot_schedule(policy, pr, 'coderabbitai', NOW)['waived_at'])

    def test_a_notice_rewritten_by_somebody_else_is_not_the_bot_speaking(self):
        # Anyone with write access can edit anyone's comment. Without this,
        # one whitespace edit of a week-old notice drops CodeRabbit's review
        # an hour later, and the report credits CodeRabbit for it.
        policy, pr = waiting(2)
        notice = {'user': 'coderabbitai[bot]', 'created_at': ago(200), 'updated_at': ago(1.5),
                  'body': '<!-- This is an auto-generated comment: rate limited by coderabbit.ai -->'}
        for editor in ('llbartekll', None):
            pr['comments'] = [dict(notice, edited_by=editor)]
            self.assertIsNone(bot_schedule(policy, pr, 'coderabbitai', NOW)['waived_at'], repr(editor))

    def test_the_rate_limit_instant_does_not_move_when_the_notice_is_rewritten(self):
        # It dates when the bots last spoke. An instant that moved with each
        # edit would read as a new report, and could announce the move again on
        # an edit that said nothing new about the diff.
        policy, pr = waiting(4)
        notice = {'user': 'coderabbitai[bot]', 'created_at': ago(3), 'updated_at': ago(3),
                  'edited_by': 'coderabbitai', 'body': '<!-- This is an auto-generated comment: rate limited by coderabbit.ai -->'}
        pr['comments'] = [notice]
        first = bot_schedule(policy, pr, 'coderabbitai', NOW)['waived_at']
        pr['comments'] = [dict(notice, updated_at=ago(0.1))]
        self.assertEqual(bot_schedule(policy, pr, 'coderabbitai', NOW)['waived_at'], first)

    def test_the_waiver_arrives_on_time_without_any_telemetry(self):
        self.assertIsNone(self.plan(15)['waived_at'])
        self.assertIsNotNone(self.plan(17)['waived_at'])

    def test_the_status_page_cannot_postpone_a_waiver(self):
        for state in (None, 'running', 'queued', 'failed'):
            with self.subTest(state=state):
                self.assertIsNone(self.plan(15, state)['waived_at'])
                self.assertIsNotNone(self.plan(17, state)['waived_at'])

    def test_the_waiver_instant_does_not_move_with_the_clock(self):
        policy, pr = waiting(20)
        first = bot_schedule(policy, pr, 'thepastaclaw', NOW)['waived_at']
        later = bot_schedule(policy, pr, 'thepastaclaw', ago(-5))['waived_at']
        self.assertEqual(first, later)
        self.assertLess(first, NOW)

    def test_a_repository_without_timeouts_never_nudges_or_waives(self):
        policy, pr = waiting(100)
        del policy['bot_timeouts']
        self.assertEqual(bot_schedule(policy, pr, 'thepastaclaw', NOW), {'nudge': False, 'waived_at': None, 'waived_reason': None})

    def test_a_head_the_controller_has_not_reported_on_has_no_clock(self):
        policy, pr = waiting(100, head_seen_at=None)
        self.assertEqual(bot_schedule(policy, pr, 'thepastaclaw', NOW), {'nudge': False, 'waived_at': None, 'waived_reason': None})


class WaiverTests(unittest.TestCase):
    def test_a_waiver_unblocks_the_pull_request_and_is_stated(self):
        policy, pr = waiting(20)
        result = evaluate(policy, pr, NOW, NOW)
        self.assertEqual(result['waived'], ['thepastaclaw'])
        self.assertIn('Proceeded without thepastaclaw: no review within the configured window',
                      result['blockers'])
        # The named state, not merely "not waiting-bots": a waiver that left the
        # pull request stuck somewhere else would still be a waiver that failed.
        self.assertEqual((result['state'], result['status']), ('ready-to-merge', 'success'))

    def test_a_sole_required_bot_can_be_waived_or_the_feature_is_pointless(self):
        policy, pr = waiting(20)
        policy['required_bots'] = ['thepastaclaw']
        pr['reviews'] = [r for r in pr['reviews'] if r['user'] != 'coderabbitai[bot]']
        result = evaluate(policy, pr, NOW, NOW)
        self.assertEqual(result['waived'], ['thepastaclaw'])
        self.assertEqual(result['status'], 'success')

    def test_a_self_review_written_before_the_waiver_still_counts(self):
        # Giving up on a bot changes no code, so it takes no attestation back.
        policy, pr = waiting(20)
        pr['comments'] = [dict(pr['comments'][0], created_at=ago(19), updated_at=ago(19))]
        self.assertEqual(evaluate(policy, pr, NOW, NOW)['state'], 'ready-to-merge')

    def test_an_objection_on_the_current_head_still_blocks_and_is_never_waived(self):
        policy, pr = waiting(20)
        pr['reviews'].append({'id': 9, 'user': 'coderabbitai[bot]', 'state': 'CHANGES_REQUESTED',
                              'commit_id': pr['head'], 'submitted_at': NOW, 'body': ''})
        result = evaluate(policy, pr, NOW, NOW)
        self.assertEqual(result['state'], 'waiting-author')
        self.assertIn('coderabbitai requested changes on this head; dismiss the review or push a fix', result['blockers'])

    def test_an_objection_against_an_earlier_head_does_not_block_forever(self):
        policy, pr = waiting(20)
        pr['reviews'].append({'id': 9, 'user': 'coderabbitai[bot]', 'state': 'CHANGES_REQUESTED',
                              'commit_id': 'e' * 40, 'submitted_at': '2026-09-10T00:00:00Z', 'body': ''})
        self.assertFalse(any('requested changes' in b for b in evaluate(policy, pr, NOW, NOW)['blockers']))

    def test_a_bot_is_not_asked_while_the_pull_request_owes_it_an_answer(self):
        policy, pr = waiting(7)
        pr['threads'] = [{'id': 't1', 'is_resolved': False, 'author': 'coderabbitai[bot]',
                          'created_at': ago(8), 'severities': ['🟠 Major']}]
        self.assertEqual(evaluate(policy, pr, NOW, NOW)['nudge'], [])
        pr['threads'] = []
        self.assertEqual(evaluate(policy, pr, NOW, NOW)['nudge'], ['thepastaclaw'])

    def test_asking_a_bot_to_review_is_not_mistaken_for_changed_evidence(self):
        _, pr = waiting(7)
        before = fingerprint(pr)
        pr['comments'].append({'user': 'github-actions[bot]', 'created_at': NOW, 'updated_at': NOW,
                               'body': f"<!-- pr-hygiene-nudge v1 bot=thepastaclaw sha={pr['head']} -->\n@thepastaclaw review"})
        self.assertEqual(fingerprint(pr), before)



class TelemetryReaderTests(unittest.TestCase):
    """The status page is a third party's: it may inform, never obstruct."""

    def payload(self, **live):
        base = {'schema_version': 1, 'data_as_of': NOW,
                'live': {'active': [], 'heads': {}, 'capacity': {}},
                'history': {'recent_events': [], 'daily': []}}
        base['live'].update(live)
        return base

    def state(self, payload, head='a' * 40, seen=None):
        from pr_review import telemetry
        return telemetry.head_state(payload, 'dashpay/x', 7, head, seen, NOW)

    def test_rubbish_is_simply_absent(self):
        for payload in [None, {}, {'schema_version': 2}, {'schema_version': 1, 'live': 'nonsense'}]:
            with self.subTest(payload=payload):
                self.assertIsNone(self.state(payload))

    def test_a_stale_page_is_ignored_entirely(self):
        payload = self.payload(active=[{'repo': 'dashpay/x', 'number': 7, 'sha': 'a' * 40,
                                        'status': 'running', 'heartbeat_at': NOW, 'deadline_at': ago(-1)}])
        payload['data_as_of'] = ago(48)
        self.assertIsNone(self.state(payload))

    def test_a_run_whose_heartbeat_stopped_is_not_running(self):
        entry = {'repo': 'dashpay/x', 'number': 7, 'sha': 'a' * 40, 'status': 'running',
                 'heartbeat_at': NOW, 'deadline_at': ago(-1)}
        self.assertEqual(self.state(self.payload(active=[entry])), 'running')
        self.assertIsNone(self.state(self.payload(active=[dict(entry, heartbeat_at=ago(3))])))
        self.assertIsNone(self.state(self.payload(active=[dict(entry, deadline_at=ago(1))])))

    def test_a_failure_before_this_head_appeared_belongs_to_an_earlier_push(self):
        payload = self.payload()
        payload['history']['recent_events'] = [
            {'kind': 'head.failed', 'repo': 'dashpay/x', 'number': 7, 'ts': ago(5), 'detail': 'after 2 attempt(s)'}]
        self.assertEqual(self.state(payload, seen=ago(9)), 'failed')
        self.assertIsNone(self.state(payload, seen=ago(2)))

    def test_a_queued_event_is_matched_by_its_short_commit(self):
        payload = self.payload()
        payload['history']['recent_events'] = [
            {'kind': 'head.queued', 'repo': 'dashpay/x', 'number': 7, 'ts': ago(1),
             'detail': 'aaaaaaaa trigger=new_push priority=0'}]
        self.assertEqual(self.state(payload, seen=ago(9)), 'queued')
        self.assertIsNone(self.state(payload, head='b' * 40, seen=ago(9)))

if __name__ == '__main__':
    unittest.main()


def skip(user, at, body='/skip-bots', edited=False):
    return dict(id=90, user=user, body=body, created_at=at, updated_at=ago(0) if edited else at)


class SkipBotsTests(unittest.TestCase):
    """A human deciding the bots are not coming, with their name on it."""

    def waiting_on_bots(self, **overrides):
        # Seen an hour ago: inside every window, so only a skip can move it.
        policy, pr = waiting(1, **overrides)
        pr['comments'] = [c for c in pr['comments'] if not c['body'].startswith('/self-reviewed')]
        return policy, pr

    def test_a_writer_can_skip_the_bots_for_this_head(self):
        policy, pr = self.waiting_on_bots()
        self.assertEqual(evaluate(policy, pr, NOW, NOW)['state'], 'waiting-bots')
        pr['comments'].append(skip('reviewer', ago(0.5)))
        result = evaluate(policy, pr, NOW, NOW)
        self.assertEqual(result['state'], 'waiting-self-review', 'the bots are done with; the author is next')
        self.assertEqual(result['waived'], ['thepastaclaw'])
        self.assertEqual(result['skipped_by'], 'reviewer')
        self.assertIn('Proceeded without thepastaclaw: skipped by @reviewer', result['blockers'])

    def test_the_author_may_skip_their_own_bots_and_it_says_so(self):
        # Decided: any writer, the author included. Whoever reviews next sees
        # who did — the name in the report is the safeguard.
        policy, pr = self.waiting_on_bots()
        pr['comments'].append(skip('owner', ago(0.5)))
        result = evaluate(policy, pr, NOW, NOW)
        self.assertEqual(result['skipped_by'], 'owner')
        self.assertIn('skipped by @owner', ' '.join(result['blockers']))

    def test_someone_without_write_access_cannot_skip(self):
        policy, pr = self.waiting_on_bots()
        pr['permissions']['passerby'] = 'read'
        pr['comments'].append(skip('passerby', ago(0.5)))
        self.assertEqual(evaluate(policy, pr, NOW, NOW)['state'], 'waiting-bots')

    def test_a_skip_written_before_this_head_had_a_status_does_not_carry(self):
        # Bare, like the bare attestation: it covers the head that has a status
        # by then. A skip from an earlier head must not wave a new push through.
        policy, pr = self.waiting_on_bots()
        pr['comments'].append(skip('reviewer', ago(2)))
        self.assertEqual(evaluate(policy, pr, NOW, NOW)['state'], 'waiting-bots')

    def test_a_skip_in_the_same_instant_as_the_status_does_not_carry(self):
        # Strictly after: the status is what proves the skip was written for
        # this head, and a comment in the same second proves nothing.
        policy, pr = self.waiting_on_bots()
        pr['comments'].append(skip('reviewer', pr['head_seen_at']))
        self.assertEqual(evaluate(policy, pr, NOW, NOW)['state'], 'waiting-bots')

    def test_an_edited_skip_does_not_count(self):
        policy, pr = self.waiting_on_bots()
        pr['comments'].append(skip('reviewer', ago(0.5), edited=True))
        self.assertEqual(evaluate(policy, pr, NOW, NOW)['state'], 'waiting-bots')

    def test_a_skip_works_where_no_timeouts_are_configured(self):
        policy, pr = self.waiting_on_bots()
        del policy['bot_timeouts']
        pr['comments'].append(skip('reviewer', ago(0.5)))
        self.assertEqual(evaluate(policy, pr, NOW, NOW)['waived'], ['thepastaclaw'])

    def test_a_skip_does_not_take_the_attestation_back(self):
        # Skipping the bots changes no code, exactly as a timeout waiver does
        # not: an attestation written before the skip still covers this diff.
        policy, pr = self.waiting_on_bots()
        pr['comments'].append(dict(id=3, user='owner', body='/self-reviewed', created_at=ago(0.8), updated_at=ago(0.8)))
        pr['comments'].append(skip('reviewer', ago(0.5)))
        self.assertEqual(evaluate(policy, pr, NOW, NOW)['state'], 'ready-to-merge')

    def test_a_skip_cannot_wave_away_a_bot_that_objected(self):
        # A bot that requested changes on this head, or left a thread open,
        # has reported. The answer is to dismiss the review or resolve the
        # thread, in the open — not to tell this controller to stop waiting.
        policy, pr = self.waiting_on_bots()
        pr['reviews'].append(dict(id=8, user='thepastaclaw', state='CHANGES_REQUESTED', commit_id=pr['head'],
                                  submitted_at=ago(0.9), body='no'))
        pr['comments'].append(skip('reviewer', ago(0.5)))
        result = evaluate(policy, pr, NOW, NOW)
        self.assertEqual(result['state'], 'waiting-author')
        self.assertEqual(result['waived'], [], 'an objection is not waived, so it is not reported as waived either')
        self.assertNotIn('skipped_by', result)
        self.assertIn('thepastaclaw requested changes on this head; dismiss the review or push a fix', result['blockers'])

        policy, pr = self.waiting_on_bots()
        pr['threads'] = [dict(id=9, author='coderabbitai[bot]', is_resolved=False, created_at=ago(0.9),
                              severities=['🟠 Major'])]
        pr['comments'].append(skip('reviewer', ago(0.5)))
        self.assertEqual(evaluate(policy, pr, NOW, NOW)['state'], 'waiting-author')

    def test_a_suggestion_left_open_does_not_stop_a_skip(self):
        # A suggestion holds nothing and is no report on this head, so the bot
        # that left it is still missing — and a skip proceeds without it.
        policy, pr = self.waiting_on_bots()
        pr['threads'] = [dict(id=9, author='thepastaclaw', is_resolved=False, created_at=ago(0.9),
                              severities=['🟡 Suggestion'])]
        self.assertEqual(evaluate(policy, pr, NOW, NOW)['state'], 'waiting-bots')
        pr['comments'].append(skip('reviewer', ago(0.5)))
        result = evaluate(policy, pr, NOW, NOW)
        self.assertEqual(result['waived'], ['thepastaclaw'])
        self.assertEqual(result['state'], 'waiting-self-review', 'the bots are done with; the author is next')

    def test_a_skip_by_someone_this_controller_cannot_vouch_for_is_ignored(self):
        # Unknown is not the same as read; neither may skip.
        for level in (None, 'read'):
            policy, pr = self.waiting_on_bots()
            pr['permissions']['stranger'] = level
            pr['comments'].append(skip('stranger', ago(0.5)))
            self.assertEqual(evaluate(policy, pr, NOW, NOW)['state'], 'waiting-bots', level)
        policy, pr = self.waiting_on_bots()
        pr['comments'].append(skip('coderabbitai[bot]', ago(0.5)))
        self.assertEqual(evaluate(policy, pr, NOW, NOW)['state'], 'waiting-bots', 'a bot cannot skip the bots')

    def test_the_earliest_skip_is_the_one_that_counts(self):
        policy, pr = self.waiting_on_bots()
        pr['comments'].append(skip('reviewer', ago(0.7)))
        pr['comments'].append(dict(id=91, user='owner', body='/skip-bots', created_at=ago(0.3), updated_at=ago(0.3)))
        result = evaluate(policy, pr, NOW, NOW)
        self.assertEqual(result['skipped_by'], 'reviewer')

    def test_a_skip_after_a_timeout_waiver_keeps_the_verdict(self):
        # Waived at +16h, attested at +17h, then someone posts /skip-bots at
        # +19h: the late skip must not take back the attestation.
        policy, pr = waiting(20)
        pr['comments'] = [c for c in pr['comments'] if not c['body'].startswith('/self-reviewed')]
        # The fixture's other bot reported at +18h; the attestation follows both.
        pr['comments'].append(dict(id=3, user='owner', body='/self-reviewed', created_at=ago(1.5), updated_at=ago(1.5)))
        self.assertEqual(evaluate(policy, pr, NOW, NOW)['state'], 'ready-to-merge')
        pr['comments'].append(skip('reviewer', ago(1)))
        self.assertEqual(evaluate(policy, pr, NOW, NOW)['state'], 'ready-to-merge')

    def test_only_the_bots_still_missing_are_waived(self):
        policy, pr = fixture()
        policy['bot_timeouts'] = {'nudge_after_hours': 6, 'waive_after_hours': 16}
        policy['required_bots'] = ['thepastaclaw', 'coderabbitai']
        pr['head_seen_at'] = ago(1)
        pr['reviews'] = [r for r in pr['reviews'] if 'coderabbitai' not in r['user']]
        pr['comments'] = [c for c in pr['comments'] if not c['body'].startswith('/self-reviewed')]
        pr['comments'].append(skip('reviewer', ago(0.5)))
        self.assertEqual(evaluate(policy, pr, NOW, NOW)['waived'], ['coderabbitai'], 'thepastaclaw reported; only the rabbit is waived')
