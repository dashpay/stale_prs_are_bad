"""Post the PR Hygiene digests to Slack.

The team digest goes to the channel on weekdays at 08:00 UTC; each mapped
person's digest goes to them as a DM at 09:00 on their own weekday morning,
by the UTC offset Slack reports for them now (09:00 UTC on a UTC weekday
when their profile has none). Run it every hour: each run
sends what is due in that hour. A run GitHub skips sends nothing later.

The service supplies the Slack text and native Block Kit payloads (team Blocks
for the channel, optional personal disclosure Blocks for DMs), with Slack's
control characters already escaped and its only links built by the service. It
is sent with `parse: none` and no unfurls, so a PR title can neither mention
anyone nor forge a link.

Without `--send`, a bot token or a channel ID this is a dry run: every
message due is written to the run summary and nothing goes to Slack.

`--only LOGIN` is a test send: that person gets their own digest and the
team digest as DMs, now, whatever the clock and even with nothing owed; the
channel and everyone else get nothing, and no channel ID is needed.

Standard library only.
"""

import argparse
from contextlib import contextmanager
from datetime import datetime, timedelta, timezone
import fcntl
from http.client import HTTPException
import json
import os
from pathlib import Path
import re
import sys
import tempfile
import urllib.error
import urllib.parse
import urllib.request

SERVICE = 'https://pr-hygiene.services.dash.org'
SLACK = 'https://slack.com/api'
CONFIG = Path(__file__).resolve().parents[2] / 'policies/slack.json'
CHANNEL_HOUR_UTC = 8
DM_LOCAL_HOUR = 9
# Slack advises keeping a message's text under 4,000 characters.
MAX_TEXT = 3900
MAX_SECTION_CHARS = 3000
MAX_TITLE_CHARS = 150
MAX_MESSAGE_CHARS = 40000
MAX_TOTAL_BLOCKS = 50
MAX_CONTAINER_CHILDREN = 10
TIMEOUT = 20
TRANSPORT_ERRORS = (OSError, HTTPException)

CHANNEL_ID = re.compile(r'[CG][A-Z0-9]{2,}')
DM_CHANNEL_ID = re.compile(r'D[A-Z0-9]{2,}')
SLACK_ERROR_CODE = re.compile(r'[a-z0-9_.-]{1,64}')
USER_ID = re.compile(r'[UW][A-Z0-9]{2,}')
LOGIN = re.compile(r'[A-Za-z0-9](?:[A-Za-z0-9-]{0,38})')
PILOT_RECIPIENT = 'shumkov'
TEAM_BLOCKS_ENDPOINT = '/api/v1/digest?format=slack-blocks'
PERSONAL_BLOCKS_V2_ENDPOINT = f'/api/v1/people/{PILOT_RECIPIENT}?format=slack-blocks-v2'
PERSONAL_TABLE_HEADERS = ('Your PRs', 'Now', 'Change')
PERSONAL_TABLE_ROWS = ('Open on board', 'Awaiting review', 'Overdue PRs')


class Failed(Exception):
    """A message that could not be built or sent; the reason is safe to print."""


class BlocksRejected(Failed):
    """Slack explicitly declined to post the supplied blocks."""


def load_config(path=CONFIG):
    """`channel_id` and the GitHub login to Slack user ID map; a malformed
    entry stops the run before anything is sent."""
    config = json.loads(Path(path).read_text())
    channel = config.get('channel_id')
    if channel is not None and not (isinstance(channel, str) and CHANNEL_ID.fullmatch(channel)):
        raise ValueError(f'slack.json: channel_id {channel!r} is not a Slack channel ID')
    users = {}
    for login, user in config.get('users', {}).items():
        if not LOGIN.fullmatch(login):
            raise ValueError(f'slack.json: {login!r} is not a GitHub login')
        if user is not None and not (isinstance(user, str) and USER_ID.fullmatch(user)):
            raise ValueError(f'slack.json: {login}: {user!r} is not a Slack user ID')
        users[login] = user
    return channel, users


def load_pilot_recipient(path=CONFIG, login=PILOT_RECIPIENT):
    """Read only `users[login]` from `slack.json` without validating `channel_id`
    or unrelated users, so personal pilot isolation does not depend on them."""
    config = json.loads(Path(path).read_text())
    if not isinstance(config, dict):
        raise ValueError('slack.json: root must be a JSON object')
    users = config.get('users')
    if not isinstance(users, dict):
        raise ValueError('slack.json: users must be a JSON object')
    user = users.get(login)
    if not (isinstance(user, str) and USER_ID.fullmatch(user)):
        raise ValueError(f'slack.json: {login}: {user!r} is not a Slack user ID')
    return user


def scrub_secret(value, secret=''):
    if not isinstance(value, str):
        return value
    if secret:
        return value.replace(secret, '[REDACTED]')
    return value


def validate_pilot_service_base(url):
    """Validate `--service` for personal pilot mode: require http(s) origin with
    optional base path only, rejecting credentials, query, fragment or invalid port."""
    try:
        parts = urllib.parse.urlsplit(url)
        port = parts.port
    except ValueError:
        raise ValueError('invalid --service URL port') from None
    if parts.scheme not in ('http', 'https') or not parts.hostname:
        raise ValueError('--service must be an http(s) URL with a hostname')
    if parts.username is not None or parts.password is not None:
        raise ValueError('--service must not contain embedded credentials')
    if parts.query or parts.fragment:
        raise ValueError('--service must not contain query or fragment components')
    host = parts.hostname
    if ':' in host and not host.startswith('['):
        host = f'[{host}]'
    netloc = f'{host}:{port}' if port is not None else host
    return urllib.parse.urlunsplit((parts.scheme, netloc, parts.path.rstrip('/'), '', ''))


def sanitize_service_url(url, secret=''):
    """Remove any embedded URL credentials, query or fragment and scrub secrets."""
    try:
        parts = urllib.parse.urlsplit(url.rstrip('/'))
        host = parts.hostname or ''
        if ':' in host and not host.startswith('['):
            host = f'[{host}]'
        netloc = f'{host}:{parts.port}' if parts.port is not None else host
        cleaned = urllib.parse.urlunsplit((parts.scheme, netloc, parts.path.rstrip('/'), '', ''))
    except ValueError:
        return '<invalid-service-url>'
    return scrub_secret(cleaned, secret)


def weekday_hour(t, hour):
    return t.weekday() < 5 and t.hour == hour


def channel_due(now):
    return weekday_hour(now, CHANNEL_HOUR_UTC)


def dm_due(now, offset_seconds):
    """Nine on a weekday where the person is; at 09:00 UTC on a UTC weekday
    when their offset is unknown."""
    return weekday_hour(now + timedelta(seconds=offset_seconds or 0), DM_LOCAL_HOUR)


