"""Select bounded reconciliation work from event metadata, never event code."""

import json
import os
import sys
from pathlib import Path

from .github import MANKI_APP, GitHub, GitHubError, current_checklist
from .main import periodic_batch, load_histories, BUILD_SCAN_SIZE, BUILD_SCAN_SECONDS
from .policy import STATE_LABELS, governs, trunk, validate_policy
from .registry import POLICIES, entry_for, load_registry, policy_path
from .main import run


# The two schedules, told apart by which cron GitHub says fired. The workflow
# needs the sweep's to know when to clone the governed repository, so both live
# here and everything else is generated from them.
SWEEP_CRON = '17 * * * *'
BUILD_SCAN_CRON = '2,32,47 * * * *'


def selections(kind, event):
    if kind == 'schedule':
        fired = event.get('schedule')
        if fired == BUILD_SCAN_CRON:
            # A build turning green raises no event this controller hears, so
            # the pull requests already waiting on one are looked at between
            # sweeps. Nothing is recorded as waiting where writes are off, so
            # there is nothing for this to find.
            if os.environ.get('PR_REVIEW_AUTOMATION_ENABLED') != 'true':
                return []
            return [['--waiting-on-build']]
        if fired and fired != SWEEP_CRON:
            # The caller's crons and this engine's idea of them are versioned
            # apart: a caller can carry a schedule an older pinned engine has
            # never heard of. Falling through runs a full sweep on it, so say
            # so rather than quietly sweeping four times an hour.
            print(f'Unrecognised schedule {fired!r}; treating it as the sweep. '
                  f'Re-pin this repository if its crons have moved.', file=sys.stderr)
    if kind == 'workflow_dispatch' and os.environ.get('PR_REVIEW_SCOPE') == 'all':
        # Every governed pull request in one run. The sweep's rotation takes
        # hours to reach them all, and there are moments — a change to what
        # the status means, a policy that now governs another branch — when
        # every head has to carry a current answer before anything else moves.
        return [[]]
    if kind in {'schedule', 'push', 'workflow_dispatch'}:
        # The sweep repairs what events missed. It runs hourly now, so it covers
        # more per run to keep a large repository's rotation inside a day.
        return [['--batch-size', '6']]
    if kind in {'pull_request_target', 'pull_request_review'}:
        numbers = [event['pull_request']['number']]
    elif kind == 'issue_comment':
        if 'pull_request' not in event['issue']:
            return []
        numbers = [event['issue']['number']]
    elif kind == 'check_run':
        # Manki's check is its verdict, and its review alone arrives before the
        # check finishes. GitHub lists no pull requests for a fork's head, so
        # those wait for the sweep.
        check = event['check_run']
        if check.get('name') != 'Manki' or (check.get('app') or {}).get('slug') != MANKI_APP:
            return []
        numbers = [pr['number'] for pr in check.get('pull_requests') or []]
    else:
        raise ValueError('Unsupported review event')
    if any(type(number) is not int or number <= 0 for number in numbers):
        raise ValueError('Invalid event PR number')
    return [['--pr', str(number)] for number in dict.fromkeys(numbers)]


def discover(api, policy, kind, event, selected=None):
    """Freeze a bounded set of numbers; author identity always comes from GitHub."""
    selected = selections(kind, event) if selected is None else selected
    if not selected:
        return []
    targets = []
    listing = None
    for selection in selected:
        if selection[:1] == ["--pr"]:
            targets.append(api.pull(int(selection[1])))
            continue
        if listing is None:
            validate_policy(policy)
            opened = api.open_prs()
            listing = [p for p in opened if governs(policy, trunk(p))
                       or set(p.get('labels') or []) & set(STATE_LABELS) or current_checklist(p.get('body'))]
            if selection != ['--waiting-on-build']:
                indexed = {p['number'] for p in listing}
                unmarked = [p for p in opened if p['number'] not in indexed]
                probes = periodic_batch(unmarked, int(selection[1])) if selection[:1] == ['--batch-size'] else unmarked
                try:
                    histories = api.histories([p['number'] for p in probes]) if probes else {}
                except GitHubError:
                    histories = {}
                for pr in probes:
                    try:
                        known = load_histories(api, [pr], histories=histories)[0]
                    except GitHubError:
                        print(f"PR #{pr['number']}: cleanup discovery history unavailable; retry on a later sweep", file=sys.stderr)
                        continue
                    if known.get('controller_state'):
                        targets.append(known)
        if selection[:1] == ["--batch-size"]:
            targets.extend(periodic_batch(listing, int(selection[1])))
        elif selection == ["--waiting-on-build"]:
            histories = load_histories(api, [p for p in listing if governs(policy, trunk(p))])
            waiting = [p for p in histories if ((p.get("controller_state") or {}).get("state")
                       or api.latest_state_from_status(p["head"])) == "waiting-build"]
            targets.extend(periodic_batch(waiting, BUILD_SCAN_SIZE, cadence=BUILD_SCAN_SECONDS))
        else:
            targets.extend(listing)
    grouped = {}
    for pr in targets:
        author = pr["author"].casefold()
        if not author or not all(c.isascii() and (c.isalnum() or c in "-[]") for c in author):
            raise ValueError("Invalid GitHub author")
        grouped.setdefault(author, set()).add(pr["number"])
    if len(grouped) > 256:
        raise ValueError("Author matrix exceeds Actions limit; use bounded batches")
    failure_scope = ('event' if any(s[:1] == ['--pr'] for s in selected) else
                     'all' if selected == [[]] else 'bounded')
    return [dict(author=author, numbers=sorted(numbers), failure_scope=failure_scope)
            for author, numbers in sorted(grouped.items())]


def main():
    event = json.loads(Path(os.environ["GITHUB_EVENT_PATH"]).read_text())
    repository = os.environ["GITHUB_REPOSITORY"]
    if os.environ.get("PR_REVIEW_DISCOVER") == "true":
        selected = selections(os.environ['GITHUB_EVENT_NAME'], event)
        policy = None
        if any(selection[:1] != ['--pr'] for selection in selected):
            root = Path(os.environ.get("PR_REVIEW_POLICIES_ROOT", POLICIES))
            policy = json.loads(policy_path(root, entry_for(load_registry(root), repository)).read_text())
        matrix = discover(GitHub(repository), policy, os.environ["GITHUB_EVENT_NAME"], event, selected)
        with open(os.environ["GITHUB_OUTPUT"], "a") as output:
            output.write("authors=" + json.dumps(matrix, separators=(",", ":")) + "\n")
        return 0
    options = ["sync", "--repo", repository]
    if os.environ.get("PR_REVIEW_REPOSITORY_ROOT"):
        options += ["--repository-root", os.environ["PR_REVIEW_REPOSITORY_ROOT"]]
    if os.environ.get("PR_REVIEW_POLICIES_ROOT"):
        options += ["--policies-root", os.environ["PR_REVIEW_POLICIES_ROOT"]]
    if os.environ.get("PR_REVIEW_AUTOMATION_ENABLED") == "true":
        options.append("--apply")
    author = os.environ.get("PR_REVIEW_SERIALIZED_AUTHOR")
    if author:
        return run(options + ["--author", author, "--numbers", os.environ["PR_REVIEW_TARGETS"],
                              '--failure-scope', os.environ['PR_REVIEW_FAILURE_SCOPE']])
    for selection in selections(os.environ["GITHUB_EVENT_NAME"], event):
        result = run(options + selection)
        if result:
            return result
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
