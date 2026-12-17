"""Exercise the scheduled sender with real API responses from the Rust router."""

from datetime import datetime, timezone
from http.client import IncompleteRead
import json
from pathlib import Path
import re
import runpy
import sys
import tempfile

poster = runpy.run_path(str(Path(__file__).resolve().parents[2] / '.github/scripts/slack_digest.py'))
answers = json.loads(Path(sys.argv[1]).read_text())
service = 'https://service.example'
users = {login: "U" + login.upper() for login in ("alice", "busy", "newcomer", "short", "solo")}
posts = []


def transport(method, url, headers, body=None):
    if url.startswith(service + '/'):
        return 200, answers[url[len(service):]].encode()
    if url in {f'https://slack.com/api/users.info?user={uid}' for uid in users.values()}:
        return 200, b'{"ok":true,"user":{"tz_offset":3600}}'
    assert method == 'POST' and url == 'https://slack.com/api/chat.postMessage', url
    posts.append(json.loads(body))
    return 200, b'{"ok":true}'


with tempfile.TemporaryDirectory() as tmp:
    config = Path(tmp) / 'slack.json'
    config.write_text(json.dumps({'channel_id': 'CTEAM', 'users': users}))
    status = poster['main'](
        ['--send', '--service', service], http=transport, config=config,
        env={'PR_REVIEW_SLACK_DM_BLOCKS': 'true', 'PR_REVIEW_SLACK_BOT_TOKEN': 'synthetic'},
        now=datetime(2026, 12, 7, 8, tzinfo=timezone.utc),
    )
assert status == 0
assert 'UNEWCOMER' in [post['channel'] for post in posts], 'A due author with only a review wait needs a DM'
team, dm, busy, newcomer, short, solo = posts
assert solo["channel"] == "USOLO"
solo_overflow, = [b for b in solo["blocks"] if b["type"] == "container"]
assert solo_overflow["title"]["text"] == "8 more reviews"
assert newcomer['channel'] == 'UNEWCOMER'
assert 'Waiting on others (1)' in newcomer['text']
assert '|platform#9100>' in newcomer['text'] and 'QuantumExplorer can approve' in newcomer['text']
assert 'by newcomer' in newcomer['text']
assert any('by newcomer' in e['text'] for b in newcomer['blocks'] for e in b.get('elements', []))
assert any(b['type'] == 'context' for b in newcomer.get('blocks', [])), 'Short DMs need native metadata blocks'
assert team['channel'] == 'CTEAM'
assert 'blocks' in team, 'scheduled channel must send native team Blocks'
assert all(b['type'] != 'divider' for b in team['blocks']), 'team Blocks must have zero dividers'
team_tables = [b for b in team['blocks'] if b['type'] == 'table']
assert len(team_tables) == 1 and len(team_tables[0]['rows']) == 4
assert [row[0]['text'] for row in team_tables[0]['rows']] == [
    'Team queue', 'Open on board', 'Awaiting review', 'Overdue PRs',
]
assert team['blocks'][0]['type'] == 'header'
assert any(
    b['type'] == 'section' and b.get('text', {}).get('text', '').startswith('*Where to help today*\n')
    for b in team['blocks']
)
assert '|Open review queue →>' in team['blocks'][-1]['elements'][0]['text']
assert team['parse'] == 'none' and team['link_names'] is False
assert team['unfurl_links'] is False and team['unfurl_media'] is False
assert '*Team queue*' in team['text'] and '*Where to help today*' in team['text']
assert '|Open review queue →>' in team['text']
assert dm['channel'] == 'UALICE'
assert short['channel'] == 'USHORT' and any(b['type'] == 'context' for b in short['blocks'])
assert len(busy['text']) <= 3900 and 'Your move' in busy['text']
assert '|Open your page →>' in busy['text']
assert any(len(b.get('child_blocks', [])) > 1 for b in busy['blocks'])


def walk(blocks, expanded=True):
    for block in blocks:
        yield block
        if expanded or not block.get('is_collapsible'):
            yield from walk(block.get('child_blocks', []), expanded)


def block_text(block):
    return block.get('text', {}).get('text', '')


def rows(blocks, expanded=True):
    return [int(n) for b in walk(blocks, expanded)
            for n in re.findall(r'\|platform#(\d+)>', block_text(b))]