class _RejectRedirects(urllib.request.HTTPRedirectHandler):
    def redirect_request(self, req, fp, code, msg, headers, newurl):
        raise urllib.error.HTTPError(req.full_url, code, 'redirect not followed', headers, fp)


_OPENER = urllib.request.build_opener(_RejectRedirects)


def http(method, url, headers, body=None):
    """(status, body bytes). Redirects are refused, so the bot token is only
    ever sent to the host it was meant for."""
    request = urllib.request.Request(url, data=body, headers=headers, method=method)
    try:
        with _OPENER.open(request, timeout=TIMEOUT) as response:
            return response.status, response.read()
    except urllib.error.HTTPError as e:
        return e.code, e.read() or b''


class Poster:
    def __init__(self, http, service, token, send, dm_blocks=False):
        self.http = http
        self.service = service.rstrip('/')
        self.token = token
        self.send = send
        self.dm_blocks = dm_blocks
        self.author_moves = None

    def get(self, path):
        try:
            return self.http('GET', self.service + path, {'Accept': '*/*'})
        except TRANSPORT_ERRORS as e:
            raise Failed(f'the service could not be reached: {type(e).__name__}') from None

    def text(self, path):
        status, body = self.get(path)
        if status != 200:
            raise Failed(f'the service answered {path} with HTTP {status}')
        try:
            return body.decode()
        except UnicodeDecodeError:
            raise Failed(f'the service answered {path} with text that is not UTF-8') from None

    def json(self, path):
        status, body = self.get(path)
        if status == 404:
            return None
        if status != 200:
            raise Failed(f'the service answered {path} with HTTP {status}')
        try:
            return json.loads(body)
        except ValueError:
            raise Failed(f'the service answered {path} with malformed JSON') from None

    def _parse_personal_blocks_v2(self, body):
        try:
            data = json.loads(body)
        except ValueError:
            raise Failed('the service answered with malformed JSON') from None
        if not (isinstance(data, dict) and isinstance(data.get('text'), str)
                and data['text'] and isinstance(data.get('blocks'), list)):
            raise Failed('the service answered with a malformed personal Blocks v2 digest')
        has_qualifying_work = data.get('has_qualifying_work')
        if has_qualifying_work is not None and not isinstance(has_qualifying_work, bool):
            raise Failed('the service answered with a malformed personal Blocks v2 digest')
        validate_personal_v2_blocks(data['blocks'], data['text'])
        return data['text'], data['blocks'], has_qualifying_work

    def personal_message(self, path):
        """Fetch the personal Blocks v2 digest when enabled, falling back once to
        plain text on HTTP 400, 5xx, or pre-post fetch error."""
        if not self.dm_blocks:
            return self.text(path + '?format=slack'), [], None, None
        endpoint = path + '?format=slack-blocks-v2'
        try:
            status, body = self.get(endpoint)
        except Failed as fetch_err:
            primary_err = str(fetch_err)
            reason = f'slack-blocks-v2 fetch failed ({primary_err})'
        else:
            if status == 200:
                text, blocks, has_qualifying_work = self._parse_personal_blocks_v2(body)
                return text, blocks, None, has_qualifying_work
            if status != 400 and not (500 <= status <= 599):
                raise Failed(f'the service answered {endpoint} with HTTP {status}')
            primary_err = f'the service answered {endpoint} with HTTP {status}'
            reason = (
                'service rejected slack-blocks-v2 (HTTP 400)'
                if status == 400
                else f'service returned HTTP {status} for slack-blocks-v2'
            )
        try:
            text = self.text(path + '?format=slack')
        except Failed as fallback_err:
            raise Failed(f'{primary_err}; fallback failed ({fallback_err})') from None
        return text, [], reason, None

    def _parse_team_blocks(self, body):
        try:
            data = json.loads(body)
        except ValueError:
            raise Failed('the service answered with malformed JSON') from None
        if not (isinstance(data, dict) and isinstance(data.get('text'), str)
                and data['text'] and isinstance(data.get('blocks'), list)):
            raise Failed('the service answered with a malformed team Blocks digest')
        validate_team_blocks(data['blocks'], data['text'])
        return data['text'], data['blocks']

    def team_message(self):
        """Fetch the team Blocks digest; fall back once to legacy text on HTTP 400, 5xx, or fetch error."""
        try:
            status, body = self.get(TEAM_BLOCKS_ENDPOINT)
        except Failed as fetch_err:
            primary_err = str(fetch_err)
            reason = f'slack-blocks fetch failed ({primary_err})'
        else:
            if status == 200:
                text, blocks = self._parse_team_blocks(body)
                return text, blocks, None
            if status != 400 and not (500 <= status <= 599):
                raise Failed(f'the service answered {TEAM_BLOCKS_ENDPOINT} with HTTP {status}')
            primary_err = f'the service answered {TEAM_BLOCKS_ENDPOINT} with HTTP {status}'
            reason = (
                'service rejected slack-blocks (HTTP 400)'
                if status == 400
                else f'service returned HTTP {status} for slack-blocks'
            )
        try:
            text = self.text('/api/v1/digest?format=slack')
        except Failed as fallback_err:
            raise Failed(f'{primary_err}; fallback failed ({fallback_err})') from None
        return text, [], reason

    def team_blocks_message(self):
        """Fetch only the team Blocks representation; never fall back to plain text."""
        status, body = self.get(TEAM_BLOCKS_ENDPOINT)
        if status != 200:
            raise Failed(f'the service answered {TEAM_BLOCKS_ENDPOINT} with HTTP {status}')
        return self._parse_team_blocks(body)

    def personal_blocks_v2_message(self):
        """Fetch only the personal Blocks v2 representation (Your PRs scorecard + best next action) for shumkov; never fall back."""
        status, body = self.get(PERSONAL_BLOCKS_V2_ENDPOINT)
        if status != 200:
            raise Failed(f'the service answered {PERSONAL_BLOCKS_V2_ENDPOINT} with HTTP {status}')
        text, blocks, _ = self._parse_personal_blocks_v2(body)
        return text, blocks

    def slack(self, method, payload=None, query=None):
        url = f'{SLACK}/{method}'
        headers = {'Authorization': 'Bearer ' + self.token}
        body = None
        if query:
            url += '?' + urllib.parse.urlencode(query)
        if payload is not None:
            headers['Content-Type'] = 'application/json; charset=utf-8'
            body = json.dumps(payload).encode()
        try:
            status, raw = self.http('POST' if body else 'GET', url, headers, body)
        except TRANSPORT_ERRORS as e:
            raise Failed(f'Slack {method} could not be reached: {type(e).__name__}') from None
        try:
            answer = json.loads(raw)
        except ValueError:
            answer = {}
        if not isinstance(answer, dict):
            answer = {}
        if status != 200 or answer.get('ok') is not True:
            raw_error = answer.get('error')
            error = (
                raw_error
                if isinstance(raw_error, str) and SLACK_ERROR_CODE.fullmatch(raw_error)
                else f'HTTP {status}'
            )
            if (status == 200 and answer.get('ok') is False and method == 'chat.postMessage'
                    and error in ('invalid_blocks', 'invalid_blocks_format', 'msg_blocks_too_long')):
                raise BlocksRejected(error)
            raise Failed(f'Slack {method}: {error}')
        return answer

    def tz_offset(self, user):
        """The offset Slack reports for `user` now, or None when their profile
        has none. A failed call raises: guessing their time instead could
        send a second DM on a day they already had one."""
        found = self.slack('users.info', query={'user': user}).get('user')
        offset = found.get('tz_offset') if isinstance(found, dict) else None
        return offset if isinstance(offset, int) and not isinstance(offset, bool) else None

    def waits_on(self, login):
        """Whether the service has a personal digest section for this login."""
        person = self.json('/api/v1/people/' + urllib.parse.quote(login))
        if person is None:
            return False
        try:
            if person['owes'] or person.get('has_authored_review_wait') is True:
                return True
            if self.author_moves is None:
                stages = self.json('/api/v1/stages')['stages']
                self.author_moves = {s['stage'] for s in stages if s['in_flow'] and s['owner'] == 'author'}
            return any(pr['stage'] in self.author_moves or pr['stage'] == 'queued' for pr in person['authored'])
        except (KeyError, TypeError):
            raise Failed('the service answered in a shape this script does not know') from None

    def post(self, channel, text, blocks):
        if self.send:
            payload = message(channel, text)
            if blocks:
                try:
                    self.slack('chat.postMessage', {**payload, 'blocks': blocks})
                    return None
                except BlocksRejected as e:
                    self.slack('chat.postMessage', payload)
                    return f'Slack rejected blocks ({e})'
            self.slack('chat.postMessage', payload)
        return None


