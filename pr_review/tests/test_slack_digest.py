"""The Slack poster: what is due when, who is skipped, and how it fails."""

import ast
from datetime import datetime, timezone
from http.client import IncompleteRead
import importlib.util
import io
import json
import os
from pathlib import Path
import re
import subprocess
import tempfile
import unittest
from unittest import mock
import urllib.parse

SCRIPT = Path(__file__).resolve().parents[2] / '.github/scripts/slack_digest.py'
spec = importlib.util.spec_from_file_location('slack_digest', SCRIPT)
digest = importlib.util.module_from_spec(spec)
spec.loader.exec_module(digest)

SERVICE = 'https://service.example'
TOKEN = 'xoxb-secret-token'
# 2026-12-07 is a Monday.
MONDAY_08 = datetime(2026, 12, 7, 8, 0, tzinfo=timezone.utc)
STAGES = {'stages': [
    {'stage': 'draft', 'owner': 'author', 'in_flow': False},
    {'stage': 'self-review', 'owner': 'author', 'in_flow': True},
    {'stage': 'review', 'owner': 'reviewers', 'in_flow': True},
]}


def utc(day, hour, minute=0):
    return datetime(2026, 12, day, hour, minute, tzinfo=timezone.utc)


class Fake:
    """The service and Slack, answering from tables and recording each call."""

    def __init__(self, people, tz=None, slack_errors=None):
        self.people = people
        self.tz = tz or {}
        self.slack_errors = slack_errors or {}
        self.calls = []

    def __call__(self, method, url, headers, body=None):
        self.calls.append((method, url, headers, body))
        parsed = urllib.parse.urlsplit(url)
        if url.startswith(SERVICE):
            path = parsed.path
            if path == '/api/v1/digest':
                if parsed.query == 'format=slack-blocks':
                    return 200, json.dumps(valid_team_blocks_payload()).encode()
                return 200, b'PR Hygiene team digest v1\nFix &lt;!channel&gt;\n'
            if path == '/api/v1/stages':
                return 200, json.dumps(STAGES).encode()
            login = urllib.parse.unquote(path.rsplit('/', 1)[1])
            if login not in self.people:
                return 404, b'{"error": "not here"}'
            if parsed.query == 'format=slack':
                return 200, f'PR Hygiene digest v1 for {login}\n'.encode()
            if parsed.query == 'format=slack-blocks-v2':
                return 200, json.dumps(valid_personal_v2_payload()).encode()
            return 200, json.dumps(self.people[login]).encode()
        self.assert_slack(headers)
        if parsed.path == '/api/users.info':
            user = urllib.parse.parse_qs(parsed.query)['user'][0]
            if self.tz.get(user) == 'error':
                return 200, b'{"ok": false, "error": "ratelimited"}'
            if self.tz.get(user) == 'crash':
                return 200, b'["not", "an", "object"]'
            if user not in self.tz:
                return 200, json.dumps({'ok': True, 'user': {'id': user}}).encode()
            return 200, json.dumps({'ok': True, 'user': {'id': user, 'tz_offset': self.tz[user]}}).encode()
        assert parsed.path == '/api/chat.postMessage', url
        channel = json.loads(body)['channel']
        if channel in self.slack_errors:
            return 200, json.dumps({'ok': False, 'error': self.slack_errors[channel]}).encode()
        return 200, b'{"ok": true, "ts": "1.2"}'

    @staticmethod
    def assert_slack(headers):
        assert headers['Authorization'] == 'Bearer ' + TOKEN

    def posts(self):
        return [json.loads(body) for method, url, _, body in self.calls if url.endswith('chat.postMessage')]


def person(owes=(), authored=()):
    return {'owes': [{'pr': {'key': k}} for k in owes], 'authored': [{'key': k, 'stage': s} for k, s in authored]}


class Clock(unittest.TestCase):
    """DMs go out at nine on the person's own weekday, the channel at 08 UTC."""

    def test_nine_in_the_morning_where_the_person_is(self):
        cases = [
            # (now UTC, offset seconds, due)
            (utc(7, 2), 7 * 3600, True),     # UTC+7: Monday 09:00
            (utc(7, 3), 7 * 3600, False),    # UTC+7: 10:00
            (utc(7, 8), 3600, True),         # UTC+1: Monday 09:00
            (utc(7, 9), 3600, False),
            (utc(7, 17), -8 * 3600, True),   # UTC-8: Monday 09:00
            (utc(7, 9), -8 * 3600, False),   # UTC-8: 01:00
            (utc(7, 8, 41), 3600, True),     # a run 41 minutes late is still the same hour
            (utc(7, 4), 19800, True),        # UTC+5:30: 09:30
            (utc(7, 3), 19800, False),       # UTC+5:30: 08:30
        ]
        for now, offset, due in cases:
            with self.subTest(now=now, offset=offset):
                self.assertEqual(digest.dm_due(now, offset), due)

    def test_the_weekend_is_the_persons_own_across_the_date_line(self):
        # Friday 20:00 UTC is Saturday 09:00 at UTC+13: no DM.
        self.assertFalse(digest.dm_due(utc(4, 20), 13 * 3600))
        # Sunday 20:00 UTC is Monday 09:00 at UTC+13: a DM, though UTC is on Sunday.
        self.assertTrue(digest.dm_due(utc(6, 20), 13 * 3600))
        # Friday 21:00 UTC is still Friday 09:00 at UTC-12: a DM.
        self.assertTrue(digest.dm_due(utc(4, 21), -12 * 3600))
        # Saturday 21:00 UTC is Saturday 09:00 at UTC-12: no DM.
        self.assertFalse(digest.dm_due(utc(5, 21), -12 * 3600))

    def test_an_unknown_offset_is_nine_utc_on_a_utc_weekday(self):
        self.assertTrue(digest.dm_due(utc(7, 9), None))
        self.assertFalse(digest.dm_due(utc(7, 8), None))
        self.assertFalse(digest.dm_due(utc(5, 9), None))  # Saturday

    def test_the_channel_hears_at_eight_utc_on_weekdays(self):
        self.assertTrue(digest.channel_due(utc(7, 8, 30)))
        self.assertFalse(digest.channel_due(utc(7, 9)))
        self.assertFalse(digest.channel_due(utc(5, 8)))  # Saturday
        self.assertTrue(digest.channel_due(utc(4, 8)))   # Friday


