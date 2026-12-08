"""Deterministic ownership, review evidence and admission decisions."""

import copy
import hashlib
import json
import re
from collections import defaultdict
from datetime import datetime, timedelta
from pathlib import Path

STATE_MARKER = 'platform-pr-review-state-v1'
NUDGE_MARKER = '<!-- pr-hygiene-nudge v1'
BOTS = {'thepastaclaw', 'coderabbitai', 'coderabbitai[bot]', 'claudbot[bot]', 'manki-review', 'manki-review[bot]'}
MANKI = frozenset({'manki-review', 'manki-review[bot]'})
# Which bots a repository actually runs is a property of that repository, not of
# the review rules: requiring a producer that never reports would never resolve.
REVIEW_BOTS = ('thepastaclaw', 'coderabbitai', 'manki-review')
# What a policy that names no `required_bots` waits for. Manki is not in it: a
# repository asks for Manki by name, since most do not run it.
DEFAULT_REQUIRED_BOTS = ('thepastaclaw', 'coderabbitai')
# Bots the window never asks or drops. Manki's webhook service ignores this
# engine's comments, and the author can start it with `/manki review`, so
# only `/skip-bots` proceeds without it.
NO_WINDOW = frozenset({'manki-review'})
# The accounts this engine writes as. Its records, statuses, nudges and diff
# prints are its memory, recognised only by who wrote them. Another engine
# continuing the same pull requests under its own identity — the PR Hygiene
# App, while repositories move to it — is listed here before it writes, so
# either can carry on the other's records and a rollback starts nothing over.
ENGINE_LOGINS = frozenset({'github-actions[bot]'})


def is_engine(login):
    """Whether `login` is one of this engine's identities, in any case.

    Only the `name[bot]` spelling counts: the bare name is one a person can
    register.
    """
    return (login or '').lower() in ENGINE_LOGINS
WRITE = {'write', 'maintain', 'admin'}

# A label says whose move it is, in a listing. A red build is visible there
# already, a satisfied policy shows as a green check, a draft is not being
# reviewed and an error is loud enough — none of those carries a label.
LABEL_FOR_STATE = {'waiting-bots': 'waiting-bots',
                   'waiting-self-review': 'waiting-self-review',
                   'waiting-author': 'waiting-self-review',
                   'too-many-open-prs': 'too-many-open-prs',
                   'ready-for-human': 'ready-for-human'}
STATE_LABELS = tuple(dict.fromkeys(LABEL_FOR_STATE.values()))
# Labels this controller used to set. Cleared wherever still seen, so a
# repository that has not deleted them yet does not show two states at once.
RETIRED_LABELS = ('waiting-slot', 'waiting-build', 'waiting-author', 'ready-to-merge')
MOVE_MARKER = '<!-- pr-hygiene:move'
CHECKLIST_START = '<!-- pr-hygiene:start -->'
CHECKLIST_END = '<!-- pr-hygiene:end -->'
# The full head the checklist was written for. Its heading shows only seven
# characters, and a ticked box attests to exactly the commit it names.
CHECKLIST_HEAD = '<!-- pr-hygiene:head={} -->'
CHECKLIST_HEAD_PATTERN = re.compile(r'<!-- pr-hygiene:head=([0-9a-f]{40}) -->')
SELF_REVIEW_BOX = re.compile(r'- \[([ xX])\]( Self-review\b.*)')
# An objection held only by a review thread nobody has resolved, after the
# objector's login. Its words ask for the thread to be resolved, where
# changes requested ask for a re-review, and they tell the two apart by this.
THREAD_LEFT_OPEN = ' left a review thread unresolved'


def _time(value):
    parsed = datetime.fromisoformat(value.replace('Z', '+00:00'))
    if parsed.tzinfo is None:
        raise ValueError('Timestamp requires timezone')
    return parsed


def _fields(value, allowed, required):
    if not isinstance(value, dict) or set(value) - allowed or required - set(value):
        raise ValueError('Unknown or missing policy fields')


def _handles(values, nonempty=False):
    if not isinstance(values, list) or (nonempty and not values):
        raise ValueError('Expected handle list')
    seen = set()
    for handle in values:
        if not isinstance(handle, str) or not re.fullmatch(r'[A-Za-z0-9](?:[A-Za-z0-9-]{0,37}[A-Za-z0-9])?', handle):
            raise ValueError('Malformed GitHub handle')
        if handle.lower() in seen or handle.lower() in {'strophy', 'silvanassss'} | BOTS | {'copilot', 'dependabot'}:
            raise ValueError('Duplicate or excluded identity')
        seen.add(handle.lower())


def missing_paths(policy, root: Path):
    """Policy directories that are not in this checkout of the governed repository."""
    return sorted(prefix for area in policy['areas'] for prefix in area['paths']
                  if not (root / prefix).is_dir())


def validate_policy(policy, root: Path | None = None):
    keys = {'version', 'repository', 'fallback', 'max_active_prs', 'target_branches', 'areas'}
    _fields(policy, keys | {'required_bots', 'bot_timeouts', 'bot_authors', 'owner_exemption'}, keys)
    if type(policy.get('owner_exemption', True)) is not bool:
        raise ValueError('owner_exemption must be true or false')
    _handles(policy.get('bot_authors', []))
    timeouts = policy.get('bot_timeouts')
    if timeouts is not None:
        _fields(timeouts, {'nudge_after_hours', 'waive_after_hours'}, {'nudge_after_hours', 'waive_after_hours'})
        if any(type(timeouts[key]) is not int or not 1 <= timeouts[key] <= 168 for key in timeouts):
            raise ValueError('bot_timeouts must be whole hours between 1 and 168')
    bots = policy.get('required_bots', list(DEFAULT_REQUIRED_BOTS))
    if (not isinstance(bots, list) or len(set(bots)) != len(bots)
            or any(bot not in REVIEW_BOTS for bot in bots)):
        raise ValueError('required_bots must be a subset of ' + ', '.join(REVIEW_BOTS))
    if type(policy['version']) is not int or policy['version'] != 1:
        raise ValueError('Unsupported policy version')
    if not isinstance(policy['repository'], str) or not re.fullmatch(r'[\w.-]+/[\w.-]+', policy['repository']):
        raise ValueError('Invalid repository')
    if type(policy['max_active_prs']) is not int or policy['max_active_prs'] != 5:
        raise ValueError('Expected five active slots')
    branches = policy['target_branches']
    if not isinstance(branches, list) or not branches or any(not isinstance(x, str) or not x.strip() for x in branches) or len(set(branches)) != len(branches):
        raise ValueError('Invalid target branches')
    # `*` is the only pattern `governs` understands; anything else GitHub's
    # rules accept would be read literally and match no branch at all.
    if any(re.search(r'[?\[\]{}\\]|\*\*', x) for x in branches):
        raise ValueError('Target branch patterns support only `*`')
    _fields(policy['fallback'], {'owners', 'reviewers'}, {'owners', 'reviewers'})
    _handles(policy['fallback']['owners'], True)
    _handles(policy['fallback']['reviewers'])
    if not isinstance(policy['areas'], list):
        raise ValueError('Expected areas list')
    names, prefixes = set(), []
    for area in policy['areas']:
        _fields(area, {'id', 'paths', 'owners', 'reviewers', 'unresolved', 'metadata'}, {'id', 'paths', 'owners', 'reviewers'})
        if not isinstance(area['id'], str) or not re.fullmatch(r'[a-z0-9][a-z0-9-]*', area['id']) or area['id'] in names or area['id'] == 'fallback':
            raise ValueError('Invalid or duplicate area id')
        names.add(area['id'])
        _handles(area['owners'])
        if not area['owners'] and not area.get('unresolved'):
            raise ValueError('Missing owners require an explicit unresolved identity')
        _handles(area['reviewers'])
        if {x.lower() for x in area['owners']} & {x.lower() for x in area['reviewers']}:
            raise ValueError('Owner and reviewer roles overlap')
        if 'unresolved' in area and (not isinstance(area['unresolved'], list) or any(not isinstance(x, str) or not x.strip() for x in area['unresolved'])):
            raise ValueError('Invalid unresolved identities')
        if 'metadata' in area and not isinstance(area['metadata'], dict):
            raise ValueError('Invalid area metadata')
        if not isinstance(area['paths'], list) or not area['paths']:
            raise ValueError('Expected literal directory prefixes')
        for prefix in area['paths']:
            if not isinstance(prefix, str) or (prefix != '' and not re.fullmatch(r'(?:[A-Za-z0-9_.-]+/)+', prefix)) or any(x in {'.', '..'} for x in prefix.split('/')):
                raise ValueError('Invalid literal directory prefix')
            if any(prefix.startswith(other) or other.startswith(prefix) for other in prefixes):
                raise ValueError('Overlapping directory prefixes')
            if root is not None and not (root / prefix).is_dir():
                raise ValueError(f'Missing policy directory: {prefix}')
            prefixes.append(prefix)
    # A machine author needs no attestation because the approval it cannot do
    # without stands in for one. Let it own an area and it needs neither: the
    # owner exemption would merge its pull requests with nobody having read
    # them at all. Read after the handles are known to be handles — reaching
    # into them earlier turned a malformed policy from a reported
    # configuration error into a crash that left the whole run without a status.
    machines = {handle.lower() for handle in policy.get('bot_authors', [])}
    named = {handle.lower() for handle in policy['fallback']['owners'] + policy['fallback']['reviewers']}
    named |= {handle.lower() for area in policy['areas']
              for handle in area['owners'] + area['reviewers']}
    if machines & named:
        raise ValueError('A machine author cannot own or review: ' + ', '.join(sorted(machines & named)))
    # Without the exemption an owner's pull request needs someone else, so an
    # area naming one person would leave that person's pull requests stuck.
    if policy.get('owner_exemption') is False:
        rosters = [('fallback', policy['fallback'])] + [(area['id'], area) for area in policy['areas']]
        alone = [name for name, roster in rosters
                 if len({x.lower() for x in roster['owners'] + roster['reviewers']}) < 2]
        if alone:
            raise ValueError('Without the owner exemption each area needs two people: ' + ', '.join(alone))


