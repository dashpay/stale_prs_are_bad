# Withdraw review requests nobody is waiting on

**Status:** draft v2. Revised after a three-lens review (code fit, failure
modes, simplicity); the changes from v1 are in §8. Line numbers refer to
master at 171af2b.

**Scope:** one small pure helper, one DELETE call, one sentence of docs. No new
state, no extra reads, no record format change.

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

Counted on 2026-11-26 over open pull requests in the five repositories, by the
last `ReviewRequestedEvent` actor of each current request:

- 47 requests made by the engine on pull requests not in `ready-for-human`:
  22 waiting on the author, 10 waiting on bots, 9 drafts, 6 waiting on a build
  or ready to merge.
- 8 more on `ready-for-human` pull requests whose area someone else had
  already approved.
- About 49 made by people. Most are batches of 4–7 people requested in the
  same second in August and September (platform#4312, #4313, #4794), which is
  GitHub's CODEOWNERS routing from before CODEOWNERS lost its rules on
  2026-09-19. They are noise of the same kind.

GitHub's "Review requested" list, the queue people open, is full of pull
requests where nothing is wanted from them.

## 2. The rule

The engine owns review requests for the people its policy names. One of them
stays requested while an area they can approve still needs an approval and
both the bots and the author are done with it; otherwise the engine takes the
request back.

On every applied reconcile (`publish` with `apply=True`):

1. **Leave alone** when the verdict is `configuration-error` (the evidence is
   not trusted) or `waiting-build`. A new head with the same diff keeps its bot
   reviews, attestation and approvals but sits in `waiting-build` until CI
   finishes. Withdrawing there and asking again on green would notify every
   reviewer on every "Update branch", although the move never left them. That
   is the same rule as the move comment, which does not repost for a build
   re-run (`main.py:390`, `PR_REVIEW_OPERATIONS.md:28`).
2. **Keep** = `result['reviewers']`, plus the eligible approvers
   (`approvers`) of every area in `result['approvals']` that is neither owned
   nor approved yet. `evaluate` records `approvals` only when the bots and the
   attestation are done (`policy.py:1096-1097`). So the second part matters
   exactly when a human objection sends the pull request back to its author:
   the people for the other areas stay requested and can review in parallel,
   and since #134 their approval survives the author's fix to a different area.
3. **Roster** = every owner and reviewer the policy names, in any area and the
   fallback, lowercased (the same set `validate_policy` builds at
   `policy.py:149-151`).
4. **Withdraw** = requested users who are in the roster and not in keep,
   compared lowercased. Nobody outside the roster is touched: thepastaclaw, a
   bot someone asked for, or a person the policy does not name.

The build latch is untouched. Once a head has been `ready-for-human`, a red
build keeps it there (`policy.py:1116-1125`), so a flake withdraws nobody.

## 3. Alternatives rejected

- **Withdraw only what the engine itself asked for** (v1). It needs one more
  GraphQL read for the request events, its own failure handling (a deleted
  account's null actor), and about twice the code and tests. It protects
  against a person deliberately asking someone the policy names for an opinion.
  Since 2026-10-01 people made 51 requests on platform: 45 were authors on
  their own pull requests and 24 were for thepastaclaw, which the roster rule
  does not touch. That leaves about one deliberate case in two months. It would
  also keep the old CODEOWNERS batches forever. To ask someone for an opinion,
  mention them in a comment.
- **Remember whom the engine asked in its record comment.** Changes the record
  format, and covers neither the requests already out there nor the
  CODEOWNERS ones.
- **Withdraw only on particular transitions (new head, bot finding).** More
  cases to get right. "Requested while your review is wanted" is one rule.
- **Leave GitHub alone and rely on the dashboard and digest.** Those already
  drop non-actionable pull requests, but GitHub's own list is the one people
  open.

## 4. Design

- `main.py`: a pure helper, about eight lines:
  `stale_requests(policy, pr, result) -> list[str]`, returning the logins to
  withdraw by §2 (`[]` for the two left-alone states).
- `github.py`: `withdraw_reviewers(number, users)`, a DELETE on
  `pulls/{n}/requested_reviewers` with `{"reviewers": users}`, beside
  `request_reviewers` (`github.py:1235-1238`). `request` already sends a body.
- `main.py` `publish`: after the first `identity_matches()` check
  (`main.py:770`) and before the "everything already correct" short-circuit
  (`main.py:858`), withdraw `stale_requests(...)` if it is non-empty, and drop
  those logins from `requested`. It is **not** added to the short-circuit's
  condition: the write path starts with a pending "Evaluating current review
  policy" status (`main.py:866`), so a `ready-to-merge` pull request's green
  check would flip to pending and back just to remove reviewers. Withdrawing
  first also frees room under the 15-reviewer cap (`main.py:936`).
- `guides/PR_REVIEW_OPERATIONS.md`, beside "A review is asked for area by
  area": requests for the people the policy names are the engine's. It takes
  them back while their review is not wanted and asks again when it is. Do not
  re-add them by hand; to ask for an opinion, mention the person.

`requested_reviewers` is outside the evidence fingerprint (`policy.py:275`), so
withdrawing does not make the next read look like new evidence.

## 5. Failure modes and effects

- **The DELETE fails.** Log and carry on, like a refused request
  (`main.py:945-952`). The verdict is posted as usual, and the next run tries
  again.
- **More notifications on a bounce.** Withdrawal notifies nobody. Being asked
  again sends a "requested your review" notification at the same moment as the
  fresh "Ready for review" move comment that already goes out today, so it is
  a second email at the same time, not a new interruption. On the 60 most
  recently updated platform pull requests, those that reached ready did so 1–2
  times (mean 1.4): roughly 19 extra request emails across them.
- **Someone mid-review.** Nothing is lost: a pending review stays with its
  author, anyone with access can still submit, and an eligible approval counts
  whether or not that person is requested. The pull request only leaves their
  list.
- **Inboxes.** As far as we know, removing a request does not unsubscribe the
  person from the pull request, so move comments still reach them. The relief
  is in the "Review requested" list.
- **A person deliberately asked for an opinion** is withdrawn at the next
  reconcile if the policy names them and their review is not wanted. Accepted
  (§3); the docs sentence says to mention them instead.
- **No loop.** Requesting or removing a reviewer does not trigger the caller
  workflow, and writes made with `GITHUB_TOKEN` start no runs.
- **Teams** are not in `requested_reviewers` and are not touched.

## 6. Tests

Written first and seen failing on master.

`stale_requests`, as plain asserts:

1. `waiting-author` after a bot finding, an owner of a touched area
   requested: withdrawn.
2. `ready-for-human` needing `a`; `a` and `b` (same area, `b` not needed
   because the area is already covered) requested: `b` withdrawn, `a` kept.
3. `ready-to-merge` with requests left over: all roster people withdrawn.
4. `waiting-author` after a human objection on area A, the reviewer for an
   unapproved area B requested: kept.
5. `waiting-build` and `configuration-error`: nothing.
6. thepastaclaw and a login outside the policy, requested on a
   `waiting-author` pull request: kept.
7. Logins compared case-insensitively.

`publish`, with the existing mocked `api`:

8. A stale request is withdrawn with one DELETE, and a pull request whose
   verdict is otherwise already published takes the quiet path (no pending
   status posted).
9. A refused DELETE is logged and the verdict is still posted.

## 7. Verification after merge

The callers run `@master`, so it goes live on merge. After one full sweep
rotation (about 13 hours on platform), re-count with the 2026-11-26 method.
Expected: no request for a person the policy names on a pull request reconciled
since the merge, unless their review is wanted or the pull request is waiting
on a build; requests for anyone else unchanged.

## 8. Changes from v1

- The who-asked read is gone. Withdrawal is limited to the people the policy
  names instead (§3).
- `waiting-build` is left alone, so "Update branch" does not re-notify
  reviewers.
- During a human objection, people for the other unapproved areas stay
  requested.
- The withdrawal runs before the short-circuit instead of being one of its
  conditions, so no green check flips to pending.
- Numbers recounted on 2026-11-26, with the method stated; §5 gives the
  notification cost and the mid-review and inbox effects.