class Run(unittest.TestCase):
    def setUp(self):
        self.dir = tempfile.TemporaryDirectory()
        self.addCleanup(self.dir.cleanup)
        self.summary = Path(self.dir.name) / 'summary.md'

    def config(self, channel='C0123', users=None):
        path = Path(self.dir.name) / 'slack.json'
        path.write_text(json.dumps({'version': 1, 'channel_id': channel, 'users': users or {}}))
        return path

    def main(self, fake, argv, token=TOKEN, channel='C0123', users=None, now=MONDAY_08, blocks=False):
        env = {'GITHUB_STEP_SUMMARY': str(self.summary)}
        if blocks:
            env['PR_REVIEW_SLACK_DM_BLOCKS'] = 'true'
        if token:
            env['PR_REVIEW_SLACK_BOT_TOKEN'] = token
        out = io.StringIO()
        with mock.patch('sys.stdout', out):
            code = digest.main(['--service', SERVICE, *argv], env=env, http=fake, now=now,
                               config=self.config(channel, users))
        self.assertNotIn(TOKEN, out.getvalue())
        self.assertNotIn(TOKEN, self.summary.read_text() if self.summary.exists() else '')
        return code, out.getvalue()

    def test_without_a_token_nothing_reaches_slack_and_everything_is_previewed(self):
        fake = Fake({'alice': person(owes=['dashpay/platform#1'])})
        code, _ = self.main(fake, ['--send', '--force'], token='', users={'alice': 'U0ALICE'})
        self.assertEqual(code, 0)
        self.assertFalse([c for c in fake.calls if 'slack.com' in c[1]])
        summary = self.summary.read_text()
        self.assertIn('dry run: nothing sent', summary)
        self.assertIn('Fix &lt;!channel&gt;', summary)
        self.assertIn('PR Hygiene digest v1 for alice', summary)

    def test_a_null_channel_or_no_send_is_a_dry_run_too(self):
        for argv, channel in ((['--send', '--force'], None), (['--force'], 'C0123')):
            with self.subTest(argv=argv, channel=channel):
                fake = Fake({'alice': person(owes=['dashpay/platform#1'])})
                code, _ = self.main(fake, argv, channel=channel, users={'alice': 'U0ALICE'})
                self.assertEqual(code, 0)
                self.assertEqual(fake.posts(), [])

    def test_a_scheduled_dry_run_previews_only_what_is_due(self):
        people = {'alice': person(owes=['dashpay/platform#1'])}
        # Monday 08:00 UTC, no token: the channel is previewed; alice's DM
        # is due at 09:00 UTC, since her offset cannot be asked for.
        fake = Fake(people)
        code, _ = self.main(fake, ['--send'], token='', users={'alice': 'U0ALICE'})
        self.assertEqual(code, 0)
        self.assertFalse([c for c in fake.calls if 'slack.com' in c[1]])
        self.assertEqual([c[1] for c in fake.calls], [SERVICE + '/api/v1/digest?format=slack-blocks'])
        self.assertIn('| alice | not due |', self.summary.read_text())
        # At 10:00 nothing is due and nothing is fetched.
        fake = Fake(people)
        self.main(fake, ['--send'], token='', users={'alice': 'U0ALICE'}, now=utc(7, 10))
        self.assertEqual(fake.calls, [])

    def test_a_preview_with_a_token_times_dms_as_a_send_would(self):
        # A null channel_id makes it a dry run, but the token still reads
        # alice's offset: at UTC+1, 08:00 UTC is her 09:00.
        fake = Fake({'alice': person(owes=['dashpay/platform#1'])}, tz={'U0ALICE': 3600})
        self.main(fake, ['--send'], channel=None, users={'alice': 'U0ALICE'})
        self.assertEqual(fake.posts(), [])
        self.assertIn('| alice | previewed |', self.summary.read_text())

    def test_nobody_is_sent_an_empty_digest(self):
        people = {
            'owes': person(owes=['dashpay/platform#1']),
            'ownmove': person(authored=[('dashpay/platform#2', 'self-review')]),
            'waiting': person(authored=[('dashpay/platform#3', 'review'), ('dashpay/platform#4', 'draft')]),
            'empty': person(),
        }
        users = {login: 'U0' + login.upper() for login in [*people, 'absent']}
        fake = Fake(people)
        code, _ = self.main(fake, ['--send', '--force'], users=users)
        self.assertEqual(code, 0)
        sent = [p['channel'] for p in fake.posts()]
        self.assertEqual(sent, ['C0123', 'U0OWES', 'U0OWNMOVE'])
        summary = self.summary.read_text()
        for login in ('waiting', 'empty', 'absent'):
            self.assertIn(f'| {login} | skipped: nothing owed or waiting |', summary)

    def test_one_slack_failure_is_reported_and_the_others_still_go(self):
        people = {login: person(owes=['dashpay/platform#1']) for login in ('alice', 'bob', 'carol')}
        users = {'alice': 'U0ALICE', 'bob': 'U0BOB', 'carol': 'U0CAROL'}
        fake = Fake(people, slack_errors={'U0BOB': 'cannot_dm_bot'})
        code, out = self.main(fake, ['--send', '--force'], users=users)
        self.assertEqual(code, 1)
        self.assertEqual([p['channel'] for p in fake.posts()], ['C0123', 'U0ALICE', 'U0BOB', 'U0CAROL'])
        self.assertIn('| bob | FAILED: Slack chat.postMessage: cannot_dm_bot |', self.summary.read_text())
        self.assertIn('| carol | sent |', self.summary.read_text())
        self.assertIn('::error::Slack digest failed for: bob', out)

    def test_scheduled_personal_blocks_keep_the_mapped_destination_and_delivery_flags(self):
        v2 = valid_personal_v2_payload()

        class Service(Fake):
            def __call__(self, method, url, headers, body=None):
                if url.endswith('/people/alice?format=slack-blocks-v2') or url.endswith('/people/bob?format=slack-blocks-v2'):
                    self.calls.append((method, url, headers, body))
                    return 200, json.dumps({
                        **v2,
                        'channel': 'CWRONG',
                        'parse': 'full',
                    }).encode()
                return super().__call__(method, url, headers, body)

        fake = Service(
            {'alice': person(owes=['p#1']), 'bob': person(authored=[('p#2', 'self-review')])},
            tz={'U0ALICE': 3600, 'U0BOB': 3600},
        )
        code, _ = self.main(
            fake,
            ['--send'],
            users={'alice': 'U0ALICE', 'bob': 'U0BOB', 'optedout': None},
            blocks=True,
        )
        self.assertEqual(code, 0)
        team, dm_alice, dm_bob = fake.posts()
        self.assertIn('blocks', team)
        self.assertTrue(all(b['type'] != 'divider' for b in team['blocks']))
        self.assertEqual(team['channel'], 'C0123')
        self.assertEqual(team['parse'], 'none')
        for dm, expected_channel in ((dm_alice, 'U0ALICE'), (dm_bob, 'U0BOB')):
            self.assertEqual(dm['channel'], expected_channel)
            self.assertEqual(dm['parse'], 'none')
            self.assertIs(dm['link_names'], False)
            self.assertIs(dm['unfurl_links'], False)
            self.assertIs(dm['unfurl_media'], False)
            self.assertEqual(dm['blocks'][0]['type'], 'table')
            self.assertEqual([c['text'] for c in dm['blocks'][0]['rows'][0]], ['Your PRs', 'Now', 'Change'])
            self.assertEqual(dm['blocks'][1]['type'], 'context')
            self.assertTrue(all(b['type'] != 'divider' for b in dm['blocks']))
            self.assertEqual(dm['text'], v2['text'])
        urls = [c[1] for c in fake.calls]
        self.assertIn(SERVICE + '/api/v1/people/alice?format=slack-blocks-v2', urls)
        self.assertIn(SERVICE + '/api/v1/people/bob?format=slack-blocks-v2', urls)
        self.assertFalse(any(u.endswith('?format=slack-blocks') and '/people/' in u for u in urls))

    def test_scheduled_channel_sends_team_blocks_even_when_personal_dm_blocks_is_off(self):
        for raw_val in (None, 'false'):
            with self.subTest(raw_val=raw_val):
                fake = Fake({'alice': person(owes=['p#1'])}, tz={'U0ALICE': 3600})
                env = {'GITHUB_STEP_SUMMARY': str(self.summary), 'PR_REVIEW_SLACK_BOT_TOKEN': TOKEN}
                if raw_val is not None:
                    env['PR_REVIEW_SLACK_DM_BLOCKS'] = raw_val
                out = io.StringIO()
                with mock.patch('sys.stdout', out):
                    code = digest.main(
                        ['--service', SERVICE, '--send'],
                        env=env,
                        http=fake,
                        now=MONDAY_08,
                        config=self.config('C0123', {'alice': 'U0ALICE'}),
                    )
                self.assertEqual(code, 0)
                team, dm = fake.posts()
                self.assertEqual(team['channel'], 'C0123')
                self.assertIn('blocks', team)
                self.assertTrue(all(b['type'] != 'divider' for b in team['blocks']))
                self.assertEqual(sum(b['type'] == 'table' for b in team['blocks']), 1)
                self.assertEqual(dm['channel'], 'U0ALICE')
                self.assertNotIn('blocks', dm)
                urls = [c[1] for c in fake.calls]
                self.assertIn(SERVICE + '/api/v1/people/alice?format=slack', urls)
                self.assertNotIn(SERVICE + '/api/v1/people/alice?format=slack-blocks-v2', urls)

    def test_channel_mixed_versions_definitive_block_rejection_and_ambiguous_errors(self):
        for error in ('old service', 'history 500', 'blocks timeout', 'blocks incomplete read',
                      'blocks 503 legacy down', 'blocks timeout legacy down',
                      'invalid_blocks', 'invalid_blocks_format', 'msg_blocks_too_long',
                      'timeout', 'slack incomplete read', 'ratelimited',
                      'malformed digest', 'missing table', 'service 404'):
            with self.subTest(error=error):
                class ChannelMixed(Fake):
                    def __call__(self, method, url, headers, body=None):
                        if url == SERVICE + '/api/v1/digest?format=slack-blocks':
                            self.calls.append((method, url, headers, body))
                            if error == 'old service':
                                return 400, b'unknown format'
                            if error == 'history 500':
                                return 500, b'{"error": "corrupt prior snapshot"}'
                            if error in ('blocks timeout', 'blocks timeout legacy down'):
                                raise TimeoutError()
                            if error == 'blocks incomplete read':
                                raise IncompleteRead(b'{"text":')
                            if error == 'blocks 503 legacy down':
                                return 503, b''
                            if error == 'service 404':
                                return 404, b'not found'
                            if error == 'malformed digest':
                                return 200, b'{}'
                            if error == 'missing table':
                                return 200, b'{"text":"accessible","blocks":[{"type":"section","text":{"type":"mrkdwn","text":"hi"}}]}'
                            return 200, json.dumps(valid_team_blocks_payload()).encode()
                        if url == SERVICE + '/api/v1/digest?format=slack':
                            if error == 'blocks 503 legacy down':
                                self.calls.append((method, url, headers, body))
                                return 503, b''
                            if error == 'blocks timeout legacy down':
                                self.calls.append((method, url, headers, body))
                                raise TimeoutError()
                            return super().__call__(method, url, headers, body)
                        if url.endswith('/chat.postMessage') and 'blocks' in json.loads(body):
                            self.calls.append((method, url, headers, body))
                            if error == 'timeout':
                                raise TimeoutError()
                            if error == 'slack incomplete read':
                                raise IncompleteRead(b'{"ok":')
                            return 200, json.dumps({'ok': False, 'error': error}).encode()
                        return super().__call__(method, url, headers, body)
                fake = ChannelMixed({})
                self.summary.write_text('')
                code, out = self.main(fake, ['--send'], users={}, blocks=False)
                posts = fake.posts()
                legacy_gets = [c for c in fake.calls if c[1] == SERVICE + '/api/v1/digest?format=slack']
                legacy_fallback_ok = ('old service', 'history 500', 'blocks timeout', 'blocks incomplete read')
                if error in (*legacy_fallback_ok, 'invalid_blocks', 'invalid_blocks_format', 'msg_blocks_too_long'):
                    self.assertEqual(code, 0)
                    self.assertNotIn('blocks', posts[-1])
                    self.assertEqual(len(posts), 1 if error in legacy_fallback_ok else 2)
                    self.assertEqual(len(legacy_gets), int(error in legacy_fallback_ok))
                    self.assertIn('::warning::channel:', out)
                    self.assertIn('sent (text fallback:', out)
                    if error == 'history 500':
                        self.assertIn('HTTP 500', out)
                    elif error == 'blocks timeout':
                        self.assertIn('TimeoutError', out)
                    elif error == 'blocks incomplete read':
                        self.assertIn('IncompleteRead', out)
                else:
                    self.assertEqual(code, 1)
                    self.assertEqual(len(posts), int(error in ('timeout', 'slack incomplete read', 'ratelimited')))
                    self.assertEqual(len(legacy_gets), int(error in ('blocks 503 legacy down', 'blocks timeout legacy down')))
                    summary = self.summary.read_text()
                    if error == 'blocks 503 legacy down':
                        self.assertIn('slack-blocks with HTTP 503', summary)
                        self.assertIn('fallback failed', summary)
                        self.assertIn('format=slack with HTTP 503', summary)
                    elif error == 'blocks timeout legacy down':
                        self.assertIn('the service could not be reached: TimeoutError', summary)
                        self.assertIn('fallback failed (the service could not be reached: TimeoutError)', summary)
                    elif error == 'slack incomplete read':
                        self.assertIn('Slack chat.postMessage could not be reached: IncompleteRead', summary)

    def test_channel_enforces_team_blocks_character_limits_before_sending(self):
        def make_payload(
            *,
            text='fallback',
            header='Delivery since yesterday',
            section='*5* merged',
            context_text='footer',
            container_title=None,
            child_sections=(),
            extra_sections=(),
            table_cell='Open on board',
        ):
            blocks = [
                {'type': 'header', 'text': {'type': 'plain_text', 'text': header}},
                {'type': 'section', 'expand': True, 'text': {'type': 'mrkdwn', 'verbatim': True, 'text': section}},
                *[
                    {'type': 'section', 'expand': True, 'text': {'type': 'mrkdwn', 'verbatim': True, 'text': s}}
                    for s in extra_sections
                ],
                {
                    'type': 'table',
                    'column_settings': [{'is_wrapped': True}, {'align': 'right'}, {'align': 'right'}],
                    'rows': [
                        [{'type': 'raw_text', 'text': 'Team queue'}, {'type': 'raw_text', 'text': 'Now'}, {'type': 'raw_text', 'text': 'Change'}],
                        [{'type': 'raw_text', 'text': table_cell}, {'type': 'raw_text', 'text': '10'}, {'type': 'raw_text', 'text': '+1'}],
                        [{'type': 'raw_text', 'text': 'Awaiting review'}, {'type': 'raw_text', 'text': '3'}, {'type': 'raw_text', 'text': '+1'}],
                        [{'type': 'raw_text', 'text': 'Overdue PRs'}, {'type': 'raw_text', 'text': '1'}, {'type': 'raw_text', 'text': '0'}],
                    ],
                },
            ]
            if container_title is not None:
                blocks.append({
                    'type': 'container',
                    'width': 'standard',
                    'is_collapsible': True,
                    'default_collapsed': True,
                    'title': {'type': 'plain_text', 'text': container_title},
                    'child_blocks': [
                        {'type': 'section', 'expand': True, 'text': {'type': 'mrkdwn', 'verbatim': True, 'text': c}}
                        for c in child_sections
                    ],
                })
            blocks.append({
                'type': 'context',
                'elements': [{'type': 'mrkdwn', 'verbatim': True, 'text': context_text}],
            })
            return {'text': text, 'blocks': blocks}

        def total_40k_payload(delta):
            # Build a payload where fallback + header + sections + table + container (title + children) + context
            # lands at exactly 40,000 + delta visible chars while every individual block stays within its own limit.
            base = make_payload(
                text='f' * 3000,
                header='h' * 100,
                section='s' * 3000,
                extra_sections=['e' * 3000 for _ in range(9)],
                table_cell='t' * 500,
                container_title='c' * 100,
                child_sections=['n' * 3000, 'n' * 2000],
                context_text='x',
            )
            # Count exact visible chars (producer block_chars + fallback text) with 1-char placeholder context_text.
            def visible(b):
                n = 0
                if isinstance(b.get('title'), dict):
                    n += len(b['title']['text'])
                if isinstance(b.get('text'), dict):
                    n += len(b['text']['text'])
                for row in b.get('rows', ()):
                    for cell in row:
                        n += len(cell['text'])
                for el in b.get('elements', ()):
                    n += len(el['text'])
                for child in b.get('child_blocks', ()):
                    n += visible(child)
                return n
            current = len(base['text']) + sum(visible(b) for b in base['blocks'])
            needed = 40000 + delta - (current - 1)
            self.assertGreater(needed, 0)
            self.assertLessEqual(needed, 3000)
            base['blocks'][-1]['elements'][0]['text'] = 'x' * needed
            return base

        valid_cases = (
            ('section_3000', make_payload(section='a' * 3000)),
            ('header_150', make_payload(header='h' * 150)),
            ('container_150_child_3000', make_payload(container_title='c' * 150, child_sections=['k' * 3000])),
            ('context_3000', make_payload(context_text='x' * 3000)),
            ('total_40000', total_40k_payload(0)),
        )
        invalid_cases = (
            ('section_3001', make_payload(section='a' * 3001)),
            ('child_section_3001', make_payload(container_title='1 PR became late', child_sections=['k' * 3001])),
            ('header_151', make_payload(header='h' * 151)),
            ('container_title_151', make_payload(container_title='c' * 151, child_sections=['ok'])),
            ('context_3001', make_payload(context_text='x' * 3001)),
            ('total_40001', total_40k_payload(1)),
        )

        for name, body_obj in valid_cases:
            with self.subTest(valid=name):
                class ValidSvc(Fake):
                    def __call__(self, method, url, headers, body=None, obj=body_obj):
                        if url == SERVICE + '/api/v1/digest?format=slack-blocks':
                            self.calls.append((method, url, headers, body))
                            return 200, json.dumps(obj).encode()
                        return super().__call__(method, url, headers, body)
                fake = ValidSvc({})
                code, _ = self.main(fake, ['--send'], users={}, blocks=False)
                self.assertEqual(code, 0, name)
                self.assertEqual(len(fake.posts()), 1, name)
                self.assertIn('blocks', fake.posts()[0], name)
                self.assertNotIn(SERVICE + '/api/v1/digest?format=slack', [c[1] for c in fake.calls], name)

        for name, body_obj in invalid_cases:
            with self.subTest(invalid=name):
                class InvalidSvc(Fake):
                    def __call__(self, method, url, headers, body=None, obj=body_obj):
                        if url == SERVICE + '/api/v1/digest?format=slack-blocks':
                            self.calls.append((method, url, headers, body))
                            return 200, json.dumps(obj).encode()
                        return super().__call__(method, url, headers, body)
                fake = InvalidSvc({})
                code, _ = self.main(fake, ['--send'], users={}, blocks=False)
                self.assertEqual(code, 1, f'{name} must fail pre-send')
                self.assertEqual(fake.posts(), [], f'{name} must produce zero Slack writes')
                self.assertNotIn(
                    SERVICE + '/api/v1/digest?format=slack',
                    [c[1] for c in fake.calls],
                    f'{name} must produce zero legacy fetches',
                )

    def test_mixed_versions_and_definitive_block_rejections_allow_one_text_fallback(self):
        v2 = valid_personal_v2_payload()
        for error in (
            'old service', 'history 500', 'blocks timeout', 'blocks incomplete read',
            'blocks 503 legacy down', 'blocks timeout legacy down',
            'invalid_blocks', 'invalid_blocks_format', 'msg_blocks_too_long',
            'timeout', 'slack incomplete read', 'ratelimited', 'slack http 500',
            'unparseable json', 'malformed digest', 'bad qualifying type', 'invalid divider',
            'wrong table', 'text over 3900', 'service 404',
        ):
            with self.subTest(error=error):
                class Mixed(Fake):
                    def __call__(self, method, url, headers, body=None):
                        if '/people/' in url and url.endswith('?format=slack-blocks-v2'):
                            self.calls.append((method, url, headers, body))
                            if error == 'old service':
                                return 400, b'unknown format'
                            if error == 'history 500':
                                return 500, b'{"error": "corrupt prior snapshot"}'
                            if error in ('blocks timeout', 'blocks timeout legacy down'):
                                raise TimeoutError()
                            if error == 'blocks incomplete read':
                                raise IncompleteRead(b'{"text":')
                            if error == 'blocks 503 legacy down':
                                return 503, b''
                            if error == 'service 404':
                                return 404, b'not found'
                            if error == 'unparseable json':
                                return 200, b'{"text":'
                            if error == 'malformed digest':
                                return 200, b'{}'
                            if error == 'bad qualifying type':
                                bad = json.loads(json.dumps(v2))
                                bad['has_qualifying_work'] = 'false'
                                return 200, json.dumps(bad).encode()
                            if error == 'invalid divider':
                                bad = json.loads(json.dumps(v2))
                                bad['blocks'].append({'type': 'divider'})
                                return 200, json.dumps(bad).encode()
                            if error == 'wrong table':
                                bad = json.loads(json.dumps(v2))
                                bad['blocks'][0]['rows'][0][0]['text'] = 'Team queue'
                                return 200, json.dumps(bad).encode()
                            if error == 'text over 3900':
                                bad = json.loads(json.dumps(v2))
                                bad['text'] = 'x' * 3901
                                return 200, json.dumps(bad).encode()
                            return 200, json.dumps(v2).encode()
                        if '/people/' in url and url.endswith('?format=slack'):
                            if error == 'blocks 503 legacy down':
                                self.calls.append((method, url, headers, body))
                                return 503, b''
                            if error == 'blocks timeout legacy down':
                                self.calls.append((method, url, headers, body))
                                raise TimeoutError()
                            return super().__call__(method, url, headers, body)
                        if url.endswith('/chat.postMessage'):
                            sent = json.loads(body)
                            if 'blocks' in sent and sent['text'] == v2['text']:
                                self.calls.append((method, url, headers, body))
                                if error == 'timeout':
                                    raise TimeoutError()
                                if error == 'slack incomplete read':
                                    raise IncompleteRead(b'{"ok":')
                                if error == 'slack http 500':
                                    return 500, b'{"ok": false, "error": "invalid_blocks"}'
                                return 200, json.dumps({'ok': False, 'error': error}).encode()
                        return super().__call__(method, url, headers, body)

                fake = Mixed({'alice': person()})
                self.summary.write_text('')
                code, out = self.main(
                    fake,
                    ['--send', '--only', 'alice'],
                    users={'alice': 'U0ALICE'},
                    channel=None,
                    blocks=True,
                )
                team, *dm = fake.posts()
                self.assertIn('blocks', team)
                self.assertEqual(team['channel'], 'U0ALICE')
                legacy_gets = [c for c in fake.calls if c[1] == SERVICE + '/api/v1/people/alice?format=slack']
                legacy_fallback_ok = ('old service', 'history 500', 'blocks timeout', 'blocks incomplete read')
                if error in (*legacy_fallback_ok, 'invalid_blocks', 'invalid_blocks_format', 'msg_blocks_too_long'):
                    self.assertEqual(code, 0)
                    self.assertNotIn('blocks', dm[-1])
                    self.assertEqual(len(dm), 1 if error in legacy_fallback_ok else 2)
                    self.assertEqual(len(legacy_gets), int(error in legacy_fallback_ok))
                    self.assertIn('::warning::alice:', out)
                    self.assertIn('sent (text fallback:', out)
                    if error == 'old service':
                        self.assertIn('slack-blocks-v2 (HTTP 400)', out)
                    elif error == 'history 500':
                        self.assertIn('HTTP 500', out)
                    elif error == 'blocks timeout':
                        self.assertIn('TimeoutError', out)
                    elif error == 'blocks incomplete read':
                        self.assertIn('IncompleteRead', out)
                else:
                    self.assertEqual(code, 1)
                    self.assertEqual(len(dm), int(error in ('timeout', 'slack incomplete read', 'ratelimited', 'slack http 500')))
                    self.assertEqual(len(legacy_gets), int(error in ('blocks 503 legacy down', 'blocks timeout legacy down')))
                    summary = self.summary.read_text()
                    if error == 'blocks 503 legacy down':
                        self.assertIn('slack-blocks-v2 with HTTP 503', summary)
                        self.assertIn('fallback failed', summary)
                        self.assertIn('format=slack with HTTP 503', summary)
                    elif error == 'blocks timeout legacy down':
                        self.assertIn(
                            '| alice | FAILED: the service could not be reached: TimeoutError; '
                            'fallback failed (the service could not be reached: TimeoutError) |',
                            summary,
                        )
                    elif error == 'unparseable json':
                        self.assertIn('malformed JSON', summary)
                    elif error == 'slack incomplete read':
                        self.assertIn('Slack chat.postMessage could not be reached: IncompleteRead', summary)

    def test_a_service_outage_fails_the_run_loudly(self):
        def down(method, url, headers, body=None):
            if url.startswith(SERVICE):
                return 503, b'{"error": "no snapshot yet"}'
            return 200, b'{"ok": true}'
        code, out = self.main(down, ['--send', '--force'], users={'alice': 'U0ALICE'})
        self.assertEqual(code, 1)
        self.assertIn(
            '| channel | FAILED: the service answered /api/v1/digest?format=slack-blocks with HTTP 503; '
            'fallback failed (the service answered /api/v1/digest?format=slack with HTTP 503) |',
            self.summary.read_text(),
        )
        self.assertIn('channel, alice', out)

    def test_a_service_outage_with_personal_blocks_enabled_preserves_both_errors(self):
        def down(method, url, headers, body=None):
            if url.endswith('/api/v1/people/alice?format=slack-blocks-v2') or url.endswith('/api/v1/people/alice?format=slack'):
                return 503, b'{"error": "no snapshot yet"}'
            if url == SERVICE + '/api/v1/stages':
                return 200, json.dumps(STAGES).encode()
            if url == SERVICE + '/api/v1/people/alice':
                return 200, json.dumps(person(owes=['dashpay/platform#1'])).encode()
            if url == SERVICE + '/api/v1/digest?format=slack-blocks':
                return 200, json.dumps(valid_team_blocks_payload()).encode()
            return 200, b'{"ok": true}'
        code, out = self.main(down, ['--send', '--force'], users={'alice': 'U0ALICE'}, blocks=True)
        self.assertEqual(code, 1)
        self.assertIn(
            '| alice | FAILED: the service answered /api/v1/people/alice?format=slack-blocks-v2 with HTTP 503; '
            'fallback failed (the service answered /api/v1/people/alice?format=slack with HTTP 503) |',
            self.summary.read_text(),
        )
        self.assertIn('alice', out)

    def test_scheduled_v2_skips_stale_queued_with_no_qualifying_work_and_preserves_compat_and_pilot(self):
        v2 = valid_personal_v2_payload()

        class V2Eligibility(Fake):
            def __call__(self, method, url, headers, body=None):
                if url == SERVICE + '/api/v1/people/stalequeued?format=slack-blocks-v2':
                    self.calls.append((method, url, headers, body))
                    return 200, json.dumps({**v2, 'has_qualifying_work': False}).encode()
                if url == SERVICE + '/api/v1/people/alice?format=slack-blocks-v2':
                    self.calls.append((method, url, headers, body))
                    return 200, json.dumps({**v2, 'has_qualifying_work': True}).encode()
                if url == SERVICE + '/api/v1/people/oldv2?format=slack-blocks-v2':
                    self.calls.append((method, url, headers, body))
                    # Older v2 service without explicit eligibility omits has_qualifying_work.
                    return 200, json.dumps(v2).encode()
                return super().__call__(method, url, headers, body)

        people = {
            'alice': person(owes=['dashpay/platform#1']),
            'idle': person(),
            'oldv2': person(authored=[('dashpay/platform#2', 'queued')]),
            'stalequeued': person(authored=[('dashpay/platform#3', 'queued')]),
        }
        users = {
            'alice': 'U0ALICE',
            'idle': 'U0IDLE',
            'oldv2': 'U0OLDV2',
            'stalequeued': 'U0STALEQUEUED',
        }
        tz = {uid: 3600 for uid in users.values()}
        fake = V2Eligibility(people, tz=tz)
        code, _ = self.main(fake, ['--send'], users=users, blocks=True)
        self.assertEqual(code, 0)
        posts = fake.posts()
        # Channel + alice (positive control) + oldv2 (back-compat); zero posts for stalequeued or idle.
        self.assertEqual([p['channel'] for p in posts], ['C0123', 'U0ALICE', 'U0OLDV2'])
        for dm in posts[1:]:
            self.assertNotIn('has_qualifying_work', dm)
        summary = self.summary.read_text()
        self.assertIn('| stalequeued | skipped: nothing owed or waiting |', summary)
        self.assertIn('| idle | skipped: nothing owed or waiting |', summary)
        self.assertIn('| alice | sent |', summary)
        self.assertIn('| oldv2 | sent |', summary)
        # Idle users never fetch ?format=slack-blocks-v2 (no extra scheduler-wide work).
        urls = [c[1] for c in fake.calls]
        self.assertNotIn(SERVICE + '/api/v1/people/idle?format=slack-blocks-v2', urls)

        # Scheduled dry run also skips stalequeued without previewing an empty digest.
        dry_fake = V2Eligibility(people, tz=tz)
        self.summary.write_text('')
        code, _ = self.main(dry_fake, [], users=users, blocks=True)
        self.assertEqual(code, 0)
        self.assertEqual(dry_fake.posts(), [])
        dry_summary = self.summary.read_text()
        self.assertIn('| stalequeued | skipped: nothing owed or waiting |', dry_summary)
        self.assertNotIn('### stalequeued', dry_summary)
        self.assertIn('### alice', dry_summary)

        # Manual --only stalequeued still delivers even when has_qualifying_work is False.
        only_fake = V2Eligibility(people, tz=tz)
        self.summary.write_text('')
        code, _ = self.main(
            only_fake,
            ['--send', '--only', 'stalequeued'],
            users=users,
            channel=None,
            blocks=True,
        )
        self.assertEqual(code, 0)
        self.assertEqual([p['channel'] for p in only_fake.posts()], ['U0STALEQUEUED', 'U0STALEQUEUED'])
        self.assertNotIn('has_qualifying_work', only_fake.posts()[1])

        # Manual --personal-blocks-pilot still delivers when has_qualifying_work is False.
        pilot_posts = []

        def pilot_http(method, url, headers, body=None):
            if url == SERVICE + '/api/v1/people/shumkov?format=slack-blocks-v2':
                return 200, json.dumps({**v2, 'has_qualifying_work': False}).encode()
            if url.endswith('/chat.postMessage'):
                sent = json.loads(body)
                pilot_posts.append(sent)
                return 200, json.dumps({
                    'ok': True,
                    'channel': 'DSHUMKOV1',
                    'ts': '1700000000.000100',
                    'message': {'blocks': sent['blocks']},
                }).encode()
            raise AssertionError(f'unexpected URL {url}')

        artifact = Path(self.dir.name) / 'pilot-v2.json'
        out = io.StringIO()
        with mock.patch('sys.stdout', out):
            code = digest.main(
                ['--service', SERVICE, '--personal-blocks-pilot', '--send', '--pilot-artifact', str(artifact)],
                env={'GITHUB_STEP_SUMMARY': str(self.summary), 'PR_REVIEW_SLACK_BOT_TOKEN': TOKEN},
                http=pilot_http,
                now=MONDAY_08,
                config=self.config(None, {'shumkov': 'U8S925N3E'}),
            )
        self.assertEqual(code, 0, out.getvalue())
        self.assertEqual(len(pilot_posts), 1)
        self.assertNotIn('has_qualifying_work', pilot_posts[0])

    def test_each_message_is_sent_inert(self):
        fake = Fake({'alice': person(owes=['dashpay/platform#1'])})
        self.main(fake, ['--send', '--force'], users={'alice': 'U0ALICE'})
        for post in fake.posts():
            self.assertEqual(post['parse'], 'none')
            self.assertIs(post['link_names'], False)
            self.assertIs(post['unfurl_links'], False)
            self.assertIs(post['unfurl_media'], False)
        self.assertEqual(fake.posts()[0]['text'], valid_team_blocks_payload()['text'])

    def test_on_the_hour_only_what_is_due_goes(self):
        people = {login: person(owes=['dashpay/platform#1']) for login in ('alice', 'bob', 'carol')}
        users = {'alice': 'U0ALICE', 'bob': 'U0BOB', 'carol': 'U0CAROL'}
        # Monday 08:00 UTC: the channel; alice at UTC+1 is at 09:00, bob at
        # UTC-8 is at midnight, and carol's offset cannot be read (09:00 UTC).
        fake = Fake(people, tz={'U0ALICE': 3600, 'U0BOB': -8 * 3600})
        code, _ = self.main(fake, ['--send'], users=users)
        self.assertEqual(code, 0)
        self.assertEqual([p['channel'] for p in fake.posts()], ['C0123', 'U0ALICE'])
        # An hour later carol's fallback hour comes; the channel is done.
        fake = Fake(people, tz={'U0ALICE': 3600, 'U0BOB': -8 * 3600})
        self.main(fake, ['--send'], users=users, now=utc(7, 9))
        self.assertEqual([p['channel'] for p in fake.posts()], ['U0CAROL'])

    def test_a_long_digest_is_cut_at_a_line_within_slacks_limit(self):
        text = ''.join(f'{i}. dashpay/platform#{i} a title\n' for i in range(400))
        link = SERVICE + '/#/people/alice'
        cut = digest.fit(text, link)
        self.assertLessEqual(len(cut), digest.MAX_TEXT)
        self.assertTrue(cut.endswith(f'...cut short; the rest is on the dashboard: {link}\n'))
        body = cut.rsplit('...cut short', 1)[0]
        self.assertTrue(text.startswith(body) and body.endswith('a title\n'))
        self.assertEqual(digest.fit('short\n', link), 'short\n')
        # One line longer than the limit is cut inside it, not dropped whole.
        cut = digest.fit('x' * 5000, link)
        self.assertLessEqual(len(cut), digest.MAX_TEXT)
        self.assertTrue(cut.startswith('x' * 3000))

    def test_a_long_dm_points_at_the_persons_page(self):
        class Long(Fake):
            def __call__(self, method, url, headers, body=None):
                if url.endswith('?format=slack'):
                    self.calls.append((method, url, headers, body))
                    return 200, ('line\n' * 2000).encode()
                return super().__call__(method, url, headers, body)
        fake = Long({'alice': person(owes=['dashpay/platform#1'])})
        self.main(fake, ['--send', '--force'], users={'alice': 'U0ALICE'})
        self.assertTrue(fake.posts()[1]['text'].endswith(f'dashboard: {SERVICE}/#/people/alice\n'))

    def test_an_unreadable_offset_fails_that_dm_instead_of_guessing_the_hour(self):
        # 09:00 UTC on a Monday: the fallback hour. A call that fails must
        # not send then, or someone east of UTC could get a second DM today.
        people = {login: person(owes=['dashpay/platform#1']) for login in ('alice', 'bob', 'carol')}
        users = {'alice': 'U0ALICE', 'bob': 'U0BOB', 'carol': 'U0CAROL'}
        fake = Fake(people, tz={'U0ALICE': 'error', 'U0BOB': 'crash'})
        code, _ = self.main(fake, ['--send'], users=users, now=utc(7, 9))
        self.assertEqual(code, 1)
        self.assertEqual([p['channel'] for p in fake.posts()], ['U0CAROL'])
        summary = self.summary.read_text()
        self.assertIn('| alice | FAILED: Slack users.info: ratelimited |', summary)
        self.assertIn('| bob | FAILED: Slack users.info: HTTP 200 |', summary)

    def test_an_unexpected_error_is_one_failed_row_not_a_lost_run(self):
        class Broken(Fake):
            def __call__(self, method, url, headers, body=None):
                if '/people/bob' in url:
                    raise RuntimeError('https://service.example/secret-looking-body')
                return super().__call__(method, url, headers, body)
        people = {login: person(owes=['dashpay/platform#1']) for login in ('alice', 'bob', 'carol')}
        fake = Broken(people)
        code, _ = self.main(fake, ['--send', '--force'],
                            users={'alice': 'U0ALICE', 'bob': 'U0BOB', 'carol': 'U0CAROL'})
        self.assertEqual(code, 1)
        self.assertEqual([p['channel'] for p in fake.posts()], ['C0123', 'U0ALICE', 'U0CAROL'])
        summary = self.summary.read_text()
        self.assertIn('| bob | FAILED: RuntimeError |', summary)
        self.assertNotIn('secret-looking-body', summary)

    def test_a_preview_cannot_close_its_code_fence(self):
        self.assertEqual(digest.fence('a ```` b'), '`````')
        self.assertEqual(digest.fence('plain'), '```')

    def test_a_test_send_reaches_only_that_person_never_the_channel(self):
        """Previewing in Slack must not post to the team channel or to anyone else."""
        people = {'alice': person(owes=['dashpay/platform#1']), 'bob': person(owes=['dashpay/platform#2'])}
        fake = Fake(people)
        code, _ = self.main(fake, ['--send', '--only', 'alice'], users={'alice': 'U0ALICE', 'bob': 'U0BOB'},
                            now=utc(5, 15))  # a Saturday afternoon: nothing is due by the clock
        self.assertEqual(code, 0)
        posts = fake.posts()
        self.assertEqual([p['channel'] for p in posts], ['U0ALICE', 'U0ALICE'])
        self.assertIn('Delivery since yesterday', posts[0]['text'])
        self.assertIn('blocks', posts[0])
        self.assertIn('digest v1 for alice', posts[1]['text'])

    def test_a_test_send_works_before_the_channel_is_configured(self):
        fake = Fake({'alice': person()})
        code, _ = self.main(fake, ['--send', '--only', 'alice'], channel=None, users={'alice': 'U0ALICE'})
        self.assertEqual(code, 0)
        # Even with nothing owed, a test send shows the person what they would get.
        self.assertEqual([p['channel'] for p in fake.posts()], ['U0ALICE', 'U0ALICE'])

    def test_a_test_send_to_someone_without_a_slack_id_is_refused(self):
        fake = Fake({'alice': person(owes=['dashpay/platform#1'])})
        with self.assertRaises(SystemExit):
            self.main(fake, ['--send', '--only', 'carol'], users={'alice': 'U0ALICE'})
        self.assertEqual(fake.posts(), [])

    def test_a_malformed_slack_mapping_stops_the_run_before_sending(self):
        for channel, users in (('#general', {}), ('C0123', {'alice': '<!channel>'}),
                               ('C0123', {'../x': 'U0X'})):
            with self.subTest(channel=channel, users=users):
                with self.assertRaises(ValueError):
                    digest.load_config(self.config(channel, users))

    def test_the_real_mapping_loads(self):
        channel, users = digest.load_config()
        self.assertTrue(channel is None or digest.CHANNEL_ID.fullmatch(channel))
        self.assertTrue(users)