def fit(text, link):
    """`text` within Slack's advised length, cut at a line with a pointer
    to `link` on the board when it is longer."""
    if len(text) <= MAX_TEXT:
        return text
    note = f'...cut short; the rest is on the dashboard: {link}\n'
    room = MAX_TEXT - len(note)
    cut = text.rfind('\n', 0, room) + 1 or room
    return text[:cut] + note


def message(channel, text):
    return {
        'channel': channel,
        'text': text,
        'parse': 'none',
        'link_names': False,
        'unfurl_links': False,
        'unfurl_media': False,
    }


def fence(text):
    """A Markdown code fence longer than any run of backticks in `text`."""
    longest = max((len(m) for m in re.findall(r'`+', text)), default=0)
    return '`' * max(3, longest + 1)


def failure(e):
    """A failed row. Only this script's own messages are printed in full:
    another exception's text could carry a URL or a response body."""
    return f'FAILED: {e}' if isinstance(e, Failed) else f'FAILED: {type(e).__name__}'


def sanitize_warning(value, limit=200):
    if not isinstance(value, str):
        return None
    cleaned = ''.join(' ' if ord(c) < 32 or ord(c) == 127 else c for c in value).strip()
    if not cleaned:
        return None
    return cleaned[:limit]


def _validate_block_tree(block, label, in_container=False, allow_dividers=True):
    if not isinstance(block, dict) or not isinstance(block.get('type'), str):
        raise Failed(f'{label} payload contains a malformed block')
    btype = block['type']
    count = 1
    chars = 0
    tables = 0
    if btype == 'divider':
        if not allow_dividers:
            raise Failed(f'{label} payload must not contain divider blocks')
    elif btype == 'header':
        text_obj = block.get('text')
        if not (isinstance(text_obj, dict) and isinstance(text_obj.get('text'), str)):
            raise Failed(f'{label} header is missing text')
        if len(text_obj['text']) > MAX_TITLE_CHARS:
            raise Failed(f'{label} header exceeds {MAX_TITLE_CHARS} characters')
        chars += len(text_obj['text'])
    elif btype == 'section':
        text_obj = block.get('text')
        if not (isinstance(text_obj, dict) and isinstance(text_obj.get('text'), str)):
            raise Failed(f'{label} section is missing text')
        if len(text_obj['text']) > MAX_SECTION_CHARS:
            raise Failed(f'{label} section exceeds {MAX_SECTION_CHARS} characters')
        chars += len(text_obj['text'])
    elif btype == 'context':
        elements = block.get('elements')
        if not isinstance(elements, list) or not elements:
            raise Failed(f'{label} context has invalid elements')
        for el in elements:
            if not (isinstance(el, dict) and isinstance(el.get('text'), str)):
                raise Failed(f'{label} context element is missing text')
            if len(el['text']) > MAX_SECTION_CHARS:
                raise Failed(f'{label} context element exceeds {MAX_SECTION_CHARS} characters')
            chars += len(el['text'])
    elif btype == 'table':
        if in_container:
            raise Failed(f'{label} container has an invalid child block')
        tables = 1
        rows = block.get('rows')
        if not (isinstance(rows, list) and len(rows) == 4):
            raise Failed(f'{label} table must have 4 rows')
        for row in rows:
            if not (isinstance(row, list) and len(row) == 3):
                raise Failed(f'{label} table row must have 3 cells')
            for cell in row:
                if not (isinstance(cell, dict) and cell.get('type') == 'raw_text'
                        and isinstance(cell.get('text'), str)):
                    raise Failed(f'{label} table cell must be raw_text')
                chars += len(cell['text'])
    elif btype == 'container':
        if in_container:
            raise Failed(f'{label} container has an invalid child block')
        title_obj = block.get('title')
        if not (isinstance(title_obj, dict) and isinstance(title_obj.get('text'), str)):
            raise Failed(f'{label} container is missing title')
        if len(title_obj['text']) > MAX_TITLE_CHARS:
            raise Failed(f'{label} container title exceeds {MAX_TITLE_CHARS} characters')
        chars += len(title_obj['text'])
        children = block.get('child_blocks')
        if not isinstance(children, list) or len(children) > MAX_CONTAINER_CHILDREN:
            raise Failed(f'{label} container exceeds {MAX_CONTAINER_CHILDREN} children')
        for child in children:
            c_count, c_chars, c_tables = _validate_block_tree(
                child, label, in_container=True, allow_dividers=allow_dividers
            )
            count += c_count
            chars += c_chars
            tables += c_tables
    else:
        for key in ('title', 'text'):
            obj = block.get(key)
            if isinstance(obj, dict) and isinstance(obj.get('text'), str):
                chars += len(obj['text'])
        elements = block.get('elements')
        if isinstance(elements, list):
            for el in elements:
                if isinstance(el, dict) and isinstance(el.get('text'), str):
                    chars += len(el['text'])
    return count, chars, tables


