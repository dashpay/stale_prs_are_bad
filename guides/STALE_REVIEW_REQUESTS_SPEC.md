# Withdraw review requests nobody is waiting on

**Status:** v3, as built. The owner chose on 2026-11-30 to withdraw only the
engine's own requests (§3). The v2 rule withdrew everyone the policy names;
it was dropped after a live dry run showed it would fight a team's own
routine. Line numbers refer to master at 171af2b.

**Scope:** one small helper, one read, one DELETE call, one sentence of
docs. No new state and no record format change.

## 1. Problem

The engine asks for reviews and never takes the ask back. `publish`
(`pr_review/main.py:798-799`) computes `missing`, the people the verdict needs
who are not requested yet, and requests them (`main.py:935-952`). Nothing
removes a request. A request stays on GitHub until the person submits a review,
so it outlives its reason:

- **The move went back to the author before human review.** A bot finding, a
  new diff that the bots and the author have to go over again, or a conversion
  to draft. Every request stays.
- **Someone else covered the area.** One approval per area is enough. When one
  of three eligible people approves, the other two stay requested, including
  on pull requests that are ready to merge.

A live dry run on 2026-11-30 over the five repositories found 31 engine-made
requests that are no longer wanted, on 11 pull requests. Examples:
platform#5581 waits on its author with 7 people still requested, and
platform#6024 is ready to merge with 3. GitHub's "Review requested" list, the
queue people actually open, is full of pull requests that want nothing from
them.

## 2. The rule

Asking is the engine's job, so taking back what it asked is too. Someone stays
requested while an area they can approve still needs an approval and the bots
and the author are done with it. Otherwise the engine withdraws its own
request. A request a person made is never touched.

On every applied reconcile (`publish` with `apply=True`):

1. **Leave alone** when the verdict is `configuration-error` (the evidence is
   not trusted) or `waiting-build`. A new head with the same diff keeps its bot
   reviews, attestation and approvals, but sits in `waiting-build` until CI
   finishes. Withdrawing there and asking again on green would notify every
   reviewer on every "Update branch", although the move never left them. The
   move comment follows the same rule and does not repost for a build re-run
   (`main.py:390`, `PR_REVIEW_OPERATIONS.md:28`).
2. **Keep** = `result['reviewers']`, plus the eligible approvers
   (`approvers`) of every area in `result['approvals']` that is neither owned
   nor approved yet. `evaluate` records `approvals` only once the bots and the
   attestation are done (`policy.py:1096-1097`). So the second part matters
   when a human objection sends the pull request back to its author: the people
   for the other areas stay requested and can review in parallel. Since #134,
   their approval also survives the author's fix to a different area. Keep
   also covers anyone still holding an objection: a change request, or a
   voice in an unresolved thread. Example: A objected, the author answered,
   and A was asked to look again. Then B objects. A's objection still holds
   the merge, so A's request stays. Keeping a few too many costs nothing.
3. **Candidates** = requested users not in keep, compared lowercased
   (`stale_requests`). Without candidates nothing more is read, which is the
   common case.
4. **Who asked.** For candidates only, one GraphQL read gives the newest
   `ReviewRequestedEvent` per requested user (`review_requesters`). A candidate
   is withdrawn only if that event's actor `is_engine` (`policy.py:25`).
5. **Withdraw** them with
   `DELETE /repos/{o}/{r}/pulls/{n}/requested_reviewers`.

The build latch is untouched. Once a head has been `ready-for-human`, a red
build keeps it there (`policy.py:1116-1125`), so a flake withdraws nobody.

When the pull request comes back to `ready-for-human`, `missing` asks those
people again, as it does today.

## 3. Alternatives rejected

- **Withdraw everyone the policy names who is not wanted now, without reading
  who asked** (v2). It needs no read. The live dry run on 2026-11-30 would have
  withdrawn 65 requests, but 34 of them were made by people:
  - 28 were batches from GitHub's CODEOWNERS routing, made before CODEOWNERS
    lost its rules on 2026-09-19. They were withdrawn once by hand on
    2026-11-30.
  - 6 are rust-dashcore's routine: ZocoLini asks xdustinface when every pull
    request opens. PR Hygiene is not the merge gate there, and those pull
    requests sit at `waiting-self-review`. The engine would take the request
    away on every run and not ask again until the author self-reviews, so the
    reviewer would lose them.
- **Remember whom the engine asked in its record comment.** It changes the
  record format, and it does not cover requests already out there.
- **Withdraw only on particular transitions (new head, bot finding).** More
  cases to get right. "Requested while your review is wanted" is one rule.