def codeowners(policy):
    """A CODEOWNERS file with no rules, on purpose.

    A CODEOWNERS with rules makes GitHub request every owner the moment a pull
    request is opened, before the bots have reported or the author has read the
    diff — the noise this controller exists to prevent, and nothing switches it
    off short of a rules-free file. The file stays so anyone looking for who
    reviews what finds the answer.
    """
    validate_policy(policy)
    name = policy['repository'].split('/')[1]
    return '\n'.join([
        f'# Generated from dashpay/stale_prs_are_bad policies/{name}.json; do not edit by hand.',
        '#',
        '# Review routing for this repository is controlled by PR Hygiene:',
        f'#   https://github.com/dashpay/stale_prs_are_bad/blob/master/policies/{name}.json',
        '#',
        '# This file has no rules on purpose. Reviewers are requested by the policy',
        '# once the bots have reported and the author has self-reviewed, not by',
        '# GitHub the moment a pull request is opened.',
    ]) + '\n'


def effective_admission(pr):
    recorded = (pr.get('controller_state') or {}).get('admitted_at')
    inactive = pr.get('lifecycle_at')
    if recorded and inactive and _time(recorded) <= _time(inactive):
        return None
    return recorded


def recorded_reservation(pr):
    """A stored reservation stays held until request cleanup commits its release."""
    return (pr.get('controller_state') or {}).get('admitted_at')


def admit(policy, prs, nowISO):
    validate_policy(policy)
    _time(nowISO)
    uncertain_authors = {pr['author'].casefold() for pr in prs if pr.get('reservation_unknown')}
    grouped = defaultdict(list)
    for pr in prs:
        record = pr.get('slot_observation', pr.get('controller_state')) or {}
        unknown = 'slot_observation' not in pr and recorded_reservation(pr)
        eligible = not pr['draft'] and governs(policy, trunk(pr)) and record.get('state') in {'ready-for-human', 'too-many-open-prs'}
        if (pr['state'] == 'open' and not machine_author(policy, pr)
                and (pr.get('reservation_held') or unknown or eligible)):
            grouped[pr['author'].lower()].append(pr)
    result = {}
    for candidates in grouped.values():
        def order(pr):
            record = pr.get('slot_observation', pr.get('controller_state')) or {}
            admitted = record.get('admitted_at') if 'slot_observation' in pr else recorded_reservation(pr)
            since = record.get('ready_since') or nowISO
            return (0, _time(admitted), pr['number']) if admitted else (1, _time(since), pr['number'])
        for pr in sorted(candidates, key=order)[:policy['max_active_prs']]:
            record = pr.get('slot_observation', pr.get('controller_state')) or {}
            if pr['author'].casefold() in uncertain_authors and not record.get('admitted_at'):
                continue
            result[pr['number']] = record.get('admitted_at') or nowISO
    return result


def diff_print(pr):
    """What a reviewer read: this pull request's own changes, whatever commit carries them.

    The changed-file list is taken against the merge base, so a commit that
    only brings the base forward leaves every entry identical, while anything
    else the merge carried appears as an entry that was not there. Both what
    each file holds and the patch that produced it are read: a conflict
    resolved by keeping your own side leaves the file byte for byte what the
    reviewer saw, and only the patch shows that it now also undoes what the
    base did.
    """
    return _print(pr.get('files') or [])


def _print(files):
    if any(not f.get('content') or not f.get('shape') for f in files):
        return None      # a read that cannot say what changed says nothing
    items = sorted((f['filename'], f.get('status') or '', f['content'], f['shape'],
                    f.get('previous_filename') or '')
                   for f in files)
    return hashlib.sha256(json.dumps(items, separators=(',', ':')).encode()).hexdigest()


def carried_heads(pr):
    """The commits whose review still applies here, newest last.

    A push that leaves the pull request's own diff untouched — a merge of the
    base, a rebase onto it — is not work anybody has to read again, so what
    the bots said about the commit before it still stands, and so does the
    author's attestation. Anything that changes the diff starts over.
    """
    record = pr.get('controller_diff') or {}
    print_now = diff_print(pr)
    if not print_now or record.get('diff') != print_now:
        return [pr['head']], pr.get('head_seen_at')
    kept = [h for h in (record.get('diff_heads') or []) if isinstance(h, str)][-20:]
    if pr['head'] not in kept:
        kept = kept + [pr['head']]
    # The moment the first of them was seen: an attestation written then was
    # written about this same diff.
    return kept, record.get('diff_seen') or pr.get('head_seen_at')


def carried_areas(pr, files_by_area, whole):
    """Per area, its files' print and the commits whose approval of it still applies, newest last.

    An approval is of an area's files. A push that leaves those files exactly
    as the reviewer read them — whatever it did elsewhere — leaves nothing in
    that area to read again, so its approval stands; one that changes them —
    a file edited, added, removed, or moved into or out of it — starts that
    area over. Whatever carries the whole diff carries each area in it, so a
    record that kept no areas, or an area whose files cannot be printed, is
    carried by the whole diff and nothing more.
    """
    kept = (pr.get('controller_diff') or {}).get('areas') or {}
    result = {}
    for area, files in files_by_area.items():
        print_now = _print(files)
        if not print_now:
            continue
        before = kept.get(area) or {}
        carried = (before.get('heads') or []) if before.get('print') == print_now else []
        heads = [h for h in dict.fromkeys(carried + whole) if isinstance(h, str) and h != pr['head']]
        result[area] = {'print': print_now, 'heads': heads[-19:] + [pr['head']]}
    return result


def fingerprint(pr):
    relevant = copy.deepcopy(pr)
    # The description carries this controller's own checklist, an effect.
    for name in ('controller_state', 'controller_comment_id', 'controller_diff',
                 'labels', 'requested_reviewers', 'ready_published', 'build', 'body'):
        relevant.pop(name, None)
    # This controller's own comments are effects, not evidence: counting them
    # would make writing one look like the world changed underneath the write.
    # Who last edited a comment is not how a change is noticed — the time it
    # was edited is, and that is here. Keeping it would only make the print
    # depend on which route read the comment. The edit time GraphQL reports
    # goes for the same reason: the listing has none, and the update time
    # already moves with every edit.
    for comment in relevant.get('comments', []):
        comment.pop('edited_by', None)
        comment.pop('edited_at', None)
    relevant['comments'] = [x for x in relevant.get('comments', []) if not (
        is_engine(x.get('user')) and
        (x.get('body', '').startswith(f'<!-- {STATE_MARKER}')
         or x.get('body', '').startswith(NUDGE_MARKER)))]
    for name in ('comments', 'reviews', 'threads', 'files'):
        if name in relevant:
            relevant[name] = sorted(relevant[name], key=lambda x: json.dumps(x, sort_keys=True))
    return hashlib.sha256(json.dumps(relevant, sort_keys=True, separators=(',', ':')).encode()).hexdigest()


