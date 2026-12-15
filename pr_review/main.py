"""Read and reconcile a repository's PR Hygiene policy using trusted repository data."""

import argparse
import copy
import hashlib
import json
import os
import re
from collections import Counter
from concurrent.futures import ThreadPoolExecutor
from datetime import datetime, timezone
from pathlib import Path
import sys

from . import push, telemetry
from .github import (AREAS_KEPT, DIFF_MARKER, STATE_MARKER, STATE_PATTERN, GitHub, GitHubError, current_checklist,
                     parse_controller_diff, parse_controller_state, _written_at)
from .policy import (CHECKLIST_END, CHECKLIST_HEAD, CHECKLIST_START, LABEL_FOR_STATE, MOVE_MARKER, NUDGE_MARKER, RETIRED_LABELS,
                     STATE_LABELS, THREAD_LEFT_OPEN, admit, codeowners, diff_print, effective_admission, evaluate,
                     fingerprint, governs, is_engine, machine_author, missing_paths, recorded_reservation, trunk, validate_policy,
                     _latest_reviews)
from .registry import POLICIES, entry_for, load_registry, policy_path

WAIVED_LABEL = 'bot-review-skipped'
NUDGES_PER_RUN = 1



def clock():
    """The current instant. The engine reads the time here and nowhere else."""
    return datetime.now(timezone.utc)


def utc_now():
    return clock().isoformat(timespec='seconds').replace('+00:00', 'Z')


def context_fingerprint(prs, author):
    """What this author's admission depends on, and nothing more.

    Hashing every open pull request made any push anywhere in the repository
    during a run demote the pull request being published to pending, and on an
    active repository something moves every few minutes. Only the author's own
    pull requests decide their slots.
    """
    # The fields admit() reads and no others: a push to another of the
    # author's pull requests changes its head, and their slots not at all.
    fields = ('number', 'base', 'stack_base', 'draft', 'state')
    values = [tuple(pr.get(k) for k in fields) for pr in prs if pr['author'].lower() == author.lower()]
    return hashlib.sha256(json.dumps(sorted(values), sort_keys=True).encode()).hexdigest()


def load_histories(api, selected, histories=None):
    """Admission evidence for every candidate, in one query rather than two each."""
    histories = api.histories([pr['number'] for pr in selected]) if histories is None else histories
    loaded = []
    for pr in selected:
        history = histories.get(pr['number'])
        if history is None:
            # A partial read cannot prove that an existing reservation ended.
            raise GitHubError(f"PR #{pr['number']}: admission history unavailable")
        state, comment_id = parse_controller_state(history['comments'])
        if state is not None and state['number'] != pr['number']:
            raise GitHubError('Controller admission history belongs to another PR')
        loaded.append(dict(pr, comments=history['comments'], controller_state=state,
                           controller_comment_id=comment_id, lifecycle_at=history['lifecycle_at'],
                           controller_diff=parse_controller_diff(history['comments'], pr['number'])))
    return loaded


def admission_conflicts(policy, candidates):
    counts = {}
    for pr in candidates:
        if (pr['state'] == 'open' and not pr['draft'] and governs(policy, trunk(pr))
                and effective_admission(pr)):
            author = pr['author'].lower()
            counts[author] = counts.get(author, 0) + 1
    return {author for author, count in counts.items() if count > policy['max_active_prs']}


def admission_fingerprint(candidates):
    return sorted((p['number'], recorded_reservation(p), p.get('lifecycle_at'),
                   (p.get('controller_state') or {}).get('ready_since')) for p in candidates)


# How far apart the scheduled sweeps that call periodic_batch actually are. The
# cursor is read from the clock rather than stored, so this has to match the
# caller workflow's cron: bucketing by a shorter interval advances the cursor
# further than one batch per sweep and leaves the skipped PRs unswept for ever.
SWEEP_SECONDS = 3600