for post in posts:
    blocks = list(walk(post.get('blocks', [])))
    assert len(blocks) <= 50
    for block in blocks:
        assert len(block.get('child_blocks', [])) <= 10
        assert len(block_text(block)) <= 3000
        if block['type'] == 'context':
            assert all(e['verbatim'] and len(e['text']) <= 3000 for e in block['elements'])
        if block['type'] == 'container':
            assert len(block['title']['text']) <= 150
            assert all(c['type'] != 'container' for c in block['child_blocks'])

for personal_post in (dm, busy, newcomer, short, solo):
    p_blocks = personal_post['blocks']
    assert p_blocks[0]['type'] == 'table'
    assert [cell['text'] for cell in p_blocks[0]['rows'][0]] == ['Your PRs', 'Now', 'Change']
    assert [row[0]['text'] for row in p_blocks[0]['rows'][1:]] == [
        'Open on board', 'Awaiting review', 'Overdue PRs',
    ]
    assert p_blocks[1]['type'] == 'context'
    assert all(b['type'] != 'divider' for b in walk(p_blocks))
    assert sum(b['type'] == 'table' for b in walk(p_blocks)) == 1
    assert len(personal_post['text']) <= 3900
    assert personal_post['text'].startswith('*Your PRs*\nOpen on board: ')
    assert 'Good morning' not in personal_post['text']

blocks = dm['blocks']
assert blocks[2]['type'] == 'section' and block_text(blocks[2]).startswith('*Best next action*\n')
assert rows([blocks[2]]) == [10], 'standalone #10 must beat stacked #11 whose lower layers are unmerged'
assert blocks[3]['type'] == 'context'
list_blocks = blocks[4:]
overflow, = [b for b in list_blocks if b.get('is_collapsible')]
assert overflow['title']['text'] == '8 more reviews'
assert overflow['width'] == 'standard' and overflow['default_collapsed']
stack, = [b for b in list_blocks if b.get('is_collapsible') is False]
assert stack['title']['text'] == 'platform stack #6913 · 7 layers'
assert rows([stack]) == [11, 9]
assert [b['type'] for b in stack['child_blocks']] == ['section', 'context'] * 2
assert 'Layer 7' in block_text(stack['child_blocks'][0])
assert 'Layer 6' in block_text(stack['child_blocks'][2])
sibling = list_blocks.index(stack) + 1
assert rows(list_blocks[sibling:sibling + 2]) == [10]
assert list_blocks[sibling + 1]['type'] == 'context'
assert all(b['type'] != 'divider' for b in walk(blocks))
assert 'Waiting on others (0)' in dm['text']
assert rows(list_blocks, False) == [11, 9, 10, 1234]
assert rows(list_blocks, True) == [11, 9, 10, 8, 7, 6, 5, 4, 3, 2, 1, 1234]
assert dm['text'].count('stack #6913') == 1
assert '7 layers' in dm['text']
assert 'Layer 7' in dm['text'] and 'stack #6913' not in short['text']
assert '|Open your page →>' in block_text(blocks[-1])
hidden = "\n".join(block_text(b) for b in overflow["child_blocks"])
assert "stack #8000" in hidden and "4 layers" in hidden
assert "stack #6913" in hidden and "Layer 5" in hidden

# Exercise the team-blocks pilot against the real Rust router's /api/v1/digest?format=slack-blocks.
pilot_posts = []


def pilot_transport(method, url, headers, body=None):
    if url.startswith(service + '/'):
        return 200, answers[url[len(service):]].encode()
    assert method == 'POST' and url == 'https://slack.com/api/chat.postMessage', url
    sent = json.loads(body)
    pilot_posts.append(sent)
    return 200, json.dumps({
        'ok': True,
        'channel': 'DSHUMKOV1',
        'ts': '1734337000.000100',
        'message': {'blocks': sent['blocks']},
    }).encode()


