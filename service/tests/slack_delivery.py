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
users = {login: "U" + login.upper() for login in ("alice", "busy", "newcomer", "short")}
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
team, dm, busy, newcomer, short = posts
assert newcomer['channel'] == 'UNEWCOMER'
assert 'Your PRs awaiting human review (1)' in newcomer['text']
assert '|platform#9100>' in newcomer['text'] and 'QuantumExplorer can approve' in newcomer['text']
assert not newcomer.get('blocks')
assert team['channel'] == 'CTEAM' and 'blocks' not in team
assert dm['channel'] == 'UALICE'
assert short['channel'] == 'USHORT' and 'blocks' not in short
assert len(busy['text']) <= 3900 and 'Your move on your PRs' in busy['text']
assert '|Open your page →>' in busy['text']
busy_container, = [b for b in busy['blocks'] if b['type'] == 'container']
assert len(busy_container['child_blocks']) > 1
blocks = dm['blocks']
container, = [b for b in blocks if b['type'] == 'container']
assert container['title']['text'] == '8 more reviews'
assert container['width'] == 'standard'
assert container['is_collapsible'] and container['default_collapsed']


def visible_rows(expanded):
    sections = []
    for block in blocks:
        if block['type'] == 'container':
            if expanded:
                sections.extend(block['child_blocks'])
        else:
            sections.append(block)
    return [int(n) for b in sections for n in re.findall(r'\|platform#(\d+)>', b['text']['text'])]


assert visible_rows(False) == [11, 10, 9, 1234]
assert visible_rows(True) == [*range(11, 0, -1), 1234]
assert '3 of 7 layers shown · 0 of 3 policy-ready' in dm['text']
assert '4 of 7 layers shown' in container['child_blocks'][0]['text']['text']
assert 'Layer 7' in dm['text'] and 'stack #6913' not in short['text']
assert visible_rows(False) == [11, 10, 9, 1234]
assert '|Open your page →>' in blocks[-1]['text']['text']