def valid_team_blocks_payload():
    return {
        'text': '*Delivery since yesterday*\nFix &lt;!channel&gt;\n\n*Team queue*\nOpen on board: 10 (+1)\n\n*Where to help today*\nPlatform review queue grew from 2 to 3 PRs.\n<https://service.example/#/?stage=review|Open review queue →>',
        'blocks': [
            {'type': 'header', 'text': {'type': 'plain_text', 'text': 'Delivery since yesterday'}},
            {'type': 'section', 'expand': True, 'text': {'type': 'mrkdwn', 'verbatim': True, 'text': '*5* merged'}},
            {
                'type': 'table',
                'column_settings': [{'is_wrapped': True}, {'align': 'right'}, {'align': 'right'}],
                'rows': [
                    [{'type': 'raw_text', 'text': 'Team queue'}, {'type': 'raw_text', 'text': 'Now'}, {'type': 'raw_text', 'text': 'Change'}],
                    [{'type': 'raw_text', 'text': 'Open on board'}, {'type': 'raw_text', 'text': '10'}, {'type': 'raw_text', 'text': '+1'}],
                    [{'type': 'raw_text', 'text': 'Awaiting review'}, {'type': 'raw_text', 'text': '3'}, {'type': 'raw_text', 'text': '+1'}],
                    [{'type': 'raw_text', 'text': 'Overdue PRs'}, {'type': 'raw_text', 'text': '1'}, {'type': 'raw_text', 'text': '0'}],
                ],
            },
            {'type': 'section', 'expand': True, 'text': {'type': 'mrkdwn', 'verbatim': True, 'text': '*Where to help today*\nPlatform review queue grew from 2 to 3 PRs.'}},
            {'type': 'context', 'elements': [{'type': 'mrkdwn', 'verbatim': True, 'text': '<https://service.example/#/?stage=review|Open review queue →>'}]},
        ],
    }


