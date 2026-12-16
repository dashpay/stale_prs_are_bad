"""Exercise the scheduled sender with real API responses from the Rust router."""

from datetime import datetime, timezone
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
assert team['channel'] == 'CTEAM' and 'blocks' not in team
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

blocks = dm['blocks']
overflow, = [b for b in blocks if b.get('is_collapsible')]
assert overflow['title']['text'] == '8 more reviews'
assert overflow['width'] == 'standard' and overflow['default_collapsed']
stack, = [b for b in blocks if b.get('is_collapsible') is False]
assert stack['title']['text'] == 'platform stack #6913 · 7 layers'
assert rows([stack]) == [11, 9]
assert [b['type'] for b in stack['child_blocks']] == ['section', 'context'] * 2
assert 'Layer 7' in block_text(stack['child_blocks'][0])
assert 'Layer 6' in block_text(stack['child_blocks'][2])
sibling = blocks.index(stack) + 1
assert rows(blocks[sibling:sibling + 2]) == [10]
assert blocks[sibling + 1]['type'] == 'context'
assert sum(b['type'] == 'divider' for b in blocks) >= 3
assert 'Waiting on others (0)' in dm['text']
assert rows(blocks, False) == [11, 9, 10, 1234]
assert rows(blocks, True) == [11, 9, 10, 8, 7, 6, 5, 4, 3, 2, 1, 1234]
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
    raw_artifact = artifact_path.read_text()
    assert 'synthetic-secret-token' not in raw_artifact
    art = json.loads(raw_artifact)
    assert art['sent'] is True
    assert art['recipient_login'] == 'shumkov'
    assert art['payload'] == pilot_posts[0]
    assert art['receipt']['channel'] == 'DSHUMKOV1'
    assert art['receipt']['confirmed_blocks'] is True