with tempfile.TemporaryDirectory() as tmp:
    config = Path(tmp) / 'slack.json'
    artifact_path = Path(tmp) / 'pilot-team-blocks.json'
    config.write_text(json.dumps({
        'channel_id': 'CTEAM',
        'users': {'shumkov': 'U8S925N3E', 'alice': 'UALICE'},
    }))
    status = poster['main'](
        ['--team-blocks-pilot', '--send', '--pilot-artifact', str(artifact_path), '--service', service],
        http=pilot_transport,
        config=config,
        env={'PR_REVIEW_SLACK_BOT_TOKEN': 'synthetic-secret-token'},
        now=datetime(2026, 12, 7, 15, tzinfo=timezone.utc),
    )
    assert status == 0
    assert len(pilot_posts) == 1
    assert pilot_posts[0]['channel'] == 'U8S925N3E'
    assert sum(b['type'] == 'table' for b in pilot_posts[0]['blocks']) == 1
    assert all(b['type'] != 'divider' for b in pilot_posts[0]['blocks'])
    raw_artifact = artifact_path.read_text()
    assert 'synthetic-secret-token' not in raw_artifact
    art = json.loads(raw_artifact)
    assert art['sent'] is True
    assert art['recipient_login'] == 'shumkov'
    assert art['payload'] == pilot_posts[0]
    assert art['receipt']['channel'] == 'DSHUMKOV1'
    assert art['receipt']['confirmed_blocks'] is True

# Regular scheduled channel sends native team Blocks even when PR_REVIEW_SLACK_DM_BLOCKS is off,
# while personal DMs stay plain text.
plain_dm_posts = []


def plain_dm_transport(method, url, headers, body=None):
    if url.startswith(service + '/'):
        return 200, answers[url[len(service):]].encode()
    if url in {f'https://slack.com/api/users.info?user={uid}' for uid in users.values()}:
        return 200, b'{"ok":true,"user":{"tz_offset":3600}}'
    assert method == 'POST' and url == 'https://slack.com/api/chat.postMessage', url
    plain_dm_posts.append(json.loads(body))
    return 200, b'{"ok":true}'


with tempfile.TemporaryDirectory() as tmp:
    config = Path(tmp) / 'slack.json'
    config.write_text(json.dumps({'channel_id': 'CTEAM', 'users': {'alice': 'UALICE'}}))
    status = poster['main'](
        ['--send', '--service', service], http=plain_dm_transport, config=config,
        env={'PR_REVIEW_SLACK_BOT_TOKEN': 'synthetic'},
        now=datetime(2026, 12, 7, 8, tzinfo=timezone.utc),
    )
    assert status == 0
    ch_post, dm_post = plain_dm_posts
    assert ch_post['channel'] == 'CTEAM' and 'blocks' in ch_post
    assert all(b['type'] != 'divider' for b in ch_post['blocks'])
    assert sum(b['type'] == 'table' for b in ch_post['blocks']) == 1
    assert dm_post['channel'] == 'UALICE' and 'blocks' not in dm_post

# Not-due hours (weekday 10:00 UTC and Saturday 08:00 UTC) must not fetch or post the channel digest.
for not_due_now in (
    datetime(2026, 12, 7, 10, tzinfo=timezone.utc),
    datetime(2026, 12, 5, 8, tzinfo=timezone.utc),
):
    not_due_calls = []

    def not_due_transport(method, url, headers, body=None):
        not_due_calls.append((method, url))
        return 200, b'{"ok":true,"user":{"tz_offset":3600}}'

    with tempfile.TemporaryDirectory() as tmp:
        config = Path(tmp) / 'slack.json'
        config.write_text(json.dumps({'channel_id': 'CTEAM', 'users': {}}))
        status = poster['main'](
            ['--send', '--service', service], http=not_due_transport, config=config,
            env={'PR_REVIEW_SLACK_BOT_TOKEN': 'synthetic'},
            now=not_due_now,
        )
        assert status == 0
        assert not_due_calls == [], f'unexpected calls when channel not due: {not_due_calls}'