class TeamBlocksPilot(unittest.TestCase):
    def setUp(self):
        self.dir = tempfile.TemporaryDirectory()
        self.addCleanup(self.dir.cleanup)
        self.summary = Path(self.dir.name) / 'summary.md'

    def config(self, channel='C0123', users=None):
        path = Path(self.dir.name) / 'slack.json'
        path.write_text(json.dumps({'version': 1, 'channel_id': channel, 'users': users or {}}))
        return path

    def run_pilot(self, fake, argv=(), token=TOKEN, channel='C0123', users=None, now=utc(5, 15)):
        users = {'shumkov': 'U8S925N3E', 'alice': 'U0ALICE'} if users is None else users
        artifact = Path(self.dir.name) / 'pilot.json'
        env = {'GITHUB_STEP_SUMMARY': str(self.summary)}
        if token:
            env['PR_REVIEW_SLACK_BOT_TOKEN'] = token
        out = io.StringIO()
        with mock.patch('sys.stdout', out):
            code = digest.main(
                ['--service', SERVICE, '--team-blocks-pilot', '--pilot-artifact', str(artifact), *argv],
                env=env,
                http=fake,
                now=now,
                config=self.config(channel, users),
            )
        self.assertNotIn(TOKEN, out.getvalue())
        self.assertNotIn(TOKEN, self.summary.read_text() if self.summary.exists() else '')
        if artifact.exists():
            self.assertNotIn(TOKEN, artifact.read_text())
        return code, out.getvalue(), artifact

    def test_pilot_sends_only_one_team_blocks_dm_to_shumkov_and_writes_non_secret_artifact(self):
        payload = valid_team_blocks_payload()

        class PilotService(Fake):
            def __call__(self, method, url, headers, body=None):
                self.calls.append((method, url, headers, body))
                if url == SERVICE + '/api/v1/digest?format=slack-blocks':
                    return 200, json.dumps({**payload, 'channel': 'CWRONG', 'parse': 'full'}).encode()
                if url.endswith('/chat.postMessage'):
                    self.assert_slack(headers)
                    sent = json.loads(body)
                    return 200, json.dumps({
                        'ok': True,
                        'channel': 'D8S925DM',
                        'ts': '1734337000.000100',
                        'warning': 'clean\nwarning',
                        'response_metadata': {'warnings': ['w1\x07', 42]},
                        'message': {'blocks': sent['blocks']},
                    }).encode()
                raise AssertionError(f'unexpected call in pilot mode: {method} {url}')

        fake = PilotService({'shumkov': person(owes=['p#1']), 'alice': person(owes=['p#2'])})
        code, _, artifact = self.run_pilot(fake, ['--send'])
        self.assertEqual(code, 0)
        posts = fake.posts()
        self.assertEqual(len(posts), 1)
        self.assertEqual(posts[0]['channel'], 'U8S925N3E')
        self.assertEqual(posts[0]['parse'], 'none')
        self.assertEqual(posts[0]['blocks'], payload['blocks'])
        data = json.loads(artifact.read_text())
        self.assertTrue(data['sent'])
        self.assertEqual(data['recipient_login'], 'shumkov')
        self.assertEqual(data['payload'], posts[0])
        self.assertEqual(data['receipt'], {
            'ok': True,
            'channel': 'D8S925DM',
            'ts': '1734337000.000100',
            'warning': 'clean warning',
            'response_warnings': ['w1'],
            'confirmed_blocks': True,
        })
        self.assertIsNone(data['error'])

    def test_pilot_dry_run_writes_preview_artifact_without_touching_slack(self):
        payload = valid_team_blocks_payload()

        def svc(method, url, headers, body=None):
            self.assertEqual(url, SERVICE + '/api/v1/digest?format=slack-blocks')
            return 200, json.dumps(payload).encode()

        code, _, artifact = self.run_pilot(svc, [], token='', channel=None)
        self.assertEqual(code, 0)
        data = json.loads(artifact.read_text())
        self.assertFalse(data['sent'])
        self.assertIsNone(data['receipt'])
        self.assertIsNone(data['error'])
        self.assertEqual(data['payload']['channel'], 'U8S925N3E')

    def test_pilot_rejects_conflicting_flags_and_missing_token_on_send(self):
        for bad_argv in (['--force'], ['--only', 'alice']):
            with self.subTest(bad_argv=bad_argv):
                fake = Fake({})
                with self.assertRaises(SystemExit):
                    self.run_pilot(fake, bad_argv)
                self.assertEqual(fake.posts(), [])

        # Missing shumkov mapping is refused before any HTTP call.
        fake = Fake({})
        with self.assertRaises(SystemExit):
            self.run_pilot(fake, ['--send'], users={'alice': 'U0ALICE'})
        self.assertEqual(fake.calls, [])

        # --send without token must fail (exit 1), never silently dry-run.
        fake = Fake({})
        code, _, artifact = self.run_pilot(fake, ['--send'], token='')
        self.assertEqual(code, 1)
        self.assertEqual(fake.calls, [])
        data = json.loads(artifact.read_text())
        self.assertFalse(data['sent'])
        self.assertIn('PR_REVIEW_SLACK_BOT_TOKEN', data['error'])

        # Team missing-token diagnostic must still create a new parent directory and write error JSON.
        nested_team_artifact = Path(self.dir.name) / 'new-team-dir' / 'pilot.json'
        fake_nested = Fake({})
        out_nested = io.StringIO()
        with mock.patch('sys.stdout', out_nested):
            code_nested = digest.main(
                ['--service', SERVICE, '--team-blocks-pilot', '--pilot-artifact', str(nested_team_artifact), '--send'],
                env={'GITHUB_STEP_SUMMARY': str(self.summary)},
                http=fake_nested,
                now=utc(5, 15),
                config=self.config('C0123', {'shumkov': 'U8S925N3E', 'alice': 'U0ALICE'}),
            )
        self.assertEqual(code_nested, 1)
        self.assertEqual(fake_nested.calls, [])
        self.assertTrue(nested_team_artifact.exists(), 'team missing-token diagnostic must create missing parent dir')
        nested_data = json.loads(nested_team_artifact.read_text())
        self.assertFalse(nested_data['sent'])
        self.assertIn('PR_REVIEW_SLACK_BOT_TOKEN', nested_data['error'])

    def test_pilot_never_falls_back_or_sends_twice_on_errors_or_stripped_blocks(self):
        payload = valid_team_blocks_payload()
        cases = (
            'service_400',
            'service_500',
            'service_timeout',
            'service_incomplete_read',
            'missing_table',
            'invalid_blocks',
            'timeout',
            'ratelimited',
            'http_500',
            'stripped_blocks',
            'non_dm_channel',
        )
        for case in cases:
            with self.subTest(case=case):
                calls = []

                def transport(method, url, headers, body=None):
                    calls.append((method, url, body))
                    if url == SERVICE + '/api/v1/digest?format=slack-blocks':
                        if case == 'service_400':
                            return 400, b'unknown format'
                        if case == 'service_500':
                            return 500, b'{"error": "corrupt history"}'
                        if case == 'service_timeout':
                            raise TimeoutError()
                        if case == 'service_incomplete_read':
                            raise IncompleteRead(b'{"text":')
                        if case == 'missing_table':
                            bad = {'text': 'hi', 'blocks': [{'type': 'section', 'text': {'type': 'mrkdwn', 'text': 'hi'}}]}
                            return 200, json.dumps(bad).encode()
                        return 200, json.dumps(payload).encode()
                    if url.endswith('/chat.postMessage'):
                        if case == 'invalid_blocks':
                            return 200, b'{"ok": false, "error": "invalid_blocks"}'
                        if case == 'timeout':
                            raise TimeoutError()
                        if case == 'ratelimited':
                            return 200, b'{"ok": false, "error": "ratelimited"}'
                        if case == 'http_500':
                            return 500, b'internal error'
                        if case == 'stripped_blocks':
                            return 200, b'{"ok": true, "channel": "D8S925DM", "ts": "1.2", "message": {"blocks": []}}'
                        if case == 'non_dm_channel':
                            return 200, json.dumps({
                                'ok': True, 'channel': 'C0123', 'ts': '1.2',
                                'message': {'blocks': payload['blocks']},
                            }).encode()
                    raise AssertionError(f'unexpected fallback or call in {case}: {method} {url}')

                code, _, artifact = self.run_pilot(transport, ['--send'])
                self.assertEqual(code, 1)
                slack_posts = [c for c in calls if c[1].endswith('/chat.postMessage')]
                expected_posts = 0 if case in ('service_400', 'service_500', 'service_timeout', 'service_incomplete_read', 'missing_table') else 1
                self.assertEqual(len(slack_posts), expected_posts, f'{case}: must never retry or resend')
                self.assertNotIn(SERVICE + '/api/v1/digest?format=slack', [c[1] for c in calls])
                data = json.loads(artifact.read_text())
                self.assertFalse(data['sent'])
                self.assertTrue(data['error'] and data['error'].startswith('FAILED:'))
                self.assertNotIn('AssertionError', data['error'])

    def test_pilot_artifact_write_error_warns_without_hiding_successful_send(self):
        payload = valid_team_blocks_payload()
        posts = []

        def transport(method, url, headers, body=None):
            if url == SERVICE + '/api/v1/digest?format=slack-blocks':
                return 200, json.dumps(payload).encode()
            sent = json.loads(body)
            posts.append(sent)
            return 200, json.dumps({
                'ok': True, 'channel': 'D8S925DM', 'ts': '1734337000.000100',
                'message': {'blocks': sent['blocks']},
            }).encode()

        # Pre-send artifact write failure aborts BEFORE calling Slack.
        with mock.patch.object(digest, 'write_pilot_artifact', side_effect=OSError('disk full')):
            code, out, _ = self.run_pilot(transport, ['--send'])
        self.assertEqual(code, 1)
        self.assertEqual(posts, [])

        # Post-send artifact write failure never retries Slack, keeps pre-send payload on disk,
        # logs sanitized receipt in summary, and exits non-zero to surface evidence loss.
        real_write = digest.write_pilot_artifact
        calls = [0]

        def fail_second_write(path, art):
            calls[0] += 1
            if calls[0] == 1:
                return real_write(path, art)
            raise OSError('disk full')

        with mock.patch.object(digest, 'write_pilot_artifact', side_effect=fail_second_write):
            code, out, artifact = self.run_pilot(transport, ['--send'])
        self.assertEqual(code, 1)
        self.assertEqual(len(posts), 1, 'must never repeat a sent message')
        self.assertTrue(artifact.exists(), 'pre-send exact payload must remain intact')
        saved = json.loads(artifact.read_text())
        self.assertEqual(saved['payload'], posts[0])
        summary = self.summary.read_text()
        self.assertIn('1734337000.000100', summary)
        self.assertIn('D8S925DM', summary)
        self.assertIn('artifact write failed', summary.lower())

    def test_pilot_sanitizes_multiline_slack_error_in_artifact(self):
        payload = valid_team_blocks_payload()

        def transport(method, url, headers, body=None):
            if url == SERVICE + '/api/v1/digest?format=slack-blocks':
                return 200, json.dumps(payload).encode()
            return 200, json.dumps({
                'ok': False,
                'error': 'weird upstream\nmultiline diagnostic with secret-ish body',
            }).encode()

        code, _, artifact = self.run_pilot(transport, ['--send'])
        self.assertEqual(code, 1)
        data = json.loads(artifact.read_text())
        self.assertNotIn('\n', data['error'])
        self.assertNotIn('multiline diagnostic', data['error'])

    def test_pilot_accepted_incomplete_receipt_warns_do_not_resend_with_and_without_write_error(self):
        payload = valid_team_blocks_payload()
        cases = (
            (
                'stripped_blocks',
                {'ok': True, 'channel': 'D8S925DM', 'ts': '1734337000.000200', 'message': {'blocks': []}},
                'D8S925DM',
                '1734337000.000200',
                'confirmed_blocks=False',
            ),
            (
                'non_dm_channel',
                {'ok': True, 'channel': 'C0123', 'ts': '1734337000.000201', 'message': {'blocks': payload['blocks']}},
                'C0123',
                '1734337000.000201',
                'confirmed_blocks=True',
            ),
            (
                'missing_ts',
                {'ok': True, 'channel': 'D8S925DM', 'message': {'blocks': payload['blocks']}},
                'D8S925DM',
                'ts=None',
                'confirmed_blocks=True',
            ),
        )
        real_write = digest.write_pilot_artifact
        for case, slack_answer, exp_channel, exp_ts, exp_blocks in cases:
            for fail_final_write in (False, True):
                with self.subTest(case=case, fail_final_write=fail_final_write):
                    posts = []

                    def transport(method, url, headers, body=None, ans=slack_answer):
                        if url == SERVICE + '/api/v1/digest?format=slack-blocks':
                            return 200, json.dumps(payload).encode()
                        sent = json.loads(body)
                        posts.append(sent)
                        return 200, json.dumps(ans).encode()

                    self.summary.write_text('')
                    if fail_final_write:
                        calls = [0]

                        def fail_second(path, art):
                            calls[0] += 1
                            if calls[0] == 1:
                                return real_write(path, art)
                            raise OSError('disk full')

                        with mock.patch.object(digest, 'write_pilot_artifact', side_effect=fail_second):
                            code, _, artifact = self.run_pilot(transport, ['--send'])
                    else:
                        code, _, artifact = self.run_pilot(transport, ['--send'])

                    self.assertEqual(code, 1)
                    self.assertEqual(len(posts), 1, 'must never retry an accepted Slack post')
                    self.assertTrue(artifact.exists())
                    saved = json.loads(artifact.read_text())
                    self.assertEqual(saved['payload'], posts[0])
                    self.assertFalse(saved['sent'])

                    summary = self.summary.read_text()
                    self.assertIn(exp_channel, summary)
                    self.assertIn(exp_ts, summary)
                    self.assertIn(exp_blocks, summary)
                    self.assertEqual(summary.lower().count('do not resend'), 1, summary)
                    if fail_final_write:
                        self.assertIn('artifact write failed', summary.lower())
                    else:
                        self.assertIn('do not resend', saved['error'].lower())
                        self.assertIn(exp_channel, saved['error'])
                        self.assertIn(exp_blocks, saved['error'])