# How a Manki check that is no approval clears, by its conclusion. A neutral
# check holds an approval for a person, and Manki never clears it once one
# approves, so `/skip-bots` is that person's decision.
MANKI_NEXT = {'NEUTRAL': 'if it waits for a person, post `/skip-bots`',
              'ACTION_REQUIRED': 'post `/manki review` to resume it'}
MANKI_FIX = 'fix or answer its threads, or post `/manki review`'


def manki_report(check):
    """When Manki's check on the head finished, and its title if it holds the pull request.

    Returns `(None, None)` while it has not finished, so the window still
    applies. Anything but an approval holds the pull request for the author.
    Only the conclusion is read: the title is Manki's wording, shown as is.
    """
    if not check or not check.get('conclusion') or not check.get('at'):
        return None, None
    if check['conclusion'].upper() == 'SUCCESS':
        return check['at'], None
    return check['at'], check.get('title') or check['conclusion'].lower()


def _latest_reviews(reviews):
    latest = {}
    for review in sorted(reviews, key=lambda x: (_time(x['submitted_at']), x['id'])):
        state = review['state'].upper()
        if state in {'APPROVED', 'CHANGES_REQUESTED', 'DISMISSED'}:
            latest[review['user'].lower()] = review
    return latest


# The two strings a CodeRabbit comment can carry that change an outcome. The
# caller workflow tests event bodies for these before starting a run, so they
# are shared rather than written twice: a marker that changed here and not
# there would stop receipts waking the controller, and nothing would fail.
RECEIPT_MARKER = 'final_review_risk_coverage'
# What this producer says about a pull request, and where. The risk block
# holds its findings and the marker for the commit they cover; its checks are
# a table of verdicts and a heading that counts them. Everything else in the
# comment is how it says it — a banner, the tips, a reworded explanation of a
# check that still passes — and none of that is a report.
RISK_BLOCK = re.compile(r'<!-- final_review_risk_start -->(.*?)<!-- final_review_risk_end -->', re.S)
# Everything this producer writes is what it said, except these. Naming what
# to ignore rather than what to read is the whole difference: a section it
# adds tomorrow is then read by default, and the worst that costs is an
# attestation asked for twice — where reading only what is named would have
# left whatever it put there unread.
# Each one paired with its own end, and both at the start of a line, which
# is how this producer writes them. An opening marker found in the middle of
# a line is text — it echoes file paths into a table, and a path may contain
# anything — and one that pairs with an end it did not open would delete
# whatever lies between, findings included.
VOLATILE = (('review_stack_entry', 'review_stack_entry'), ('tips', 'tips'),
            ('finishing_touch_checkbox', 'finishing_touch_checkbox'))
NOTICES = tuple(
    # When it can review and whether it did: its capacity, a review it did
    # not run, one it is still running, one it paused, and an invitation to
    # praise it. Nothing here is about the code.
    #
    # Its tool failures are not on this list, and were: a tool that would not
    # run says which file and which line stopped it, which is a finding about
    # the author's code — "File contains syntax errors that prevent linting:
    # Line 126: Expected an array" — and dropping the notice dropped that.
    # One it writes tomorrow is read like anything else, and the worst that
    # costs is a print that moves once.
    (f'<!-- This is an auto-generated comment: {what} by coderabbit.ai -->',
     f'<!-- end of auto-generated comment: {what} by coderabbit.ai -->')
    for what in ('rate limited', 'skip review', 'review in progress', 'review paused',
                 'tweet message'))
# Which run walked which commits and how many files it opened. What it found
# in them is everything else, and stays — a finding written inside a fold is
# still a finding.
# Named exactly, not by a word appearing somewhere in the summary: a fold
# called "Commits with problems" is a report, and matching loosely made it
# a place to put a finding where nothing would read it.
# The name has to start the summary, after whatever sign it puts in front of
# it — and one of those signs, ℹ, is a letter, so a rule that skipped
# anything but letters could never reach the name behind it. That fold has
# never been dropped, and it carries the reviewer's own hourly allowance.
BOOKKEEPING = re.compile(
    r'(?is)<details>\s*<summary>[^A-Za-z<]*(?:run configuration|commits'
    r'|files selected for processing|recent review info)\s*(?:\(\d+\))?\s*</summary>.*?</details>')
# A box a person ticks is not the bot speaking, and it writes one as a list
# item of its own — that whole item goes, label and all, because it adds and
# removes it as its checks pass. The same marker anywhere else is somebody
# putting it there, and only the marker goes: dropping the line it sits on
# dropped whatever else that line said, a failed check among it.
CHECKBOX_ITEM = re.compile(r'(?m)^[-*]\s*\[[ xX]\]\s*<!--\s*\{"checkboxId"[^>]*-->.*$')
CHECKBOX = re.compile(r'<!--\s*\{"checkboxId"[^>]*-->')
# Beside a verdict that passed, the column is prose it rewrites — dropping
# it is what stops an author being asked to attest again for nothing. Beside
# anything else it is what the author has to do about it, and it is read.
# Named the other way round on purpose: passed is the one thing that says
# there is nothing to do, and a list of the ways it can say otherwise —
# failed, warning, inconclusive, skipped, one it has not invented yet —
# leaves whatever is missing from the list unread.
PASSED = re.compile(r'✅')
# The rule under a table's heading: dashes and colons, as wide as the widest
# cell under them, so it is redrawn whenever anything in the column changes
# width. It says nothing, and a row of dashes can hide nothing.
SEPARATOR = re.compile(r'(?m)^\|(?:\s*:?-+:?\s*\|)+[ \t]*$\n?')
# Split where a cell really ends. A pipe the producer escaped is text — and
# a check's name is written by whoever configures it, so one named
# "Team sanity \\| ✅ ok" put a passed verdict in the column this reads and
# hid the real verdict, its explanation and what it asked for.
TABLE_ROW = re.compile(r'(?m)^(\|(?:\\.|[^|\n\\])*\|((?:\\.|[^|\n\\])*)\|).*$')
TABLE = re.compile(r'(?m)(?:^\|.*\n?)+')
SPACES = re.compile(r'\s+')
# The phrase, however the author spells it. It is still the author writing it
# in their own words, so the spelling weakens nothing — and `/self-review`
# without the d has cost two people a merge already.
ATTESTATION = re.compile(r'/self[- ]?review(?:ed)?(?:\s+(?P<head>[0-9a-fA-F]{40}))?', re.IGNORECASE)
# The caller workflow starts a run on a comment that contains one of these.
# Every spelling the pattern above accepts has to contain one, or the phrase
# is read by the next sweep hours later instead of at once — which is the
# complaint that widened the pattern in the first place.
ATTESTATION_TRIGGERS = ('/self-review', '/selfreview', '/self review')
RATE_LIMITED = '<!-- This is an auto-generated comment: rate limited by coderabbit.ai -->'
RATE_LIMITED_MARKER = 'rate limited by coderabbit.ai'
RATE_LIMITED_END = '<!-- end of auto-generated comment: rate limited by coderabbit.ai -->'
# How each review bot labels a finding it opens a thread for. A suggestion is
# the author's to take or leave; anything else — a blocker, a label not in that
# bot's own table, no label at all — holds the pull request until the thread is
# resolved, so a format either bot changes fails closed. CodeRabbit's
# "🧹 Nitpick" is the kind of finding beside its severity, not a severity.
FINDING_BLOCKS = {'thepastaclaw': {'🔴 Blocking': True, '🟡 Suggestion': False, '💬 Nitpick': False},
                  'coderabbitai': {'🔴 Critical': True, '🟠 Major': True, '🟡 Minor': False, '🔵 Trivial': False}}