# Regular channel fallback semantics against the real service responses:
# HTTP 400, 5xx, timeout, or IncompleteRead on Blocks GET with healthy legacy text -> one legacy GET and one text post;
# Blocks GET error with legacy unavailable -> zero posts and both diagnoses preserved;
# BlocksRejected -> one text resend; ambiguous Slack POST error (timeout, IncompleteRead, ratelimited) -> zero resend.
for mode in (
    'http_400',
    'http_500_legacy_ok',
    'http_500_legacy_down',
    'blocks_timeout_legacy_ok',
    'blocks_incomplete_read_legacy_ok',
    'blocks_timeout_legacy_down',
    'invalid_blocks',
    'timeout',
    'slack_incomplete_read',
    'ratelimited',
):
    fb_posts = []
    legacy_gets = []

    def fb_transport(method, url, headers, body=None, m=mode):
        if url == service + '/api/v1/digest?format=slack-blocks':
            if m == 'http_400':
                return 400, b'unknown format'
            if m in ('http_500_legacy_ok', 'http_500_legacy_down'):
                return 500, b'{"error":"corrupt history"}'
            if m in ('blocks_timeout_legacy_ok', 'blocks_timeout_legacy_down'):
                raise TimeoutError()
            if m == 'blocks_incomplete_read_legacy_ok':
                raise IncompleteRead(b'{"text":')
            return 200, answers['/api/v1/digest?format=slack-blocks'].encode()
        if url == service + '/api/v1/digest?format=slack':
            legacy_gets.append(url)
            if m in ('http_500_legacy_down', 'blocks_timeout_legacy_down'):
                return 503, b'{"error":"no snapshot yet"}'
            return 200, answers['/api/v1/digest?format=slack'].encode()
        assert method == 'POST' and url == 'https://slack.com/api/chat.postMessage', url
        sent = json.loads(body)
        fb_posts.append(sent)
        if 'blocks' in sent:
            if m == 'invalid_blocks':
                return 200, b'{"ok":false,"error":"invalid_blocks"}'
            if m == 'timeout':
                raise TimeoutError()
            if m == 'slack_incomplete_read':
                raise IncompleteRead(b'{"ok":')
            if m == 'ratelimited':
                return 200, b'{"ok":false,"error":"ratelimited"}'
        return 200, b'{"ok":true}'

    with tempfile.TemporaryDirectory() as tmp:
        config = Path(tmp) / 'slack.json'
        summary_file = Path(tmp) / 'summary.md'
        config.write_text(json.dumps({'channel_id': 'CTEAM', 'users': {}}))
        status = poster['main'](
            ['--send', '--service', service], http=fb_transport, config=config,
            env={
                'PR_REVIEW_SLACK_BOT_TOKEN': 'synthetic',
                'GITHUB_STEP_SUMMARY': str(summary_file),
            },
            now=datetime(2026, 12, 7, 8, tzinfo=timezone.utc),
        )
        summary_text = summary_file.read_text()
        if mode in ('http_400', 'http_500_legacy_ok', 'blocks_timeout_legacy_ok', 'blocks_incomplete_read_legacy_ok'):
            assert status == 0, f'{mode}: {summary_text}'
            assert len(legacy_gets) == 1, f'{mode}: expected exactly 1 legacy GET, got {legacy_gets}'
            assert len(fb_posts) == 1 and 'blocks' not in fb_posts[0]
            assert fb_posts[0]['text'].startswith('*PR Hygiene · ')
            assert 'text fallback:' in summary_text
            if mode == 'http_500_legacy_ok':
                assert 'HTTP 500' in summary_text
            elif mode == 'blocks_timeout_legacy_ok':
                assert 'TimeoutError' in summary_text
            elif mode == 'blocks_incomplete_read_legacy_ok':
                assert 'IncompleteRead' in summary_text
        elif mode in ('http_500_legacy_down', 'blocks_timeout_legacy_down'):
            assert status == 1
            assert len(legacy_gets) == 1, f'{mode}: expected exactly 1 legacy GET, got {legacy_gets}'
            assert fb_posts == [], f'{mode}: must post nothing when both reads fail'
            first_diag = 'HTTP 500' if mode == 'http_500_legacy_down' else 'TimeoutError'
            assert first_diag in summary_text and 'HTTP 503' in summary_text, summary_text
        elif mode == 'invalid_blocks':
            assert status == 0
            assert legacy_gets == []
            assert len(fb_posts) == 2 and 'blocks' in fb_posts[0] and 'blocks' not in fb_posts[1]
            assert fb_posts[1]['text'] == fb_posts[0]['text']
        else:
            assert status == 1
            assert legacy_gets == []
            assert len(fb_posts) == 1, f'{mode}: must not double-send on ambiguous Slack error'
            if mode == 'slack_incomplete_read':
                assert 'Slack chat.postMessage could not be reached: IncompleteRead' in summary_text, summary_text