def validate_team_blocks(blocks, text=''):
    """Verify the team Blocks payload has one 4x3 native table and respects Slack limits."""
    if not isinstance(blocks, list) or not blocks:
        raise Failed('team Blocks payload has no blocks')
    tables = 0
    total = 0
    total_chars = len(text) if isinstance(text, str) else 0
    for block in blocks:
        b_count, b_chars, b_tables = _validate_block_tree(block, 'team Blocks')
        total += b_count
        total_chars += b_chars
        tables += b_tables
    if tables != 1:
        raise Failed(f'team Blocks payload must have exactly 1 table, found {tables}')
    if total > MAX_TOTAL_BLOCKS:
        raise Failed(f'team Blocks payload exceeds {MAX_TOTAL_BLOCKS} blocks ({total})')
    if total_chars > MAX_MESSAGE_CHARS:
        raise Failed(f'team Blocks payload exceeds {MAX_MESSAGE_CHARS} characters ({total_chars})')


def validate_personal_v2_blocks(blocks, text=''):
    """Verify the personal Blocks v2 payload starts with the 4x3 table,
    has a muted context second block, zero dividers, and fits all Slack limits."""
    if not (isinstance(text, str) and text):
        raise Failed('personal Blocks v2 payload has empty text')
    if len(text) > MAX_TEXT:
        raise Failed(f'personal Blocks v2 fallback text exceeds {MAX_TEXT} characters ({len(text)})')
    if not isinstance(blocks, list) or len(blocks) < 2:
        raise Failed('personal Blocks v2 payload must have at least table and context blocks')
    if not (isinstance(blocks[0], dict) and blocks[0].get('type') == 'table'):
        raise Failed('personal Blocks v2 first block must be the queue table')
    if not (isinstance(blocks[1], dict) and blocks[1].get('type') == 'context'):
        raise Failed('personal Blocks v2 second block must be the interval context')

    tables = 0
    total = 0
    total_chars = len(text)
    for block in blocks:
        b_count, b_chars, b_tables = _validate_block_tree(
            block, 'personal Blocks v2', allow_dividers=False
        )
        total += b_count
        total_chars += b_chars
        tables += b_tables
    if tables != 1:
        raise Failed(f'personal Blocks v2 payload must have exactly 1 table, found {tables}')
    rows = blocks[0]['rows']
    headers = tuple(cell['text'] for cell in rows[0])
    row_labels = tuple(row[0]['text'] for row in rows[1:])
    if headers != PERSONAL_TABLE_HEADERS or row_labels != PERSONAL_TABLE_ROWS:
        raise Failed('personal Blocks v2 table headers or rows do not match contract')
    if total > MAX_TOTAL_BLOCKS:
        raise Failed(f'personal Blocks v2 payload exceeds {MAX_TOTAL_BLOCKS} blocks ({total})')
    if total_chars > MAX_MESSAGE_CHARS:
        raise Failed(f'personal Blocks v2 payload exceeds {MAX_MESSAGE_CHARS} characters ({total_chars})')


def extract_pilot_receipt(answer, secret=''):
    """Extract only allowlisted, non-secret delivery confirmation fields from Slack."""
    ok = answer.get('ok') is True
    channel = (
        sanitize_warning(scrub_secret(answer.get('channel'), secret), limit=64)
        if isinstance(answer.get('channel'), str) and answer['channel']
        else None
    )
    ts = (
        sanitize_warning(scrub_secret(answer.get('ts'), secret), limit=64)
        if isinstance(answer.get('ts'), str) and answer['ts']
        else None
    )
    warning = sanitize_warning(scrub_secret(answer.get('warning'), secret))
    metadata = answer.get('response_metadata')
    raw_warnings = metadata.get('warnings') if isinstance(metadata, dict) else None
    response_warnings = []
    if isinstance(raw_warnings, list):
        for item in raw_warnings[:20]:
            cleaned = sanitize_warning(scrub_secret(item, secret))
            if cleaned:
                response_warnings.append(cleaned)
    msg = answer.get('message')
    msg_blocks = msg.get('blocks') if isinstance(msg, dict) else None
    confirmed_blocks = (
        isinstance(msg_blocks, list)
        and bool(msg_blocks)
        and any(isinstance(b, dict) and b.get('type') == 'table' for b in msg_blocks)
    )
    return {
        'ok': ok,
        'channel': channel,
        'ts': ts,
        'warning': warning,
        'response_warnings': response_warnings,
        'confirmed_blocks': confirmed_blocks,
    }


class _DirSyncError(OSError):
    """Raised when atomic file replacement succeeded but containing-directory fsync failed."""


def _fsync_dir(dir_path):
    """Flush directory entry updates (creates and atomic renames) to storage."""
    flags = os.O_RDONLY | getattr(os, 'O_DIRECTORY', 0)
    fd = os.open(dir_path, flags)
    try:
        os.fsync(fd)
    finally:
        os.close(fd)


def _write_bytes_atomic(path, raw_bytes):
    dest = Path(path)
    dest.parent.mkdir(parents=True, exist_ok=True)
    tmp_path = None
    try:
        with tempfile.NamedTemporaryFile(
            mode='wb',
            dir=dest.parent,
            prefix=f'.{dest.name}.',
            suffix='.tmp',
            delete=False,
        ) as tmp:
            tmp_path = Path(tmp.name)
            tmp.write(raw_bytes)
            tmp.flush()
            os.fsync(tmp.fileno())
        os.replace(tmp_path, dest)
        tmp_path = None
    finally:
        if tmp_path is not None:
            try:
                tmp_path.unlink(missing_ok=True)
            except OSError:
                pass
    try:
        _fsync_dir(dest.parent)
    except OSError as e:
        raise _DirSyncError(str(e)) from None


def write_pilot_artifact(path, artifact):
    if not path:
        return
    _write_bytes_atomic(path, (json.dumps(artifact, indent=2) + '\n').encode('utf-8'))


def format_receipt_summary(receipt, secret=''):
    channel = (
        sanitize_warning(scrub_secret(receipt.get('channel'), secret), limit=64)
        if receipt.get('channel')
        else None
    )
    ts = (
        sanitize_warning(scrub_secret(receipt.get('ts'), secret), limit=64)
        if receipt.get('ts')
        else None
    )
    return f"channel={channel}, ts={ts}, confirmed_blocks={receipt.get('confirmed_blocks')}"


def _canonical_artifact_path(path):
    """Resolve `path` once so locking, reading, and atomic replacement target
    the exact same underlying file (even through symlink aliases)."""
    return Path(os.path.realpath(path)) if path else None


def _same_file(path_a, path_b):
    return bool(path_a and path_b) and _canonical_artifact_path(path_a) == _canonical_artifact_path(path_b)