HIDDEN_MARKUP = re.compile(r'<!--.*?-->', re.S)
# thepastaclaw: `**🟡 Suggestion: title**`. The label leads with an emoji, which
# keeps a bold "Why:" in the text from reading as a heading.
PASTA_HEADING = re.compile(r'(?m)^\*\*(?P<label>[^\x00-\x7f][^*:\n]*):')
# CodeRabbit: `_🎯 Functional Correctness_ | _🟠 Major_ | _⚡ Quick win_`, a line
# of two or more italic segments and nothing else.
RABBIT_HEADING = re.compile(r'(?m)^_[^_\n]+_(?:[ \t]*\|[ \t]*_[^_\n]+_)+[ \t\r]*$')


def _producer(author):
    return (author or '').lower().removesuffix('[bot]')


def finding_severities(author, body):
    """The severity of every finding a review bot opened a thread with.

    One opening can hold several findings under their own headings, so every
    heading is read: reading the first alone would let a Major sit behind a
    Minor. Only the bot's own heading shape names a suggestion, so one quoted
    in the text is not taken for a label. A blocking label counts wherever it
    appears, so a heading this cannot parse beside one it can still holds the
    thread; a heading with no severity that bot uses is kept as written, which
    holds it too.
    """
    table = FINDING_BLOCKS.get(_producer(author))
    if table is None:
        return []
    text = HIDDEN_MARKUP.sub('', body or '')
    if _producer(author) == 'thepastaclaw':
        labels = [m['label'].strip() for m in PASTA_HEADING.finditer(text)]
    else:
        labels = []
        for line in RABBIT_HEADING.findall(text):
            segments = [s.strip().strip('_').strip() for s in line.split('|')]
            labels += [s for s in segments if s in table] or [line.strip()]
    return labels + [label for label, blocks in table.items()
                     if blocks and label in (body or '') and label not in labels]


def finding_blocks(thread):
    """Whether a bot's thread holds the pull request until it is resolved.

    Manki's never does. Its check on the head already counts every thread it
    still holds, and it clears a thread by an accepted reply or a downgrade
    that leaves the opening comment as it was.
    """
    if _producer(thread.get('author')) == 'manki-review':
        return False
    table = FINDING_BLOCKS.get(_producer(thread.get('author')), {})
    labels = thread.get('severities')
    return not labels or any(table.get(label, True) for label in labels)


def _may_object(permissions, user):
    """Whether this person's objection counts.

    An answer that never arrived is kept rather than discarded. Everywhere else
    an unreadable permission holds a pull request back; dropping an objection on
    the strength of it would be the one place the same uncertainty let one
    through, and a dropped objection is invisible to whoever raised it.
    """
    return permissions.get(user) in WRITE or permissions.get(user) is None


def receipt_print(comment):
    """What this producer said about the code, apart from how it said it.

    It keeps one comment and rewrites it — for a banner, for a re-run that
    found nothing, to reword the explanation of a check that still passes —
    and the time it was last written says only that it was written. Two
    authors were asked to attest a second time to reports that said nothing
    new, and this is what tells the two apart.

    The whole comment counts as what it said, less four things it rewrites
    without meaning anything by it: its own banner and tips, the checkbox a
    person ticks, the bookkeeping of which run walked which commits, and the
    column of prose explaining a verdict — that last one is what it rewrote
    on rust-dashcore#1048, beside a check that stayed passed, and an author
    was asked to attest again to it. Whitespace is not what it said either.

    Nothing is compared unless the findings themselves were readable: the
    marker that makes this a receipt sits at the top of that block, so a
    block this cannot read to the end — markup that changed, a comment
    trimmed at GitHub's limit — would otherwise leave the findings invisible
    while the rest of the comment still produced a print.
    """
    body = comment['body']
    if not RISK_BLOCK.search(body):
        return None
    # Line endings first: the markers below are matched line by line, and a
    # body that arrives with carriage returns would keep every section this
    # means to drop.
    said = body.replace('\r\n', '\n')
    # Gone, not marked: whether it wrote its banner at all is as much its own
    # business as what the banner says.
    for start, end in [(f'<!-- {a}_start -->', f'<!-- {b}_end -->') for a, b in VOLATILE] + list(NOTICES):
        # Its own marker, alone on its line, and only where it wrote that
        # marker once. Seen twice, one of them is text it echoed back — a
        # path, a title — and deleting from the first to the real end would
        # take the findings with it, so nothing is deleted at all.
        if len(re.findall(r'(?m)^' + re.escape(start) + r'[ \t]*$', said)) != 1:
            continue
        said = re.sub(r'(?ms)^' + re.escape(start) + r'[ \t]*$.*?^' + re.escape(end) + r'[ \t]*$', '', said)
    said = BOOKKEEPING.sub('', said)
    said = CHECKBOX_ITEM.sub('', said)
    said = CHECKBOX.sub('', said)
    said = SEPARATOR.sub('', said)
    said = TABLE_ROW.sub(lambda row: row.group(1) if PASSED.search(row.group(2)) else row.group(0), said)
    # A table it reordered between two writes of the same report is not it
    # saying anything new, and it did that twice in four recorded versions of
    # one comment. Sorted as text: nothing is dropped, so a verdict that
    # changed, a check added or one removed all still read as changed.
    said = TABLE.sub(lambda block: ''.join(sorted(block.group(0).splitlines(keepends=True))), said)
    said = SPACES.sub(' ', said).strip()
    # Per comment: two of them saying the same thing are still two reports.
    return hashlib.sha256(f'{comment.get("id")}\n{said}'.encode()).hexdigest()


def receipt_instant(pr, comment):
    """When this producer first said this, for this head.

    A block it has not changed is not a new report, however often the comment
    around it is rewritten. Anything in the block — a finding, a risk level,
    the commit it covers — makes it one.
    """
    said = receipt_print(comment)
    known = ((pr.get('controller_diff') or {}).get('receipts') or {})
    if said and isinstance(known.get(said), str):
        return known[said]
    return comment['updated_at']


def _rabbit_receipt(body, head):
    # The producer embeds a JSON object directly after its named HTML marker.
    for marker in re.finditer(r'(?m)^<!-- ' + re.escape(RECEIPT_MARKER) + r':\s*', body):
        try:
            value, end = json.JSONDecoder().raw_decode(body[marker.end():])
        except (ValueError, TypeError):
            continue
        if not re.match(r'\s*-->[ \t]*(?:\r?\n|$)', body[marker.end() + end:]):
            continue
        if isinstance(value, dict) and value.get('kind') == 'reviewed' and value.get('coveredCommitId') == head:
            return True
    return False



def holders(policy, pr):
    """Whoever this pull request belongs to: the one who opened it, and anyone it was handed to.

    Holding it confers one thing — that they may say they read it — and
    nothing else. Anyone with triage access can hand a pull request to
    anybody, so a set the people being gated can add to must never be the
    reason a requirement goes away: whoever it is handed to does not thereby
    own the areas it touches, and their own unresolved thread is still an
    objection. What keeps two people on the gate is that the approval cannot
    come from whoever attested, which is a fact about what was done rather
    than about who is named. Machine accounts are not holders, as far as they
    can be told apart — GitHub's own, the accounts a policy names under
    `bot_authors`, and any `[bot]` login: nobody is there to read anything.
    """
    named = {pr['author'].lower()} | {who.lower() for who in pr.get('assignees') or []}
    return {who for who in named if not is_machine(policy, who)}


def is_machine(policy, login):
    """Whether `login` is an account with no person behind it, as far as one can be told apart."""
    login = login.lower()
    return login in BOTS or login.endswith('[bot]') or login in {h.lower() for h in policy.get('bot_authors', [])}


def governs(policy, branch):
    """Whether pull requests into `branch` are under this policy.

    Each target is a branch name or a pattern in the form the repository's
    own branch rules use — `*` matches any run of characters except `/` — so
    a release that renames its development branches stays covered.
    """
    return bool(branch) and any(re.fullmatch('[^/]*'.join(map(re.escape, target.split('*'))), branch)
                                for target in policy['target_branches'])


def trunk(pr):
    """The branch whose rules a pull request is held to.

    A pull request above the bottom of a GitHub stack targets the branch below
    it, but GitHub holds it to the rules of the stack's base: the required
    status included. Anything else is held to the branch it targets.
    """
    return pr.get('stack_base') or pr['base']


def machine_author(policy, pr):
    """Whether this pull request was opened by something that cannot attest for itself.

    GitHub marks Copilot and dependabot as bots; the accounts a team runs its
    own automation from are ordinary users by every API, so the policy names
    them. The review bots are machines wherever they appear, and a policy may
    not name them at all. Either way nobody is there to read the diff and say
    so, and the eligible approval such a pull request needs anyway stands in
    for it.
    """
    if pr.get('author_is_bot'):
        return True
    author = (pr.get('author') or '').lower()
    return author in BOTS or author in {h.lower() for h in policy.get('bot_authors', [])}


