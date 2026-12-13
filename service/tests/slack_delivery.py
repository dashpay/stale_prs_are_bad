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
assert 'Your PRs awaiting human review (1)' in newcomer['text']
assert '|platform#9100>' in newcomer['text'] and 'QuantumExplorer can approve' in newcomer['text']
assert not newcomer.get('blocks')
assert team['channel'] == 'CTEAM' and 'blocks' not in team
assert dm['channel'] == 'UALICE'
assert short['channel'] == 'USHORT' and 'blocks' not in short
assert len(busy['text']) <= 3900 and 'Your move on your PRs' in busy['text']
assert '|Open your page →>' in busy['text']
assert any(len(b.get('child_blocks', [])) > 1 for b in busy['blocks'])
assert all(len(post.get("blocks", [])) <= 50 for post in posts)
blocks = dm['blocks']
stack, overflow = [b for b in blocks if b['type'] == 'container']
title = stack['title']['text']
assert all(token in title for token in ('stack #6913', '7/7', '#11', '#9', 'objection')), title
assert '#10' not in title
assert overflow['title']['text'] == '3 more reviews'
assert all(b['width'] == 'standard' and b['is_collapsible'] and b['default_collapsed'] for b in (stack, overflow))


def visible_rows(expanded):
    sections = []
    for block in blocks:
        if block['type'] == 'container':
            if expanded:
                sections.extend(block['child_blocks'])
        else:
            sections.append(block)
    return [int(n) for b in sections for n in re.findall(r'\|platform#(\d+)>', b['text']['text'])]


assert visible_rows(False) == [10, 1234]
assert visible_rows(True) == [11, 9, 8, 7, 6, 5, 4, 10, 3, 2, 1, 1234]
assert dm['text'].count('stack #6913') == 1
assert '7 of 7 layers shown' in dm['text']
assert 'Layer 7' in dm['text'] and 'stack #6913' not in short['text']
assert '|Open your page →>' in blocks[-1]['text']['text']

assert all(b["type"] == "section" for b in overflow["child_blocks"])
hidden = "\n".join(b["text"]["text"] for b in overflow["child_blocks"])
assert hidden.count("stack #8000") == 1 and "2 of 4 layers shown" in hidden
assert "stack #6913" not in hidden