@contextmanager
def _artifact_lock(canonical_path):
    """Acquire a non-blocking exclusive POSIX lock on the canonical artifact's
    sidecar lock file so concurrent preview, diagnostic, and live writes cannot
    race or erase prior send evidence."""
    lock_path = canonical_path.with_name(f'.{canonical_path.name}.lock')
    lock_path.parent.mkdir(parents=True, exist_ok=True)
    lock_file = open(lock_path, 'a+', encoding='utf-8')
    try:
        fcntl.flock(lock_file.fileno(), fcntl.LOCK_EX | fcntl.LOCK_NB)
        yield
    finally:
        try:
            fcntl.flock(lock_file.fileno(), fcntl.LOCK_UN)
        except OSError:
            pass
        try:
            lock_file.close()
        except OSError:
            pass


def _write_diagnostic_pilot_artifact(
    artifact_path, artifact, *, personal_only=False, require_existing_dir=False
):
    """Persist an early refusal artifact under the canonical artifact lock only
    when no pilot operation holds the lock and no prior send evidence exists."""
    canonical = _canonical_artifact_path(artifact_path)
    if canonical is None:
        return
    if require_existing_dir and not canonical.parent.is_dir():
        return
    check = _has_personal_send_evidence if personal_only else _has_prior_send_evidence
    try:
        with _artifact_lock(canonical):
            if check(canonical):
                return
            write_pilot_artifact(canonical, artifact)
    except BlockingIOError:
        return
    except OSError as e:
        print(f'::error::could not write pilot artifact: {type(e).__name__}')


def _has_personal_send_evidence(path):
    """True when `path` exists and either records personal-blocks-pilot send
    evidence or cannot be read/parsed cleanly to rule it out."""
    if not path:
        return False
    p = Path(path)
    try:
        raw = p.read_text(encoding='utf-8')
    except FileNotFoundError:
        return False
    except (OSError, UnicodeDecodeError):
        return True
    try:
        data = json.loads(raw)
    except ValueError:
        return True
    if not isinstance(data, dict):
        return True
    if data.get('mode') != 'personal-blocks-pilot':
        return False
    return bool(
        data.get('sent') is True
        or data.get('send_attempted') not in (None, False)
        or data.get('receipt') is not None
    )


def _has_prior_send_evidence(path):
    """True when `path` already exists and records a prior send attempt,
    delivery, receipt, or unreadable state that must not be overwritten."""
    if not path:
        return False
    p = Path(path)
    try:
        raw = p.read_text(encoding='utf-8')
    except FileNotFoundError:
        return False
    except (OSError, UnicodeDecodeError):
        return True
    try:
        data = json.loads(raw)
    except ValueError:
        return True
    if not isinstance(data, dict):
        return True
    return bool(
        data.get('sent') is True
        or data.get('send_attempted') not in (None, False)
        or data.get('receipt') is not None
    )


def load_prepared_personal_payload(path, recipient_uid):
    """Load and verify an untouched dry-run personal-blocks-pilot artifact
    so live send posts the exact immutable payload uploaded before send."""
    try:
        raw = Path(path).read_text(encoding='utf-8')
        data = json.loads(raw)
    except (OSError, UnicodeDecodeError, ValueError) as e:
        raise Failed(f'invalid prepared pilot payload ({type(e).__name__})') from None
    if not isinstance(data, dict):
        raise Failed('prepared pilot payload must be a JSON object')
    if data.get('mode') != 'personal-blocks-pilot':
        raise Failed('prepared pilot payload has wrong mode')
    if data.get('sent') is not False:
        raise Failed('prepared pilot payload was already sent or lacks sent=false')
    if data.get('send_attempted') not in (None, False):
        raise Failed('prepared pilot payload already records a send attempt; do not resend')
    if data.get('error') is not None or data.get('receipt') is not None:
        raise Failed('prepared pilot payload records a prior error or receipt; do not resend')
    if data.get('recipient_login') != PILOT_RECIPIENT:
        raise Failed('prepared pilot payload has wrong recipient_login')
    if data.get('endpoint') != PERSONAL_BLOCKS_V2_ENDPOINT:
        raise Failed('prepared pilot payload has wrong endpoint')
    payload = data.get('payload')
    if not isinstance(payload, dict):
        raise Failed('prepared pilot payload is missing outbound payload')
    text = payload.get('text')
    blocks = payload.get('blocks')
    validate_personal_v2_blocks(blocks, text)
    expected = {**message(recipient_uid, text), 'blocks': blocks}
    if payload != expected:
        raise Failed('prepared pilot payload does not match canonical outbound contract')
    return expected