def _hours(stamp, nowISO):
    return (_time(nowISO) - _time(stamp)).total_seconds() / 3600


def skipped_by(comments, permissions, head_seen_at):
    """Who told this controller not to wait for the bots on this head, and when.

    Any writer may, the author included: whoever reviews next sees who did.
    Bare `/skip-bots` covers the head that has a status by then, exactly as the
    bare attestation does, so a skip written for an earlier head cannot carry.
    """
    if not head_seen_at:
        return None
    skips = [(c['created_at'], c['user']) for c in comments
             if c['body'].strip() == '/skip-bots' and c['created_at'] == c['updated_at']
             and permissions.get(c['user'].lower()) in WRITE
             and _time(c['created_at']) > _time(head_seen_at)]
    if not skips:
        return None
    when, user = min(skips, key=lambda item: _time(item[0]))
    return {'user': user, 'at': when}


def nudged_at(comments, bot, heads):
    """When this controller last asked a bot to look at this work.

    Any commit carrying the same diff counts: the bot was asked about this
    code, and asking again because the base moved underneath it is noise.
    """
    markers = [f'{NUDGE_MARKER} bot={bot} sha={h} -->' for h in ([heads] if isinstance(heads, str) else heads)]
    stamps = [c['created_at'] for c in comments
              if is_engine(c['user']) and any(m in c['body'] for m in markers)]
    return max(stamps, key=_time) if stamps else None


def _limited_block(body):
    """The rate-limit notice itself, without the rest of the comment around it."""
    start = body.find(RATE_LIMITED)
    if start < 0:
        return ''
    end = body.find(RATE_LIMITED_END, start)
    # Without its end, the notice has no extent, and reading to the end of the
    # comment would let the walkthrough below it speak for the limit.
    return '' if end < 0 else body[start:end]


def rate_limited_at(comments, head_seen_at, head=None):
    """When CodeRabbit first said, about this head, that it was rate limited.

    It keeps one comment and edits it, so a notice about this head can sit
    under a creation date from the week the pull request opened; reading that
    date found nothing at all and the pull request waited the whole window.
    An edit counts as the bot's word only when the bot made it — anyone with
    write access can edit anyone's comment, and a stranger's edit of a stale
    notice would otherwise read as "it cannot review this head", with the
    report crediting the bot for a skip a person performed.

    The instant returned is a property of the head: the later of the notice
    and the head, never the moment of the edit that revealed it. An instant
    that moved with the clock would keep moving when the bots last spoke, so a
    no-op edit would read as a new report and announce the move again.

    The marker is in the body only while the limit stands: a review that
    succeeds later rewrites the comment without it.
    """
    if not head_seen_at:
        return None
    stamps = []
    for c in comments:
        if c['user'].lower() not in {'coderabbitai', 'coderabbitai[bot]'} or RATE_LIMITED not in c['body']:
            continue
        edited = c.get('updated_at') or c['created_at']
        # The notice names the commit it could not review, and that is what
        # says it is about this head. Its own timestamp does not: the bot can
        # say it before this controller has reported on the head, and on
        # dash-evo-tool#1021 it did, by four minutes — so the pull request
        # waited the whole window for a review the bot had already refused.
        about_this_head = _limited_block(c['body']).find(head) >= 0 if head else False
        if not about_this_head and _time(edited) < _time(head_seen_at):
            continue
        # Unedited, it is the bot's own words. Edited, only if the bot is who
        # edited it — and where that cannot be known, the ordinary window
        # applies rather than a skip nobody can attribute.
        if edited != c['created_at'] and (c.get('edited_by') or '').lower() not in {'coderabbitai', 'coderabbitai[bot]'}:
            continue
        stamps.append(max(c['created_at'], head_seen_at, key=_time))
    return min(stamps, key=_time) if stamps else None


def bot_schedule(policy, pr, bot, nowISO, telemetry_state=None):
    """Whether to nudge a missing bot now, and whether to stop requiring it.

    Positive evidence that a review is in flight delays both; the absence of
    evidence delays neither, so a stale or hostile status page can cost one
    extra nudge but can never hold a pull request back.
    """
    timeouts = policy.get('bot_timeouts')
    seen = pr.get('head_seen_at')
    if not timeouts or not seen or bot in NO_WINDOW:
        return {'nudge': False, 'waived_at': None, 'waived_reason': None}
    waited = _hours(seen, nowISO)
    nudge_after, waive_after = timeouts['nudge_after_hours'], timeouts['waive_after_hours']
    already = nudged_at(pr['comments'], bot, pr.get('reviewed_heads') or [pr['head']])

    limited = rate_limited_at(pr['comments'], seen, pr.get('head')) if bot == 'coderabbitai' else None
    if bot == 'coderabbitai' and pr.get('coderabbit_rate_limited_at'):
        status_limit = max(pr['coderabbit_rate_limited_at'], seen, key=_time)
        limited = min(limited, status_limit, key=_time) if limited else status_limit
    if limited is not None:
        # CodeRabbit announced its own limit and documents this exact retry.
        due = _hours(limited, nowISO) >= 1
    elif telemetry_state == 'failed':
        due = True            # no receipt is ever coming for this head
    elif telemetry_state in {'running', 'queued'}:
        due = False           # in flight: nudging would only add load
    else:
        due = waited >= nudge_after

    # A review demonstrably still running may finish late; nothing else waits.
    # The moment a waiver takes effect is a property of the head, not of the run
    # that noticed it: an instant that moved with the clock would be later than
    # every announcement, and each run would read as the bots speaking again.
    # Nothing here consults the status page, so no third party can hold a pull
    # request back by claiming a review is still running.
    due_at = (_time(seen) + timedelta(hours=waive_after)).isoformat().replace('+00:00', 'Z')
    waived = waited >= waive_after
    reason = 'window' if waived else None
    # A bot that has said it cannot review this head is not a bot that has not
    # answered yet. CodeRabbit documents an hour's retry; when the hour passes
    # with no receipt, proceed without it rather than hold the pull request
    # for the whole window — sixteen hours of waiting for a review its author
    # was already told is not coming.
    if limited is not None and _hours(limited, nowISO) >= 1:
        limit_at = (_time(limited) + timedelta(hours=1)).isoformat().replace('+00:00', 'Z')
        if not waived or _time(limit_at) < _time(due_at):
            due_at, waived, reason = limit_at, True, 'rate-limit'
    return {'nudge': due and already is None and not waived,
            'waived_at': due_at if waived else None, 'waived_reason': reason}


def _checklist(**items):
    """Every requirement, met or not, in the order the verdict weighs them."""
    return [dict(item=name, **facts) for name, facts in items.items()]