# Exercise the personal Blocks v2 pilot against the real Rust router's
# /api/v1/people/shumkov?format=slack-blocks-v2 (both dry run and live send).
personal_pilot_posts = []


def personal_pilot_transport(method, url, headers, body=None):
    if url.startswith(service + '/'):
        assert url == service + '/api/v1/people/shumkov?format=slack-blocks-v2', url
        return 200, answers[url[len(service):]].encode()
    assert method == 'POST' and url == 'https://slack.com/api/chat.postMessage', url
    sent = json.loads(body)
    personal_pilot_posts.append(sent)
    return 200, json.dumps({
        'ok': True,
        'channel': 'DSHUMKOV2',
        'ts': '1734400000.000100',
        'message': {'blocks': sent['blocks']},
    }).encode()


with tempfile.TemporaryDirectory() as tmp:
    config = Path(tmp) / 'slack.json'
    artifact_path = Path(tmp) / 'pilot-personal-blocks.json'
    # Include an intentionally invalid channel_id and unrelated user to verify
    # personal pilot reads and validates only shumkov.
    config.write_text(json.dumps({
        'channel_id': '#not-a-channel-id',
        'users': {'shumkov': 'U8S925N3E', 'alice': 'UALICE', 'lklimek': None},
    }))
    status = poster['main'](
        ['--personal-blocks-pilot', '--send', '--pilot-artifact', str(artifact_path), '--service', service],
        http=personal_pilot_transport,
        config=config,
        env={'PR_REVIEW_SLACK_BOT_TOKEN': 'synthetic-personal-secret'},
        now=datetime(2026, 12, 7, 15, tzinfo=timezone.utc),
    )
    assert status == 0
    assert len(personal_pilot_posts) == 1
    sent_dm = personal_pilot_posts[0]
    assert sent_dm['channel'] == 'U8S925N3E'
    assert sent_dm['blocks'][0]['type'] == 'table'
    assert [cell['text'] for cell in sent_dm['blocks'][0]['rows'][0]] == ['Your PRs', 'Now', 'Change']
    assert [row[0]['text'] for row in sent_dm['blocks'][0]['rows'][1:]] == [
        'Open on board', 'Awaiting review', 'Overdue PRs',
    ]
    assert sent_dm['blocks'][1]['type'] == 'context'
    assert all(b['type'] != 'divider' for b in walk(sent_dm['blocks']))
    assert sum(b['type'] == 'table' for b in walk(sent_dm['blocks'])) == 1
    assert len(sent_dm['text']) <= 3900
    assert sent_dm['text'].startswith('*Your PRs*\nOpen on board: ')
    assert 'Good morning' not in sent_dm['text']
    raw_artifact = artifact_path.read_text()
    assert 'synthetic-personal-secret' not in raw_artifact
    art = json.loads(raw_artifact)
    assert art['mode'] == 'personal-blocks-pilot'
    assert art['sent'] is True
    assert art['endpoint'] == '/api/v1/people/shumkov?format=slack-blocks-v2'
    assert art['recipient_login'] == 'shumkov'
    assert art['payload'] == sent_dm
    assert art['receipt']['channel'] == 'DSHUMKOV2'
    assert art['receipt']['confirmed_blocks'] is True

# Regular scheduled delivery with PR_REVIEW_SLACK_DM_BLOCKS=true sends personal
# Blocks v2 to eligible due non-shumkov recipients and skips users with no
# owed/waiting/authored moves — including when a retained queued PR in legacy
# JSON is already superseded by reconciled closure evidence in v2.
sched_posts = []


def sched_transport(method, url, headers, body=None):
    if url.startswith(service + '/'):
        return 200, answers[url[len(service):]].encode()
    if url.startswith('https://slack.com/api/users.info?'):
        return 200, b'{"ok":true,"user":{"tz_offset":3600}}'
    assert method == 'POST' and url == 'https://slack.com/api/chat.postMessage', url
    sched_posts.append(json.loads(body))
    return 200, b'{"ok":true}'