def run_personal_blocks_pilot(
    now, recipient_uid, poster, summary, artifact_path=None, prepared_payload_path=None
):
    """Send or preview ONLY the personal Blocks v2 digest (queue table + best next action)
    as a single DM to configured shumkov (no team digest, no channel, no fallback, no retry)."""
    if not (isinstance(recipient_uid, str) and USER_ID.fullmatch(recipient_uid)):
        raise Failed(f'{PILOT_RECIPIENT} has no valid Slack user ID in slack.json')

    secret = poster.token or ''
    safe_service = sanitize_service_url(poster.service, secret)
    artifact = {
        'mode': 'personal-blocks-pilot',
        'sent': False,
        'service': safe_service,
        'endpoint': PERSONAL_BLOCKS_V2_ENDPOINT,
        'recipient_login': PILOT_RECIPIENT,
        'payload': None,
        'receipt': None,
        'error': None,
    }
    previews = []
    outcome = None
    base_error = None
    pre_send_write_failed = False
    send_attempted = False
    canonical_artifact = _canonical_artifact_path(artifact_path)
    lock_cm = None
    try:
        try:
            if poster.send:
                if canonical_artifact is None:
                    pre_send_write_failed = True
                    raise Failed('--personal-blocks-pilot --send requires --pilot-artifact')
                if prepared_payload_path is not None and not _same_file(prepared_payload_path, canonical_artifact):
                    pre_send_write_failed = True
                    raise Failed('--prepared-payload must match --pilot-artifact (in-place send contract)')
                if not canonical_artifact.parent.is_dir():
                    pre_send_write_failed = True
                    raise Failed('pilot artifact directory does not exist for --send')
            if canonical_artifact is not None:
                lock_cm = _artifact_lock(canonical_artifact)
                try:
                    lock_cm.__enter__()
                except BlockingIOError:
                    lock_cm = None
                    pre_send_write_failed = True
                    raise Failed(
                        'another personal pilot operation is already in progress for this artifact; do not resend'
                    ) from None
                except OSError as e:
                    lock_cm = None
                    pre_send_write_failed = True
                    raise Failed(f'could not lock pilot artifact ({type(e).__name__})') from None
            prepared_original_bytes = None
            if prepared_payload_path is not None:
                try:
                    payload = load_prepared_personal_payload(canonical_artifact, recipient_uid)
                    prepared_original_bytes = canonical_artifact.read_bytes()
                except Exception:
                    pre_send_write_failed = True
                    raise
                text = payload['text']
            else:
                if canonical_artifact is not None and _has_prior_send_evidence(canonical_artifact):
                    pre_send_write_failed = True
                    raise Failed(
                        'pilot artifact already records a prior send attempt or receipt; do not resend'
                    )
                text, blocks = poster.personal_blocks_v2_message()
                # Construct outbound Slack message strictly locally, ignoring any extra
                # service fields.
                payload = {**message(recipient_uid, text), 'blocks': blocks}
            artifact['payload'] = payload
            if poster.send:
                # Persist durable send-attempt guard atomically BEFORE calling Slack so
                # a crash, timeout, or post-send write error still blocks any resend.
                artifact['send_attempted'] = True
                artifact['error'] = (
                    'FAILED: send attempt in progress or interrupted; delivery unknown; do not resend'
                )
                try:
                    write_pilot_artifact(canonical_artifact, artifact)
                except OSError as e:
                    pre_send_write_failed = True
                    err_type = 'OSError' if isinstance(e, _DirSyncError) else type(e).__name__
                    if prepared_original_bytes is not None:
                        try:
                            _write_bytes_atomic(canonical_artifact, prepared_original_bytes)
                        except _DirSyncError:
                            raise Failed(
                                f'could not persist pilot payload before send ({err_type}); '
                                'Slack was not contacted; prepared artifact was restored on disk, '
                                'but directory sync failed'
                            ) from None
                        except OSError:
                            raise Failed(
                                f'could not persist pilot payload before send ({err_type}); '
                                'Slack was not contacted, but could not restore prepared artifact; inspect before retrying'
                            ) from None
                        raise Failed(
                            f'could not persist pilot payload before send ({err_type}); '
                            'Slack was not contacted and prepared artifact was restored'
                        ) from None
                    pre_post_artifact = {
                        **artifact,
                        'send_attempted': False,
                        'error': (
                            f'FAILED: could not persist pilot payload before send ({err_type}); '
                            'Slack was not contacted'
                        ),
                    }
                    try:
                        write_pilot_artifact(canonical_artifact, pre_post_artifact)
                    except _DirSyncError:
                        raise Failed(
                            f'could not persist pilot payload before send ({err_type}); '
                            'Slack was not contacted; pre-POST failure was written to disk, '
                            'but directory sync failed'
                        ) from None
                    except OSError:
                        raise Failed(
                            f'could not persist pilot payload before send ({err_type}); '
                            'Slack was not contacted, but could not clear attempt marker; inspect before retrying'
                        ) from None
                    raise Failed(
                        f'could not persist pilot payload before send ({err_type}); Slack was not contacted'
                    ) from None
                # Single send attempt only: never retry or fall back to legacy/text.
                send_attempted = True
                answer = poster.slack('chat.postMessage', payload)
                raw_channel = answer.get('channel')
                raw_ts = answer.get('ts')
                receipt = extract_pilot_receipt(answer, secret=secret)
                artifact['receipt'] = receipt
                if not (receipt['ok'] and isinstance(raw_ts, str) and raw_ts.strip() and receipt['ts']):
                    raise Failed('Slack receipt missing delivery timestamp')
                if not (isinstance(raw_channel, str) and DM_CHANNEL_ID.fullmatch(raw_channel)):
                    raise Failed('Slack receipt did not confirm a DM channel')
                if not receipt['confirmed_blocks']:
                    raise Failed('Slack accepted the message without native personal blocks')
                artifact['sent'] = True
                artifact['error'] = None
                outcome = f"sent (personal-blocks pilot; ts={receipt['ts']})"
            else:
                previews.append((f'{PILOT_RECIPIENT} (personal-blocks pilot)', text))
                outcome = 'previewed (personal-blocks pilot)'
        except Exception as e:
            base_error = sanitize_warning(scrub_secret(failure(e), secret), limit=300) or 'FAILED: unexpected_error'
            r = artifact.get('receipt')
            if isinstance(r, dict) and r.get('ok') is True:
                outcome = f'{base_error} ({format_receipt_summary(r, secret)}); do not resend'
            elif send_attempted and not isinstance(e, BlocksRejected):
                outcome = f'{base_error}; delivery unknown; do not resend'
            else:
                outcome = base_error
            artifact['error'] = outcome

        if not pre_send_write_failed and canonical_artifact is not None:
            try:
                write_pilot_artifact(canonical_artifact, artifact)
            except OSError as e:
                print(f'::error::could not write pilot artifact: {type(e).__name__}')
                r = artifact.get('receipt')
                if artifact['sent'] and isinstance(r, dict):
                    outcome = (
                        f'FAILED: artifact write failed after send '
                        f'({format_receipt_summary(r, secret)}); do not resend'
                    )
                elif isinstance(r, dict) and r.get('ok') is True:
                    prefix = base_error or outcome
                    outcome = (
                        f'{prefix}; artifact write failed '
                        f'({format_receipt_summary(r, secret)}); do not resend'
                    )
                elif isinstance(r, dict):
                    outcome = f'{outcome}; artifact write failed ({format_receipt_summary(r, secret)})'
                elif not outcome.startswith('FAILED'):
                    outcome = f'FAILED: artifact write failed ({type(e).__name__})'
    finally:
        if lock_cm is not None:
            lock_cm.__exit__(None, None, None)

    rows = [(f'{PILOT_RECIPIENT} (personal-blocks pilot)', outcome)]
    report = [f'## Slack personal-blocks pilot, {now:%a %Y-%m-%d %H:%M} UTC'
              f'{" (dry run: nothing sent)" if not poster.send else ""}', '',
              '| To | Outcome |', '|---|---|']
    report += [f'| {target} | {out} |' for target, out in rows]
    for target, text in previews:
        f = fence(text)
        report += ['', f'### {target}', '', f, text.rstrip('\n'), f]
    summary('\n'.join(report) + '\n')
    return rows


