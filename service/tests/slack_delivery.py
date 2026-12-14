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
assert not newcomer.get('blocks')
assert team['channel'] == 'CTEAM' and 'blocks' not in team
assert dm['channel'] == 'UALICE'
assert short['channel'] == 'USHORT' and 'blocks' not in short
assert len(busy['text']) <= 3900 and 'Your move' in busy['text']
assert '|Open your page →>' in busy['text']
assert any(len(b.get('child_blocks', [])) > 1 for b in busy['blocks'])
assert all(len(post.get("blocks", [])) <= 50 for post in posts)
blocks = dm['blocks']
overflow, = [b for b in blocks if b['type'] == 'container']
assert overflow['title']['text'] == '8 more reviews'
assert overflow['width'] == 'standard' and overflow['is_collapsible'] and overflow['default_collapsed']
preview = blocks[1]['text']['text']
assert all(token in preview for token in ('Reviews you owe (11)', 'stack #6913', '7 layers', 'Layer 7', 'Layer 6', 'objection'))
assert 'Waiting on others (0)' in dm['text']


def visible_rows(expanded):
    sections = []
    for block in blocks:
        if block['type'] == 'container':
            if expanded:
                sections.extend(block['child_blocks'])
        else:
            sections.append(block)
    return [int(n) for b in sections for n in re.findall(r'\|platform#(\d+)>', b['text']['text'])]


assert visible_rows(False) == [11, 9, 10, 1234]
assert visible_rows(True) == [11, 9, 10, 8, 7, 6, 5, 4, 3, 2, 1, 1234]
assert dm['text'].count('stack #6913') == 1
assert '7 layers' in dm['text']
assert 'Layer 7' in dm['text'] and 'stack #6913' not in short['text']
assert '|Open your page →>' in blocks[-1]['text']['text']

assert all(b["type"] == "section" for b in overflow["child_blocks"])
hidden = "\n".join(b["text"]["text"] for b in overflow["child_blocks"])
assert hidden.count("stack #8000") == 1 and "4 layers" in hidden
assert hidden.count("stack #6913") == 1 and "Layer 5" in hidden