- **Leave GitHub alone and rely on the dashboard and digest.** Those already
  drop non-actionable pull requests, but GitHub's own list is the one people
  open.

## 4. Design

- `main.py`, `stale_requests(pr, result) -> list[str]`: a pure helper for
  steps 1–3.
- `github.py`, `review_requesters(number) -> {login_lower: requester}`:
  `timelineItems(last:100, itemTypes:[REVIEW_REQUESTED_EVENT])`. Actors are
  normalised by `_graphql_login`, so the engine reads as
  `github-actions[bot]`. A null actor (a deleted account) maps to `None`. A
  request with no `User` reviewer (a team) is skipped.
- `github.py`, `withdraw_reviewers(number, users)`: the DELETE, beside
  `request_reviewers`.
- `main.py` `publish`: right before `missing` is computed, after the identity
  and evidence checks. The withdrawal is not a condition of the "everything
  already correct" short-circuit (`main.py:858`). That path posts a pending
  "Evaluating current review policy" status first (`main.py:866`), so a
  `ready-to-merge` pull request's green check would flip to pending and back
  just to remove reviewers.
- `guides/PR_REVIEW_OPERATIONS.md`, beside "A review is asked for area by
  area": the engine takes back the requests it made once that person's review
  is not wanted, and asks again when it is. Requests people make themselves
  stay.

`requested_reviewers` is outside the evidence fingerprint (`policy.py:275`), so
withdrawing does not make the next read look like new evidence.

## 5. Failure modes and effects

- **The who-asked read or the DELETE fails.** Log it and publish the verdict
  as usual. The next run tries again.
- **A request older than the hundred newest request events** reads as nobody's
  and stays. The most seen on one pull request was 11.
- **Read cost.** One GraphQL read per reconcile of a pull request with a
  candidate. A request somebody made stays a candidate, so it costs that read
  on every reconcile of that pull request. That is small next to the reads a
  reconcile already makes.
- **More notifications on a bounce.** Withdrawal notifies nobody. Asking again
  sends a "requested your review" notification at the same moment as the
  "Ready for review" move comment that already goes out today.
- **Someone mid-review.** Nothing is lost. A pending review stays with its
  author, anyone with access can still submit, and an eligible approval counts
  whether or not the person is requested. The pull request only leaves their
  list.
- **Shared identity.** `github-actions[bot]` is every `GITHUB_TOKEN`
  workflow. No workflow in the five repositories requests reviewers today. If
  the engine moves to its own App, keep `github-actions[bot]` in
  `ENGINE_LOGINS` so today's requests can still be taken back.
- **No loop.** Requesting or removing a reviewer does not trigger the caller
  workflow, and writes made with `GITHUB_TOKEN` start no runs.

## 6. Tests

Each was seen failing before the change.

`stale_requests`, through the real `evaluate`:

1. After a bot finding, every request is a candidate.
2. Once an area is covered, its other people are candidates; the people of
   areas still waiting are kept.
3. A pull request that is ready to merge keeps nobody.
4. During a human objection, the people of unapproved areas are kept.
5. On `waiting-build` and `configuration-error`, nothing is a candidate.
6. Logins are compared case-insensitively, under GitHub's spelling.
7. Whoever still holds an objection, by a change request or in an open
   thread, stays asked while the author answers a newer one.

`publish`:

8. An engine-made stale request is withdrawn with one DELETE, and a published
   verdict takes the quiet path (no pending status).
9. A request somebody made themselves stays.
10. With no candidates, who asked is not read.
11. A refused DELETE, or an unreadable timeline, leaves the requests and still
    posts the verdict.

`review_requesters`: the newest request per person; `github-actions` as
`github-actions[bot]`; a deleted requester as `None`; a team request skipped;
an incomplete answer, including a null node, raises `GitHubError`.

## 7. Verification after merge

The callers run `@master`, so this goes live on merge. After one full sweep
rotation (about 13 hours on platform), re-run the 2026-11-30 dry-run count.
Expected:
- no engine-made request left on a pull request reconciled since the merge,
  except where that person's review is wanted or the pull request is waiting
  on a build;
- requests people made unchanged.

## 8. History

- v1 withdrew only engine-made requests. Review found it heavier than needed.
- v2 dropped the who-asked read and withdrew everyone the policy names. It
  also added two rules: leave `waiting-build` alone, and keep the other areas
  during a human objection. It moved the withdrawal before the short-circuit.
- v3 (built) brings the who-asked read back, because of rust-dashcore's
  routine (§3). It keeps v2's rules for which states and which people stay
  wanted.