def run_team_blocks_pilot(now, configured_channel, users, poster, summary, artifact_path=None):
    """Send or preview ONLY the team Blocks digest as a single DM to configured shumkov."""
    recipient_uid = users.get(PILOT_RECIPIENT)
    if not (isinstance(recipient_uid, str) and USER_ID.fullmatch(recipient_uid)):
        raise Failed(f'{PILOT_RECIPIENT} has no valid Slack user ID in slack.json')

    artifact = {
        'mode': 'team-blocks-pilot',
        'sent': False,
        'service': poster.service,
        'endpoint': TEAM_BLOCKS_ENDPOINT,
        'recipient_login': PILOT_RECIPIENT,
        'payload': None,
        'receipt': None,
        'error': None,
    }
    previews = []
    outcome = None
    base_error = None
    pre_send_write_failed = False
    canonical_artifact = _canonical_artifact_path(artifact_path)
    lock_cm = None
    try:
        try:
            if canonical_artifact is not None:
                lock_cm = _artifact_lock(canonical_artifact)
                try:
                    lock_cm.__enter__()
                except BlockingIOError:
                    lock_cm = None
                    pre_send_write_failed = True
                    raise Failed(
                        'another pilot operation is already in progress for this artifact; choose a fresh artifact path'
                    ) from None
                except OSError as e:
                    lock_cm = None
                    pre_send_write_failed = True
                    raise Failed(f'could not lock pilot artifact ({type(e).__name__})') from None
                if _has_personal_send_evidence(canonical_artifact):
                    pre_send_write_failed = True
                    raise Failed(
                        'pilot artifact records prior personal send evidence; choose a fresh artifact path'
                    )
            text, blocks = poster.team_blocks_message()
            text = fit(text, poster.service + '/#/?stage=review')
            payload = {**message(recipient_uid, text), 'blocks': blocks}
            artifact['payload'] = payload
            if poster.send:
                # Persist the exact safe payload atomically BEFORE calling Slack so
                # a post-send write error can never lose the sent payload and a
                # pre-send write error aborts without posting.
                try:
                    write_pilot_artifact(canonical_artifact, artifact)
                except OSError as e:
                    pre_send_write_failed = True
                    raise Failed(f'could not persist pilot payload before send ({type(e).__name__})') from None
                # Single send attempt only: never retry or fall back to plain text.
                answer = poster.slack('chat.postMessage', payload)
                receipt = extract_pilot_receipt(answer)
                artifact['receipt'] = receipt
                if not (receipt['ok'] and receipt['ts']):
                    raise Failed('Slack receipt missing delivery timestamp')
                if not (receipt['channel'] and DM_CHANNEL_ID.fullmatch(receipt['channel'])
                        and receipt['channel'] != configured_channel):
                    raise Failed('Slack receipt did not confirm a DM channel')
                if not receipt['confirmed_blocks']:
                    raise Failed('Slack accepted the message without native team blocks')
                artifact['sent'] = True
                outcome = f"sent (team-blocks pilot; ts={receipt['ts']})"
            else:
                previews.append((f'{PILOT_RECIPIENT} (team-blocks pilot)', text))
                outcome = 'previewed (team-blocks pilot)'
        except Exception as e:
            base_error = sanitize_warning(failure(e), limit=300) or 'FAILED: unexpected_error'
            r = artifact.get('receipt')
            if isinstance(r, dict) and r.get('ok') is True:
                outcome = f'{base_error} ({format_receipt_summary(r)}); do not resend'
            else:
                outcome = base_error
            artifact['error'] = outcome

        if not pre_send_write_failed and canonical_artifact is not None:
            try:
                write_pilot_artifact(canonical_artifact, artifact)
            except OSError as e:
                print(f'::error::could not write pilot artifact: {type(e).__name__}')
                r = artifact.get('receipt')
                if artifact['sent'] and isinstance(r, dict):
                    outcome = (
                        f'FAILED: artifact write failed after send '
                        f'({format_receipt_summary(r)}); do not resend'
                    )
                elif isinstance(r, dict) and r.get('ok') is True:
                    prefix = base_error or outcome
                    outcome = (
                        f'{prefix}; artifact write failed '
                        f'({format_receipt_summary(r)}); do not resend'
                    )
                elif isinstance(r, dict):
                    outcome = f'{outcome}; artifact write failed ({format_receipt_summary(r)})'
                elif not outcome.startswith('FAILED'):
                    outcome = f'FAILED: artifact write failed ({type(e).__name__})'
    finally:
        if lock_cm is not None:
            lock_cm.__exit__(None, None, None)

    rows = [(f'{PILOT_RECIPIENT} (team-blocks pilot)', outcome)]
    report = [f'## Slack team-blocks pilot, {now:%a %Y-%m-%d %H:%M} UTC'
              f'{" (dry run: nothing sent)" if not poster.send else ""}', '',
              '| To | Outcome |', '|---|---|']
    report += [f'| {target} | {out} |' for target, out in rows]
    for target, text in previews:
        f = fence(text)
        report += ['', f'### {target}', '', f, text.rstrip('\n'), f]
    summary('\n'.join(report) + '\n')
    return rows


def run(now, channel, users, poster, force, summary, only=None):
    """Send or preview what is due at `now`; returns (target, outcome) rows."""
    rows = []
    previews = []
    if only:
        channel, users, force = users[only], {only: users[only]}, True

    def deliver(target, destination, path, link, personal=False):
        if personal:
            text, blocks, warning, has_qualifying_work = poster.personal_message(path)
            if not only and has_qualifying_work is False:
                rows.append((target, 'skipped: nothing owed or waiting'))
                return
        else:
            text, blocks, warning = poster.team_message()
        text = fit(text, link)
        warning = poster.post(destination, text, blocks) or warning
        if not poster.send:
            previews.append((target, text))
        outcome = 'sent' if poster.send else 'previewed'
        if warning:
            print(f'::warning::{target}: using text because {warning}')
            outcome += f' (text fallback: {warning})'
        rows.append((target, outcome))

    if force or channel_due(now):
        try:
            deliver('channel', channel, None, poster.service + '/')
        except Exception as e:
            rows.append(('channel', failure(e)))
    else:
        rows.append(('channel', 'not due'))

    for login, user in sorted(users.items(), key=lambda u: u[0].lower()):
        if user is None:
            rows.append((login, 'no Slack ID'))
            continue
        try:
            offset = poster.tz_offset(user) if poster.token and not force else None
            if not (force or dm_due(now, offset)):
                rows.append((login, 'not due'))
                continue
            if not only and not poster.waits_on(login):
                rows.append((login, 'skipped: nothing owed or waiting'))
                continue
            quoted = urllib.parse.quote(login)
            deliver(login, user, f'/api/v1/people/{quoted}',
                    f'{poster.service}/#/people/{quoted}', personal=True)
        except Exception as e:
            rows.append((login, failure(e)))

    report = [f'## Slack digest, {now:%a %Y-%m-%d %H:%M} UTC'
              f'{" (dry run: nothing sent)" if not poster.send else ""}', '',
              '| To | Outcome |', '|---|---|']
    report += [f'| {target} | {outcome} |' for target, outcome in rows]
    for target, text in previews:
        f = fence(text)
        report += ['', f'### {target}', '', f, text.rstrip('\n'), f]
    summary('\n'.join(report) + '\n')
    return rows


