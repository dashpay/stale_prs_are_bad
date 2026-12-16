# Channel progress digest

Replace the shared Slack digest's recurring oldest-PR list with a morning progress report in four fixed sections: delivery since the previous morning cutoff, team queue movement, one actionable place to help today (with a collapsible list of newly overdue PRs), and a review-queue footer. Keep personal digests and legacy plain-text endpoints unchanged. Scheduled channel delivery posts `/api/v1/digest?format=slack-blocks` with its plain-text fallback independent of `PR_REVIEW_SLACK_DM_BLOCKS`, while the isolated `--team-blocks-pilot` mode remains available for single-recipient verification DMs to `shumkov`.

## Data sources and privacy

All aggregates come strictly from the service's public stored snapshots (`snapshots.raw`, 30-day retention) and the live overlaid `View`. No SQLite schema migration is required (`SCHEMA_VERSION` remains `4`, preserving single-release rollback safety).

- **Private Speed policy:** The team digest never queries `merges`, `reviews`, `asks`, `turns`, `pr_authors`, `opt_outs`, `sessions`, or `prelogins`, and never outputs per-person speed metrics or rankings.
- **No broad GitHub lookups at Slack send time:** Neither the service nor `slack_digest.py` calls GitHub when building or posting the digest.
- **Engine-only creation timestamps and filtered-out openings:** In the analyzer, `fetch_all_open_prs` already reads `createdAt` for every open PR before dashboard filters drop excluded/grace-period rows. Carry `created_at: Option<DateTime<Utc>>` on `PrFacts` (`src/dashboard.rs`, populated in `src/fetcher.rs`) and assign `created_at: facts.created_at` in `engine_only_pr` (zero extra GitHub API calls or GraphQL points). In the 16 Dec 2026 verification snapshot, this recovers all 7 missing creation timestamps on engine-only rows (`dashpay/tenderdash#1730..1736`) at ~420 bytes of JSON while `fit_snapshot` has ~81 KB of trimmable `review_evidence` before touching `stack`. Note that open PRs filtered out by `analyzer::analyze` (`src/analyzer.rs:39`) that also target non-governed branches (omitted from `pr_review/main.py:211` exports) are not present in `Dashboard.prs`, so `opened` counts board-visible PRs (tracked open PRs, governed engine-only open PRs with `created_at`, and all closed PRs in the window). For older stored snapshots (or any engine-only PR absent from GitHub's open list) where a newly seen open PR still has `created_at: None`, do not substitute `since`; exclude it from `opened` and report the exact count in a coverage note.
- **Closure horizon (`closed_since`):** Because the analyzer accepts `--closed-days` down to 1 (`src/main.rs:66`), add an additive optional `closed_since: Option<DateTime<Utc>>` field to `Dashboard` (`#[serde(default, skip_serializing_if = "Option::is_none")]`, validated in `service/src/snapshot.rs` within `EARLIEST..=generated_at`, populated in `src/main.rs` whenever closed PRs are requested). When `closed_since` is present, verify `closed_since <= T_prev` for the delivery window and `closed_since <= T_prev - 7 days` for the preceding 7-day turnaround cohort. On legacy stored snapshots without `closed_since`, require `T_cur_delivery - T_prev <= 7 days` AND (`T_cur_delivery - T_prev <= 1 day` OR at least one closed PR with `closed_at <= T_prev`) for delivery, and require at least one closed PR with `closed_at <= T_prev - 7 days` before claiming complete 7-day closure horizon coverage.

### Decision on the optional `reviewed` metric

**Omit `reviewed` and show `opened · merged · closed` (at most three nonzero counts, where `closed` counts closures without merge).**

Evidence from the codebase and the 15–16 Dec 2026 verification snapshots:

1. **Missing `COMMENTED` reviews:** `PrOut.reviews` and `ClosedPr.reviews` come only from `decisiveReviews: reviews(states: [APPROVED, CHANGES_REQUESTED, DISMISSED], last: 100)` (`src/fetcher.rs:57,214`). Substantive human `COMMENTED` reviews are neither fetched for closed PRs nor stored on open PRs.
2. **`DISMISSED` ambiguity:** A `DISMISSED` review retains its original `submittedAt` and loses whether it was originally an approval or a request for changes (nor when/why it was dismissed). In the 16 Dec snapshot, `ZocoLini`'s only review on `dashpay/rust-dashcore#1668` in the delivery window is `dismissed`, shifting the count between 9 and 10.
3. **Unrecorded latest-100 cap:** `DECISIVE_REVIEWS = 100` logs `pageInfo.hasPreviousPage` as a warning (`src/fetcher.rs:1254-1262`) without storing a truncation flag on `PrOut` or `ClosedPr`, so stored snapshots cannot certify review-list completeness.
4. **Incomplete human-vs-bot identity:** `DecisiveReview` stores `(reviewer, reviewer_id, state, at)` with no `reviewer_kind` or GraphQL `__typename`. Non-`[bot]` machine accounts listed in `policies/*.json` `bot_authors` (such as `infraclaw-dash`) are omitted from `Dashboard.people` whenever they hold no open PR or owed review, preventing sound bot filtering from stored snapshots alone.
5. **Private Speed boundary:** `speed.rs`'s `reviews` table excludes opted-out users and is private per user; it cannot be used for team aggregates.
6. **Observed divergence:** Across 54 merged PRs in the 15–16 Dec window, only 10 distinct PRs had a human non-self decisive review (9 excluding `dismissed`) in `end.json`; reporting `10 reviewed` alongside `54 merged` without `COMMENTED` coverage or truncation/identity guarantees would mislead the team.

## Cutoffs, snapshots, and comparability

Let `view` be the live overlaid view at snapshot `view.version` (`T_cur = view.generated_at`), and let `cur_raw` be the stored raw `Dashboard` row for `snapshots.id = view.version` (if not purged past `RAW_RETENTION`).

### Morning snapshot selection and window tiling

Query metadata only (`SELECT id, generated_at FROM snapshots WHERE id <= ?1 AND raw IS NOT NULL AND generated_at >= ?2 ORDER BY id DESC` with `?2 = T_cur - 8 days`). For any UTC calendar date `D`:

1. **Primary canonical morning:** the latest snapshot on `D` with `generated_at` in `[D 06:00:00Z, D 08:00:00Z)` (already ingested before the `08:00 UTC` digest runs, and unaffected when the `08:00` analyzer finishes at `08:11`).
2. **Fallback slot (only when `[D 06:00, D 08:00)` has no snapshot on `D`, e.g., missed `07:00` run or `08:0x`-only replay):** the snapshot on `D` in `[D 08:00:00Z, D 09:00:00Z)` closest to `D 08:00:00Z` (ties broken by higher `id`).

When today's canonical morning snapshot exists (`id <= view.version`), Delivery uses that canonical snapshot as its upper cutoff `T_cur_delivery` so consecutive mornings tile as exact half-open intervals `(canon(D_prev), canon(D_cur)]` without dropping or double-counting PRs in `(07:xx, 08:1x]` regardless of cron jitter. When today has no canonical morning snapshot yet (e.g., early-morning run before `06:00 UTC` or off-hours first snapshot), Delivery ends at `cur_raw` (`view.version`). Deserialize only the selected snapshots (at most 7 rows) using lightweight structs outside SQLite's `Reader` mutex.

### Delivery cutoff and weekend handling

- On **Monday** (UTC), the expected previous morning cutoff is **Friday** (`D_cur - 3 days`); header: `Delivery since Friday`.
- On **Tuesday–Sunday** (UTC), the expected previous morning cutoff is **yesterday** (`D_cur - 1 day`); header: `Delivery since yesterday`.
- If the expected morning snapshot is missing, search **earlier** mornings first (`expected_days + 1 ..= 7`, e.g., Thursday before Sunday on Monday so weekend work is not dropped), and only then `1 .. expected_days` if no earlier morning exists. Always label the header explicitly with the actual cutoff's UTC date (e.g., `Delivery since Thu 10 Dec` or `Delivery since Sun 13 Dec`, never `yesterday` or `Friday`) and add a coverage note naming both dates (`Morning snapshot for {expected} was unavailable; using {actual} cutoff.`).
- If no prior morning snapshot exists in `D_cur - 1 ..= D_cur - 7` (**first run**), use header `Delivery`, state clearly that daily delivery counts and changes start after the next morning snapshot, show `—` in the table's `Change` column, omit the 7-morning trend and newly overdue disclosure, and still show the current queue table, busiest actionable queue/PR (when healthy), and footer.

### Aggregates, coverage, and boundary rules

All delivery counts use the half-open interval `(T_prev, T_cur_delivery]` (`t > T_prev && t <= T_cur_delivery`) from the selected delivery snapshot `delivery_raw` (today's canonical morning snapshot when present, otherwise `cur_raw`, so `open_lists` pushes hiding newly merged PRs between hourly snapshots do not drop them before `closed` records them):

- **Healthy repositories for delivery:** repos in `delivery_raw.repos` with `view::is_good(r)` and `r.closed_error.is_none()`, provided the delivery closure horizon covers `T_prev`. If a repo failed (`!view::is_good(r)`) in `delivery_raw` even after recovering in `view`, report `Delivery counts exclude {repos} (unavailable in morning cutoff snapshot).` in the coverage notes.
- **Same-day closures & opened count:** take the union of `delivery_raw.closed` and `delivery_raw.prs` for delivery-healthy repos, deduplicated by `pr.key` (`closed` wins if a PR appears in both, since `closed` is fetched after `open`). Count entries with `created_at` in `(T_prev, T_cur_delivery]`. Track `missing_opened_timestamps`: open PRs in delivery-healthy repos with `created_at.is_none()` whose key was absent from `prev_cutoff.prs`.
- **Merged:** entries in `delivery_raw.closed` (delivery-healthy repos) with `merged_at` in `(T_prev, T_cur_delivery]`.
- **Closed (`closed` label):** entries in `delivery_raw.closed` (delivery-healthy repos) with `merged_at.is_none()` and `closed_at` in `(T_prev, T_cur_delivery]`. Merged PRs are never counted under `closed`.
- **Distinguishing unavailable from zero:**
  - When `delivery_raw` is missing (`raw IS NULL`), no listed repository has delivery-healthy reads, or the delivery closure horizon does not cover `T_prev`, display `Delivery counts unavailable (missing or incomplete snapshot data).` rather than zeros or an empty-day line.
  - When all listed repositories are delivery-healthy, `missing_opened_timestamps == 0`, and `opened == merged == closed_unmerged == 0`, display `No PRs opened, merged, or closed {since_label}.`
  - When only a subset of repositories is delivery-healthy and their counts are all zero, display `No opened, merged, or closed PRs in the {n} covered {repository|repositories}.` alongside the coverage note.
- **Dating stale data & coverage notes:** Whenever any repository in `view.repos` is stale (`r.stale`), include its actual `data_as_of` UTC timestamp (e.g. `platform (data from 2026-12-15 08:11 UTC)`, or `no data yet` when `None`). Also report any delivery-snapshot repo exclusion, `closed_error`, truncated `closed_since`, current or prior `stage_times_error`, missing expected morning, or `missing_opened_timestamps > 0` in the coverage context block; omit that block entirely when coverage is complete.
- **Turnaround (ready for review to merge):** computed only when `delivery_raw` exists, **every** listed repository is delivery-healthy (`is_good && closed_error.is_none()`), and the delivery closure horizon covers `T_prev`:
  - Current cohort: merged PRs in `delivery_raw.closed` with `merged_at` in `(T_prev, T_cur_delivery]`, `ready_at.is_some()`, and `ready_at <= merged_at`; each PR contributes one duration `merged_at - ready_at`. Show median only when `n >= 3`.
  - Preceding non-overlapping 7-day cohort: requires the 7-day closure horizon check (`closed_since <= T_prev - 7 days`, or on legacy snapshots without `closed_since`, `T_cur_delivery - T_prev <= 7 days` and at least one closed PR with `closed_at <= T_prev - 7 days`). Includes merged PRs in `delivery_raw.closed` with `merged_at` in `(T_prev - 7 days, T_prev]`, `ready_at.is_some()`, and `ready_at <= merged_at`. Show comparison context only when both cohorts have `n >= 3`.
  - Median of sorted durations (seconds): middle element for odd `n`, arithmetic mean of middle two for even `n`. Format rounded to nearest minute: `< 1 min` (0 min), `{m} min` (< 1 h), `{h} h` (exact hours < 24 h), `{h} h {m} min` (1–23 h), `{d} d` or `{d} d {h} h` (>= 24 h).

### Team queue table and 7-morning trend

Current (`Now`) values come from the live overlaid `view` (excluding any key already present in `cur_raw.closed`, and analogously excluding each prior snapshot's own `closed` keys from `prev_cutoff` and the 6 prior mornings so table counts, deltas, 7-morning trend, focus counts, and PR selection stay consistent):

- **Open on board:** count of non-closed `pr` in `view.prs`
- **Awaiting review:** count of non-closed `pr` in `view.prs` where `digest::awaiting_review(view, pr)`
- **Overdue PRs:** count of non-closed `pr` in `view.prs` where `let owner = digest::board_owner(view, pr); owner.is_some() && digest::waits_on_people(pr, owner) && digest::late(pr).is_some()`

`Change` is computed against `prev_cutoff` (using the same predicates) only when `prev_cutoff` exists, every repository in `view.repos` is non-stale (`!r.stale`), every repository in `prev_cutoff.repos` satisfies `is_good`, and both snapshots list the exact same non-empty repository set. Additionally, **`Overdue PRs` `Change` requires `stage_times_error.is_none()` on every repository in both `view.repos` and `prev_cutoff.repos`** (because `view::is_good` does not check `stage_times_error`, and incomplete stage times understate overdue counts). Format positive as `+{n}`, negative with Unicode minus `−{n}` (`U+2212`), zero as `0`, and non-comparable as `—` (`U+2014`).

**7-morning review queue trend:** collect the six consecutive calendar mornings `D_cur - 6 ..= D_cur - 1` (including Saturday and Sunday) plus `view`'s current `Awaiting review` count (7 observations). Comparable only when:

1. `T_cur` itself falls within the UTC morning window `[06:00:00Z, 09:00:00Z)` (off-hours live views are excluded from morning trends),
2. All 6 prior morning snapshots exist, and
3. All 7 snapshots have healthy reads (`!stale` / `is_good`) for the exact same non-empty repository set.

When comparable (with 7-point median `med`, `min`, `max`):

- Strictly greater than all 6 prior mornings (`now > max(prior 6)`): `Review queue: highest in 7 mornings. Median: {med} {PR|PRs}.`
- Strictly less than all 6 prior mornings (`now < min(prior 6)`): `Review queue: lowest in 7 mornings. Median: {med} {PR|PRs}.`
- Otherwise: `7-morning review queue: median {med} {PR|PRs} (range {min}–{max}).`
- Suppress the line entirely when not comparable.

## Section 3: Where to help today and newly overdue disclosure

Operate on live overlaid `view`, considering only non-stale repositories (`!r.stale`). Exclude any PR whose `key` already appears in `cur_raw.closed` (merged/closed during the analyzer run) from both actionable PR selection and newly overdue disclosure.

### Queue selection

Track four actionable in-flow owner queues per healthy repository (filtered by `waits_on_people`, excluding already-closed keys):

1. `Owner::Reviewers` (`stage == Review`) — `#/?repo={repo}&stage=review`, `{RepoLabel} review queue`
2. `Owner::Author` (`in_flow && owner == Author`) — `#/?repo={repo}&owner=author`, `{RepoLabel} author queue`
3. `Owner::Maintainers` (`stage == Blocked`) — `#/?repo={repo}&stage=blocked`, `{RepoLabel} blocked queue`
4. `Stage::Ci` (`stage == Ci`) — `#/?repo={repo}&stage=ci`, `{RepoLabel} CI queue`

(`RepoLabel` uses the repository name after `/`, capitalizing single-word names like `Tenderdash` / `Platform` and keeping hyphenated names like `rust-dashcore` / `dash-evo-tool` verbatim.)

- **Comparable baseline per repository:** a repository has a comparable baseline only when `prev_cutoff` exists AND that repository was healthy (`is_good`) in `prev_cutoff` AND is non-stale (`!r.stale`) in `view`.
- **Repeated unchanged check:** when a repo has a comparable baseline, a PR is *repeated unchanged* if `prev_cutoff.prs` contains the same `key` with equal `stage`, `engine_state`, `asks`, `objectors`, `next_action`, `ci_failing`, `merge_conflict`, and `changes_requested`.
- **When at least one healthy repository has a comparable baseline:**
  - Find all comparable `(repo, queue)` pairs with `now_count > prev_count` (positive growth).
  - Prefer `Owner::Reviewers` growth over `Author > Maintainers > Ci`; within the same queue kind, prefer queues having at least one selectable actionable PR, then largest `delta`, then largest `now_count`, then `repo` ascending.
  - Headline: `*Where to help today*\n<{queue_url}|{RepoLabel} {queue_name}> grew from {prev_count} to {now_count} {PR|PRs}.`
  - **Quiet day (no comparable queue grew):**
    - If full-board queue baseline is comparable: if total `Awaiting review` fell, show `Review queue fell from {prev} to {now} {PR|PRs}.`; else if `now > 0`, show `Review queue held steady at {now} {PR|PRs}.`; else show `No PRs await human review and no queues grew.`
    - If full-board queue baseline is NOT comparable (e.g., another repo was stale or added/removed), use healthy current counts only: pick the busiest healthy repository queue (`<{queue_url}|{RepoLabel} {queue_name}> has {now_count} {PR|PRs}.`), or `No PRs await action in healthy repositories.` when empty.
    - Recommend a selectable fresh (non-repeated-unchanged) PR when available across queue priority order (`Reviewers > Author > Maintainers > Ci`, largest healthy queue within the winning kind); if all remaining PRs are repeated unchanged (or none are selectable), omit the PR call to action.
- **When NO healthy repository has a comparable baseline (first run or incomparable baseline):** use healthy current counts only — pick the healthy repository with the largest `Owner::Reviewers` queue (fallback `Author > Maintainers > Ci`, ranked by queue size then repo name ascending, keeping PR recommendation optional): `<{queue_url}|{RepoLabel} {queue_name}> has {now_count} {PR|PRs}.` If all repositories are stale, state that no healthy repository queue is available and retain the footer.

### Actionable PR selection and wording

Within the selected `(repo, queue)`:

1. **Already-closed filter:** exclude any PR present in `cur_raw.closed`.
2. **Review-readiness filter (BEFORE priority and stack ranking):** for `Owner::Reviewers`, keep ONLY PRs with `!pr.ci_failing && !pr.merge_conflict` AND at least one actionable person (`!pr.objectors.is_empty()` OR `pr.asks.iter().any(|a| !a.approvers.is_empty())`). Never recommend a broken, conflicted, or unassigned PR for human review.
3. **Stack lower-layer check (BEFORE repeat filtering):** across all open PRs in `view.prs` for each `(repo, stack.number)`, compute `min_open_position` and `observed_open_count`. A stack has **complete open membership** iff `observed_open_count == (s.size - s.closed) as usize` (`src/stacks.rs:64` guarantees `<=`, not `==`). Within the queue's ready candidate pool (before repeat filtering), if a candidate has `stack: Some(s)` and a strictly lower open reviewable layer of that same stack is already in the pool (even if that lower layer is repeated unchanged!), skip the upper layer so an upper layer is never recommended ahead of a reviewable lower layer (and an upper layer is never called "the first open layer" when any lower layer remains open in `view.prs`).
4. **Repeat filter:** when the repository has a comparable baseline, exclude repeated unchanged PRs. If none remain, omit the PR call to action.
5. **Rank remaining candidates:**
   - `Priority::Critical` first
   - Lowest open layer of a complete multi-PR stack (`stack.is_some()` with complete membership `is_complete()`, `s.position == min_open_position`, and `s.size > s.closed + 1`) ahead of unstacked/incomplete/upper layers
   - Oldest recorded stage start (`recorded_start` ascending, `None` last)
   - `tracked` true before false, then `pr.key` ascending.
6. **Wording:**
   - **Stack phrase:** use `, the first open layer of stack #{n}` ONLY when the stack has complete open membership (`observed_open_count == size - closed`), `s.position == min_open_position`, and `s.size > 1`. If `stack` is present with incomplete membership (or not the minimum open position), use `, layer {pos} of {size} in stack #{n}`. When `pr.stack` is `None` (fitted or overlay-invalidated snapshot), omit any stack claim.
   - **Review with outstanding objector(s):** surface the objection explicitly: `Re-review or resolve the objection on <pr_link>{stack_clause} ({objectors}).`
   - **Review without objectors:**
     - Lead: `Review <pr_link>{stack_clause}.` (when stacked) or `Review <pr_link> ({short_title}).` (when unstacked).
     - Approvers: if all asks have non-empty identical approver lists: `{a} can approve it.` (1), `Either {a} or {b} can approve it.` (2), `{a}, {b} or {c} can approve it.` (3+, capped at 3 with `(+K more)`). Otherwise list up to 2 areas (`Needs approval for {area} ({who})...`, rendering unassigned areas as `{area} (no eligible approver)` rather than hiding them behind a shorthand sentence).
   - **Author:** normalize the self-review checkbox action identically to personal digests (`<pr_link> ({author}): tick the Self-review checkbox on GitHub.`), else `is ready to merge` for `Stage::Mergeable`, else `<pr_link> ({author}): {shortened_next_action}.`
   - **Maintainers (`Blocked`):** `<pr_link> is blocked for maintainers: {shortened_next_action}.`
   - **CI:** `<pr_link> is waiting on CI ({author}).`

### Newly overdue disclosure

Computed when `prev_cutoff` exists, strictly over repositories that are non-stale (`!stale` / `is_good`) AND have `stage_times_error.is_none()` in **both** `prev_cutoff` and `view`. Exclude keys present in `cur_raw.closed`. Select PRs currently overdue (`in_flow && waits_on_people && late`) whose `key` was not overdue in `prev_cutoff`, sorted by `recorded_start` ascending then `key`.

- Omit the container when the list is empty (or no repo had complete stage times in both snapshots).
- Title: `{n} PR became late` / `{n} PRs became late` (counting only PRs included inside the container).
- Row text: `<pr_link> · {reason}` where `{reason}` describes the stage concisely (`human review for {areas}` / `human review` / `re-review or resolve ({objectors})` / `author self-review` / `failing CI` / `address review feedback` / `ready to merge` / `waiting on bots` / `blocked for maintainers` / `queued for review`).
- Fit within Slack's limits: 1 native `table` block, `<= 10` children per container, `<= 50` total blocks counting children, `<= 3000` chars per section, `<= 150` chars per header/container title, `<= 40,000` total chars including fallback text. Pack multiple rows per section when >10 newly overdue PRs exist; if rows still remain, append a `context` note `{rem} more overdue on the dashboard`.

## Block structure, plain text, and API

### Four-section Block Kit order

1. **Delivery:** `header` (`plain_text`) → `section` (counts, empty-day line, or unavailable line) → optional `section` (turnaround median) → optional `context` (previous 7 days turnaround) → optional `context` (coverage caveat when degraded).
2. **Team queue:** native 3-column `table` (`column_settings: [{"is_wrapped":true},{"align":"right"},{"align":"right"}]`, `raw_text` cells for `Team queue | Now | Change`, `Open on board`, `Awaiting review`, `Overdue PRs`) → optional `context` (7-morning review trend).
3. **Where to help today:** `section` (`*Where to help today*\n{queue line}`) → optional `section` (one actionable PR) → optional collapsible `container` (`width: "standard"`, `is_collapsible: true`, `default_collapsed: true`, `child_blocks`) + optional overflow `context`.
4. **Footer:** `context` (`<{board}/#/?stage=review|Open review queue →>`).

No full-width `divider` blocks are emitted between sections in the team progress payload. Every `mrkdwn` text object sets `"verbatim": true`; every `section` sets `"expand": true`. All untrusted GitHub strings pass through `digest::clean`; every URL is constructed strictly from the service audience or `https://github.com/{repo}/pull/{number}`.

### API contract and caching

- `GET /api/v1/digest?format=slack-blocks`: returns `200 application/json` (`{ "text": "...", "blocks": [...] }`) with strong ETag, `If-None-Match` 304, `public_headers`, and CORS.
- `text` is a useful plain-text rendering of the exact same 4-section digest (<= 3,900 chars, budgeting all 4 required sections — Delivery, Team queue, Where to help today, and the review-queue footer — first, then fitting optional coverage notes with a concise fallback if oversized, and finally newly overdue rows).
- `GET /api/v1/digest?format=slack` and `?format=text` remain **unchanged** as legacy plain-text endpoints (and `?format=slack` serves as the HTTP 400 older-service, HTTP 5xx, or pre-post fetch/timeout fallback for scheduled channel delivery when current-view text is still healthy).
- **Scheduled channel delivery:** `slack_digest.py` always fetches `/api/v1/digest?format=slack-blocks` for the regular channel digest (independent of `PR_REVIEW_SLACK_DM_BLOCKS`), falling back once to `/api/v1/digest?format=slack` with an explicit warning on HTTP 400 from an older service, HTTP 5xx, or a pre-post transport/read error (`OSError`, `TimeoutError`, `http.client.HTTPException` such as `IncompleteRead`), preserving both errors and posting nothing if legacy text also fails. Malformed HTTP 200 payloads (bad JSON, missing/invalid table, limit violations) and non-400 4xx responses intentionally fail loudly without falling back. After fetch, `Poster.post` falls back once to the payload's plain `text` only on definitive Slack `BlocksRejected` (`invalid_blocks`, `invalid_blocks_format`, `msg_blocks_too_long`); ambiguous Slack POST errors (`TimeoutError`, `OSError`, `http.client.HTTPException`, HTTP 5xx, `ratelimited`) fail without retrying or double-sending.
- **Cache invalidation & coalescing:** expose `AppState::view_with_pushes()` returning `(Arc<View>, u64)` where the `u64` is the exact `pushes` generation captured *before* `reader.pushes()` when building that `View` (`service/src/app.rs`). Cache the computed team Blocks `Arc<Value>` on `AppState` under `(view.version, view_pushes)` and coalesce concurrent cold-cache misses behind an async build lock (`team_blocks_build`) with double-checked lookup so concurrent requests share a single history fetch/parse/render per generation.

## Single-recipient pilot workflow and sender isolation

Add a dedicated team-Blocks pilot mode to `.github/workflows/slack-digest.yml` and `.github/scripts/slack_digest.py`:

- **Mutually exclusive workflow steps (`workflow_dispatch` only):** add `team_blocks_pilot` (`boolean`, default `false`) input to `workflow_dispatch`.
  - The existing normal step adds `if: ${{ !(github.event_name == 'workflow_dispatch' && inputs.team_blocks_pilot) }}`, so it is completely excluded during a pilot and scheduled runs never touch pilot mode.
  - A separate pilot step runs ONLY when `github.event_name == 'workflow_dispatch' && inputs.team_blocks_pilot`, rejecting conflicting inputs (`force == true`, `blocks == true`, or `only` set to anything other than `''` or `'shumkov'`), pinning the default production service URL (no `--service` override input), and invoking `python3 .github/scripts/slack_digest.py --team-blocks-pilot --pilot-artifact pilot-team-blocks.json` (plus `--send` only when `inputs.send == true`).
- **Strict sender isolation inside `slack_digest.py`:**
  - `--team-blocks-pilot` rejects `--force`, rejects `--only` unless `None` or `'shumkov'`, and fails immediately with exit 1 if `--send` is requested without a non-empty `PR_REVIEW_SLACK_BOT_TOKEN` (never silently degrading to a dry run).
  - Resolves ONLY `users['shumkov']` from `policies/slack.json` (must match `USER_ID`, fails closed if absent/null). Never reads or sends to `channel_id`, never fetches `/api/v1/people/*`, and never sends any personal DM.
- **Pre-send block validation, Slack delivery verification, zero fallback, zero duplicate sends:**
  - Fetches ONLY `GET /api/v1/digest?format=slack-blocks`. Non-200 (including 400), malformed JSON, empty `text`, or invalid `blocks` fails immediately (exit 1) without fetching `?format=slack`.
  - Validates `blocks` before posting: non-empty list of dicts, exactly 1 `table` block (with 4 rows of 3 `raw_text` cells), total block count including `child_blocks` `<= 50`, every `container` has `<= 10` non-container `child_blocks`, `<= 3000` characters per section/context text object (including nested child blocks), `<= 150` characters per header/container title, and `<= 40,000` total visible characters including fallback `text` and table cells.
  - Posts once with `parse: "none"`, `link_names: false`, `unfurl_links: false`, `unfurl_media: false`, overriding `channel` with `shumkov`'s configured Slack user ID.
  - On `BlocksRejected` or any transport/timeout/5xx/rate-limit/ambiguous error, **never retries and never falls back to plain text**; exits 1.
  - After HTTP 200 with `ok: true`, verifies the Slack receipt confirms native DM delivery: non-empty `ts`, `channel` is a DM channel (`D...`, never `channel_id` / `C...` / `G...`), and `message.blocks` is a non-empty list still containing the `table` block. If Slack stripped or omitted `message.blocks` or returned a non-DM channel, **report failure (exit 1) without retrying or sending a second message**.
- **Non-secret payload artifact (atomic pre-send persistence, uploaded even on failure):**
  - `--pilot-artifact pilot-team-blocks.json` writes an allowlisted JSON document atomically (temp file + `os.replace`) containing `mode`, `sent`, `service`, `endpoint`, `recipient_login` (`"shumkov"`), the exact `payload`, an allowlisted sanitized `receipt` (`ok`, `channel`, `ts`, `warning` as bounded control-stripped string or `null`, `response_warnings` as bounded list of bounded sanitized strings, `confirmed_blocks` boolean), and allowlisted/sanitized single-line `error` on failure. Tokens, Authorization headers, and arbitrary raw error bodies are never written.
  - On `--send`, the exact safe `payload` is persisted atomically **before** calling `chat.postMessage`; if the pre-send write fails, the pilot aborts before contacting Slack (exit 1). After `chat.postMessage` completes, the artifact is atomically updated with `sent`/`receipt`/`error`; if that post-send write fails, Slack is **never retried**, the pre-send exact payload remains intact on disk, the sanitized Slack receipt is printed in the workflow summary with a do-not-resend warning, and the script exits 1 so evidence-publication failure is surfaced loudly.
  - Uploaded via `actions/upload-artifact@ea165f8d65b6e75b540449e92b4886f43607fa02` (`name: team-blocks-pilot`, `retention-days: 7`, `if-no-files-found: error`) with `if: ${{ always() && !cancelled() && github.event_name == 'workflow_dispatch' && inputs.team_blocks_pilot }}` so a missing artifact fails upload explicitly and the coordinator can inspect failures or render desktop (900 px) and mobile (390 px) previews from the exact delivered payload.

## Verification plan

1. **Analyzer tests:** verify `PrFacts.created_at` populates `engine_only_pr.created_at` without extra GitHub requests, `Dashboard.closed_since` round-trips and validates cleanly, and `fit_snapshot` preserves `stack` under size pressure.
2. **Historical fixture verification:** replay the 7 morning snapshots from `/tmp/team-story-102` (`d10..end`) in a local verification pass (without hard-coding `/tmp` paths in committed tests) confirming: untouched `end.json` produces `48` opened plus `7` missing creation timestamps with explicit coverage note, while enriching those 7 engine-only rows yields `55 opened · 54 merged · 2 closed` (where `closed` counts unmerged closures only), `7 h 47 min` vs `16 h 43 min`, `225 (−1) / 21 (+11) / 19 (−3)`, `highest in 7 mornings. Median: 17 PRs`, Tenderdash `1 to 6`, `#1705` first open layer, and `2 PRs became late`.
3. **Boundary & degradation tests (committed synthetic fixtures):** empty day vs unavailable counts, partial nonzero counts, weekend Monday→Friday window, stable per-day `08:00 UTC` cutoff across runs, off-hours view suppressing 7-morning trend, missing expected morning fallback, first run, stale repository with `data_as_of` date, `closed_error`, truncated `closed_since` (`--closed-days 1`), incomplete `stage_times_error` suppressing overdue delta and disclosure, incomparable baseline falling back to healthy current counts, already-closed/conflicted/failing/unassigned review PR exclusion before priority, lower stack layer checked before repeat filter, incomplete stack membership omitting "first open layer" claim, legacy missing `created_at`, same-day closures, fitted snapshot (`stack: None`), `< 3` timed merges, objection surfacing, author/blocked/CI focus queue, repeated unchanged PR suppression, quiet day, newly overdue overflow packing (>10 PRs), hostile string escaping, Slack limits, ETag/304, cache invalidation on push, replacing the obsolete 400 assertion in `service/tests/api.rs:126`, and unchanged `/api/v1/digest?format=slack`.
4. **Sender isolation, channel activation & pilot tests (`pr_review/tests/test_slack_digest.py` + `service/tests/slack_delivery.py`):** verify `--team-blocks-pilot` targets only configured `shumkov`, cannot send personal or channel messages, rejects conflicting flags, fails `--send` without a token, rejects malformed/missing-table blocks pre-send, fails without retry when Slack strips `message.blocks` or returns a non-DM channel, never falls back to plain text on 400, 500, timeout, `IncompleteRead`, or `BlocksRejected`, never sends a second message on ambiguous/timeout/5xx/rate-limit failure, and writes the sanitized non-secret payload + receipt artifact (including on failure) without leaking tokens; and verify regular scheduled channel delivery sends `/api/v1/digest?format=slack-blocks` (with zero dividers, independent of `PR_REVIEW_SLACK_DM_BLOCKS`) with single-GET HTTP 400/5xx/timeout/`IncompleteRead` and `BlocksRejected` text fallbacks, full error visibility if both service reads fail, and no double delivery on ambiguous Slack POST errors (`TimeoutError`, `IncompleteRead`, `ratelimited`).
5. **Layout verification:** render generated payloads through the offline HTML/Playwright check at 900 px and 390 px confirming zero horizontal overflow, 4-row table, and working disclosure toggle.
6. **Full checks:** `cargo fmt --all -- --check`, `cargo clippy --workspace --all-targets --locked -- -D warnings`, `cargo test --workspace --locked`, `serde_json` feature check, `bash site/check.sh`, `node --test site/tests/*.test.mjs`, and `python3 -m unittest pr_review/tests/test_slack_digest.py`.