def valid_personal_v2_payload():
    return {
        'text': (
            '*Your PRs*\n'
            'Open on board: 4 (+1)\n'
            'Awaiting review: 1 (0)\n'
            'Overdue PRs: 1 (+1)\n'
            'Changes since yesterday morning · 3 of your PRs merged.\n\n'
            '*Best next action*\n'
            'Review <https://github.com/dashpay/tenderdash/pull/1705|tenderdash#1705> · pass witnesses\n'
            'First open layer of stack #1693 · waiting 14h. You or lklimek can approve.\n\n'
            '<https://service.example/#/people/shumkov|Open your page →>\n'
        ),
        'blocks': [
            {
                'type': 'table',
                'column_settings': [{'is_wrapped': True}, {'align': 'right'}, {'align': 'right'}],
                'rows': [
                    [{'type': 'raw_text', 'text': 'Your PRs'}, {'type': 'raw_text', 'text': 'Now'}, {'type': 'raw_text', 'text': 'Change'}],
                    [{'type': 'raw_text', 'text': 'Open on board'}, {'type': 'raw_text', 'text': '4'}, {'type': 'raw_text', 'text': '+1'}],
                    [{'type': 'raw_text', 'text': 'Awaiting review'}, {'type': 'raw_text', 'text': '1'}, {'type': 'raw_text', 'text': '0'}],
                    [{'type': 'raw_text', 'text': 'Overdue PRs'}, {'type': 'raw_text', 'text': '1'}, {'type': 'raw_text', 'text': '+1'}],
                ],
            },
            {
                'type': 'context',
                'elements': [{'type': 'mrkdwn', 'verbatim': True, 'text': 'Changes since yesterday morning · 3 of your PRs merged.'}],
            },
            {
                'type': 'section',
                'expand': True,
                'text': {'type': 'mrkdwn', 'verbatim': True, 'text': '*Best next action*\nReview <https://github.com/dashpay/tenderdash/pull/1705|tenderdash#1705> · pass witnesses'},
            },
            {
                'type': 'context',
                'elements': [{'type': 'mrkdwn', 'verbatim': True, 'text': 'First open layer of stack #1693 · waiting 14h. You or lklimek can approve.'}],
            },
            {
                'type': 'section',
                'expand': True,
                'text': {'type': 'mrkdwn', 'verbatim': True, 'text': '<https://service.example/#/people/shumkov|Open your page →>'},
            },
        ],
    }