def evaluate(policy, pr, admitted_at, nowISO, telemetry_states=None, *, slot_gate=True):
    result = {k: pr.get(k) for k in ('number', 'head', 'author', 'title', 'url')}
    result.update(state='configuration-error', status='error', blockers=[], reviewers=[], objectors=[], areas=[],
                  ready_since=None, admitted_at=admitted_at, bot_completed_at=None, self_reviewed_at=None,
                  nudge=[], waived=[], approvals=[], objections=[], checklist=[],
                  reviewed_heads=[pr.get('head')] if pr.get('head') else [], reviewed_since=pr.get('head_seen_at'),
                  receipts=((pr.get('controller_diff') or {}).get('receipts') or {}))
    # Before anything can gate: a verdict that stops early must still record
    # what carries this diff, or one configuration error cuts the chain and
    # the pull request silently starts asking for its reviews again.
    try:
        result['reviewed_heads'], result['reviewed_since'] = carried_heads(pr)
    except (KeyError, TypeError, ValueError):
        pass

    # This status is a required check, so it passes only when the policy is
    # satisfied. Everything still waiting is pending — not red, because an
    # open pull request spends most of its life waiting and red the whole way
    # would hide the one red that matters — and only a configuration problem
    # someone must fix is an error.
    # A waiver is reported wherever the pull request ends up, not only where it
    # was granted: whoever reads the status has to know a bot was given up on.
    notes = []

    def stop(state, *reasons, status='pending'):
        result.update(state=state, status=status, blockers=list(reasons) + notes)
        if state == "too-many-open-prs":
            result["reviewers"] = []
            result["objectors"] = []
        if state == 'configuration-error':
            previous = pr.get('controller_state') or {}
            result['admitted_at'] = effective_admission(pr)
            result['ready_since'] = previous.get('ready_since')
        if state not in {'ready-for-human', 'too-many-open-prs', 'configuration-error'}:
            result.update(admitted_at=None, ready_since=None)
        result['slot_occupied'] = bool(result['admitted_at']) and not machine_author(policy, pr)
        return result

    try:
        validate_policy(policy)
        _time(nowISO)
        required = {'number','author','head','base','base_sha','created_at','draft','state','files','reviews','comments','threads','permissions','complete','build'}
        if required - set(pr) or not pr['complete']:
            return stop('configuration-error', 'Incomplete GitHub snapshot', status='error')
        if not re.fullmatch(r'[0-9a-f]{40}', pr['head']):
            return stop('configuration-error', 'Invalid head SHA', status='error')
        if pr['state'] != 'open' or not governs(policy, trunk(pr)):
            return stop('configuration-error', 'PR is outside the active policy scope')
        if pr['draft']:
            return stop('draft', 'Draft PR does not occupy a review slot')
        if admitted_at:
            _time(admitted_at)
        # The snapshot is complete, so an empty list is GitHub saying this pull
        # request changes nothing against its base — its changes landed some
        # other way. Nobody has anything to review; only the author can close
        # it or push something to it.
        if not pr['files']:
            return stop('waiting-author', 'No changes against the base branch: close this pull request or push changes')
        touched, files_by_area, entries_by_area = {}, {}, {}
        for file in pr['files']:
            # In a fixed order, not a set's: the order areas are first touched
            # in is the order every surface lists them, and a wording that
            # changed with the process's string hash rewrote the move comment
            # on alternate runs.
            for path in dict.fromkeys((file['filename'], file.get('previous_filename', file['filename']))):
                if not isinstance(path, str) or path.startswith('/') or any(x in {'.','..',''} for x in path.split('/')):
                    raise ValueError('Invalid changed path')
                area = next((a for a in policy['areas'] if any(path.startswith(p) for p in a['paths'])), None)
                area = area or dict(policy['fallback'], id='fallback')
                touched[area['id']] = area
                files_by_area.setdefault(area['id'], set()).add(path)
                # A file moved across areas belongs to both: it left one and
                # arrived in the other, and each has to be read again.
                entries = entries_by_area.setdefault(area['id'], [])
                if not entries or entries[-1] is not file:
                    entries.append(file)
        result['areas'] = sorted(touched)
        # Recorded before anything below can stop the verdict, like the
        # whole diff's commits above; a verdict that stopped earlier keeps
        # what the record held.
        result['reviewed_areas'] = carried_areas(pr, entries_by_area, result['reviewed_heads'])
        permissions = {k.lower(): v for k,v in pr['permissions'].items()}
        people = {x.lower(): x for a in touched.values() for x in a['owners'] + a['reviewers']}
        for area in touched.values():
            if area.get('unresolved'):
                return stop('configuration-error', 'Unresolved identities in ' + area['id'], status='error')
        unverified = sorted(x for x in people if permissions.get(x) is None)
        if unverified:
            # Not the same as lacking access: the answer never arrived.
            return stop('configuration-error',
                        'Cannot verify write access for ' + ', '.join(people.get(x, x) for x in unverified),
                        status='error')
        if any(permissions.get(x) not in WRITE for x in people):
            return stop('configuration-error', 'An assigned owner/reviewer lacks verified write access', status='error')
        # From here on every requirement is computed, whether or not an earlier
        # one is met: the checklist shows the whole road. The verdict is still
        # the first unmet requirement in this order, and fields that used to be
        # set only past a gate are still set only past it.
        first = None

        def gate(state, *reasons):
            nonlocal first
            if first is None:
                first = (state, list(reasons))

        required = set(policy.get('required_bots', DEFAULT_REQUIRED_BOTS))
        # A push that leaves this pull request's own diff untouched carries
        # the review of the commit before it: what the bots said still
        # describes the code, and so does the author's attestation. Anything
        # that changes the diff — a conflict resolved inside a merge commit is
        # code that exists nowhere else — starts over.
        reviewed, seen_first = carried_heads(pr)
        heads = {h.lower() for h in reviewed}
        result['reviewed_heads'] = reviewed
        result['reviewed_since'] = seen_first
        latest = _latest_reviews(pr['reviews'])
        # Manki is answered by its check on the head, below.
        bot_blocks = [r for u,r in latest.items() if u in BOTS - MANKI and r['state'].upper() == 'CHANGES_REQUESTED']
        # Only a thread holding a blocker is something the bot is owed an
        # answer on. Threads outlive the commit they were written on: a blocker
        # left from an earlier commit still holds the pull request, so it
        # stands for the bot having spoken; a suggestion holds nothing, so it
        # is no evidence the bot has reviewed this head.
        bot_threads = [t for t in pr['threads']
                       if not t['is_resolved'] and t['author'].lower() in BOTS and finding_blocks(t)]
        pasta, rabbit = [], []
        for review in pr['reviews']:
            user, state = review['user'].lower(), review['state'].upper()
            if (review['commit_id'] or '').lower() not in heads:
                continue
            if user == 'thepastaclaw' and state in {'APPROVED','COMMENTED'} and re.search(
                r'(?mi)^<!-- thepastaclaw-review-phase v1 phase=final sha=(' + '|'.join(re.escape(h) for h in sorted(heads))
                    + r')(?:\s+[^<>]*?)?\s*-->', review['body']):
                pasta.append(review['submitted_at'])
            if user in {'coderabbitai','coderabbitai[bot]'} and state == 'APPROVED':
                rabbit.append(review['submitted_at'])
        seen_said = {}
        for comment in pr['comments']:
            if comment['user'].lower() in {'coderabbitai','coderabbitai[bot]'} and any(
                    _rabbit_receipt(comment['body'], h) for h in reviewed):
                instant = receipt_instant(pr, comment)
                rabbit.append(instant)
                said = receipt_print(comment)
                if said:
                    seen_said[said] = instant
        result['receipts'] = seen_said
        # A bot that requested changes on an earlier head has not reported on
        # this one: that is the shape a nudge and a waiver exist for. An
        # objection raised against the current head is a report, and blocks.
        bot_blocks = [r for r in bot_blocks if (r.get('commit_id') or '').lower() in heads]
        # Manki is read from its own check on the head, not its reviews: it
        # withdraws an approval by dismissing it, and holds an approval for
        # reasons a comment review does not tell apart.
        manki_at, manki_holds = manki_report(pr.get('manki_check'))
        manki_conclusion = ((pr.get('manki_check') or {}).get('conclusion') or '').upper()
        receipts = {'thepastaclaw': pasta, 'coderabbitai': rabbit,
                    'manki-review': [manki_at] if manki_at else []}
        waived, why, reasons = {}, {}, []
        skip = skipped_by(pr['comments'], permissions, seen_first)
        if manki_holds and skip and manki_conclusion == 'NEUTRAL':
            waived['manki-review'] = skip['at']
            result['skipped_by'] = skip['user']
            manki_holds = None
        # A bot that objected to this head, or left a thread open, has
        # reported. It is not missing, so nothing waives it: the objection is
        # answered by dismissing the review or resolving the thread, in the
        # open, not by telling this controller to stop waiting.
        objecting = {u.removesuffix('[bot]') for u, r in latest.items() if u in BOTS - MANKI
                     and (r.get('commit_id') or '').lower() in heads and r['state'].upper() == 'CHANGES_REQUESTED'}
        heard = objecting | {t['author'].lower().removesuffix('[bot]') for t in bot_threads}
        missing = [bot for bot in sorted(required) if not receipts[bot] and bot not in heard]
        outstanding = bool(bot_blocks or bot_threads or manki_holds)
        for bot in missing:
            plan = bot_schedule(policy, dict(pr, head_seen_at=seen_first, reviewed_heads=reviewed),
                                bot, nowISO, (telemetry_states or {}).get(bot))
            if skip:
                # A human decided the bots are not coming. That is a waiver
                # with a name on it, and the name is what keeps it honest. A
                # waiver that had already taken effect keeps its earlier
                # instant, or a late skip would read as the bots speaking again
                # and announce the move afresh.
                instants = [skip['at']] + ([plan['waived_at']] if plan['waived_at'] else [])
                waived[bot] = min(instants, key=_time)
                result['skipped_by'] = skip['user']
                continue
            # Asking for a review while the pull request owes the bots an answer
            # anyway would spend someone else's capacity on nothing.
            if plan['nudge'] and not outstanding:
                result['nudge'].append(bot)
            # A repository that sets timeouts has accepted that a silent bot is
            # eventually proceeded without, including when it is the only one.
            # The label and the stated blocker are what keep that honest.
            if plan['waived_at']:
                waived[bot] = plan['waived_at']
                why[bot] = plan['waived_reason']
            else:
                reasons.append(f'{bot} has not reported for the current head'
                               + ('; post `/manki review` to start it' if bot in NO_WINDOW else ''))
        result['waived'] = sorted(waived)
        notes.extend((f"Proceeded without {bot}: skipped by @{skip['user']}" if skip
                      else f'Proceeded without {bot}: it reported a rate limit and did not return'
                      if why.get(bot) == 'rate-limit'
                      else f'Proceeded without {bot}: no review within the configured window')
                     for bot in sorted(waived))
        # Everything about each bot, not the first thing: a bot can have
        # reported and still hold the box open with an objection or a thread,
        # and a line that said only "✓" left the open box unexplained.
        threads_by = {}
        for thread in bot_threads:
            who = thread['author'].lower().removesuffix('[bot]')
            threads_by[who] = threads_by.get(who, 0) + 1
        # A bot that reviewed an earlier commit is behind, not silent. GitHub
        # keeps showing that review beside the pull request, so a bare "not
        # yet" read as though this controller had overlooked it.
        earlier = {r['user'].lower().removesuffix('[bot]') for r in pr['reviews']
                   if r['user'].lower() in BOTS and (r['commit_id'] or '').lower() not in heads}
        bot_lines = []
        for bot in sorted(set(required) | set(objecting) | set(threads_by) | ({'manki-review'} if manki_holds else set())):
            parts = []
            if bot in waived:
                parts.append(f"skipped by {skip['user']}" if skip
                             else 'skipped after its own rate limit' if why.get(bot) == 'rate-limit'
                             else 'skipped after the window')
            elif receipts.get(bot):
                parts.append('✓')
            elif bot not in objecting and bot not in threads_by:
                parts.append('reviewed an earlier commit, not yet this one' if bot in earlier else 'not yet')
            if bot in objecting:
                parts.append('requested changes — dismiss the review or push a fix')
            if bot == 'manki-review' and manki_holds:
                parts.append(f'did not approve ({manki_holds}) — see its Manki check')
            if bot in threads_by:
                n = threads_by[bot]
                parts.append(f"{n} thread{'s' if n > 1 else ''} unresolved — resolve {'them' if n > 1 else 'it'}")
            bot_lines.append(f"{bot} {', '.join(parts)}")
        # Waiting for the bots means a bot has not reported. Once it has, what
        # it said is the author's to answer — and a pull request cannot be
        # waiting for a bot that was skipped, which is what those two labels
        # said together on a third of the queue.
        findings = []
        for review in bot_blocks:
            who = review['user'].lower().removesuffix('[bot]')
            findings.append(f'{who} requested changes on this head; dismiss the review or push a fix')
        for bot in sorted({th['author'].lower().removesuffix('[bot]') for th in bot_threads}):
            findings.append(f'{bot} left review threads unresolved; resolve them')
        if manki_holds:
            findings.append(f'manki-review did not approve this head ({manki_holds}); '
                            f'{MANKI_NEXT.get(manki_conclusion, MANKI_FIX)}')
        if reasons:
            gate('waiting-bots', *(reasons + findings))
        elif findings:
            gate('waiting-author', *findings)
        bots_done = first is None
        # An attestation says the author read this code, so only a change to
        # the code takes it back. A bot reporting on the same code afterwards
        # does not: what it found is answered in its own threads, and a
        # blocker there holds the pull request on its own.
        instants = pasta + rabbit + receipts['manki-review'] + list(waived.values())
        completed = max(instants, key=_time) if instants else pr['created_at']
        # When the bots last spoke, recorded whether or not they are done with
        # it. A finding arriving after the author was told their move is a new
        # thing to answer, and whoever has to tell them again reads this.
        result['bot_completed_at'] = completed if instants else None
        # `/self-reviewed <sha>` names the commit it covers. Bare `/self-reviewed`
        # means "everything pushed so far", which is only safe once this head has
        # a status: that timestamp cannot be moved, so an attestation written
        # before the last push can never be reused for it.
        seen = seen_first
        # An attestation is the author saying it, wherever they say it: a
        # comment, or the body of their own review — which is one action from
        # the diff they are attesting to. A review carries no edit history
        # here, and anyone with write access can edit one, but it carries the
        # commit it was submitted on: one written on another diff says nothing
        # about this one, however it reads now.
        written = [dict(user=c['user'], body=c['body'], at=c['created_at'])
                   for c in pr['comments'] if c['created_at'] == c['updated_at']]
        written += [dict(user=r['user'], body=r['body'] or '', at=r['submitted_at']) for r in pr['reviews']
                    if (r.get('commit_id') or '').lower() in heads]
        # Twice in two days somebody posted the phrase on a pull request that
        # was not theirs and nothing happened. It cannot count — an
        # attestation is whoever holds the pull request saying they read what
        # is in it — but silence about it leaves them believing they have
        # done the thing.
        # Whoever is holding it: the one who opened it, and anyone it has been
        # handed to. Pull requests change hands here — a colleague picks one
        # up and finishes it — and the person finishing it is the one who can
        # say they read what is in it.
        holding = holders(policy, pr)
        claims = []
        for comment in written:
            said = ATTESTATION.fullmatch(comment['body'].strip())
            if said:
                claims.append(dict(user=comment['user'], at=comment['at'], head=said['head']))
        # Ticking the self-review box is the same attestation, by whoever the
        # description's edit history names as having ticked it, for the head
        # the checklist names. Their latest click on it for that head decides,
        # so unticking it takes back what a tick gave, never a comment's attestation.
        clicks = {}
        for click in pr.get('self_review_clicks') or []:
            clicks[click['user'].lower(), click['head'].lower()] = click
        claims += [click for click in clicks.values() if click['ticked']]
        attestations, attested_by, on_their_behalf = [], set(), []
        for claim in claims:
            # Nobody is there to read it, and naming the account would tell it
            # to take over a pull request it can never hold.
            if is_machine(policy, claim['user']):
                continue
            if claim['head'] and claim['head'].lower() not in heads:
                continue
            if not claim['head'] and (not seen or _time(claim['at']) <= _time(seen)):
                continue
            if claim['user'].lower() in holding:
                attestations.append(claim['at'])
                attested_by.add(claim['user'].lower())
            else:
                # Everything but whose it is: telling them to take the pull
                # request over is only true advice when taking it over would
                # make what they wrote count, so it is given only for an
                # attestation that would count for this diff.
                on_their_behalf.append(claim['user'])
        if not attestations and machine_author(policy, pr):
            # An account that opens pull requests without a person behind it
            # cannot post an attestation. It never owns an area — the policy
            # refuses to load if it does — so the eligible approval it needs
            # anyway is what stands in for one.
            # Stands in for an attestation, so it is dated when this diff was
            # first seen, else when the bots last spoke, and only failing both
            # when the pull request opened — which can predate an objection it
            # has already answered.
            attestations = [seen or completed]
        if not attestations:
            gate('waiting-self-review', 'Author must tick the Self-review box or post /self-reviewed ' + pr['head'])
        self_time = max(attestations, key=_time) if attestations else None
        if first is None:
            result['self_reviewed_at'] = self_time
        objectors, objection_lines = {}, []
        for user, review in latest.items():
            if user not in BOTS and _may_object(permissions, user) and review['state'].upper() == 'CHANGES_REQUESTED':
                objectors[user] = review['submitted_at']
                objection_lines.append(f'{review["user"]} requested changes')
        for thread in pr['threads']:
            # A bot's thread is answered, not objected in: the replies under
            # its findings are whoever is working on the pull request saying
            # "fixed in …" or "not applicable", and reading those as objections
            # would hold the pull requests they are finishing. A reviewer who
            # wants a suggestion taken requests changes or opens a thread.
            if thread['is_resolved'] or thread['author'].lower() in BOTS:
                continue
            # Everyone who spoke in the thread, not only whoever opened it: an
            # author's own thread carrying a reviewer's objection in reply is
            # that reviewer's objection. The author's own words are not one.
            for voice in thread.get('voices') or [dict(user=thread['author'], created_at=thread['created_at'])]:
                user = voice['user'].lower()
                # The author's own words are not an objection to their own
                # pull request. Anybody else's are, including whoever it was
                # handed to: "assign the owner, the owner leaves concerns in a
                # thread" is the ordinary way one of these is reviewed, and
                # reading those as the author's silenced them.
                if user in BOTS or user == pr['author'].lower() or not _may_object(permissions, user):
                    continue
                if user not in objectors:
                    objection_lines.append(f"{voice['user']}{THREAD_LEFT_OPEN}")
                objectors[user] = max(objectors.get(user, voice['created_at']), voice['created_at'], key=_time)
        if first is None:
            result['objections'] = objection_lines
        author = pr['author'].lower()
        owner_exemption = policy.get('owner_exemption', True)
        needed, stranded = set(), []
        approvals = []
        for area in touched.values():
            # The rule is that you may merge your own work in your own area
            # without a second person, and the work is whoever wrote it. A
            # policy with `owner_exemption` false asks a second person anyway.
            # Being handed a pull request is not having written it: it is how
            # an owner says they will look at one, and on the repositories
            # where an area has a single owner and no reviewers, counting it
            # as ownership left every requirement there is one
            # `gh pr edit --add-assignee` away from a green check.
            if owner_exemption and author in {x.lower() for x in area['owners']}:
                approvals.append({'area': area['id'], 'files': sorted(files_by_area.get(area['id'], ())),
                                  'approvers': [], 'approved_by': [], 'owned': True})
                continue
            # Nobody approves what they attested to. Without this the same
            # person could say they read a pull request and then approve it as
            # though they were somebody else. Whoever is holding it and said
            # nothing may still approve — assigning the reviewer is how half
            # of these are handed out, and that is two people, not one.
            eligible = ({x.lower() for x in area['owners'] + area['reviewers']} - {author}) - attested_by
            # An approval is of the area's own files, so it stands while they
            # do, whatever else the pull request changed since.
            carried = result['reviewed_areas'].get(area['id'])
            covered = {h.lower() for h in carried['heads']} if carried else heads
            approved_by = sorted(people[u] for u in eligible
                                 if u in latest and latest[u]['state'].upper() == 'APPROVED'
                                 and (latest[u]['commit_id'] or '').lower() in covered)
            # Recorded either way: an approval that already covers an area is
            # as much of the answer as the one still missing, and the author
            # seeing "romchornyi approved swift-sdk" beside "nobody has
            # approved .github/" is what tells them what they are waiting for.
            approvals.append({
                'area': area['id'], 'files': sorted(files_by_area.get(area['id'], ())),
                'approvers': sorted(people[u] for u in eligible), 'approved_by': approved_by, 'owned': False})
            if not approved_by:
                needed.update(eligible)
                # Everyone who could approve this area attested to it instead.
                # Nobody is being asked for anything, and an empty ask read as
                # a met one would merge it unread.
                if not eligible:
                    stranded.append(area['id'])
        if first is None:
            result['approvals'] = approvals
        # An objection at or after the attestation is the author's to answer;
        # one before it has been answered and waits on the objector.
        unanswered = {u for u, at in objectors.items() if self_time is None or _time(at) >= _time(self_time)}
        if self_time is not None and unanswered:
            gate('waiting-author', 'Author response is required after the latest human objection')
        needed.update(u for u in objectors if u != author and _may_object(permissions, u) and u not in BOTS)
        human = bool(needed or objectors or stranded)
        previous = pr.get('controller_state') or {}
        # Only an uninterrupted human review episode carries its invitation
        # through a CI rerun. Returning to the author starts that check over.
        episode_start = previous.get('ready_since') or effective_admission(pr)
        objections_since = list(objectors.values()) + [r['submitted_at'] for r in pr['reviews']
            if r['state'].upper() == 'CHANGES_REQUESTED' and r['user'].lower() not in BOTS | {author}
            and _may_object(permissions, r['user'].lower())]
        objections_since += [voice['created_at'] for thread in pr['threads'] if thread['author'].lower() not in BOTS
            for voice in thread.get('voices') or [dict(user=thread['author'], created_at=thread['created_at'])]
            if voice['user'].lower() not in BOTS | {author} and _may_object(permissions, voice['user'].lower())]
        interrupted = bool(episode_start and any(_time(at) > _time(episode_start) for at in objections_since))
        continuous = (not interrupted and previous.get('state') in {'ready-for-human', 'configuration-error'} and effective_admission(pr)
                      and previous.get('head') in reviewed)
        machine_ready = machine_author(policy, pr) and (pr.get('ready_published') or
            (previous.get('state') == 'ready-for-human' and previous.get('head') == pr['head']))
        was_ready = bool(machine_ready or continuous)
        build = pr['build']
        if human:
            if not was_ready and build != 'green':
                gate('waiting-build',
                     'The build must pass before a human is asked' if build == 'failed'
                     else 'Waiting for the build to finish')
            eligible = first is None and bool(needed)
            if eligible:
                same_episode = (not interrupted and previous.get('state') in {'ready-for-human', 'too-many-open-prs', 'configuration-error'}
                                and previous.get('head') in reviewed
                                and not (pr.get('lifecycle_at') and previous.get('ready_since')
                                         and _time(previous['ready_since']) <= _time(pr['lifecycle_at'])))
                result['ready_since'] = (previous.get('ready_since') if same_episode else None) or nowISO
                if not slot_gate and not same_episode:
                    result['admitted_at'] = None
                result['reviewers'] = sorted(people.get(u,u) for u in needed)
                result['objectors'] = sorted(people.get(u,u) for u in objectors if u in needed)
            if slot_gate and eligible and not admitted_at and not machine_author(policy, pr):
                # Five at a time per author is a limit on human attention, so
                # it applies here, where a human would be asked, and not to a
                # pull request that needs none. An account that opens pull
                # requests on its own has no attention to ration; what it
                # costs reviewers is governed by the approvals it still needs,
                # not by a queue its author never feels.
                gate('too-many-open-prs', 'Human review is still required; automatic reviewer requests are paused until a review slot is available')
            reasons = ['Human approval or objection resolution is required']
            if stranded:
                reasons.append('Nobody may approve ' + ', '.join(sorted(stranded))
                               + ': everyone who could has attested to it instead')
            gate('ready-for-human', *reasons)
        elif build != 'green':
            # The owner path asks no human, so nothing else looks at the build.
            gate('waiting-build',
                 'The build must pass before this can merge' if build == 'failed'
                 else 'Waiting for the build to finish')
        # Keep recorded requirements in the order the verdict weighs them;
        # rendered admission is informational, separate from merge requirements.
        # Attested-and-nothing-objected-since is what checks
        # self-review: an objection at or after the attestation is the
        # author's to answer, and the box stays open.
        result['checklist'] = _checklist(
            bots=dict(done=bots_done, lines=bot_lines, skippable=any(bot not in waived for bot in missing)),
            self_review=dict(done=bool(attestations) and not (self_time is not None and unanswered),
                             bot_author=machine_author(policy, pr),
                             on_their_behalf=sorted(set(on_their_behalf)),
                             address=[line for line in objection_lines
                                      if line.split(' ', 1)[0].lower() in unanswered or self_time is None]),
            slot=dict(done=first is None or first[0] != 'too-many-open-prs',
                      limit=policy['max_active_prs']),
            build=dict(done=build == 'green', state=build, latched=was_ready and human),
            approvals=dict(done=not human, areas=approvals,
                           awaiting=[line for line in objection_lines
                                     if self_time is not None and line.split(' ', 1)[0].lower() not in unanswered]))
        if first is not None:
            state, reasons = first
            return stop(state, *reasons)
        return stop('ready-to-merge', 'All policy requirements are satisfied', status='success')
    except (ValueError, TypeError, KeyError) as error:
        return stop('configuration-error', str(error), status='error')
