# Review-slot writer cutover

Five human-review slots belong to each human author **in each repository**, across
all governed branches. rust-dashcore participates. Machine authors remain exempt.
Existing eligible approvals count even if a PR was never invited automatically.
The approved design is [REVIEW_SLOT_ADMISSION_SPEC.md](REVIEW_SLOT_ADMISSION_SPEC.md).

## Decisions and clocks

The evaluator first determines who owes the next action without applying the slot
limit. Bots, self-review, an unanswered objection, an initial red/running build,
or no actionable eligible reviewer cannot consume a slot. A stranded approval
still explains why nobody can approve. Human review already in progress survives
a CI rerun on the same diff. Returning to the author ends that episode: a later
response on the same SHA must pass the initial build check again.
Unknown observations keep the record's last verified state, head and evidence,
with the current error carried by the status/report.
A legacy `configuration-error` record without verified active-review evidence
must pass initial CI on recovery; a reservation alone is not an invitation.
An objection sharing the episode's whole-second timestamp has the existing
ordering ambiguity. Full snapshot hashes cannot prove the age of that particular
objection after unrelated edits or an unchanged-diff rebase; no new ordering rule
is introduced here. Later objections still end the episode as described above.

`ready_since` is the engine's first observation of uninterrupted eligibility,
including time queued. `admitted_at` starts actual human review. Existing admitted
episodes stay first; waiters sort by eligibility timestamp, then PR number. New
work, draft/close, or leaving governance ends the episode. Verified unchanged-diff
rebases carry it. These timestamps come from trusted controller records, never
author text. Records retain the exact v1 schema so older pinned engines can read
them; report rows add optional occupancy evidence for newer consumers.

WIP remains all open non-draft governed PRs. Dashboard, service overlays, text
digests and Slack separately show observed slot occupancy and queue depth. Older
snapshots have WIP only. Partial slot evidence is identified as partial. Review
waiting time begins at admission; queue time does not count as reviewer delay.

## One writer per repository and author

Every production mutation goes through `pr-review-reusable.yml`. Read-only
discovery freezes target PR numbers from events, dispatch, sweep or build scan,
resolves their current GitHub authors, canonicalizes login case, and creates an
independent matrix job per author. Empty selections run no writer. Discovery and
writer each verify the running reusable job's engine identity and central branch
protection using repository-local credentials. The caller's existing token grant
is inherited; nothing gains permissions from the split.

Each writer uses `pr-review-author-<repository>-<author>`, `queue: max`, and no
cancellation of running work. Matrix failures do not cancel other authors. Four
authors can run concurrently per discovery batch. This bounds parallel snapshot
traffic; tune it only after observing real writer traffic and API quota. GitHub
queues at most 100 pending jobs per concurrency group; overflow requires the
bounded sweep to repair missed events. Queue eligibility, not Actions start order,
decides PR admission. More than 256 authors in an explicit full dispatch fails
discovery before writes; use bounded batches instead.

Each bounded sweep selects up to six normal targets and separately probes up to
six unmarked off-policy PRs, rotating both selections. A trusted hidden record
adds its author to cleanup even when that author has no governed PR left. Failed
optional probes wait for the next sweep and do not cancel normal discovery. Full
dispatch probes all unmarked off-policy rows; its target count remains unbounded.
The build scan reads only governed histories, leaving off-policy cleanup to the
sweep/full paths.

Inside the lock the writer re-reads the full repository open list, its author's
trusted histories, the frozen targets, and up to 12 indexed active/queued peers.
Unmarked off-policy peers receive a separate batched history probe: visible marks
can disappear while a reservation remains. Complete probes with no trusted record
are excluded from the admission index. A failed probe is excluded only after a
fresh complete open listing confirms absence; otherwise new admissions wait for
evidence while existing reservations and independently satisfied merge gates remain
valid. The uncertainty is reported explicitly, rather than as five occupied slots.
Unknown PRs enter the readiness index only when successfully observed. Full
snapshot reads are bounded by frozen targets plus those peers; pagination and
history size can still add requests. A full dispatch is explicitly unbounded in
target count. A missing history is unknown, not proof of closure. Releases commit
before new reservations. Failed/ambiguous withdrawals preserve reservations, and
unread peer snapshots preserve their last known reservation. Promotions revalidate
evidence and identity before inviting. A crash after reservation retries missing
requests on that same PR. Manual requests stay manual; a missing requester on an
active reservation requires another read before recycling it. Request ownership
can fall back through at most five pages of 100 request events. A null newest
actor never inherits older ownership. Missing provenance after that bound retains
capacity and names the unresolved reviewers in the workflow log; an operator can
inspect the request history and explicitly change the outstanding request, but
must not infer automatic ownership. Each publication replans releases before
promotions after a failed withdrawal. Independently revalidated merge-ready gates
still pass while cleanup is retried; their retained reservation remains occupied
until withdrawal and the release record succeed.