class PersonalBlocksPilot(unittest.TestCase):
    def setUp(self):
        self.dir = tempfile.TemporaryDirectory()
        self.addCleanup(self.dir.cleanup)
        self.summary = Path(self.dir.name) / 'summary.md'
        self._artifact_seq = 0

    def config(self, channel='C0123', users=None):
        path = Path(self.dir.name) / 'slack.json'
        path.write_text(json.dumps({'version': 1, 'channel_id': channel, 'users': users or {}}))
        return path

    def run_pilot(
        self,
        fake,
        argv=(),
        token=TOKEN,
        channel='C0123',
        users=None,
        now=utc(5, 15),
        service=SERVICE,
        with_artifact=True,
        artifact_path=None,
    ):
        users = {'shumkov': 'U8S925N3E', 'alice': 'U0ALICE'} if users is None else users
        if artifact_path is None:
            self._artifact_seq += 1
            artifact = Path(self.dir.name) / f'personal-pilot-{self._artifact_seq}.json'
        else:
            artifact = Path(artifact_path)
        env = {'GITHUB_STEP_SUMMARY': str(self.summary)}
        if token:
            env['PR_REVIEW_SLACK_BOT_TOKEN'] = token
        cli = ['--service', service, '--personal-blocks-pilot']
        if with_artifact:
            cli += ['--pilot-artifact', str(artifact)]
        cli += list(argv)
        out = io.StringIO()
        with mock.patch('sys.stdout', out):
            code = digest.main(
                cli,
                env=env,
                http=fake,
                now=now,
                config=self.config(channel, users),
            )
        if token:
            self.assertNotIn(token, out.getvalue())
            self.assertNotIn(token, self.summary.read_text() if self.summary.exists() else '')
            if artifact.exists():
                self.assertNotIn(token, artifact.read_text())
        return code, out.getvalue(), artifact

    def test_personal_pilot_sends_single_dm_to_shumkov_ignores_unrelated_config_and_redacts_secrets(self):
        payload = valid_personal_v2_payload()

        class PilotService(Fake):
            def __call__(self, method, url, headers, body=None):
                self.calls.append((method, url, headers, body))
                if url.endswith('/api/v1/people/shumkov?format=slack-blocks-v2'):
                    return 200, json.dumps({**payload, 'channel': 'CWRONG', 'parse': 'full'}).encode()
                if url.endswith('/chat.postMessage'):
                    self.assert_slack(headers)
                    sent = json.loads(body)
                    return 200, json.dumps({
                        'ok': True,
                        'channel': 'D8S925DM',
                        'ts': '1734400000.000100',
                        'warning': f'echo {TOKEN} warning\nline2',
                        'response_metadata': {'warnings': [f'tok={TOKEN}']},
                        'message': {'blocks': sent['blocks']},
                    }).encode()
                raise AssertionError(f'unexpected call in personal pilot: {method} {url}')

        fake = PilotService({})
        # Invalid channel_id and invalid unrelated login must not break personal pilot;
        # use a plain service origin so endpoint concatenation targets the exact path.
        code, _, artifact = self.run_pilot(
            fake,
            ['--send'],
            channel='#bad-channel',
            users={'shumkov': 'U8S925N3E', '../bad': 'NOT_A_UID'},
            service=SERVICE,
        )
        self.assertEqual(code, 0)
        self.assertEqual(
            [c[1] for c in fake.calls],
            [SERVICE + '/api/v1/people/shumkov?format=slack-blocks-v2', 'https://slack.com/api/chat.postMessage'],
        )
        posts = fake.posts()
        self.assertEqual(len(posts), 1)
        self.assertEqual(posts[0]['channel'], 'U8S925N3E')
        self.assertEqual(posts[0]['parse'], 'none')
        self.assertEqual(posts[0]['blocks'], payload['blocks'])
        data = json.loads(artifact.read_text())
        self.assertEqual(data['mode'], 'personal-blocks-pilot')
        self.assertEqual(data['service'], 'https://service.example')
        self.assertTrue(data['sent'])
        self.assertEqual(data['recipient_login'], 'shumkov')
        self.assertEqual(data['payload'], posts[0])
        self.assertEqual(data['receipt']['channel'], 'D8S925DM')
        self.assertTrue(data['receipt']['confirmed_blocks'])
        self.assertIn('[REDACTED]', data['receipt']['warning'])
        self.assertIn('[REDACTED]', data['receipt']['response_warnings'][0])

        # Re-running direct live send against the same artifact refuses without contacting
        # service or Slack and preserves the confirmed receipt byte-for-byte.
        receipt_bytes = artifact.read_text()
        dup_calls = []

        def forbid_dup(method, url, headers, body=None):
            dup_calls.append((method, url))
            raise AssertionError('direct repeat must not call service or Slack')

        code_dup, _, _ = self.run_pilot(
            forbid_dup,
            ['--send'],
            artifact_path=artifact,
        )
        self.assertEqual(code_dup, 1)
        self.assertEqual(dup_calls, [])
        self.assertEqual(artifact.read_text(), receipt_bytes)

    def test_personal_pilot_rejects_unsupported_service_base_and_sanitizes_urls(self):
        # sanitize_service_url strips credentials, query, fragment, secrets, and invalid ports.
        self.assertEqual(
            digest.sanitize_service_url(f'https://user:{TOKEN}@service.example:8443/base/?secret={TOKEN}#frag', TOKEN),
            'https://service.example:8443/base',
        )
        self.assertEqual(digest.sanitize_service_url('https://service.example:badport'), '<invalid-service-url>')

        for bad_service in (
            'https://service.example?mode=preview',
            'https://service.example#frag',
            f'https://user:{TOKEN}@service.example',
            'https://service.example:badport',
            'ftp://service.example',
        ):
            with self.subTest(bad_service=bad_service):
                fake = Fake({})
                with self.assertRaises(SystemExit):
                    self.run_pilot(fake, ['--send'], service=bad_service)
                self.assertEqual(fake.calls, [], f'{bad_service} must be rejected before any HTTP call')

    def test_personal_pilot_rejects_raw_malformed_channel_over_64_chars_and_live_reruns(self):
        payload = valid_personal_v2_payload()
        calls = []

        def malformed_raw_channel_transport(method, url, headers, body=None):
            calls.append((method, url))
            if url == SERVICE + '/api/v1/people/shumkov?format=slack-blocks-v2':
                return 200, json.dumps(payload).encode()
            return 200, json.dumps({
                'ok': True,
                'channel': 'D' + ('A' * 63) + '!',
                'ts': '1734400000.000777',
                'message': {'blocks': payload['blocks']},
            }).encode()

        self.summary.write_text('')
        code, _, artifact = self.run_pilot(malformed_raw_channel_transport, ['--send'])
        self.assertEqual(code, 1)
        self.assertEqual(
            calls,
            [
                ('GET', SERVICE + '/api/v1/people/shumkov?format=slack-blocks-v2'),
                ('POST', 'https://slack.com/api/chat.postMessage'),
            ],
        )
        data = json.loads(artifact.read_text())
        self.assertFalse(data['sent'])
        self.assertIn('do not resend', data['error'].lower())
        self.assertIn('do not resend', self.summary.read_text().lower())

        # Live rerun (run_attempt > 1) must refuse before contacting service or Slack.
        rerun_calls = []

        def fail_if_called(method, url, headers, body=None):
            rerun_calls.append((method, url))
            raise AssertionError('must not contact service or Slack on live rerun')

        self.summary.write_text('')
        code, _, artifact = self.run_pilot(fail_if_called, ['--send', '--run-attempt', '2'])
        self.assertEqual(code, 1)
        self.assertEqual(rerun_calls, [])
        data = json.loads(artifact.read_text())
        self.assertFalse(data['sent'])
        self.assertIn('run_attempt=2', data['error'])
        self.assertIn('do not resend', data['error'].lower())

    def test_personal_pilot_dry_run_writes_preview_artifact_without_slack(self):
        payload = valid_personal_v2_payload()

        def svc(method, url, headers, body=None):
            self.assertEqual(url, SERVICE + '/api/v1/people/shumkov?format=slack-blocks-v2')
            return 200, json.dumps(payload).encode()

        code, _, artifact = self.run_pilot(svc, [], token='', channel=None)
        self.assertEqual(code, 0)
        data = json.loads(artifact.read_text())
        self.assertEqual(data['mode'], 'personal-blocks-pilot')
        self.assertFalse(data['sent'])
        self.assertIsNone(data['receipt'])
        self.assertIsNone(data['error'])
        self.assertEqual(data['payload']['channel'], 'U8S925N3E')

    def test_personal_pilot_rejects_conflicting_flags_missing_token_and_missing_artifact_on_send(self):
        for bad_argv in (['--force'], ['--only', 'alice'], ['--team-blocks-pilot']):
            with self.subTest(bad_argv=bad_argv):
                fake = Fake({})
                with self.assertRaises(SystemExit):
                    self.run_pilot(fake, bad_argv)
                self.assertEqual(fake.posts(), [])

        # Missing shumkov mapping is refused before any HTTP call.
        fake = Fake({})
        with self.assertRaises(SystemExit):
            self.run_pilot(fake, ['--send'], users={'alice': 'U0ALICE', 'shumkov': None})
        self.assertEqual(fake.calls, [])

        # --send without --pilot-artifact must fail before touching service or Slack.
        fake = Fake({})
        code, out, _ = self.run_pilot(fake, ['--send'], with_artifact=False)
        self.assertEqual(code, 1)
        self.assertEqual(fake.calls, [])
        self.assertIn('--pilot-artifact', out)

        # --send without token fails exit 1 and writes error artifact.
        fake = Fake({})
        code, _, artifact = self.run_pilot(fake, ['--send'], token='')
        self.assertEqual(code, 1)
        self.assertEqual(fake.calls, [])
        data = json.loads(artifact.read_text())
        self.assertFalse(data['sent'])
        self.assertIn('PR_REVIEW_SLACK_BOT_TOKEN', data['error'])

    def test_personal_pilot_pre_send_validation_rejects_contract_violations(self):
        def make_bad(kind):
            p = valid_personal_v2_payload()
            if kind == 'text_over_3900':
                p['text'] = 'x' * 3901
            elif kind == 'top_divider':
                p['blocks'].append({'type': 'divider'})
            elif kind == 'nested_divider':
                p['blocks'].append({
                    'type': 'container',
                    'width': 'standard',
                    'title': {'type': 'plain_text', 'text': '1 more review'},
                    'is_collapsible': True,
                    'default_collapsed': True,
                    'child_blocks': [{'type': 'divider'}],
                })
            elif kind == 'first_not_table':
                p['blocks'].insert(0, {'type': 'section', 'text': {'type': 'mrkdwn', 'text': 'Greeting'}})
            elif kind == 'second_not_context':
                p['blocks'][1] = {'type': 'section', 'text': {'type': 'mrkdwn', 'text': 'Not context'}}
            elif kind == 'wrong_table_header':
                p['blocks'][0]['rows'][0][0]['text'] = 'Team queue'
            elif kind == 'legacy_table_labels':
                p['blocks'][0]['rows'][0][0]['text'] = 'Personal queue'
                p['blocks'][0]['rows'][1][0]['text'] = 'Reviews you owe'
                p['blocks'][0]['rows'][2][0]['text'] = 'Your move'
                p['blocks'][0]['rows'][3][0]['text'] = 'Waiting on others'
            elif kind == 'over_50_blocks':
                p['blocks'].extend(
                    {'type': 'section', 'text': {'type': 'mrkdwn', 'text': f'row {i}'}}
                    for i in range(50)
                )
            elif kind == 'over_10_children':
                p['blocks'].append({
                    'type': 'container',
                    'width': 'standard',
                    'title': {'type': 'plain_text', 'text': '11 more reviews'},
                    'is_collapsible': True,
                    'default_collapsed': True,
                    'child_blocks': [
                        {'type': 'section', 'text': {'type': 'mrkdwn', 'text': f'c {i}'}}
                        for i in range(11)
                    ],
                })
            elif kind == 'section_over_3000':
                p['blocks'][2]['text']['text'] = 'a' * 3001
            return p

        for kind in (
            'text_over_3900',
            'top_divider',
            'nested_divider',
            'first_not_table',
            'second_not_context',
            'wrong_table_header',
            'legacy_table_labels',
            'over_50_blocks',
            'over_10_children',
            'section_over_3000',
        ):
            with self.subTest(kind=kind):
                bad = make_bad(kind)
                calls = []

                def transport(method, url, headers, body=None, obj=bad):
                    calls.append((method, url))
                    return 200, json.dumps(obj).encode()

                code, _, artifact = self.run_pilot(transport, ['--send'])
                self.assertEqual(code, 1)
                self.assertEqual(len(calls), 1, f'{kind} must never call Slack or fallback')
                data = json.loads(artifact.read_text())
                self.assertFalse(data['sent'])
                self.assertTrue(data['error'].startswith('FAILED:'))

    def test_personal_pilot_never_falls_back_or_resends_and_preserves_evidence(self):
        payload = valid_personal_v2_payload()
        for case in (
            'service_400',
            'service_500',
            'service_timeout',
            'service_incomplete_read',
            'invalid_blocks',
            'timeout',
            'slack_incomplete_read',
            'ratelimited',
            'http_500',
            'stripped_blocks',
            'non_dm_channel',
            'missing_ts',
        ):
            with self.subTest(case=case):
                calls = []

                def transport(method, url, headers, body=None, c=case):
                    calls.append((method, url))
                    if url == SERVICE + '/api/v1/people/shumkov?format=slack-blocks-v2':
                        if c == 'service_400':
                            return 400, b'unknown format'
                        if c == 'service_500':
                            return 500, b'internal'
                        if c == 'service_timeout':
                            raise TimeoutError()
                        if c == 'service_incomplete_read':
                            raise IncompleteRead(b'{')
                        return 200, json.dumps(payload).encode()
                    if url.endswith('/chat.postMessage'):
                        if c == 'invalid_blocks':
                            return 200, b'{"ok": false, "error": "invalid_blocks"}'
                        if c == 'timeout':
                            raise TimeoutError()
                        if c == 'slack_incomplete_read':
                            raise IncompleteRead(b'{')
                        if c == 'ratelimited':
                            return 200, b'{"ok": false, "error": "ratelimited"}'
                        if c == 'http_500':
                            return 500, b'oops'
                        if c == 'stripped_blocks':
                            return 200, b'{"ok": true, "channel": "D8S925DM", "ts": "1.2", "message": {"blocks": []}}'
                        if c == 'non_dm_channel':
                            return 200, json.dumps({
                                'ok': True, 'channel': 'C0123', 'ts': '1.2',
                                'message': {'blocks': payload['blocks']},
                            }).encode()
                        if c == 'missing_ts':
                            return 200, json.dumps({
                                'ok': True, 'channel': 'D8S925DM',
                                'message': {'blocks': payload['blocks']},
                            }).encode()
                    raise AssertionError(f'unexpected fallback/call in {c}: {method} {url}')

                self.summary.write_text('')
                code, _, artifact = self.run_pilot(transport, ['--send'])
                self.assertEqual(code, 1)
                expected_calls = [('GET', SERVICE + '/api/v1/people/shumkov?format=slack-blocks-v2')]
                if not case.startswith('service_'):
                    expected_calls.append(('POST', 'https://slack.com/api/chat.postMessage'))
                self.assertEqual(calls, expected_calls, f'{case}: unexpected request sequence')
                data = json.loads(artifact.read_text())
                self.assertFalse(data['sent'])
                if case in ('stripped_blocks', 'non_dm_channel', 'missing_ts', 'timeout', 'slack_incomplete_read', 'ratelimited', 'http_500'):
                    self.assertIn('do not resend', data['error'].lower())
                    self.assertIn('do not resend', self.summary.read_text().lower())
                    self.assertIsNotNone(data['payload'])

        # Pre-send artifact write failure aborts BEFORE calling Slack.
        pre_posts = []

        def pre_fail_transport(method, url, headers, body=None):
            if url == SERVICE + '/api/v1/people/shumkov?format=slack-blocks-v2':
                return 200, json.dumps(payload).encode()
            pre_posts.append(json.loads(body))
            return 200, b'{"ok": true}'

        with mock.patch.object(digest, 'write_pilot_artifact', side_effect=OSError('disk full')):
            code, _, _ = self.run_pilot(pre_fail_transport, ['--send'])
        self.assertEqual(code, 1)
        self.assertEqual(pre_posts, [], 'pre-send artifact failure must abort before calling Slack')

        # Post-send write failure preserves pre-send payload, never resends, warns do not resend.
        real_write = digest.write_pilot_artifact
        writes = [0]
        posts = []

        def fail_second_write(path, art):
            writes[0] += 1
            if writes[0] == 1:
                return real_write(path, art)
            raise OSError('disk full')

        def ok_transport(method, url, headers, body=None):
            if url == SERVICE + '/api/v1/people/shumkov?format=slack-blocks-v2':
                return 200, json.dumps(payload).encode()
            sent = json.loads(body)
            posts.append(sent)
            return 200, json.dumps({
                'ok': True, 'channel': 'D8S925DM', 'ts': '1734400000.000500',
                'message': {'blocks': sent['blocks']},
            }).encode()

        self.summary.write_text('')
        with mock.patch.object(digest, 'write_pilot_artifact', side_effect=fail_second_write):
            code, _, artifact = self.run_pilot(ok_transport, ['--send'])
        self.assertEqual(code, 1)
        self.assertEqual(len(posts), 1)
        self.assertEqual(json.loads(artifact.read_text())['payload'], posts[0])
        summary_text = self.summary.read_text()
        self.assertIn('1734400000.000500', summary_text)
        self.assertIn('do not resend', summary_text.lower())

    def test_workflow_concurrency_separates_rejected_pilots_and_live_reruns_from_valid_queues(self):
        workflow_path = Path(__file__).resolve().parents[2] / '.github/workflows/slack-digest.yml'
        workflow_text = workflow_path.read_text()
        # Extract the workflow-level concurrency group expression.
        lines = workflow_text.splitlines()
        group_expr_lines = []
        in_concurrency = False
        in_group = False
        for line in lines:
            if line.startswith('concurrency:'):
                in_concurrency = True
                continue
            if in_concurrency and line and not line.startswith(' '):
                break
            if in_concurrency and line.strip().startswith('group:'):
                in_group = True
                after = line.split('group:', 1)[1].strip()
                if after and after != '>-':
                    group_expr_lines.append(after)
                continue
            if in_group:
                if line.startswith('  ') and not line.startswith('    ') and ':' in line:
                    break
                group_expr_lines.append(line.strip())
        expr = ' '.join(group_expr_lines)
        self.assertTrue(expr.startswith('${{') and expr.endswith('}}'), expr)
        inner = expr[3:-2].strip()

        # Verify the admission guard rejects conflicting pilots and live personal reruns
        # into a run-scoped group rather than valid pilot/scheduled groups.
        self.assertIn("slack-digest-rejected-", inner)
        self.assertIn("github.run_attempt != '1'", inner)
        self.assertIn("inputs.team_blocks_pilot && inputs.personal_blocks_pilot", inner)
        self.assertIn("'slack-digest-personal-pilot'", inner)
        self.assertIn("'slack-digest-pilot'", inner)
        self.assertIn("'slack-digest'", inner)

        # Evaluate the GitHub Actions expression using Actions' case-insensitive
        # string equality (`==` / `!=`) semantics via AST (no raw eval).
        def _actions_eq(left, right):
            if isinstance(left, str) and isinstance(right, str):
                return left.lower() == right.lower()
            return left == right

        def _eval_ast(node, env):
            if isinstance(node, ast.Expression):
                return _eval_ast(node.body, env)
            if isinstance(node, ast.Constant):
                return node.value
            if isinstance(node, ast.Name):
                return env[node.id]
            if isinstance(node, ast.Attribute):
                return getattr(_eval_ast(node.value, env), node.attr)
            if isinstance(node, ast.UnaryOp) and isinstance(node.op, ast.Not):
                return not _eval_ast(node.operand, env)
            if isinstance(node, ast.BoolOp):
                if isinstance(node.op, ast.And):
                    val = True
                    for item in node.values:
                        val = _eval_ast(item, env)
                        if not val:
                            return val
                    return val
                if isinstance(node.op, ast.Or):
                    val = False
                    for item in node.values:
                        val = _eval_ast(item, env)
                        if val:
                            return val
                    return val
            if isinstance(node, ast.Compare) and len(node.ops) == 1 and len(node.comparators) == 1:
                left = _eval_ast(node.left, env)
                right = _eval_ast(node.comparators[0], env)
                if isinstance(node.ops[0], ast.Eq):
                    return _actions_eq(left, right)
                if isinstance(node.ops[0], ast.NotEq):
                    return not _actions_eq(left, right)
            if isinstance(node, ast.Call):
                fn = _eval_ast(node.func, env)
                return fn(*(_eval_ast(arg, env) for arg in node.args))
            raise AssertionError(f'unsupported AST node in workflow expression: {ast.dump(node)}')

        py_expr = inner.replace('&&', ' and ').replace('||', ' or ')
        py_expr = re.sub(r'!(?!=)', ' not ', py_expr)
        expr_tree = ast.parse(py_expr, mode='eval')

        def eval_group(event_name, *, team=False, personal=False, send=False, force=False, blocks=False, only='', run_id='42', run_attempt='1'):
            env = {
                'github': type('GH', (), {'event_name': event_name, 'run_id': run_id, 'run_attempt': run_attempt})(),
                'inputs': type('IN', (), {
                    'team_blocks_pilot': team,
                    'personal_blocks_pilot': personal,
                    'send': send,
                    'force': force,
                    'blocks': blocks,
                    'only': only,
                })(),
                'format': lambda tmpl, *vals: tmpl.format(*vals),
            }
            return _eval_ast(expr_tree, env)

        def extract_step_run(step_name):
            marker = f'- name: {step_name}'
            idx = next((i for i, l in enumerate(lines) if l.strip() == marker), None)
            self.assertIsNotNone(idx, f'missing workflow step {step_name!r}')
            run_idx = next(
                (i for i in range(idx + 1, len(lines)) if lines[i].strip() == 'run: |'),
                None,
            )
            self.assertIsNotNone(run_idx, f'missing run block for {step_name!r}')
            indent = len(lines[run_idx]) - len(lines[run_idx].lstrip(' '))
            body = []
            for l in lines[run_idx + 1:]:
                if l.strip() and (len(l) - len(l.lstrip(' '))) <= indent:
                    break
                body.append(l[indent + 2:] if len(l) >= indent + 2 else '')
            return '\n'.join(body)

        team_step_run = extract_step_run('Post team Blocks pilot DM to shumkov')
        personal_step_run = extract_step_run('Prepare personal Blocks pilot payload')
        personal_send_run = extract_step_run('Send personal Blocks pilot DM to shumkov')

        # Create a portable fixed-shell python3 stub inside a spaced directory to capture
        # exact NUL-delimited CLI args without depending on sys.executable in a shebang.
        stub_dir = Path(self.dir.name) / 'spaced bin dir'
        stub_dir.mkdir(exist_ok=True)
        log_dir = Path(self.dir.name) / 'spaced log dir'
        log_dir.mkdir(exist_ok=True)
        argv_log = log_dir / 'python3 argv.nul'
        stub_py = stub_dir / 'python3'
        stub_py.write_text(
            '#!/bin/sh\n'
            'if [ "$#" -gt 0 ]; then\n'
            '  printf \'%s\\0\' "$@" > "$ARGV_LOG"\n'
            'else\n'
            '  : > "$ARGV_LOG"\n'
            'fi\n'
        )
        stub_py.chmod(0o755)

        def run_pilot_guard(step_run, *, send=False, force=False, blocks=False, only='', other_pilot=False, run_attempt='1'):
            if argv_log.exists():
                argv_log.unlink()
            env = {
                'PATH': f'{stub_dir}:{os.environ.get("PATH", "")}',
                'ARGV_LOG': str(argv_log),
                'SEND': 'true' if send else 'false',
                'FORCE': 'true' if force else 'false',
                'ONLY': only,
                'BLOCKS': 'true' if blocks else 'false',
                'PERSONAL_PILOT': 'true' if other_pilot else 'false',
                'TEAM_PILOT': 'true' if other_pilot else 'false',
                'RUN_ATTEMPT': run_attempt,
            }
            proc = subprocess.run(
                ['bash', '-c', step_run],
                env=env,
                capture_output=True,
                text=True,
                check=False,
            )
            if not argv_log.exists():
                invoked = None
            else:
                raw = argv_log.read_bytes()
                if not raw:
                    invoked = []
                else:
                    self.assertTrue(raw.endswith(b'\0'), raw)
                    invoked = [part.decode('utf-8') for part in raw[:-1].split(b'\0')]
            return proc.returncode, proc.stdout + proc.stderr, invoked

        self.assertEqual(eval_group('schedule'), 'slack-digest')
        self.assertEqual(eval_group('workflow_dispatch', send=True, force=True), 'slack-digest')
        self.assertEqual(eval_group('workflow_dispatch', team=True, send=True), 'slack-digest-pilot')
        self.assertEqual(eval_group('workflow_dispatch', personal=True, send=True, run_attempt='1'), 'slack-digest-personal-pilot')
        self.assertEqual(eval_group('workflow_dispatch', personal=True, send=False, run_attempt='2'), 'slack-digest-personal-pilot')

        # Mixed-case 'Shumkov' / 'SHUMKOV' / 'shumkov' / '' must be admitted to the pilot
        # queue AND accepted by both Bash guards, always invoking the hardcoded canonical
        # shumkov pilot command (never forwarding --only).
        for only_val in ('', 'shumkov', 'Shumkov', 'SHUMKOV'):
            with self.subTest(admitted_only=only_val):
                self.assertEqual(
                    eval_group('workflow_dispatch', personal=True, send=True, only=only_val, run_attempt='1'),
                    'slack-digest-personal-pilot',
                )
                rc, out, invoked = run_pilot_guard(personal_step_run, send=True, only=only_val, run_attempt='1')
                self.assertEqual(rc, 0, f'personal guard rejected {only_val!r}: {out}')
                self.assertEqual(
                    invoked,
                    [
                        '.github/scripts/slack_digest.py',
                        '--personal-blocks-pilot',
                        '--pilot-artifact', 'pilot-personal-blocks.json',
                        '--run-attempt', '1',
                    ],
                )
                self.assertNotIn('--only', invoked)
                rc_s, out_s, invoked_s = run_pilot_guard(personal_send_run, send=True, only=only_val, run_attempt='1')
                self.assertEqual(rc_s, 0, f'personal send step failed: {out_s}')
                self.assertEqual(
                    invoked_s,
                    [
                        '.github/scripts/slack_digest.py',
                        '--personal-blocks-pilot',
                        '--prepared-payload', 'pilot-personal-blocks.json',
                        '--pilot-artifact', 'pilot-personal-blocks.json',
                        '--run-attempt', '1',
                        '--send',
                    ],
                )
                self.assertNotIn('--only', invoked_s)

                self.assertEqual(
                    eval_group('workflow_dispatch', team=True, send=True, only=only_val),
                    'slack-digest-pilot',
                )
                rc_t, out_t, invoked_t = run_pilot_guard(team_step_run, send=True, only=only_val)
                self.assertEqual(rc_t, 0, f'team guard rejected {only_val!r}: {out_t}')
                self.assertEqual(
                    invoked_t,
                    [
                        '.github/scripts/slack_digest.py',
                        '--team-blocks-pilot',
                        '--pilot-artifact', 'pilot-team-blocks.json',
                        '--send',
                    ],
                )
                self.assertNotIn('--only', invoked_t)

        # Rejected combinations and live personal reruns must never enter any valid queue,
        # and non-rerun rejected combinations must also be refused by the Bash guard before python3.
        valid_queues = {'slack-digest', 'slack-digest-pilot', 'slack-digest-personal-pilot'}
        for label, kwargs in (
            ('both_pilots', dict(team=True, personal=True)),
            ('live_personal_rerun', dict(personal=True, send=True, run_attempt='2')),
            ('personal_with_force', dict(personal=True, force=True)),
            ('personal_with_blocks', dict(personal=True, blocks=True)),
            ('personal_with_other_only', dict(personal=True, only='alice')),
            ('personal_with_padded_only', dict(personal=True, only=' shumkov')),
            ('personal_with_newline_only', dict(personal=True, only='shumkov\n')),
            ('team_with_force', dict(team=True, force=True)),
            ('team_with_other_only', dict(team=True, only='alice')),
            ('team_with_padded_only', dict(team=True, only='shumkov ')),
        ):
            with self.subTest(label=label):
                got = eval_group('workflow_dispatch', **kwargs)
                self.assertNotIn(got, valid_queues, f'{label} must not displace a valid queue: {got}')
                self.assertTrue(got.startswith('slack-digest-rejected-'), got)
                if label == 'live_personal_rerun':
                    rc, _, invoked = run_pilot_guard(
                        personal_step_run, send=True, run_attempt='2'
                    )
                    self.assertEqual(rc, 0)
                    self.assertEqual(
                        invoked,
                        [
                            '.github/scripts/slack_digest.py',
                            '--personal-blocks-pilot',
                            '--pilot-artifact', 'pilot-personal-blocks.json',
                            '--run-attempt', '2',
                            '--send',
                        ],
                    )
                else:
                    step_run = personal_step_run if kwargs.get('personal') else team_step_run
                    other_pilot = bool(kwargs.get('team') and kwargs.get('personal'))
                    rc, _, invoked = run_pilot_guard(
                        step_run,
                        send=kwargs.get('send', False),
                        force=kwargs.get('force', False),
                        blocks=kwargs.get('blocks', False),
                        only=kwargs.get('only', ''),
                        other_pilot=other_pilot,
                        run_attempt=kwargs.get('run_attempt', '1'),
                    )
                    self.assertEqual(rc, 1, f'{label}: Bash guard must reject')
                    self.assertIsNone(invoked, f'{label}: Bash guard must not invoke python3')

    def test_personal_pilot_prepared_payload_sends_exact_uploaded_payload_without_refetch_and_rejects_tampering(self):
        payload = valid_personal_v2_payload()

        # Phase 1 (prepare / dry run): fetches service once, writes exact outbound payload, never touches Slack.
        prepare_calls = []

        def prepare_transport(method, url, headers, body=None):
            prepare_calls.append((method, url))
            self.assertEqual(url, SERVICE + '/api/v1/people/shumkov?format=slack-blocks-v2')
            return 200, json.dumps(payload).encode()

        code, _, prepared_path = self.run_pilot(prepare_transport, [], token='', channel=None)
        self.assertEqual(code, 0)
        self.assertEqual(prepare_calls, [('GET', SERVICE + '/api/v1/people/shumkov?format=slack-blocks-v2')])
        prepared_data = json.loads(prepared_path.read_text())
        self.assertFalse(prepared_data['sent'])
        saved_copy = Path(self.dir.name) / 'prepared-copy.json'
        saved_copy.write_text(prepared_path.read_text())

        # Phase 2 (send --prepared-payload in-place): separate input/output paths are rejected;
        # in-place send makes ZERO service GETs and ONE Slack POST with the exact prepared payload,
        # and a repeated invocation on the same file refuses without resending and preserves receipt.
        def make_forbid_transport(label):
            calls = []

            def _transport(method, url, headers, body=None):
                calls.append((method, url))
                raise AssertionError(label)

            return calls, _transport

        sep_calls, sep_transport = make_forbid_transport('must reject separate paths')
        with self.assertRaises(SystemExit):
            self.run_pilot(
                sep_transport,
                ['--prepared-payload', str(saved_copy), '--send'],
            )
        self.assertEqual(sep_calls, [])

        send_calls = []
        posted = []

        def send_transport(method, url, headers, body=None):
            send_calls.append((method, url))
            if url.endswith('/chat.postMessage'):
                sent = json.loads(body)
                posted.append(sent)
                return 200, json.dumps({
                    'ok': True,
                    'channel': 'D8S925DM',
                    'ts': '1734500000.000100',
                    'message': {'blocks': sent['blocks']},
                }).encode()
            raise AssertionError(f'prepared send must never re-fetch service: {method} {url}')

        env_live = {
            'GITHUB_STEP_SUMMARY': str(self.summary),
            'PR_REVIEW_SLACK_BOT_TOKEN': TOKEN,
        }
        with mock.patch('sys.stdout', io.StringIO()):
            code = digest.main(
                [
                    '--service', SERVICE,
                    '--personal-blocks-pilot',
                    '--prepared-payload', str(saved_copy),
                    '--pilot-artifact', str(saved_copy),
                    '--send',
                ],
                env=env_live,
                http=send_transport,
                now=utc(5, 15),
                config=self.config('C0123', {'shumkov': 'U8S925N3E', 'alice': 'U0ALICE'}),
            )
        self.assertEqual(code, 0)
        self.assertEqual(send_calls, [('POST', 'https://slack.com/api/chat.postMessage')])
        self.assertEqual(len(posted), 1)
        self.assertEqual(posted[0], prepared_data['payload'])
        final_bytes = saved_copy.read_text()
        final_data = json.loads(final_bytes)
        self.assertTrue(final_data['sent'])
        self.assertEqual(final_data['payload'], prepared_data['payload'])
        self.assertEqual(final_data['receipt']['ts'], '1734500000.000100')

        # Repeating the exact same in-place send refuses and preserves receipt byte-for-byte.
        repeat_calls, repeat_transport = make_forbid_transport('must never resend')
        with mock.patch('sys.stdout', io.StringIO()):
            code_repeat = digest.main(
                [
                    '--service', SERVICE,
                    '--personal-blocks-pilot',
                    '--prepared-payload', str(saved_copy),
                    '--pilot-artifact', str(saved_copy),
                    '--send',
                ],
                env=env_live,
                http=repeat_transport,
                now=utc(5, 15),
                config=self.config('C0123', {'shumkov': 'U8S925N3E', 'alice': 'U0ALICE'}),
            )
        self.assertEqual(code_repeat, 1)
        self.assertEqual(repeat_calls, [])
        self.assertEqual(saved_copy.read_text(), final_bytes)

        # Ambiguous failure (timeout) records durable attempt marker BEFORE Slack POST starts,
        # and refuses retry afterward.
        ambig_copy = Path(self.dir.name) / 'prepared-ambig.json'
        ambig_copy.write_text(prepared_path.read_text())
        seen_at_post_start = []

        def timeout_transport(method, url, headers, body=None):
            seen_at_post_start.append(json.loads(ambig_copy.read_text()))
            raise TimeoutError()

        with mock.patch('sys.stdout', io.StringIO()):
            code_ambig = digest.main(
                [
                    '--service', SERVICE,
                    '--personal-blocks-pilot',
                    '--prepared-payload', str(ambig_copy),
                    '--pilot-artifact', str(ambig_copy),
                    '--send',
                ],
                env=env_live,
                http=timeout_transport,
                now=utc(5, 15),
                config=self.config('C0123', {'shumkov': 'U8S925N3E', 'alice': 'U0ALICE'}),
            )
        self.assertEqual(code_ambig, 1)
        self.assertEqual(len(seen_at_post_start), 1)
        self.assertTrue(seen_at_post_start[0].get('send_attempted'))
        self.assertFalse(seen_at_post_start[0]['sent'])
        self.assertEqual(seen_at_post_start[0]['payload'], prepared_data['payload'])
        self.assertIn('in progress or interrupted', seen_at_post_start[0]['error'].lower())
        self.assertIn('do not resend', seen_at_post_start[0]['error'].lower())
        ambig_bytes = ambig_copy.read_text()
        ambig_data = json.loads(ambig_bytes)
        self.assertTrue(ambig_data.get('send_attempted'))
        self.assertIn('do not resend', ambig_data['error'].lower())
        ambig_retry_calls, ambig_retry_transport = make_forbid_transport('must never resend after ambiguous attempt')
        with mock.patch('sys.stdout', io.StringIO()):
            code_ambig_retry = digest.main(
                [
                    '--service', SERVICE,
                    '--personal-blocks-pilot',
                    '--prepared-payload', str(ambig_copy),
                    '--pilot-artifact', str(ambig_copy),
                    '--send',
                ],
                env=env_live,
                http=ambig_retry_transport,
                now=utc(5, 15),
                config=self.config('C0123', {'shumkov': 'U8S925N3E', 'alice': 'U0ALICE'}),
            )
        self.assertEqual(code_ambig_retry, 1)
        self.assertEqual(ambig_retry_calls, [])
        self.assertEqual(ambig_copy.read_text(), ambig_bytes)

        # Directory fsync failure during pre-send persistence must abort BEFORE calling Slack,
        # record ZERO transport calls, and restore the prepared artifact when storage recovers.
        dirsync_copy = Path(self.dir.name) / 'prepared-dirsync.json'
        dirsync_original = prepared_path.read_text()
        dirsync_copy.write_text(dirsync_original)
        dirsync_calls = []

        def record_dirsync_call(method, url, headers, body=None):
            dirsync_calls.append((method, url))
            raise AssertionError('dir fsync failure must abort before Slack')

        real_fsync_dir = digest._fsync_dir
        fsync_attempts = [0]

        def fail_first_dirsync(path):
            fsync_attempts[0] += 1
            if fsync_attempts[0] == 1:
                raise OSError('transient dir fsync failed')
            return real_fsync_dir(path)

        dirsync_out = io.StringIO()
        with mock.patch.object(digest, '_fsync_dir', side_effect=fail_first_dirsync):
            with mock.patch('sys.stdout', dirsync_out):
                code_dirsync = digest.main(
                    [
                        '--service', SERVICE,
                        '--personal-blocks-pilot',
                        '--prepared-payload', str(dirsync_copy),
                        '--pilot-artifact', str(dirsync_copy),
                        '--send',
                    ],
                    env=env_live,
                    http=record_dirsync_call,
                    now=utc(5, 15),
                    config=self.config('C0123', {'shumkov': 'U8S925N3E', 'alice': 'U0ALICE'}),
                )
        self.assertEqual(code_dirsync, 1)
        self.assertEqual(dirsync_calls, [], 'dir fsync failure must make zero transport calls')
        self.assertIn('could not persist pilot payload before send', dirsync_out.getvalue())
        self.assertIn('slack was not contacted', dirsync_out.getvalue().lower())
        self.assertEqual(
            dirsync_copy.read_text(),
            dirsync_original,
            'recoverable pre-POST dir fsync failure must restore prepared artifact',
        )

        # Pre-POST dir-fsync failure followed by a failed restore write makes zero transport
        # calls, retains the conservative send_attempted marker, and reports restoration failure.
        dirsync_persist = Path(self.dir.name) / 'prepared-dirsync-persist.json'
        dirsync_persist.write_text(dirsync_original)
        persist_calls = []

        def record_persist_call(method, url, headers, body=None):
            persist_calls.append((method, url))
            raise AssertionError('persistent dir fsync failure must abort before Slack')

        real_write_bytes = digest._write_bytes_atomic
        write_bytes_calls = [0]

        def fail_restore_write(path, raw_bytes):
            write_bytes_calls[0] += 1
            if write_bytes_calls[0] == 1:
                return real_write_bytes(path, raw_bytes)
            raise OSError('disk full during restore')

        persist_out = io.StringIO()
        with mock.patch.object(digest, '_fsync_dir', side_effect=OSError('persistent EIO')):
            with mock.patch.object(digest, '_write_bytes_atomic', side_effect=fail_restore_write):
                with mock.patch('sys.stdout', persist_out):
                    code_persist = digest.main(
                        [
                            '--service', SERVICE,
                            '--personal-blocks-pilot',
                            '--prepared-payload', str(dirsync_persist),
                            '--pilot-artifact', str(dirsync_persist),
                            '--send',
                        ],
                        env=env_live,
                        http=record_persist_call,
                        now=utc(5, 15),
                        config=self.config('C0123', {'shumkov': 'U8S925N3E', 'alice': 'U0ALICE'}),
                    )
        self.assertEqual(code_persist, 1)
        self.assertEqual(persist_calls, [])
        self.assertIn('could not persist pilot payload before send', persist_out.getvalue())
        self.assertIn('could not restore', persist_out.getvalue().lower())
        self.assertTrue(json.loads(dirsync_persist.read_text()).get('send_attempted'))

        # Pre-POST dir-fsync failure where recovery replace succeeds but recovery dir-fsync also
        # fails: Slack was never contacted, restored bytes are on disk, and output accurately
        # reports directory sync failure rather than claiming replacement failed.
        dirsync_unsynced = Path(self.dir.name) / 'prepared-dirsync-unsynced.json'
        dirsync_unsynced.write_text(dirsync_original)
        unsynced_calls, unsynced_transport = make_forbid_transport('dir fsync failure must abort before Slack')
        unsynced_out = io.StringIO()
        with mock.patch.object(digest, '_fsync_dir', side_effect=OSError('persistent dir EIO')):
            with mock.patch('sys.stdout', unsynced_out):
                code_unsynced = digest.main(
                    [
                        '--service', SERVICE,
                        '--personal-blocks-pilot',
                        '--prepared-payload', str(dirsync_unsynced),
                        '--pilot-artifact', str(dirsync_unsynced),
                        '--send',
                    ],
                    env=env_live,
                    http=unsynced_transport,
                    now=utc(5, 15),
                    config=self.config('C0123', {'shumkov': 'U8S925N3E', 'alice': 'U0ALICE'}),
                )
        self.assertEqual(code_unsynced, 1)
        self.assertEqual(unsynced_calls, [])
        self.assertIn('slack was not contacted', unsynced_out.getvalue().lower())
        self.assertIn('directory sync failed', unsynced_out.getvalue().lower())
        self.assertEqual(dirsync_unsynced.read_text(), dirsync_original)

        # Live personal pilot --send requires an existing destination directory (never auto-creates).
        missing_dir_artifact = Path(self.dir.name) / 'nonexistent-subdir' / 'pilot.json'
        missing_dir_calls = []

        def record_missing_dir_call(method, url, headers, body=None):
            missing_dir_calls.append((method, url))
            raise AssertionError('missing dir on live send must abort before HTTP')

        missing_dir_out = io.StringIO()
        with mock.patch('sys.stdout', missing_dir_out):
            code_missing_dir = digest.main(
                [
                    '--service', SERVICE,
                    '--personal-blocks-pilot',
                    '--pilot-artifact', str(missing_dir_artifact),
                    '--send',
                ],
                env=env_live,
                http=record_missing_dir_call,
                now=utc(5, 15),
                config=self.config('C0123', {'shumkov': 'U8S925N3E', 'alice': 'U0ALICE'}),
            )
        self.assertEqual(code_missing_dir, 1)
        self.assertEqual(missing_dir_calls, [])
        self.assertFalse(missing_dir_artifact.parent.exists())
        self.assertIn('directory does not exist', missing_dir_out.getvalue().lower())

        # Team pilot writes (preview, live send, missing-token diagnostic) must never overwrite
        # confirmed personal send evidence on a shared --pilot-artifact path.
        for team_argv, team_env in (
            ([], {'GITHUB_STEP_SUMMARY': str(self.summary)}),
            (['--send'], env_live),
            (['--send'], {'GITHUB_STEP_SUMMARY': str(self.summary)}),
        ):
            team_calls = []

            def record_team_call(method, url, headers, body=None):
                team_calls.append((method, url))
                raise AssertionError('team pilot over personal receipt must not call service/Slack')

            with mock.patch('sys.stdout', io.StringIO()):
                rc_team = digest.main(
                    [
                        '--service', SERVICE,
                        '--team-blocks-pilot',
                        '--pilot-artifact', str(saved_copy),
                        *team_argv,
                    ],
                    env=team_env,
                    http=record_team_call,
                    now=utc(5, 15),
                    config=self.config('C0123', {'shumkov': 'U8S925N3E', 'alice': 'U0ALICE'}),
                )
            self.assertEqual(rc_team, 1)
            self.assertEqual(team_calls, [])
            self.assertEqual(
                saved_copy.read_text(),
                final_bytes,
                f'team pilot {team_argv} must preserve personal receipt byte-for-byte',
            )

        # Unreadable or corrupt existing artifact must also be treated as protected by team pilot
        # (preview, live send, and missing-token diagnostic) so unreadable personal evidence is
        # never overwritten.
        corrupt_path = Path(self.dir.name) / 'corrupt-personal-receipt.json'
        corrupt_bytes = '{truncated-personal-receipt'
        corrupt_path.write_text(corrupt_bytes)
        for team_argv, team_env in (
            ([], {'GITHUB_STEP_SUMMARY': str(self.summary)}),
            (['--send'], env_live),
            (['--send'], {'GITHUB_STEP_SUMMARY': str(self.summary)}),
        ):
            corrupt_calls, corrupt_transport = make_forbid_transport('team pilot must not overwrite corrupt artifact')
            with mock.patch('sys.stdout', io.StringIO()):
                rc_corrupt = digest.main(
                    [
                        '--service', SERVICE,
                        '--team-blocks-pilot',
                        '--pilot-artifact', str(corrupt_path),
                        *team_argv,
                    ],
                    env=team_env,
                    http=corrupt_transport,
                    now=utc(5, 15),
                    config=self.config('C0123', {'shumkov': 'U8S925N3E', 'alice': 'U0ALICE'}),
                )
            self.assertEqual(rc_corrupt, 1)
            self.assertEqual(corrupt_calls, [])
            self.assertEqual(corrupt_path.read_text(), corrupt_bytes)

        unreadable_path = Path(self.dir.name) / 'unreadable-personal-receipt.json'
        unreadable_path.write_text(final_bytes)
        unreadable_path.chmod(0o000)
        try:
            for team_argv, team_env in (
                ([], {'GITHUB_STEP_SUMMARY': str(self.summary)}),
                (['--send'], env_live),
                (['--send'], {'GITHUB_STEP_SUMMARY': str(self.summary)}),
            ):
                unreadable_calls, unreadable_transport = make_forbid_transport(
                    'team pilot must not overwrite unreadable artifact'
                )
                with mock.patch('sys.stdout', io.StringIO()):
                    rc_unreadable = digest.main(
                        [
                            '--service', SERVICE,
                            '--team-blocks-pilot',
                            '--pilot-artifact', str(unreadable_path),
                            *team_argv,
                        ],
                        env=team_env,
                        http=unreadable_transport,
                        now=utc(5, 15),
                        config=self.config('C0123', {'shumkov': 'U8S925N3E', 'alice': 'U0ALICE'}),
                    )
                self.assertEqual(rc_unreadable, 1)
                self.assertEqual(unreadable_calls, [])
        finally:
            unreadable_path.chmod(0o600)
        self.assertEqual(unreadable_path.read_text(), final_bytes)

        # Symlink alias pointing to real.json must lock AND replace real.json in place,
        # so real.json carries the receipt and cannot be resent.
        real_target = Path(self.dir.name) / 'real-prepared.json'
        alias_link = Path(self.dir.name) / 'alias-prepared.json'
        real_target.write_text(prepared_path.read_text())
        alias_link.symlink_to(real_target)
        alias_posts = []

        def alias_transport(method, url, headers, body=None):
            if url.endswith('/chat.postMessage'):
                sent = json.loads(body)
                alias_posts.append(sent)
                return 200, json.dumps({
                    'ok': True,
                    'channel': 'D8S925DM',
                    'ts': '1734500000.000200',
                    'message': {'blocks': sent['blocks']},
                }).encode()
            raise AssertionError(f'unexpected call: {method} {url}')

        with mock.patch('sys.stdout', io.StringIO()):
            code_alias = digest.main(
                [
                    '--service', SERVICE,
                    '--personal-blocks-pilot',
                    '--prepared-payload', str(real_target),
                    '--pilot-artifact', str(alias_link),
                    '--send',
                ],
                env=env_live,
                http=alias_transport,
                now=utc(5, 15),
                config=self.config('C0123', {'shumkov': 'U8S925N3E', 'alice': 'U0ALICE'}),
            )
        self.assertEqual(code_alias, 0)
        self.assertEqual(len(alias_posts), 1)
        self.assertTrue(alias_link.is_symlink(), 'symlink alias must not be replaced by a detached file')
        real_after = json.loads(real_target.read_text())
        self.assertTrue(real_after['sent'])
        self.assertTrue(real_after.get('send_attempted'))
        self.assertEqual(real_after['receipt']['ts'], '1734500000.000200')
        real_retry_calls, real_retry_transport = make_forbid_transport('real.json must not resend after alias send')
        with mock.patch('sys.stdout', io.StringIO()):
            code_real_retry = digest.main(
                [
                    '--service', SERVICE,
                    '--personal-blocks-pilot',
                    '--prepared-payload', str(real_target),
                    '--pilot-artifact', str(real_target),
                    '--send',
                ],
                env=env_live,
                http=real_retry_transport,
                now=utc(5, 15),
                config=self.config('C0123', {'shumkov': 'U8S925N3E', 'alice': 'U0ALICE'}),
            )
        self.assertEqual(code_real_retry, 1)
        self.assertEqual(real_retry_calls, [])

        # Preview (dry-run) and diagnostic refusals must NOT overwrite prior send evidence or
        # bypass the artifact lock while a live send holds it.
        preview_calls, preview_transport = make_forbid_transport('preview over receipt must refuse before service')
        with mock.patch('sys.stdout', io.StringIO()):
            code_preview_over_receipt = digest.main(
                [
                    '--service', SERVICE,
                    '--personal-blocks-pilot',
                    '--pilot-artifact', str(saved_copy),
                ],
                env={'GITHUB_STEP_SUMMARY': str(self.summary)},
                http=preview_transport,
                now=utc(5, 15),
                config=self.config('C0123', {'shumkov': 'U8S925N3E', 'alice': 'U0ALICE'}),
            )
        self.assertEqual(code_preview_over_receipt, 1)
        self.assertEqual(preview_calls, [])
        self.assertEqual(saved_copy.read_text(), final_bytes)

        # Diagnostic refusals (run_attempt > 1 or missing token) while another process holds
        # the lock on an untouched artifact must leave the artifact untouched byte-for-byte.
        import fcntl
        diag_locked = Path(self.dir.name) / 'diag-locked.json'
        diag_bytes = prepared_path.read_text()
        diag_locked.write_text(diag_bytes)
        diag_lock_path = diag_locked.with_name(f'.{diag_locked.name}.lock')
        with open(diag_lock_path, 'w') as lock_f:
            fcntl.flock(lock_f.fileno(), fcntl.LOCK_EX | fcntl.LOCK_NB)
            try:
                for extra_argv, extra_env in (
                    (['--send', '--run-attempt', '2'], env_live),
                    (['--send'], {'GITHUB_STEP_SUMMARY': str(self.summary)}),
                    ([], {'GITHUB_STEP_SUMMARY': str(self.summary)}),
                ):
                    locked_calls, locked_transport = make_forbid_transport('locked artifact must not call service/Slack')
                    with mock.patch('sys.stdout', io.StringIO()):
                        rc_locked = digest.main(
                            [
                                '--service', SERVICE,
                                '--personal-blocks-pilot',
                                '--pilot-artifact', str(diag_locked),
                                *extra_argv,
                            ],
                            env=extra_env,
                            http=locked_transport,
                            now=utc(5, 15),
                            config=self.config('C0123', {'shumkov': 'U8S925N3E', 'alice': 'U0ALICE'}),
                        )
                    self.assertEqual(rc_locked, 1)
                    self.assertEqual(locked_calls, [])
                    self.assertEqual(diag_locked.read_text(), diag_bytes)
            finally:
                fcntl.flock(lock_f.fileno(), fcntl.LOCK_UN)

        # Concurrent invocation while another send holds the lock fails closed without calling Slack.
        conc_copy = Path(self.dir.name) / 'prepared-concurrent.json'
        conc_bytes = prepared_path.read_text()
        conc_copy.write_text(conc_bytes)
        lock_path = conc_copy.with_name(f'.{conc_copy.name}.lock')
        conc_calls, conc_transport = make_forbid_transport('concurrent attempt must not call Slack')
        with open(lock_path, 'w') as lock_f:
            fcntl.flock(lock_f.fileno(), fcntl.LOCK_EX | fcntl.LOCK_NB)
            try:
                with mock.patch('sys.stdout', io.StringIO()):
                    code_conc = digest.main(
                        [
                            '--service', SERVICE,
                            '--personal-blocks-pilot',
                            '--prepared-payload', str(conc_copy),
                            '--pilot-artifact', str(conc_copy),
                            '--send',
                        ],
                        env=env_live,
                        http=conc_transport,
                        now=utc(5, 15),
                        config=self.config('C0123', {'shumkov': 'U8S925N3E', 'alice': 'U0ALICE'}),
                    )
            finally:
                fcntl.flock(lock_f.fileno(), fcntl.LOCK_UN)
        self.assertEqual(code_conc, 1)
        self.assertEqual(conc_calls, [])
        self.assertEqual(conc_copy.read_text(), conc_bytes)

        # Restore fresh copy for tampering subtests below.
        saved_copy.write_text(prepared_path.read_text())

        # Refuses tampered recipient, already-sent artifact, prior error/receipt, invalid blocks,
        # and live rerun BEFORE calling Slack, and preserves the input file byte-for-byte even when
        # --prepared-payload and --pilot-artifact point to the exact same path.
        for label, mutate, extra_argv in (
            ('wrong_channel', lambda d: d['payload'].update(channel='U0ALICE'), []),
            ('already_sent', lambda d: d.update(sent=True, receipt={'ok': True, 'channel': 'D8S925DM', 'ts': '1.2', 'confirmed_blocks': True}), []),
            ('prior_error', lambda d: d.update(error='FAILED: ambiguous; do not resend'), []),
            ('prior_receipt', lambda d: d.update(receipt={'ok': True, 'channel': 'D8S925DM', 'ts': None, 'confirmed_blocks': True}), []),
            ('extra_field', lambda d: d['payload'].update(username='spoof'), []),
            ('bad_blocks', lambda d: d['payload']['blocks'].append({'type': 'divider'}), []),
            ('live_rerun', lambda d: None, ['--run-attempt', '2']),
        ):
            with self.subTest(label=label):
                tampered = Path(self.dir.name) / f'tampered-{label}.json'
                obj = json.loads(saved_copy.read_text())
                mutate(obj)
                original_bytes = json.dumps(obj, indent=2) + '\n'
                tampered.write_text(original_bytes)
                bad_calls = []

                def never_call(method, url, headers, body=None):
                    bad_calls.append((method, url))
                    raise AssertionError(f'{label}: must never call service or Slack')

                # Pass the SAME path for both --prepared-payload and --pilot-artifact.
                env = {
                    'GITHUB_STEP_SUMMARY': str(self.summary),
                    'PR_REVIEW_SLACK_BOT_TOKEN': TOKEN,
                }
                out = io.StringIO()
                with mock.patch('sys.stdout', out):
                    code = digest.main(
                        [
                            '--service', SERVICE,
                            '--personal-blocks-pilot',
                            '--prepared-payload', str(tampered),
                            '--pilot-artifact', str(tampered),
                            '--send',
                            *extra_argv,
                        ],
                        env=env,
                        http=never_call,
                        now=utc(5, 15),
                        config=self.config('C0123', {'shumkov': 'U8S925N3E', 'alice': 'U0ALICE'}),
                    )
                self.assertEqual(code, 1, f'{label}: must fail closed')
                self.assertEqual(bad_calls, [])
                self.assertEqual(
                    tampered.read_text(),
                    original_bytes,
                    f'{label}: failed validation must preserve input artifact even when output is same path',
                )

        # Workflow must upload the durable pre-send payload BEFORE the live Slack send step.
        workflow_text = (Path(__file__).resolve().parents[2] / '.github/workflows/slack-digest.yml').read_text()
        pre_upload_pos = workflow_text.find('name: personal-blocks-pilot-prepared')
        send_step_pos = workflow_text.find('--prepared-payload pilot-personal-blocks.json')
        self.assertNotEqual(pre_upload_pos, -1, 'workflow must upload durable personal-blocks-pilot-prepared artifact')
        self.assertNotEqual(send_step_pos, -1, 'live send step must send the immutable --prepared-payload')
        self.assertLess(pre_upload_pos, send_step_pos, 'pre-send durable upload must occur BEFORE live Slack send')


if __name__ == '__main__':
    unittest.main()