def main(argv=None, env=os.environ, http=http, now=None, config=CONFIG):
    parser = argparse.ArgumentParser(description=__doc__.split('\n')[0])
    parser.add_argument('--send', action='store_true', help='send to Slack; otherwise preview only')
    parser.add_argument('--force', action='store_true', help='send everything now, whatever the clock')
    parser.add_argument('--only', metavar='LOGIN',
                        help='test send: this person gets their digest and the team digest as DMs, nobody else anything')
    parser.add_argument('--team-blocks-pilot', action='store_true',
                        help='pilot mode: send only the team Blocks digest as a single DM to configured shumkov')
    parser.add_argument('--personal-blocks-pilot', action='store_true',
                        help='pilot mode: send only the personal Blocks v2 digest as a single DM to configured shumkov')
    parser.add_argument('--pilot-artifact', metavar='PATH',
                        help='write non-secret pilot payload and Slack receipt JSON to PATH')
    parser.add_argument('--prepared-payload', metavar='PATH',
                        help='send in-place the exact immutable payload previously written to PATH by --personal-blocks-pilot (must match --pilot-artifact)')
    parser.add_argument('--run-attempt', type=int, default=1,
                        help='workflow run attempt number (live personal pilot refuses attempts > 1)')
    parser.add_argument('--service', default=SERVICE)
    args = parser.parse_args(argv)
    if args.run_attempt < 1:
        parser.error('--run-attempt must be >= 1')
    if args.team_blocks_pilot and args.personal_blocks_pilot:
        parser.error('--team-blocks-pilot and --personal-blocks-pilot cannot be combined')
    if args.prepared_payload is not None and not (args.personal_blocks_pilot and args.send):
        parser.error('--prepared-payload requires --personal-blocks-pilot --send')
    if args.prepared_payload is not None and not _same_file(args.prepared_payload, args.pilot_artifact):
        parser.error('--prepared-payload must match --pilot-artifact (in-place send contract)')

    def summary(text):
        print(text)
        path = env.get('GITHUB_STEP_SUMMARY')
        if path:
            with open(path, 'a') as f:
                f.write(text)

    token = env.get('PR_REVIEW_SLACK_BOT_TOKEN', '')
    if args.personal_blocks_pilot:
        if args.force:
            parser.error('--personal-blocks-pilot cannot be combined with --force')
        if args.only is not None and args.only != PILOT_RECIPIENT:
            parser.error(f'--personal-blocks-pilot only targets {PILOT_RECIPIENT!r}')
        try:
            service_base = validate_pilot_service_base(args.service)
        except ValueError as e:
            parser.error(f'--personal-blocks-pilot: {e}')
        try:
            recipient_uid = load_pilot_recipient(config, PILOT_RECIPIENT)
        except ValueError as e:
            parser.error(f'--personal-blocks-pilot: {e}')
        if args.send and not args.pilot_artifact:
            err = 'FAILED: --personal-blocks-pilot --send requires --pilot-artifact'
            print(f'::error::{err}')
            return 1
        if args.send and args.run_attempt > 1:
            err = (
                f'FAILED: refusing to resend on workflow rerun (run_attempt={args.run_attempt} > 1); '
                'inspect attempt 1 and Slack DM before a fresh dispatch; do not resend'
            )
            if args.prepared_payload is None:
                _write_diagnostic_pilot_artifact(args.pilot_artifact, {
                    'mode': 'personal-blocks-pilot',
                    'sent': False,
                    'service': sanitize_service_url(service_base, token),
                    'endpoint': PERSONAL_BLOCKS_V2_ENDPOINT,
                    'recipient_login': PILOT_RECIPIENT,
                    'payload': None,
                    'receipt': None,
                    'error': err,
                }, require_existing_dir=True)
            print(f'::error::{err}')
            return 1
        if args.send and not token:
            err = 'FAILED: --personal-blocks-pilot --send requires PR_REVIEW_SLACK_BOT_TOKEN'
            if args.prepared_payload is None:
                _write_diagnostic_pilot_artifact(args.pilot_artifact, {
                    'mode': 'personal-blocks-pilot',
                    'sent': False,
                    'service': sanitize_service_url(service_base),
                    'endpoint': PERSONAL_BLOCKS_V2_ENDPOINT,
                    'recipient_login': PILOT_RECIPIENT,
                    'payload': None,
                    'receipt': None,
                    'error': err,
                }, require_existing_dir=True)
            print(f'::error::{err}')
            return 1
        poster = Poster(http, service_base, token, bool(args.send), dm_blocks=False)
        rows = run_personal_blocks_pilot(
            now or datetime.now(timezone.utc),
            recipient_uid,
            poster,
            summary,
            args.pilot_artifact,
            prepared_payload_path=args.prepared_payload,
        )
        failed = [target for target, outcome in rows if outcome.startswith('FAILED')]
        if failed:
            print(f'::error::Slack personal-blocks pilot failed for: {", ".join(failed)}')
            return 1
        return 0

    channel, users = load_config(config)
    if args.team_blocks_pilot:
        if args.force:
            parser.error('--team-blocks-pilot cannot be combined with --force')
        if args.only is not None and args.only != PILOT_RECIPIENT:
            parser.error(f'--team-blocks-pilot only targets {PILOT_RECIPIENT!r}')
        if not users.get(PILOT_RECIPIENT):
            parser.error(f'--team-blocks-pilot requires {PILOT_RECIPIENT!r} to have a Slack ID in slack.json')
    elif args.only is not None and not users.get(args.only):
        parser.error(f'--only {args.only!r} has no Slack ID in slack.json')

    if args.team_blocks_pilot:
        if args.send and not token:
            err = 'FAILED: --team-blocks-pilot --send requires PR_REVIEW_SLACK_BOT_TOKEN'
            _write_diagnostic_pilot_artifact(args.pilot_artifact, {
                'mode': 'team-blocks-pilot',
                'sent': False,
                'service': args.service.rstrip('/'),
                'endpoint': TEAM_BLOCKS_ENDPOINT,
                'recipient_login': PILOT_RECIPIENT,
                'payload': None,
                'receipt': None,
                'error': err,
            }, personal_only=True)
            print(f'::error::{err}')
            return 1
        poster = Poster(http, args.service, token, bool(args.send), dm_blocks=False)
        rows = run_team_blocks_pilot(
            now or datetime.now(timezone.utc), channel, users, poster, summary, args.pilot_artifact
        )
        failed = [target for target, outcome in rows if outcome.startswith('FAILED')]
        if failed:
            print(f'::error::Slack team-blocks pilot failed for: {", ".join(failed)}')
            return 1
        return 0

    send = bool(args.send and token and (channel or args.only))
    if args.send and not send:
        print('Dry run: ' + ('the bot token is not set' if not token else 'slack.json has no channel_id'))
    poster = Poster(http, args.service, token, send, env.get('PR_REVIEW_SLACK_DM_BLOCKS') == 'true')

    rows = run(now or datetime.now(timezone.utc), channel, users, poster, args.force, summary, args.only)
    failed = [target for target, outcome in rows if outcome.startswith('FAILED')]
    if failed:
        print(f'::error::Slack digest failed for: {", ".join(failed)}')
        return 1
    return 0


if __name__ == '__main__':
    sys.exit(main())