The dashboard push still includes **every open PR in the repository**, even though
the writer only mutates one author. Cleanup and failures stay scoped to that
author. CLI commands default to read-only. Operational apply must dispatch the
repository's existing **PR Hygiene policy** workflow, with `scope=batch` or `all`;
bare local `sync --apply` is refused. Do not create a second apply script or a
different concurrency key.

Read-only sampling on 2026-12-08 found 1–2 REST pages for repository discovery and
one GraphQL query for the sampled author's batched histories (2–14 peers). Full
snapshots with reused histories cost 5 REST + 3 GraphQL requests in platform,
rust-dashcore, tenderdash and dash-evo-tool; the sampled grovedb PR cost 23 REST +
3 GraphQL because of its additional file reads. These are single-snapshot costs,
not complete job costs: bootstrap, publication rechecks, pagination and peer reads
add requests. They were measured with a developer credential, not a live Actions
token. Verify repository-local token limits and actual mutating-job traffic before
cutover; do not infer a production budget from developer-token quota.

## Activation, migration, and rollback

This PR does not deploy or change live settings. Before enabling its invitations:

1. Inventory caller pins on every governed branch with
   `python3 .github/scripts/repo_checks.py pins --policies-root policies` using
   Python 3.12 with PyYAML. On pasta, replace `python3` with
   `uv run --python 3.12 --with pyyaml python`. Validate the
   proposed policies with each pinned engine and current master. Keep the policy
   files compatible with old readers. Deploy the service/site consumers before
   new report rows need to be displayed.
2. Pause invitation writers for the handover and drain every old per-PR/sweep
   writer. A caller tracking master changes when the central merge resolves;
   already running jobs keep their old engine. Confirm that no older job can
   still invite under the old lock. Do not run old and new apply paths together.
3. Shadow the new engine without `--apply` and compare representative author
   queues. Shadow runs do not withdraw requests or migrate stored reservations.
   Plan the bounded author batches from those observations. Confirmed
   active human review retains priority; a legacy admission while waiting on bots
   or self-review is released after safe request cleanup. Legacy queued rows with
   no recoverable eligibility timestamp enter at first observation with a
   PR-number tie-break. Do not seed timestamps from PR creation or editable text.
4. After old writers drain, permit a controlled **apply** dispatch through the
   new serialized workflow while normal event/scheduled writers remain quiesced.
   Use a reviewed temporary dispatch-only condition in the caller for this
   handover; enabling `PR_REVIEW_AUTOMATION_ENABLED` alone permits every trigger
   and does not isolate the migration. Dispatch bounded batches with apply enabled
   to revalidate active episodes, withdraw obsolete automatic requests and persist
   releases/admissions under the same repository/author concurrency key. Repeat
   over the complete inventory, including after an interrupted batch. Unknown
   peers may conservatively delay invitations until their reads succeed. Check
   every author and stored record before declaring migration complete.
   Only then restore normal event/scheduled writers and confirm close/draft/retarget,
   build-scan and full-dispatch jobs use the same author key.
5. Verify live reusable-job identity, token scopes, authenticated dashboard OIDC
   push, real empty/mixed-author matrices, request counts and remaining quota per
   repository. Confirm no author exceeds five engine reservations, no duplicate
   invitations occur on replay, manual requests/approvals survive, and queued PRs
   appear for authors while staying out of automatic reviewer queues.

Rollback pauses invitations, drains new writers, and hands ownership back before
resuming an older writer. Keep existing human reviews and independent merge
evidence intact. Old engines can parse these v1 records but implement the old
allocation policy; do not run competing versions during rollback. Closed-PR
historical label cleanup is separate.

## Integrated notification behavior

Master includes PR #145's global quiet notifications and conservative receipt
timing. This branch incorporates that implementation. The slot allocator uses
controller state and current policy evidence, not move-comment wording or receipt
fields. Both changes keep v1 state records readable.

Approval-only completion reconstructs the prior wait using its recorded admission:
`evaluate(policy, before, previous.get('admitted_at'), utc_now(), slot_gate=False)`.
The expected verdict is normalized to `'ready-for-human'`, including a queued
prior wait. Reconstruction retains the prior-state guard and exact
notification-evidence equality; the live merge verdict independently releases
admission. State records use notification evidence while configuration failures
retain the recorded episode head until complete evidence establishes continuity.

Integrated serialized-author tests cover admitted and queued approval-only
completion with another PR releasing a slot, interruption after the record write,
promotion, capacity at durable writes and quiet replay. CI, a waiver, or
simultaneous approval/CI completing the requirements still announces once. The
full notification suite also retains multi-approval/timestamp ties, same-diff
prompt recovery, new-diff handoffs, legacy prompts and per-voice thread/receipt
timing controls. These exercise the combined implementation, replacing the earlier
isolated pre-merge probes. #153 and #155 remain outside this change.

## Verification boundary

Local unit/integration, workflow-script, policy compatibility, Rust service/API and
site checks prove the implementation's deterministic paths. They do not prove a
new workflow version's live Actions matrix, token grant, OIDC identity, queue
overflow handling by GitHub, production traffic cost, or migration completion.
Those are cutover checks and remain unverified until the authorized deployment.