def periodic_batch(prs, size, epoch_seconds=None, cadence=SWEEP_SECONDS):
    """Rotate a bounded slice without a persisted scheduler cursor."""
    if type(size) is not int or size < 1:
        raise ValueError('Batch size must be positive')
    if type(cadence) is not int or cadence < 1:
        raise ValueError('Sweep cadence must be positive')
    ordered = sorted(prs, key=lambda p: p['number'])
    if not ordered:
        return []
    seconds = clock().timestamp() if epoch_seconds is None else epoch_seconds
    start = (int(seconds // cadence) * size) % len(ordered)
    return [ordered[(start + offset) % len(ordered)] for offset in range(min(size, len(ordered)))]


# Three intervening scans per hour. The fourth quarter-hour belongs to the sweep.
BUILD_SCAN_SECONDS = 900
BUILD_SCAN_SIZE = 12


def needs_status_retry(recorded, published):
    """Compare a same-head record with the public status, allowing its display spellings."""
    if published is None:
        return bool(recorded)
    state, description = published
    if state == 'foreign':
        # A different publisher can overwrite the context even before this controller
        # has a record comment. Only the writer can establish a fresh verdict.
        return True
    token = description.partition(': ')[0]
    if state == 'pending' and (token == 'waiting-build' or description == 'Evaluating current review policy'
                               or description.endswith('; reconciliation required')):
        return True
    if state == 'error':
        # A completed configuration error intentionally preserves the prior verified record.
        return description == 'Incomplete policy evidence; reconciliation required'
    if not recorded:
        return False
    if recorded == 'waiting-author':
        recorded = 'waiting-self-review'
    if token in ('Missing human approval', 'Human review unresolved'):
        token = 'too-many-open-prs'
    expected = 'success' if recorded == 'ready-to-merge' else 'pending'
    return (state, token) != (expected, recorded)


def frequent_scan_batch(api, candidates):
    waiting = []
    others = []
    for pr in candidates:
        record = pr.get('controller_state') or {}
        recorded = record.get('state') if record.get('head') == pr['head'] else None
        if recorded == 'waiting-build':
            waiting.append(pr)
        else:
            others.append((pr, recorded))
    try:
        statuses = api.policy_statuses([pr['head'] for pr, _ in others]) if others else {}
    except GitHubError as error:
        if not waiting:
            raise
        print(f'Policy status scan unavailable ({error}); processing recorded build waits', file=sys.stderr)
        statuses = {}
    waiting.extend(pr for pr, recorded in others
                   if pr['head'] in statuses and needs_status_retry(recorded, statuses[pr['head']]))
    # Count actual scan slots. Counting the hourly sweep as a fourth scan
    # would skip the same slice forever with e.g. 48 candidates.
    hours, quarter = divmod(int(clock().timestamp()) // BUILD_SCAN_SECONDS, 4)
    tick = hours * 3 + max(0, quarter - 1)
    return periodic_batch(waiting, BUILD_SCAN_SIZE, epoch_seconds=tick * BUILD_SCAN_SECONDS, cadence=BUILD_SCAN_SECONDS)


def policy_indexed(policy, pr, known_numbers=()):
    """Select evidence-bearing peers; visible marks locate records but do not grant admission."""
    return (governs(policy, trunk(pr)) or pr['number'] in known_numbers
            or bool(pr.get('controller_state')) or bool(recorded_reservation(pr)) or pr.get('reservation_unknown', False)
            or bool(set(pr.get('labels') or []) & set(STATE_LABELS))
            or current_checklist(pr.get('body')) is not None)


def author_histories(api, policy, prs, known_numbers=()):
    """Probe unmarked peers without making unrelated histories a publication dependency."""
    required = [p for p in prs if policy_indexed(policy, p, known_numbers)]
    probes = [p for p in prs if not policy_indexed(policy, p, known_numbers)]
    loaded = load_histories(api, required)
    if not probes:
        return loaded
    try:
        histories = api.histories([p['number'] for p in probes])
    except GitHubError:
        histories = {}
    uncertain = []
    for pr in probes:
        try:
            found = load_histories(api, [pr], histories=histories)[0]
        except GitHubError:
            uncertain.append(pr)
            continue
        if found.get('controller_state'):
            loaded.append(found)
    if uncertain:
        try:
            present = {p['number'] for p in api.open_prs(inventory_only=True)}
        except GitHubError:
            present = {p['number'] for p in uncertain}
        for pr in uncertain:
            if pr['number'] in present:
                # No visible marks does not prove that a reservation never
                # committed. Only an authoritative absence can release it.
                loaded.append(dict(pr, reservation_unknown=True, controller_state=None,
                                   comments=[], lifecycle_at=None))
                print(f"PR #{pr['number']}: peer reservation evidence unavailable; new admissions deferred", file=sys.stderr)
    return loaded


def collect(api, policy, number=None, apply=False, reconcile_author=False, batch_size=None,
            waiting_on_build=False, author=None, numbers=None, failure_scope='event'):
    """Load global admission history, then full evidence for requested PRs."""
    prs = api.open_prs(stack_author=author)
    selected = ([p for p in prs if p['author'].casefold() == author.casefold()] if author else
                [p for p in prs if governs(policy, trunk(p))])
    batch_numbers = None
    if batch_size is not None:
        if number is not None:
            raise ValueError('Batch selection cannot be combined with a PR selector')
        batch = periodic_batch(selected, batch_size)
        batch_numbers = {p['number'] for p in batch}
        authors = {p['author'].lower() for p in batch}
        selected = [p for p in selected if p['author'].lower() in authors]
    if number is not None:
        principal = next((p for p in prs if p['number'] == number), None) or api.pull(number)
        selected = [p for p in selected if p['author'].lower() == principal['author'].lower()]
    try:
        candidates = (author_histories(api, policy, selected, numbers or ()) if author
                      else load_histories(api, selected))
        requested = [p for p in candidates if number is None or p['number'] == number]
        if numbers is not None:
            # Frozen event targets are refreshed inside the author's lock. The
            # full open list remains intact for the dashboard's closure index.
            targets = set(numbers)
            for target in targets:
                current = api.pull(target)
                if current['author'].casefold() != author.casefold():
                    raise GitHubError('Discovered PR author changed; rediscovery required')
            peers = sorted((p for p in candidates if p['number'] not in targets
                            and ((p.get('controller_state') or {}).get('ready_since') or recorded_reservation(p))),
                           key=lambda p: (not bool(recorded_reservation(p)),
                                          (p.get('controller_state') or {}).get('ready_since') or '', p['number']))
            requested = [p for p in candidates if p['number'] in targets] + peers[:12]
        if number is not None and reconcile_author:
            peers = sorted((p for p in candidates if p['number'] != number
                            and ((p.get('controller_state') or {}).get('ready_since')
                                 or recorded_reservation(p))),
                           key=lambda p: (not bool(recorded_reservation(p)),
                                          (p.get('controller_state') or {}).get('ready_since') or '', p['number']))
            requested = [p for p in candidates if p['number'] == number] + peers[:12]
        if batch_numbers is not None:
            requested = [p for p in requested if p['number'] in batch_numbers]
        if waiting_on_build:
            requested = frequent_scan_batch(api, candidates)
        requested = [p for p in requested if policy_indexed(policy, p)]
        if number is not None and not requested and not reconcile_author:
            raise GitHubError(f'PR #{number} is not open on a configured target branch')
        with ThreadPoolExecutor(max_workers=4) as pool:
            # load_histories already read these comments and this transition for
            # every candidate in one query; the snapshot reuses that read.
            def snapshot(p):
                try:
                    return api.snapshot(p['number'], policy,
                                        history={'comments': p['comments'], 'lifecycle_at': p['lifecycle_at']})
                except GitHubError as error:
                    return error
            taken = list(pool.map(snapshot, requested))
        # Admission was decided above, from every candidate's history, so one
        # pull request whose evidence could not be read invalidates only itself.
        # Marking everything selected — which a full pass makes everything
        # open — turned one rate-limited read into a repository-wide outage.
        snapshots = []
        for p, taken_one in zip(requested, taken):
            if isinstance(taken_one, GitHubError):
                print(f"PR #{p['number']}: {taken_one}; its status says so", file=sys.stderr)
                if apply:
                    _mark_unreadable(api, policy, p)
                continue
            snapshots.append(taken_one)
        return prs, candidates, snapshots
    except GitHubError:
        if apply:
            # A read the whole selection depends on failed: the history every
            # candidate shares, or the build scan's status read for a head
            # with no record. The run cannot go on, and what that leaves
            # untrustworthy depends on why it was started. An event says this
            # pull request's evidence changed: the status it carries may be
            # stale and must not stay green. Its author's other pull requests
            # had no event, and a slot only decides whether reviewers are
            # asked, never whether a pull request passes, so the verdicts
            # they carry are as good as before. A sweep or a build scan picks
            # its pull requests by the clock or by their record, not because
            # any of them changed: the work did not happen, and the failed
            # job says so. The scan looks again at its next run, and the
            # rotation comes back to the sweep's batch. Marking everything
            # they selected would turn one timed-out query into a repository
            # of red heads, each unmergeable until the rotation reached it. A
            # full pass exists to replace every head's status with one
            # computed now, so when it cannot read, no earlier verdict is
            # trusted.
            if numbers is not None:
                unreadable = ([p for p in selected if p['number'] in set(numbers)]
                              if failure_scope in {'event', 'all'} else [])
            elif number is not None:
                unreadable = [p for p in selected if p['number'] == number]
            elif batch_size is not None or waiting_on_build:
                unreadable = []
            else:
                unreadable = selected
            for pr in unreadable:
                _mark_unreadable(api, policy, pr)
        raise


def _mark_unreadable(api, policy, pr):
    try:
        current = api.pull(pr['number'])
        if current['state'] == 'open' and current['head'] == pr['head'] and governs(policy, trunk(current)):
            if any(p['number'] != current['number'] and p['head'] == current['head'] for p in api.open_prs(inventory_only=True)):
                return
            api.post_status(current['head'], 'error', 'Incomplete policy evidence; reconciliation required')
    except GitHubError:
        print(f"PR #{pr['number']}: unable to publish evidence error status", file=sys.stderr)


def _mark_configuration_error(repository, policy, number, author=None):
    """Invalidate only a verified event target, never infer a sweep from an error.

    If even the repository/branch scope is unreadable, the failed Actions job
    is the diagnostic. Drafts cannot merge, and commit-scoped statuses cannot
    isolate a head shared with another PR: neither is a safe error-write target.
    """
    if (type(number) is not int or number < 1 or not isinstance(policy, dict)
            or policy.get('repository') != repository):
        return
    branches = policy.get('target_branches')
    if (not isinstance(branches, list) or not branches
            or any(not isinstance(branch, str) or not branch.strip() for branch in branches)):
        return
    api = GitHub(repository)
    try:
        current = api.pull(number)
        if author and current['author'].casefold() != author.casefold():
            return
        if current['state'] != 'open' or current['draft'] or not governs(policy, trunk(current)):
            return
        if any(pr['number'] != number and pr['head'] == current['head'] for pr in api.open_prs(inventory_only=True)):
            print(f'PR #{number}: shared head; configuration error reported by the workflow only', file=sys.stderr)
            return
        confirmed = api.pull(number)
        identity = ('head', 'base', 'stack_base', 'state', 'draft')
        if any(confirmed.get(key) != current.get(key) for key in identity):
            return
        run_id = os.environ.get('GITHUB_RUN_ID', '')
        url = f'https://github.com/{repository}/actions/runs/{run_id}' if re.fullmatch(r'[0-9]+', run_id) else None
        api.post_status(current['head'], 'error', 'Invalid policy configuration; inspect workflow log', target_url=url)
    except GitHubError:
        print(f'PR #{number}: unable to publish configuration error status', file=sys.stderr)


def _was_ours(api, pr, apply):
    """Whether this controller's record comment is still on a pull request it no longer governs."""
    if not apply:
        return False
    try:
        return bool(bot_comments(dict(pr, comments=api.comments(pr['number'])), STATE_MARKER))
    except GitHubError:
        return False


def clear_marks(api, policy, prs, apply=False):
    """Take this controller's marks off a pull request it no longer governs.

    A pull request rebased onto a branch outside the policy is never selected
    again, so its labels and its checklist stayed exactly as they were the day
    it left — a pull request wearing `waiting-bots` and `bot-review-skipped`
    two days after this controller stopped looking at it, which reads as a
    verdict and is not one. The record comment stays, saying why nothing is
    checked, and keeps what was said about each diff; the review slot and the
    review clock it held are given up (see `_set_aside_record`).

    A name this controller has retired goes too, but only where it left a
    mark of its own: `ready-to-merge` is ordinary English, and a pull request
    that was never governed may be wearing somebody else's.
    """
    mine = set(STATE_LABELS) | {WAIVED_LABEL}
    for pr in prs:
        if pr['state'] != 'open' or governs(policy, trunk(pr)):
            continue
        labels = set(pr.get('labels') or [])
        block = current_checklist(pr.get('body'))
        # A retired name on its own proves nothing — `ready-to-merge` is
        # ordinary English — so the record comment is what says whether this
        # controller put it there. That read costs a request and is spent only
        # on the few pull requests still wearing one. A pull request with no
        # mark at all is not read at all: a record comment with no label and
        # no checklist beside it, a draft rebased away, shows as an empty line
        # and is not worth a request against every pull request every sweep.
        if not labels & mine and block is None:
            if not (labels & set(RETIRED_LABELS) and _was_ours(api, pr, apply)):
                continue
        stale = sorted(labels & (mine | set(RETIRED_LABELS)))
        print(f"PR #{pr['number']}: no longer governed ({pr['base']}); clearing "
              + ', '.join(filter(None, [', '.join(stale), 'the checklist' if block else ''])), file=sys.stderr)
        if not apply:
            continue
        # The record goes first: if it cannot be written, the marks stay and
        # the next sweep comes back to it.
        current = api.pull(pr['number'])
        if (not same_pr_identity(current, pr) or current.get('labels') != pr.get('labels')
                or current.get('body') != pr.get('body')):
            continue
        if not _set_aside_record(api, current):
            continue
        for label in stale:
            try:
                api.set_label(pr['number'], label, False, pr.get('labels') or [])
            except GitHubError:
                print(f"PR #{pr['number']}: could not remove {label}", file=sys.stderr)
        if block is not None:
            try:
                api.remove_checklist(pr['number'])
            except GitHubError as error:
                print(f"PR #{pr['number']}: could not remove the checklist: {error}", file=sys.stderr)


def _set_aside_record(api, pr):
    """Keep what was said about each diff; give up the review slot and clock.

    A pull request that leaves the policy and comes back is treated like one
    converted to draft and back: it queues for a slot again and its review
    wait starts again, instead of displacing whoever was admitted while it
    was away or counting the time away as waiting. What the bots and the
    author said about each diff is kept byte for byte, so none of it is asked
    again. Only the current record — the one written last — is rewritten:
    rewriting an older one too could make its stale state the newest.
    Returns whether the pull request may lose its marks now.
    """
    try:
        # Read where each comment's editor is known: without it a forged
        # record cannot be told from this controller's own, and the record
        # reader refuses what the comments listing read.
        comments = api.histories([pr['number']]).get(pr['number'], {'comments': []})['comments']
        state, comment_id = parse_controller_state(comments)
    except GitHubError as error:
        print(f"PR #{pr['number']}: could not read the record comment: {error}", file=sys.stderr)
        return False
    if comment_id is None or state.get('number') != pr['number']:
        return True
    holder = next(c for c in comments if c['id'] == comment_id)
    diff_line = next((line for line in holder['body'].partition('\n\n')[0].split('\n')
                      if line.startswith(DIFF_MARKER)), None)
    base = pr['base'].replace('`', '')
    note = (f"PR Hygiene is not checking this pull request: it targets `{base}`, outside the policy. "
            "What was said about its diffs is kept for when it returns; it will queue for a review slot again.")
    marker, _, display = GitHub.state_comment_body(
        dict(state, admitted_at=None, ready_since=None, state='not-governed'), note).partition('\n\n')
    body = marker + (f'\n{diff_line}' if diff_line else '') + '\n\n' + display
    if body == holder['body']:
        return True
    try:
        api.edit_comment(comment_id, body)
    except GitHubError as error:
        print(f"PR #{pr['number']}: could not update the record comment: {error}", file=sys.stderr)
        return False
    return True


def notification_evidence(pr):
    """Review evidence including the build that can release a merge notification.

    The ready status latch and first status timestamp are effects of this controller's writes, not evidence.
    Conversation comments are left out too. The commands they carry are met before a pull request waits for
    approval, and counting the discussion would rewrite the record on every comment.
    """
    evidence = {key: value for key, value in pr.items() if key not in {'ready_published', 'head_seen_at'}}
    return fingerprint(dict(evidence, comments=[], notification_build=pr.get('build')))


def state_record(pr, result, context):
    record = {key: result.get(key) for key in
            ('number', 'head', 'admitted_at', 'ready_since', 'state')} | {
                'version': 1, 'evidence': notification_evidence(pr), 'context': context}
    if result['state'] == 'configuration-error' and (pr.get('controller_state') or {}).get('head'):
        # An unknown observation must not move an existing episode to a new
        # head before complete evidence can establish diff continuity.
        record['head'] = pr['controller_state']['head']
        # Preserve the last verified verdict through an unknown observation.
        # A stored legacy reservation alone does not prove humans were invited.
        record['state'] = pr['controller_state'].get('state') or record['state']
        record['evidence'] = pr['controller_state'].get('evidence', record['evidence'])
    return record


def diff_record(pr, result):
    """The diff this pull request carries and the commits that have carried it.

    Beside the record, not inside it: the record's schema is an exact set of
    keys, and an engine that predates this would refuse one carrying more and
    report a configuration error on every pull request in its repository.
    """
    if not result.get('number'):
        return None
    print_now = diff_print(pr)
    # A verdict that stopped before any area was read keeps what the record
    # held. Past the cap the areas are not written at all, and every area is
    # carried by the whole diff alone, as before they were kept.
    areas = (result['reviewed_areas'] if 'reviewed_areas' in result
             else (pr.get('controller_diff') or {}).get('areas')) or {}
    areas = areas if len(areas) <= AREAS_KEPT else {}
    if not print_now and not areas:
        return None
    record = {'number': result['number']}
    if print_now:
        record.update(diff=print_now,
                      diff_heads=(result.get('reviewed_heads') or [pr['head']])[-20:],
                      diff_seen=result.get('reviewed_since') or pr.get('head_seen_at'))
    if areas:
        record['areas'] = areas
    return record


SAFE_PATH = re.compile(r'[A-Za-z0-9._/@+-]+')
MOVE_STATES = {'waiting-self-review': 'waiting-self-review', 'waiting-author': 'waiting-self-review',
               'waiting-bots': 'waiting-bots', 'too-many-open-prs': 'too-many-open-prs',
               'ready-for-human': 'ready-for-human', 'ready-to-merge': 'ready-to-merge'}
# The states that wait only on a human approval, with or without a review slot.
APPROVAL_WAITS = ('ready-for-human', 'too-many-open-prs')
POINTER = 'PR Hygiene: the checklist is in the description.'
SELF_REVIEW_PROMPT = '<!-- pr-hygiene:self-review-prompt -->'


def _files(files):
    """A few paths, quoted only when safe: a path is the pull request's to choose."""
    safe = [f for f in files if SAFE_PATH.fullmatch(f)]
    if not safe:
        return f'{len(files)} files'
    shown = ', '.join(f'`{f}`' for f in safe[:3])
    return shown + (f' and {len(files) - 3} more' if len(files) > 3 else '')


STATUS_LIMIT = 140
# The move line's only characters outside ASCII, and the backticks GitHub
# does not render in a status. A status is plain text; one GitHub refused
# would be refused on every verdict and turn every pull request red.
STATUS_FOLD = (('`', ''), ('—', '-'), ('·', '|'), ('✓', 'done'))


def status_description(result):
    """The status's words: the state, then what is owed, as the move comment says it.

    The state is what comes before the first `: ` — no state's name holds
    one — so whatever reads the status back still finds it. The unmet review
    requirement stays separate from automatic reviewer routing, and a state
    nobody is told a move in, a green check, a bot author's self-review move
    and a line that would not be plain printable ASCII say the state alone.
    Cut at a word to what GitHub keeps.
    """
    if result['state'] == 'too-many-open-prs':
        approvals = next(item for item in result['checklist'] if item['item'] == 'approvals')
        return 'Human review unresolved' if approvals['awaiting'] else 'Missing human approval'
    token = 'waiting-self-review' if result['state'] == 'waiting-author' else result['state']
    if result['state'] == 'ready-to-merge':
        return token
    line = move_line(result)
    if line is None:
        return token
    if token == 'waiting-self-review' and _items(result).get('self_review', {}).get('bot_author'):
        return token
    for unsafe, plain in STATUS_FOLD:
        line = line.replace(unsafe, plain)
    said = f'{token}: {line}'
    # Anything else a line might come to hold — a character GitHub could
    # refuse, a line break, a mention a status cannot deliver — is not sent.
    if '@' in said or not all(' ' <= c <= '~' for c in said):
        return token
    if len(said) <= STATUS_LIMIT:
        return said
    return said[:STATUS_LIMIT - 2].rsplit(' ', 1)[0] + '...'


def checklist_block(result):
    """The description's block: every requirement, met or not, checked when met.

    Merge requirements are checkboxes; reviewer admission is informational.
    An author with an approval in hand can see which files it did not cover,
    before anyone has to ask.
    """
    items = {item['item']: item for item in result.get('checklist') or []}
    if not items:
        return None
    box = lambda done: '[x]' if done else '[ ]'
    lines = [CHECKLIST_START, CHECKLIST_HEAD.format(result['head']), f"# PR Hygiene · `{result['head'][:7]}`"]
    bots = items['bots']
    line = f"- {box(bots['done'])} Bots — {' · '.join(bots['lines'])}"
    if bots['skippable']:
        line += ' — `/skip-bots` proceeds without the ones not yet reported'
    lines.append(line)
    attest = items['self_review']
    if attest['bot_author']:
        # A plain bullet: ticking a box here would attest, and cost whoever
        # ticked it their approval.
        lines.append('- Self-review — not asked of a bot author')
    elif attest['address']:
        lines.append(f"- {box(attest['done'])} Self-review — address {'; '.join(attest['address'])}, "
                     "then tick this box or post `/self-reviewed`")
    elif attest['done']:
        lines.append('- [x] Self-review — done; again after any push')
    else:
        lines.append('- [ ] Self-review — tick this box or post `/self-reviewed`')
    # Somebody posted it who is not the author. It cannot count, and saying so
    # is the difference between a pull request that moves and one whose author
    # believes it already has.
    if attest['on_their_behalf'] and not attest['done'] and not attest['bot_author']:
        # Say what to do about it: whoever posted it has read the diff, they
        # are simply not holding the pull request yet. Assigning themselves
        # makes what they already wrote count.
        who = ', '.join('@' + name for name in attest['on_their_behalf'])
        lines[-1] += (f' — {who} attested to it. If you have taken this pull request over, '
                      'assign it to yourself and that counts')
    slot = items['slot']
    if not slot['done']:
        lines.append(f"- Reviewer requests paused — your {slot['limit']} review slots are occupied; "
                     "this PR is excluded from reviewers' queues. Required approvals still count without a slot.")
    build = items['build']
    text = {'green': 'Build green', 'failed': 'Build failed', 'running': 'Build running'}.get(build['state'], f"Build {build['state']}")
    if build['latched'] and not build['done']:
        text += ' — review was already requested; it still has to pass to merge'
    lines.append(f"- {box(build['done'])} {text}")
    approvals = items['approvals']
    areas = approvals['areas']
    if all(a.get('owned') for a in areas) and not approvals['awaiting']:
        lines.append(f"- {box(approvals['done'])} Approvals — you own every area touched; none needed")
    else:
        # A plain bullet, not a task: a task parent counts in GitHub's N-of-M
        # beside its children and the bar would read double.
        lines.append('- Approvals')
        for area in areas:
            name = area_name(area['area'])
            if area.get('owned'):
                lines.append(f'  - [x] {name} — you own it')
            elif area['approved_by']:
                lines.append(f"  - [x] {name} ({_files(area['files'])}) — approved by {', '.join(area['approved_by'])}")
            else:
                who = ' or '.join(area['approvers']) or 'nobody may approve: everyone who could attested to it'
                lines.append(f"  - [ ] {name} ({_files(area['files'])}) — {who}")
        for objection in approvals['awaiting']:
            who = _thread_objector(objection)
            if who is None:
                lines.append(f'  - [ ] {objection} — waiting for them to re-review or dismiss')
            else:
                approved = ' (their approval counts)' if who in _approved(areas) else ''
                lines.append(f'  - [ ] {objection} — resolve every thread they left open{approved}')
    lines.append('')
    lines.append('When every merge requirement is met, the `PR Hygiene` check passes. '
                 'Reviewer limits do not block merging; other required GitHub checks and protections still apply.')
    lines.append(CHECKLIST_END)
    return '\n'.join(lines)


def area_name(area, code=True):
    if area == 'fallback':
        return 'files with no dedicated owner'
    return f'`{area}`' if code else area


def _thread_objector(objection):
    """Whose objection this line is, lowercased, when all it holds is a review thread nobody has resolved."""
    return objection[:-len(THREAD_LEFT_OPEN)].lower() if objection.endswith(THREAD_LEFT_OPEN) else None


def _threads_only(result):
    """The objectors, lowercased, holding the pull request only by a review thread nobody has resolved.

    `evaluate` writes one line per objector: changes requested, or else a
    thread left open. One worded any other way is not taken for a thread,
    and its objector is asked to re-review, as every objector used to be.
    """
    return {who for who in map(_thread_objector, result.get('objections') or []) if who is not None}


def _approved(areas):
    """Everyone whose approval counts for one of these areas, lowercased."""
    return {name.lower() for area in areas if not area.get('owned') for name in area['approved_by']}


def asks(result, code=True):
    """What review a pull request still waits for: each area nobody has approved, then the objectors.

    An area lists everyone who may approve it — any one of them is enough —
    and one nobody may approve says so, so an empty ask never reads as a met one.
    An objector who requested changes is asked to re-review. One held only by
    a thread is asked for the thread, which anybody who may resolve it can
    do; their approval, where it counts, is said after it, so it never reads
    as lost, and a status cut short keeps the ask.
    """
    parts = []
    for area in result.get('approvals') or []:
        if not area.get('owned') and not area['approved_by']:
            parts.append(f"{area_name(area['area'], code)}: {' or '.join(area['approvers']) or 'nobody may approve'}")
    objectors = result.get('objectors') or []
    if objectors:
        threads = _threads_only(result)
        rereview = [o for o in objectors if o.lower() not in threads]
        if rereview:
            parts.append('re-review or resolve: ' + ', '.join(rereview))
        approved = _approved(result.get('approvals') or [])
        for objector in objectors:
            if objector.lower() in threads:
                parts.append(f'resolve every review thread {objector} left open'
                             + (' (their approval counts)' if objector.lower() in approved else ''))
    return parts


def your_part(result, logins, code=True):
    """The areas one person (all of their logins) may approve and nobody has, and what their own objection needs."""
    mine = {login.lower() for login in logins}
    parts = []
    for area in result.get('approvals') or []:
        if area.get('owned') or area['approved_by'] or not mine & {a.lower() for a in area['approvers']}:
            continue
        others = [a for a in area['approvers'] if a.lower() not in mine]
        parts.append(area_name(area['area'], code) + (f" (you or {' or '.join(others)})" if others else ''))
    owed = [o for o in result.get('objectors') or [] if o.lower() in mine]
    if owed:
        threads = _threads_only(result)
        if all(o.lower() in threads for o in owed):
            approved = _approved(result.get('approvals') or [])
            parts.append('resolve every review thread you left open'
                         + (' (your approval counts)' if all(o.lower() in approved for o in owed) else ''))
        else:
            parts.append('re-review or resolve your objection')
    return ' · '.join(parts)


def review_text(row, user=None):
    """The review half of a report's next action: what is needed, and the user's own part of it."""
    text = 'needs ' + (' · '.join(asks(row)) or 'an owner')
    part = your_part(row, [user]) if user else ''
    return text + (f'; your part: {part}' if part else '')


def _items(result):
    return {item['item']: item for item in result.get('checklist') or []}


def announced_move(result, pr=None, policy=None):
    """Whether this move is announced with a new comment: only where no review or request tells whoever takes it.

    Plain attestation prompts, empty diffs, slot waits and newly green heads
    need a handoff. Fresh objections and reviewer requests already deliver
    one through GitHub. A newly counted approval can deliver green itself.
    """
    move = MOVE_STATES.get(result['state'])
    items = _items(result)
    if move == 'ready-to-merge':
        previous = (pr or {}).get('controller_state') or {}
        if previous.get('head') == result['head'] and previous.get('state') == 'ready-to-merge':
            return False
        if pr and policy and previous.get('head') == result['head'] and previous.get('state') in APPROVAL_WAITS:
            counted = _approved(result.get('approvals') or [])
            holder = next((c for c in bot_comments(pr, STATE_MARKER)
                           if c['id'] == pr.get('controller_comment_id')), None)
            # Remove the counted approvals submitted since the record was
            # written together. Matching its evidence proves nothing else
            # changed; approvals already recorded must stay in the comparison.
            # Whole-second ties are safe only when that fingerprint matches.
            since = _written_at(holder) if holder else None
            approvals = [r for r in pr['reviews']
                         if r['user'].lower() in counted and r['state'].upper() == 'APPROVED']
            boundary = datetime.fromisoformat(since.replace('Z', '+00:00')) if since else None
            after, tied = set(), set()
            for review in approvals if boundary else []:
                at = datetime.fromisoformat(review['submitted_at'].replace('Z', '+00:00'))
                if at > boundary:
                    after.add(review['id'])
                elif at == boundary:
                    tied.add(review['id'])
            # A review can arrive between the snapshot and the record write.
            # Try timestamp ties separately, then the whole counted set,
            # without searching subsets of approvals.
            for removed in dict.fromkeys(map(frozenset, (after, after | tied, {r['id'] for r in approvals}))):
                if not removed:
                    continue
                before = dict(pr, reviews=[r for r in pr['reviews'] if r['id'] not in removed])
                if notification_evidence(before) == previous.get('evidence') and evaluate(
                        policy, before, previous.get('admitted_at'), utc_now(), slot_gate=False)['state'] == 'ready-for-human':
                    return False
        return True
    if move == 'too-many-open-prs':
        return True
    return move == 'waiting-self-review' and (
        not items or items['bots']['done'] and (
            not items['self_review']['address'] or result.get('objections_predate_diff', False)))


def move_text(result):
    """The move comment's words, under the marker that says which move and which head."""
    line = move_line(result)
    if line is None:
        return None
    pointer = '\nFull checklist in the description.' if result.get('checklist') else ''
    return f"{MOVE_MARKER} state={MOVE_STATES[result['state']]} sha={result['head']} -->\n{line}{pointer}"


def move_line(result):
    """One line for the person whose move it now is. No mentions: the comment itself notifies."""
    move = MOVE_STATES.get(result['state'])
    if move is None:
        return None
    items = _items(result)
    if move == 'waiting-bots':
        line = f"Waiting for bot review — {' · '.join(items['bots']['lines'])}."
        if items['bots']['skippable']:
            line += ' Wait for the missing reviews, or a writer can post `/skip-bots` to proceed without them; blocking findings still need addressing.'
    elif move == 'too-many-open-prs':
        line = (f"{status_description(result)}. Automatic reviewer requests are paused and this PR is excluded "
                "from reviewers' queues. Merge, close, or draft another active PR by this author to free a "
                "review slot. Required human review can be satisfied without a slot; once all merge "
                "requirements are met, PR Hygiene passes.")
    elif move == 'waiting-self-review':
        # What actually blocks it, not what usually does. A bot's own finding
        # lands in this move too, and "bots are done, post /self-reviewed" is
        # wrong three ways there: the bots are not done, the author has
        # already attested, and the thing owed goes unsaid. Which of the two
        # it is, is the bots line of the checklist — an objection to answer
        # can sit beside an open bot finding, and used to decide the wording.
        reasons = [b for b in result.get('blockers') or [] if not b.startswith('Proceeded without')]
        # A pull request with nothing to review has no checklist, and its
        # reasons are the whole of the move.
        address = items['self_review']['address'] if items else []
        if items and items['bots']['done']:
            attest = 'tick Self-review or post `/self-reviewed`'
            what = f"address {'; '.join(address)}, then {attest}" if address else attest
            line = f'Bots are done — your move: {what}.'
        else:
            what = '; '.join(reasons) or 'answer the review'
            line = f'Your move: {what}.'
    elif move == 'ready-for-human':
        line = f"Ready for review — {' · '.join(asks(result)) or 'needs an owner'}."
    else:
        line = 'Policy satisfied — this can merge.'
    return line


def _visible(comment_body):
    """A record comment's text, without the records it carries.

    There is more than one marker line now, and stripping only the first left
    the second in the text: the words never matched what this run would write,
    so the comment was rewritten on every run, and where the record had to be
    refreshed under a state that posts no words, writing it back raised.
    """
    body = comment_body
    while body.startswith(STATE_MARKER) or body.startswith(DIFF_MARKER):
        # A line somebody truncated is still that line, and leaving it in the
        # words is not harmless: the words are written back, and a write that
        # carries a marker is refused — so the pull request took an error it
        # could never leave, because the write that would repair the comment
        # is the write that fails.
        head, sep, rest = body.partition('-->')
        body = (rest if sep else head.split('\n', 1)[-1] if '\n' in head else '').lstrip('\n')
    return body.strip()


def _same(a, b):
    return (a or '').replace('\r\n', '\n').strip() == (b or '').replace('\r\n', '\n').strip()


def bot_comments(pr, marker):
    """This controller's own comments carrying `marker`, oldest first by last write.

    Its own: written under one of its identities AND carrying a record that parses
    and names this pull request. Another workflow's bot comment that quotes
    a marker is nobody's business here, least of all to edit or delete.
    """
    def own(c):
        if not is_engine(c.get('user')) or marker not in c.get('body', ''):
            return False
        found = STATE_PATTERN.findall(c.get('body', ''))
        if len(found) != 1:
            return False
        try:
            return json.loads(found[0]).get('number') == pr['number']
        except (ValueError, TypeError, AttributeError):
            return False
    return sorted((c for c in pr.get('comments', []) if own(c)),
                  key=lambda c: (_written_at(c), c.get('id', 0)))


def _hours_since(iso, now):
    from datetime import datetime
    a = datetime.fromisoformat(iso.replace('Z', '+00:00')); b = datetime.fromisoformat(now.replace('Z', '+00:00'))
    return (b - a).total_seconds() / 3600


def same_pr_identity(current, snapshot):
    return all(current.get(key) == snapshot.get(key)
               for key in ('head', 'base', 'stack_base', 'base_sha', 'draft', 'state'))


def nudge(api, pr, result, allowance):
    """Ask a bot to look at this head, at most once per head and a few per run.

    Asking is best effort: a comment that cannot be posted is reported and
    retried on the next run. It must never fail a reconciliation, because the
    waiver that eventually unblocks the pull request does not depend on it.
    """
    posted = 0
    for bot in result.get('nudge', []):
        if posted >= allowance:
            break
        current = api.pull(pr['number'])
        if current['state'] != 'open' or not same_pr_identity(current, pr):
            break
        marker = f"{NUDGE_MARKER} bot={bot} sha={pr['head']} -->"
        body = (f"{marker}\n@{bot} review\n\n"
                f"No review for `{pr['head'][:8]}` yet, so PR Hygiene is asking once. "
                f"If nothing arrives, the requirement is dropped for this commit and the pull "
                f"request is labelled `{WAIVED_LABEL}`.")
        try:
            api.comment(pr['number'], body)
            posted += 1
        except GitHubError:
            print(f"PR #{pr['number']}: could not ask {bot} to review; will retry", file=sys.stderr)
    return posted


def stale_requests(pr, result):
    """Requested people whose review is not wanted now.

    They stay asked while an area they can approve still needs an approval and
    the bots and the author are done with it — during a human objection as
    well, so the other areas can be reviewed in parallel — and while an
    objection of theirs stands. A pull request
    waiting on its build keeps everyone: a new head with the same diff waits
    there with every review carried, and asking again on green would notify
    every reviewer on every branch update. Only the requests this controller
    made are its to take back; `publish` asks GitHub who made each one.
    """
    if result['state'] == 'configuration-error':
        return []
    if (result['state'] != 'ready-for-human' or
            (recorded_reservation(pr) and result.get('admitted_at') != recorded_reservation(pr))):
        return list(pr.get('requested_reviewers') or [])
    keep = {login.lower() for login in result.get('reviewers') or []}
    keep |= {login.lower() for area in result.get('approvals') or []
             if not area['owned'] and not area['approved_by'] for login in area['approvers']}
    # Whoever still holds an objection, by a change request or in an open
    # thread, is waiting to see it answered, whatever else is going on. A
    # change request holds only while it is that person's newest decisive
    # review, as `evaluate` reads it.
    keep |= {user for user, review in _latest_reviews(pr.get('reviews') or []).items()
             if review['state'].upper() == 'CHANGES_REQUESTED'}
    keep |= {voice['user'].lower() for thread in pr.get('threads') or [] if not thread['is_resolved']
             for voice in thread.get('voices') or [dict(user=thread['author'])]}
    return [login for login in pr.get('requested_reviewers') or [] if login.lower() not in keep]


def publish(api, policy, pr, result, context_prs, apply=False, candidates=None, confirmed=None,
            reservation_writes=None):
    """Publish only after revalidating the PR and its policy evidence.

    When the evaluated status is posted on the head, or found already there,
    the pull request's number is added to `confirmed`. A run that leaves the
    head pending for the next one to reconcile adds nothing.
    """
    if not apply:
        return
    candidates = context_prs if candidates is None else candidates
    actionable = result['state'] in {'ready-for-human', 'ready-to-merge'}
    known_numbers = {p['number'] for p in candidates if p.get('controller_state')}

    def indexed(prs):
        return [p for p in prs if p['author'].lower() == pr['author'].lower()
                and policy_indexed(policy, p, known_numbers)]

    def admission_valid(expected):
        current_prs = api.open_prs(stack_author=pr['author'])
        if context_fingerprint(indexed(current_prs), pr['author']) != context:
            return False
        # Only this author's histories can change this PR's admission decision.
        relevant = [p for p in current_prs if p['author'].lower() == pr['author'].lower()]
        histories = author_histories(api, policy, relevant, known_numbers)
        baseline = indexed(expected)
        if admission_fingerprint(histories) != admission_fingerprint(baseline):
            return False
        return True

    def post_verdict():
        api.post_status(pr['head'], result['status'], status_description(result))
        if confirmed is not None:
            confirmed.add(pr['number'])

    def identity_matches():
        return same_pr_identity(api.pull(pr['number']), pr)

    if not identity_matches():
        return
    context = context_fingerprint(indexed(context_prs), pr['author'])
    if actionable and not admission_valid(candidates):
        api.post_status(pr['head'], 'pending', 'PR admission context changed; reconciliation required')
        return
    if actionable:
        api.forget_cached_access()
        current = api.snapshot(pr['number'], policy)
        if fingerprint(current) != fingerprint(pr):
            api.post_status(pr['head'], 'pending', 'Review evidence changed; reconciliation required')
            return
        if (result['state'] == 'ready-for-human' and pr.get('complete')
                and evaluate(policy, current, result.get('admitted_at'), utc_now(), slot_gate=False)['state'] != 'ready-for-human'):
            api.post_status(pr['head'], 'pending', 'Review eligibility changed; reconciliation required')
            return
    desired = state_record(pr, result, context)

    def write_record(text, comment_id):
        if reservation_writes is not None and desired.get('admitted_at'):
            reservation_writes[pr['number']] = dict(desired)
        api.upsert_state(pr['number'], desired, text, comment_id, carried)

    def finish(expected):
        # Admission history reads can be slow. Read this PR's review evidence
        # after those reads so a dismissed approval is not reused from before them.
        valid_admission = admission_valid(expected)
        api.forget_cached_access()
        final = api.snapshot(pr['number'], policy)
        if not valid_admission or fingerprint(final) != fingerprint(pr):
            api.post_status(pr['head'], 'pending', 'Review evidence changed; reconciliation required')
            return
        check = evaluate(policy, final, result.get('admitted_at'), utc_now())
        if result['status'] == 'success' and check['status'] != 'success':
            api.post_status(pr['head'], 'pending', 'Policy changed; reconciliation required')
            return
        post_verdict()

    ready = result['state'] == 'ready-for-human'
    requested = set(pr.get('requested_reviewers', []))
    # Before deciding whether anything else has to change: withdrawing a
    # request is not a reason to set the status pending, and a verdict that
    # is already green must not flicker for it.
    stale = stale_requests(pr, result)
    if stale:
        try:
            # A request somebody made themselves stays theirs, whoever it
            # names: an author who asks a reviewer the day a pull request
            # opens has decided that, not this controller.
            asked = api.review_requesters(pr['number'], stale)
            if (recorded_reservation(pr) and result.get('admitted_at') != recorded_reservation(pr)
                    and any(not asked.get(login.lower()) for login in stale)):
                unknown = ', '.join(login for login in stale if not asked.get(login.lower()))
                raise GitHubError(f'Unknown request ownership for {unknown}; reservation retained; inspect request history')
            stale = [login for login in stale if is_engine(asked.get(login.lower()))]
            if stale:
                api.withdraw_reviewers(pr['number'], stale)
                requested -= set(stale)
        except GitHubError as error:
            print(f"PR #{pr['number']}: review requests left as they are ({error}); the next run tries again",
                  file=sys.stderr)
            if recorded_reservation(pr) and result.get('admitted_at') != recorded_reservation(pr):
                if result['status'] != 'success':
                    raise GitHubError('Reservation retained until automatic requests can be withdrawn') from error
                desired.update(admitted_at=recorded_reservation(pr),
                               ready_since=(pr.get('controller_state') or {}).get('ready_since'))
                result['slot_occupied'] = not machine_author(policy, pr)
    missing = [u for u in result.get('reviewers', []) if u not in requested] if ready else []
    labels = pr.get('labels', [])
    wanted = ({LABEL_FOR_STATE[result['state']]} if result['state'] in LABEL_FOR_STATE else set()) \
             | ({WAIVED_LABEL} if result.get('waived') else set())
    managed = set(STATE_LABELS) | set(RETIRED_LABELS) | {WAIVED_LABEL}
    label_correct = set(labels) & managed == wanted
    # The description carries the checklist; a draft's does not (its author is
    # still writing it, and nobody reviews a draft). A description with no room
    # for it is left alone, and not fought over on every run.
    body_now = pr.get('body') or ''
    block = None if result['state'] == 'draft' else checklist_block(result)
    fits = block is None or len(body_now) - len(current_checklist(body_now) or '') + len(block) + 2 <= 65536
    stale_block = block is None and current_checklist(body_now) is not None
    block_correct = not stale_block and (block is None or not fits or _same(current_checklist(body_now), block))
    # The record lives in this controller's newest comment, whichever kind. It
    # is refreshed there silently whenever what it holds has changed — the
    # state, the head, the admission, the waiting time — never by a new
    # comment: a new comment is a notification, and a record is not news.
    holders = bot_comments(pr, STATE_MARKER)
    # The holder is the comment the record was read from — the one written
    # last — not the one created last.
    holder = next((c for c in holders if c['id'] == pr.get('controller_comment_id')), holders[-1] if holders else None)
    recorded = pr.get('controller_state') or {}
    record_fields = ('state', 'head', 'admitted_at', 'ready_since')
    record_correct = holder is None or all(recorded.get(k) == desired.get(k) for k in record_fields)
    if result['state'] in APPROVAL_WAITS:
        record_correct = record_correct and recorded.get('evidence') == desired.get('evidence')
    # The diff beside the record is what tells the next run whether a push was
    # new work. A run that leaves it behind teaches the next one nothing.
    if record_correct and holder is not None:
        record_correct = (pr.get('controller_diff') or None) == (diff_record(pr, result) or None)
    move = MOVE_STATES.get(result['state'])
    # Nothing is told its move: there is nobody there to take it.
    move_body = move_text(result) if move and not (machine_author(policy, pr) and move == 'waiting-self-review') else None
    # An announcement is made when the move passes to somebody and is kept
    # current in place while it stays with them. The move going to someone
    # else and coming back takes it out of their hands: editing through that
    # leaves the person with nothing in their inbox, which is how three of
    # four pull requests on one repository went quiet in a day. A state nobody
    # is asked to act on, such as a build re-run or a permission read that
    # failed, is not a change of hands and must not repost. Nor is a bot or a
    # person reporting: their own review is what tells the author.
    # A move something else already told its taker about is not announced.
    # An announcement of it for this head is kept current in place. Otherwise
    # the record goes into the holder under the holder's own words, so no
    # comment reads as this move announced and a later one on this head is
    # still posted.
    was = MOVE_STATES.get(recorded.get('state'))
    announcement_heads = result.get('reviewed_heads', [pr['head']]) if move == 'waiting-self-review' else [pr['head']]
    announced = [c for c in bot_comments(pr, MOVE_MARKER)
                 if any(f'{MOVE_MARKER} state={move} sha={head} -->' in c['body'] for head in announcement_heads)
                 and (result['state'] != 'waiting-self-review' or 'Bots are done' in _visible(c['body'])
                      or SELF_REVIEW_PROMPT in c['body'])]
    same_hand = was == move or was is None
    if move == 'waiting-self-review' and holder and any(
            c['id'] == holder['id'] and SELF_REVIEW_PROMPT in c['body'] for c in announced):
        same_hand = True
    quiet = not announced_move(result, pr, policy)
    target = announced[-1] if announced and (quiet or same_hand) else None
    # A standing comment of the earlier engine that already recorded this move
    # for this head is that announcement: it becomes the move comment in place.
    # A pointer announced nothing, so the move is posted beside it.
    standing = [c for c in holders if MOVE_MARKER not in c['body']]
    if target is None and move_body and not quiet and standing and recorded.get('state') == result['state'] \
            and recorded.get('head') == pr['head'] and not _same(_visible(standing[-1]['body']), POINTER):
        target = standing[-1]
    if target is not None and holder is not None:
        # Updating the newest holder also wins when GitHub timestamps two
        # writes in the same second and the parser breaks the tie by ID.
        target = holder
    needs_holder = holder is not None or move_body is not None
    if quiet or move_body is None:
        target = holder or target
        # A state with no move keeps this head's announcement marker, so the
        # move returning after a build re-run is not announced a second time.
        marker = [line for line in _visible(target['body']).split('\n')
                  if line.startswith(MOVE_MARKER) and f'sha={pr["head"]} -->' in line] if target and move is None else []
        move_body = move_body if target in announced else '\n'.join(marker[:1] + [POINTER])
        # A bot's temporary block does not take a same-diff prompt back.
        # Keep its notification marker apart from the visible words, and drop it when
        # the move passes to human reviewers or the diff changes.
        if target and move in {None, 'waiting-bots', 'waiting-self-review'} and (
                'Bots are done' in _visible(target['body']) or SELF_REVIEW_PROMPT in target['body']):
            prompt = next((line for line in _visible(target['body']).splitlines()
                           if any(line == f'{MOVE_MARKER} state=waiting-self-review sha={head} -->'
                                  for head in result.get('reviewed_heads', [pr['head']]))), None)
            if prompt:
                move_body = '\n'.join([prompt, SELF_REVIEW_PROMPT, POINTER])
    # Drafts acquire no conversation comment until there is something to say.
    carrier = target
    move_correct = not needs_holder or (carrier is not None and _same(_visible(carrier['body']), move_body))
    kept = carrier['id'] if carrier else None
    superseded = [c for c in standing if c['id'] != kept]
    standing_correct = not superseded
    if block_correct and label_correct and not missing and move_correct and record_correct and standing_correct \
            and (not needs_holder or carrier == holder):
        # Read current evidence on every run, but avoid churning the description, labels and comments.
        if actionable:
            finish(candidates)
        else:
            post_verdict()
        return

    api.post_status(pr['head'], 'pending', 'Evaluating current review policy')
    if not identity_matches():
        return
    if stale_block:
        try:
            api.remove_checklist(pr['number'])
        except GitHubError as error:
            print(f"PR #{pr['number']}: stale checklist not removed: {error}", file=sys.stderr)
        if not identity_matches():
            return desired
    if block is not None and not block_correct:
        try:
            api.set_checklist(pr['number'], block)
        except GitHubError as error:
            # The description is the author's; the check and the labels still
            # carry the state, and one refused write must not mark the pull
            # request an error.
            print(f"PR #{pr['number']}: checklist not written: {error}", file=sys.stderr)
        if not identity_matches():
            return desired
    written = False
    carried = diff_record(pr, result)
    if needs_holder and (not move_correct or not record_correct or carrier != holder):
        write_record(move_body, kept)
        written = True
    # Persist the surviving holder before deleting any legacy records. A
    # failed deletion is retried from the holder selected on the next read.
    for old in superseded:
        try:
            api.delete_comment(old['id'])
        except GitHubError:
            print(f"PR #{pr['number']}: could not remove an old state comment", file=sys.stderr)
    if (written or superseded) and not identity_matches():
        return desired
    try:
        api.set_state_label(pr['number'], result['state'], pr.get('labels', []))
    except GitHubError:
        # The labels were read from a snapshot that another run reconciling this
        # author can invalidate, and removing a label that is already gone is a
        # 404. The state is in the status and the description either way.
        print(f"PR #{pr['number']}: could not set the state label; the status and description still carry the state",
              file=sys.stderr)
    try:
        api.set_label(pr['number'], WAIVED_LABEL, bool(result.get('waived')), pr.get('labels', []))
    except GitHubError:
        # The repository may not have the label yet. Say so and carry on: the
        # waiver is already in the status and the description, and one missing
        # label must not abort the remaining pull requests.
        print(f"PR #{pr['number']}: could not set {WAIVED_LABEL}; create the label to see waivers in listings",
              file=sys.stderr)
    if missing:
        room = max(0, 15 - len(requested))
        if len(missing) > room:
            print(f"PR #{pr['number']}: reviewer request capacity reached; "
                  f"{len(missing) - room} request(s) deferred", file=sys.stderr)
        if room:
            if not identity_matches():
                return desired
            try:
                api.request_reviewers(pr['number'], missing[:room])
            except GitHubError:
                # The room left over is read from a snapshot that another run
                # reconciling this author can invalidate, and GitHub refuses a
                # request past its own cap. The reviewers are already named in
                # the description and the status, and one refusal must not abort
                # the remaining pull requests.
                print(f"PR #{pr['number']}: could not request {', '.join(missing[:room])}; "
                      f"the description still names them", file=sys.stderr)

    if not actionable:
        if identity_matches():
            post_verdict()
        return desired

    # Review decisions and comments can change without changing the commit SHA.
    expected = [dict(p, controller_state=desired) if p['number'] == pr['number'] else p for p in candidates]
    finish(expected)
    return desired


def age(since, now):
    if not since:
        return 'not recorded'
    try:
        seconds = max(0, (datetime.fromisoformat(now.replace('Z', '+00:00'))
                          - datetime.fromisoformat(since.replace('Z', '+00:00'))).total_seconds())
    except (ValueError, TypeError, AttributeError):
        return 'unknown'
    hours = int(seconds // 3600)
    return f'{hours // 24}d {hours % 24}h' if hours >= 24 else f'{hours}h'


def cell(value):
    return str(value).replace('&', '&amp;').replace('<', '&lt;').replace('>', '&gt;').replace('|', '&#124;').replace('\n', ' ')


def selected_rows(rows, user=None):
    return [r for r in rows if not user or r['author'].lower() == user.lower()
            or user.lower() in [x.lower() for x in r.get('reviewers', [])]]


def render_report(rows, now, user=None):
    lines = [f'# PR Hygiene — {now}', '',
             'Read-only snapshot. Waiting time is for the current actionable review cycle.', '',
             '| PR | Author | Areas | State | Awaiting review | Next action |',
             '| --- | --- | --- | --- | --- | --- |']
    for r in selected_rows(rows, user):
        next_action = '; '.join(r.get('blockers', [])) or 'Policy satisfied; check remaining GitHub gates'
        if r['state'] == 'ready-for-human':
            next_action += '; ' + review_text(r, user)
        link = f"[#{r['number']}: {cell(r.get('title', ''))}]({r.get('url', '')})"
        lines.append('| ' + ' | '.join([link, cell(r['author']), cell(', '.join(r.get('areas', []))),
                                      cell(r['state']), age(r.get('admitted_at') or
                                          (r.get('ready_since') if r['state'] == 'ready-for-human' else None), now), cell(next_action)]) + ' |')
    if not selected_rows(rows, user):
        lines += ['', 'No matching PRs.']
    return '\n'.join(lines) + '\n'


def telemetry_states(policy, snapshots, now, payload):
    """Per PR, what the review system last said about the head it is awaiting."""
    if not payload:
        return {}
    states = {}
    for pr in snapshots:
        state = telemetry.head_state(payload, policy['repository'], pr['number'],
                                     pr['head'], pr.get('head_seen_at'), now)
        if state:
            states[pr['number']] = {telemetry.BOT: state}
    return states


def evaluate_snapshots(policy, context, candidates, snapshots, now, payload=None):
    """Use the same policy decisions for local enforcement and combined reports."""
    states = telemetry_states(policy, snapshots, now, payload)
    head_counts = Counter(pr['head'] for pr in context)
    observations = {pr['number']: evaluate(policy, pr, effective_admission(pr), now,
                                          states.get(pr['number']), slot_gate=False) for pr in snapshots}
    indexed = []
    for pr in candidates:
        observed = observations.get(pr['number'])
        if (observed is not None and head_counts[pr['head']] <= 1 and not pr.get('reservation_held')
                and observed['state'] != 'configuration-error'):
            observed = dict(observed)
            if observed['state'] == 'ready-for-human' and not observed['reviewers']:
                observed['state'] = 'ineligible'
            indexed.append(dict(pr, slot_observation=observed))
        else:
            indexed.append(pr)
    admissions = admit(policy, indexed, now)
    uncertain_authors = {p['author'].casefold() for p in candidates if p.get('reservation_unknown')}
    # More than five persisted admissions is a race between two runs for one
    # author. admit() keeps the five oldest, deterministically, and the surplus
    # returns to waiting for a slot on its next write — marking the whole
    # queue an error instead held every pull request of that author.
    for author in sorted(admission_conflicts(policy, candidates)):
        print(f'{author}: more than five persisted admissions; keeping the five oldest', file=sys.stderr)
    rows = []
    for pr in snapshots:
        result = evaluate(policy, pr, admissions.get(pr['number']), now, states.get(pr['number']))
        if result['state'] == 'too-many-open-prs' and pr['author'].casefold() in uncertain_authors:
            result = dict(observations[pr['number']], state='configuration-error', status='error',
                          admitted_at=None, slot_occupied=False, reviewers=[], objectors=[],
                          blockers=['Cannot confirm review-slot reservations; retry when peer evidence is available'])
        if not governs(policy, trunk(pr)):
            result.update(state='not-governed', status='pending', admitted_at=None, ready_since=None,
                          reviewers=[], slot_occupied=False)
        if head_counts[pr['head']] > 1:
            result.update(state='configuration-error', status='error', reviewers=[], objectors=[],
                          admitted_at=effective_admission(pr), slot_occupied=bool(effective_admission(pr)))
            result['blockers'].append('Another open PR shares this head; commit-scoped status is ambiguous')
        result['repository'] = policy['repository']
        rows.append(result)
    return rows


def run(argv=None):
    """The command line."""
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument('command', choices=['validate', 'codeowners', 'report', 'sync'])
    parser.add_argument('--repo', default='dashpay/platform')
    parser.add_argument('--policies-root', type=Path, default=POLICIES,
                        help='directory holding repositories.json and the policy files')
    parser.add_argument('--repository-root', type=Path,
                        help='checkout of the governed repository, for path and CODEOWNERS checks')
    parser.add_argument('--policy', type=Path, help='explicit policy file instead of the registry entry')
    parser.add_argument('--pr', type=int)
    parser.add_argument('--author', help='canonical author selected by the serialized workflow')
    parser.add_argument('--numbers', help='JSON array of frozen discovery targets')
    parser.add_argument('--failure-scope', choices=['event', 'bounded', 'all'], default='event',
                        help='origin of frozen targets, used to scope failure statuses')
    parser.add_argument('--batch-size', type=int)
    parser.add_argument('--waiting-on-build', action='store_true',
                        help='reconcile build waits and deferred or unpublished policy statuses')
    parser.add_argument('--user')
    parser.add_argument('--format', choices=['markdown', 'json'], default='markdown')
    parser.add_argument('--check', action='store_true')
    parser.add_argument('--apply', action='store_true')
    args = parser.parse_args(argv)
    numbers = json.loads(args.numbers) if args.numbers is not None else None
    if numbers is not None and (not args.author or not isinstance(numbers, list)
                                or not numbers or any(type(n) is not int or n < 1 for n in numbers)):
        parser.error('--numbers requires an author and positive PR numbers')
    if args.pr is not None and args.pr <= 0:
        parser.error('--pr must be positive')
    if args.batch_size is not None and (args.batch_size < 1 or args.command != 'sync' or args.pr is not None):
        parser.error('--batch-size requires sync, a positive size, and no --pr')
    if args.apply and args.command != 'sync':
        parser.error('--apply is only valid for sync')
    if args.apply and args.policy:
        parser.error('apply requires the registered policy, not an explicit file')
    if args.command == 'codeowners' and args.check and not args.repository_root:
        parser.error('codeowners --check requires --repository-root')
    if args.waiting_on_build and (args.pr is not None or args.batch_size is not None):
        parser.error('waiting-on-build selects its own pull requests')
    if args.apply and (os.environ.get('GITHUB_ACTIONS') != 'true'
                       or os.environ.get('GITHUB_REPOSITORY') != args.repo
                       or os.environ.get('PR_REVIEW_AUTOMATION_ENABLED') != 'true'):
        parser.error('apply is restricted to the enabled repository Actions workflow')
    apply = args.apply
    if apply and (not args.author or numbers is None
                  or os.environ.get('PR_REVIEW_SERIALIZED_AUTHOR') != args.author):
        parser.error('apply requires the author job; dispatch the PR Hygiene workflow instead')
    repository_root = args.repository_root.resolve() if args.repository_root else None
    policy = None
    try:
        registry = load_registry(args.policies_root)
        source = args.policy or policy_path(args.policies_root, entry_for(registry, args.repo))
        policy = json.loads(source.read_text())
        validate_policy(policy, repository_root if args.command == 'validate' else None)
        if repository_root is not None and args.command != 'validate':
            # The dedicated validate step reports a missing directory. Failing
            # the reconcile over it too would mark every open pull request an
            # error — and, as a required check, unmergeable — until a policy
            # change lands, for a directory someone has legitimately removed.
            for gone in missing_paths(policy, repository_root):
                print(f'Policy path {gone} is not in the target tree; reconciling anyway', file=sys.stderr)
        if policy['repository'] != args.repo:
            raise ValueError('Repository must match the registered policy')
    except (ValueError, OSError):
        if apply:
            # A PR event is not permission to turn a configuration failure into
            # a repository-wide status sweep. Batch/full runs have no validated
            # target set yet; fail the job without changing any PR status.
            targets = ([args.pr] if args.pr is not None else
                       numbers if args.author and args.failure_scope == 'event' else [])
            for target in targets:
                _mark_configuration_error(args.repo, policy, target, args.author if args.pr is None else None)
        raise
    if args.command == 'validate':
        print('Policy schema and paths are valid.' if repository_root else 'Policy schema is valid.')
        unresolved = [(a['id'], a['unresolved']) for a in policy['areas'] if a.get('unresolved')]
        if unresolved:
            print('Activation blockers: ' + json.dumps(unresolved))
        return 0
    if args.command == 'codeowners':
        generated = codeowners(policy)
        if args.check:
            locations = [repository_root / path for path in
                         ('.github/CODEOWNERS', 'CODEOWNERS', 'docs/CODEOWNERS')]
            effective = next((path for path in locations if path.is_file()), locations[0])
            if effective.read_text() != generated:
                raise GitHubError('CODEOWNERS differs from canonical policy; regenerate it')
        else:
            print(generated, end='')
        return 0

    api = GitHub(args.repo)
    read_at = utc_now()
    context, candidates, snapshots = collect(api, policy, args.pr, apply=apply,
                                           reconcile_author=args.command == 'sync', batch_size=args.batch_size,
                                           waiting_on_build=args.waiting_on_build,
                                           **({'author': args.author, 'numbers': numbers,
                                               'failure_scope': args.failure_scope} if args.author else {}))
    now = utc_now()
    # Read the review system's public page once per run, never inside evaluation:
    # that runs twice per publication and must give the same answer both times.
    payload = telemetry.fetch() if policy.get('bot_timeouts') else None
    rows = evaluate_snapshots(policy, context, candidates, snapshots, now, payload)
    nudged = 0
    failed = []
    confirmed = set()
    checked_labels = []
    published_rows = []
    reservation_writes = {}
    pending = list(snapshots)
    while pending:
        current_rows = {row['number']: row for row in (
            evaluate_snapshots(policy, context, candidates, snapshots, now, payload) if apply else rows)}
        # A failed release changes who must yield capacity. Replan before
        # selecting the next writer, so every release precedes promotion.
        pr = min(pending, key=lambda p: (
            not (recorded_reservation(p) and not current_rows[p['number']].get('admitted_at')),
            datetime.fromisoformat((current_rows[p['number']].get('ready_since') or now).replace('Z', '+00:00')),
            p['number'])) if apply else pending[0]
        pending.remove(pr)
        result = current_rows[pr['number']]
        if args.command == 'sync':
            try:
                if apply:
                    if not checked_labels:
                        # Say once which labels are missing. A POST creates one
                        # as a side effect, in a default colour — ugly, but a
                        # missing label must not mark every pull request an
                        # error under a required check.
                        for label in STATE_LABELS + (WAIVED_LABEL,):
                            try:
                                api.request('GET', f'repos/{args.repo}/labels/{label}')
                            except GitHubError:
                                print(f'Label {label} does not exist in {args.repo}; create it', file=sys.stderr)
                        checked_labels.append(True)
                    nudged += nudge(api, pr, result, NUDGES_PER_RUN - nudged)
                written = publish(api, policy, pr, result, context, apply, candidates=candidates,
                                  confirmed=confirmed, reservation_writes=reservation_writes)
                if written:
                    for candidate in candidates:
                        if candidate['number'] == pr['number']:
                            candidate['controller_state'] = written
                            candidate['reservation_held'] = bool(written.get('admitted_at') and not result.get('admitted_at'))
                    pr['controller_state'] = written
                elif apply and recorded_reservation(pr) and not result.get('admitted_at'):
                    for candidate in candidates:
                        if candidate['number'] == pr['number']:
                            candidate['reservation_held'] = True
            except GitHubError as error:
                # Every pull request selected gets its turn. Stopping at the
                # first failure left the rest with whatever status they had —
                # on a full pass, possibly a passing one from before the check
                # became the gate.
                failed.append(pr['number'])
                for candidate in candidates:
                    if candidate['number'] == pr['number']:
                        if recorded_reservation(candidate) or pr['number'] in reservation_writes:
                            candidate['reservation_held'] = True
                            if pr['number'] in reservation_writes:
                                candidate['controller_state'] = reservation_writes[pr['number']]
                print(f"PR #{pr['number']}: {error}", file=sys.stderr)
                if apply:
                    _mark_unreadable(api, policy, pr)
        published_rows.append(result)
    rows = published_rows
    if args.command == 'sync':
        # When statuses are applied, only a verdict whose status is now on its
        # head is handed over. One that failed carries an error there, and one
        # held pending for the next run to reconcile carries pending; either
        # way the board keeps its last snapshot rather than show what the gate
        # does not say. A run that applies nothing has no gate to contradict.
        handed = [r for r in rows if (r['number'] in confirmed if apply else r['number'] not in failed)]
        push.write(args.repo, read_at, context, handed)
    if failed:
        raise GitHubError(f"reconciliation failed for {', '.join(f'#{n}' for n in failed)}")
    # A sweep tidies what it passes; a run aimed at one pull request does not
    # go looking through the repository.
    if args.pr is None:
        held = {pr['number'] for pr in candidates if recorded_reservation(pr)} if apply else set()
        cleanup = [pr for pr in context if (not args.author or pr['author'].casefold() == args.author.casefold())
                   and pr['number'] not in held]
        clear_marks(api, policy, cleanup, apply and args.command == 'sync')
    rows.sort(key=lambda r: (r['state'] != 'ready-for-human', r.get('ready_since') or now, r['number']))
    if args.format == 'json':
        print(json.dumps({'generated_at': now, 'pull_requests': selected_rows(rows, args.user)}, indent=2))
    else:
        print(render_report(rows, now, args.user), end='')
    return 0


if __name__ == '__main__':
    try:
        sys.exit(run())
    except (GitHubError, ValueError, KeyError, OSError) as exc:
        print(f'PR Hygiene error: {exc}', file=sys.stderr)
        sys.exit(1)