with tempfile.TemporaryDirectory() as tmp:
    config = Path(tmp) / 'slack.json'
    summary_path = Path(tmp) / 'summary.md'
    config.write_text(json.dumps({
        'channel_id': 'CTEAM',
        'users': {
            'alice': 'UALICE',
            'idleuser': 'UIDLEUSER',
            'stalequeued': 'USTALEQUEUED',
            'lklimek': None,
        },
    }))
    status = poster['main'](
        ['--send', '--service', service],
        http=sched_transport,
        config=config,
        env={
            'PR_REVIEW_SLACK_DM_BLOCKS': 'true',
            'PR_REVIEW_SLACK_BOT_TOKEN': 'synthetic',
            'GITHUB_STEP_SUMMARY': str(summary_path),
        },
        now=datetime(2026, 12, 7, 8, tzinfo=timezone.utc),
    )
    assert status == 0
    idle_v2 = json.loads(answers['/api/v1/people/idleuser?format=slack-blocks-v2'])
    assert '1 of your PRs merged.' in idle_v2['blocks'][1]['elements'][0]['text']
    assert idle_v2['has_qualifying_work'] is False
    stale_json = json.loads(answers['/api/v1/people/stalequeued'])
    assert [p['stage'] for p in stale_json['authored']] == ['queued']
    stale_v2 = json.loads(answers['/api/v1/people/stalequeued?format=slack-blocks-v2'])
    assert stale_v2['has_qualifying_work'] is False
    alice_v2 = json.loads(answers['/api/v1/people/alice?format=slack-blocks-v2'])
    assert alice_v2['has_qualifying_work'] is True
    channels = [p['channel'] for p in sched_posts]
    assert channels == ['CTEAM', 'UALICE'], (
        f'idleuser, stalequeued, and opt-out must not receive a DM while alice does: {channels}'
    )
    assert '| stalequeued | skipped: nothing owed or waiting |' in summary_path.read_text()
    alice_dm = sched_posts[1]
    assert alice_dm['blocks'][0]['type'] == 'table'
    assert [cell['text'] for cell in alice_dm['blocks'][0]['rows'][0]] == ['Your PRs', 'Now', 'Change']
    assert alice_dm['blocks'][1]['type'] == 'context'
    assert all(b['type'] != 'divider' for b in walk(alice_dm['blocks']))
    assert alice_dm['text'].startswith('*Your PRs*\nOpen on board: ')
    assert 'Good morning' not in alice_dm['text']
    assert 'has_qualifying_work' not in alice_dm

    # Manual --only stalequeued still delivers even when v2 reports no qualifying work.
    sched_posts.clear()
    status = poster['main'](
        ['--send', '--only', 'stalequeued', '--service', service],
        http=sched_transport,
        config=config,
        env={'PR_REVIEW_SLACK_DM_BLOCKS': 'true', 'PR_REVIEW_SLACK_BOT_TOKEN': 'synthetic'},
        now=datetime(2026, 12, 7, 8, tzinfo=timezone.utc),
    )
    assert status == 0
    assert [p['channel'] for p in sched_posts] == ['USTALEQUEUED', 'USTALEQUEUED']
    assert sched_posts[1]['blocks'][0]['type'] == 'table'
    assert 'has_qualifying_work' not in sched_posts[1]

    # Rollback: unsetting or setting PR_REVIEW_SLACK_DM_BLOCKS=false reverts
    # scheduled personal DMs to plain text while keeping native team Blocks.
    for env_override in ({}, {'PR_REVIEW_SLACK_DM_BLOCKS': 'false'}):
        sched_posts.clear()
        status = poster['main'](
            ['--send', '--service', service],
            http=sched_transport,
            config=config,
            env={'PR_REVIEW_SLACK_BOT_TOKEN': 'synthetic', **env_override},
            now=datetime(2026, 12, 7, 8, tzinfo=timezone.utc),
        )
        assert status == 0
        assert [p['channel'] for p in sched_posts] == ['CTEAM', 'UALICE', 'USTALEQUEUED']
        assert 'blocks' in sched_posts[0]
        assert 'blocks' not in sched_posts[1]
        assert 'Good morning, alice!' in sched_posts[1]['text']
