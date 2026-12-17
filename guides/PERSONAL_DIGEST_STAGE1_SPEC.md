# Personal PR Hygiene digest — Stage 1

Add a compact morning summary at the top of the personal Slack DM: a native 4×3 queue-movement table, a muted interval and authored-merge line, and one concrete linked `Best next action` when an eligible action exists, followed by the existing personal work lists, slot capacity, and dashboard link with zero dividers.

Stage 1 uses strictly public stored snapshots (`snapshots.raw`) and the live overlaid `View`. Private per-person Speed metrics remain out of scope for Stage 2. Existing personal endpoints (`?format=slack`, `?format=slack-blocks`, `?format=text`, JSON), scheduled personal DMs (even when `PR_REVIEW_SLACK_DM_BLOCKS=true`), channel delivery, team pilot mode, and DM opt-outs remain unchanged until a separately accepted rollout.

## Data sources, privacy, and caching

- **Public data only:** Reads only `snapshots.raw` (30-day retention) and the overlaid `View`. Never queries private Speed tables (`merges`, `reviews`, `asks`, `turns`, `pr_authors`, `opt_outs`, `sessions`, `prelogins`), never adds authentication, and never calls GitHub. No SQLite schema migration (`SCHEMA_VERSION` stays `4`).
- **History loading and lightweight projection:** Reuse `team_progress`'s canonical UTC morning selector (`pick_morning_for_date`, weekend Monday→Friday cutoff, and missing-morning fallback search) via shared `pub(crate)` helpers. Load at most two raw rows for a snapshot (`cur_raw` at `view.version` and `prev_cutoff` at the prior canonical UTC morning) under SQLite's `Reader` mutex, then parse lightweight structs outside the lock in `spawn_blocking`:
  - `RawPersonalCurrent`: `generated_at`, `repos`, `closed` (projecting `key`, `repo`, `#[serde(default)] author: Option<String>`, `merged_at`, `closed_at`), `closed_since`, plus `prs` projecting `(key, stack)` to detect overlay-invalidated stacks (`overlay.rs:90`).
  - `RawPersonalPrior`: `generated_at`, `repos`, `stages`, `prs` (`key`, `repo`, `stage`), `people` (`login`, `owes` -> `pr`, `authored`), `closed` (`key`).
- **Snapshot-scoped cache on `AppState`:** Cache `Arc<PersonalHistory>` keyed by `view.version` behind an async build lock (`personal_history_build`) with double-checked lookup so concurrent or multi-person requests share one history read/parse per snapshot without unbounded per-login cache growth. Rendering a person's payload always reads the live overlaid `View` so verdict and open-list pushes take effect immediately.

## Cutoffs, comparability, and counts

- **Excluding already-closed keys (`dashboard.rs:39`):** Because closed PRs are read after open PRs during an analyzer run—and a partial snapshot (GitHub data without review-engine verdicts) can report closures for still-retained PRs—`view::repo_part` records per-repository overlap keys (`RepoData.closed_overlap`, omitted when empty for compatibility with already-persisted rows), and `store::ingest` also merges newly observed closures from accepted partial snapshots into the retained repository's `closed_overlap` without advancing `good_at` or replacing last-good repository data. `view::assemble` carries these keys across one or more failed fetches until the next healthy refresh supersedes them, `View.closed_overlap` (also omitted when empty) carries the union of current snapshot and retained stale-repository overlap keys, and `personal_blocks_v2` unions `view.closed_overlap` with `cur_raw.closed` (retrying once against a newer `View` if a concurrent ingest purged `cur_raw`) so already-closed keys stay excluded from v2 counts, lists, and `Best next action` even when `snapshots.raw` is purged or a repository fetch fails, while leaving legacy endpoints unchanged. Exclude `prev_cutoff.closed` from `prev_cutoff`'s prior counts. This prevents a PR merged mid-run from appearing both in "N of your PRs merged" and in an active work list, while guaranteeing exact parity between table `Now` counts and rendered v2 lists.
- **Current (`Now`) counts:** Built from the live overlaid `View` (excluding `cur_raw.closed`) using the same predicates as `slack.rs` / `digest.rs`:
  - `Reviews you owe`: `owed_oldest_first(view, person)` filtered to `!closed_keys.contains(pr.key)`
  - `Your move`: `authored(view, person)` filtered to `!closed_keys.contains(pr.key)` and `board_owner(view, pr) == Some(Owner::Author)`
  - `Waiting on others`: `authored(view, person)` filtered to `!closed_keys.contains(pr.key)` and `awaiting_review(view, pr)`
  (`Your PRs queued for review` also excludes `cur_raw.closed` and is rendered after `Waiting on others` only when non-empty.)
- **Prior UTC morning baseline (`Change`):** Compute the same three PR-level predicates on `prev_cutoff` (excluding `prev_cutoff.closed`, matching `person.login` case-insensitively in `prev_cutoff.people`; a person absent from a comparable `prev_cutoff.people` had `0/0/0`). `Change` is computed **only** when `prev_cutoff` exists, every repository in `view.repos` is non-stale (`!r.stale`), every repository in `prev_cutoff.repos` satisfies `view::is_good`, and both snapshots list the exact same non-empty repository set. Otherwise every `Change` cell renders as `—` (`U+2014`). Format deltas with `team_progress::format_delta` (`+{n}`, `−{n}` using `U+2212`, `0`, `—`).
- **Authored merges (`(T_prev, T_cur]`):** Live queues reflect the overlaid `View`; authored merges come from `cur_raw.closed` over the explicit UTC interval `(T_prev, T_cur]` where `T_prev = prev_cutoff.generated_at` and `T_cur = cur_raw.generated_at`. Require `t_prev < t_cur` and proven closure-horizon coverage:
  - Modern snapshots (`closed_since: Some(s)`): require `s <= t_prev`.
  - Legacy snapshots (`closed_since: None`): require `(t_cur - t_prev) <= 7 days` AND at least one entry in `cur_raw.closed` with `closed_at <= t_prev` (so an empty legacy `closed: []` is never mistaken for verified zero merges).
  - Deduplicate merged PR keys (`HashSet<&str>` on `c.key`) across delivery-healthy repositories (`view::is_good(r) && r.closed_error.is_none()`) where `c.author` matches `person.login` case-insensitively and `c.merged_at` is in `(t_prev, t_cur]`.
  - Track removed repositories: any repository present in `prev_cutoff.repos` that is absent from `cur_raw.repos` prevents claiming complete merge coverage across the prior repo set and is qualified in partial coverage wording.
- **Honest wording for missing/partial history (incomplete history is never zero):**
  - **No prior morning snapshot (first run):** `"No prior morning snapshot yet — daily changes and merged counts start after the next morning snapshot."`
  - **Window label (`prev_cutoff` exists):** `"yesterday morning"` (Tue–Sun expected), `"Friday morning"` (Monday expected), or `"{Day D Mon} morning"` when a fallback UTC morning was used (with parenthetical naming the unavailable expected UTC morning date, e.g. `"(Fri 11 Dec snapshot unavailable)"`).
  - **Left clause:** `"Changes since {window}"` when `queue_comparable`, else `"Queue changes unavailable since {window} (incomplete snapshot coverage)"`.
  - **Right clause:**
    - Complete merge coverage (all repos in `cur_raw` delivery-healthy, horizon proven, and no repo removed since `prev_cutoff`): `"{n} of your PRs merged"`.
    - Partial merge coverage (`0 < healthy` and either `healthy < cur_raw.repos.len()` or repos were removed since `prev_cutoff`): `"{n} of your PRs merged across {healthy} of {total} repositories"` (adding `"; removed repositories excluded"` if applicable) when `n > 0`, or `"no merged PRs seen in {healthy} of {total} repositories (partial coverage)"` when `n == 0`.
    - Unavailable (`cur_raw` missing, horizon unproven/incomplete, or `healthy == 0`): `"merged PRs unavailable"`.
  - **Stale data folding:** When any repo in `view.repos` is stale (`r.stale`), fold the stale-data caveat (each stale repo with its UTC `data_as_of` timestamp, summarized as `"Stale data for N repositories."` if the cleaned text would exceed its budget) directly into Block 1 (`context`, second element) rather than adding an extra top-level block. Omit when all repos are healthy.

## Best next action selection

Omit `Best next action` completely if no candidate qualifies. Never suggest a PR in a stale repository or present in `cur_raw.closed`.

- **Stack-order safety (`stacks.rs:107`, `overlay.rs:90`):**
  - Build `stack_summaries(view, &closed_keys)` across all non-closed open PRs in `view.prs`.
  - **Overlay-invalidated stacks:** `View` carries an in-memory (`#[serde(skip)]`) `stack_invalidated` set populated by `overlay()` whenever an `open_lists` push strips stack metadata (`overlay.rs:90`). Even if `cur_raw` is later purged past `RAW_RETENTION`, any PR in `view.stack_invalidated` (or whose `cur_raw` stack was dropped) has unknown stack order and is skipped for `Best next action`.
  - **Proven lower-layer order:** Because `Stack.closed` counts closures anywhere in the stack (not only lower layers), an incomplete stack (`!summary.is_complete()`) can hide an open lower layer whenever `s.position > 1`. Therefore:
    - If `pr.stack == Some(s)` and `!summary.is_complete()` and `s.position > 1`: skip `pr`.
    - Only call a PR `"First open layer of stack #{n}"` when `summary.is_complete() && s.position == summary.min_open_position && s.size > 1` (or `s.position == 1 && s.size > 1`); otherwise use `"Layer {pos} of {size} in stack #{n}"`.

1. **Eligible owed reviews (preferred):** Start from `owed_oldest_first(view, person)` (excluding `cur_raw.closed`, stale repos, and overlay-invalidated stacks). Keep `(owed, pr)` only when:
   - `awaiting_review(view, pr)` and `!pr.ci_failing` and `!pr.merge_conflict`
   - Objection check: if `!pr.objectors.is_empty()`, require `owed.rereview == true` (never suggest another person's objection); if `pr.objectors.is_empty()`, require `!owed.areas.is_empty()` or `owed.rereview`
   - Lower-layer check: if `pr.stack == Some(s)`, require proven lower-layer order (complete stack or `s.position == 1`), and for every non-closed open PR `other` in the same `(repo, s.number)` with `other.position < s.position`, require `other` to be cleanly mergeable (`other.stage == Stage::Mergeable && !other.ci_failing && !other.merge_conflict && other.engine_state.as_deref() == Some("ready-to-merge")`). Any unreviewed, draft, CI, self-review, blocked, or broken/conflicted `Mergeable` lower layer blocks recommending an upper layer.
   - **Ranking:** `Priority::Critical` first → sole actor (`owed.rereview || owed.areas.iter().any(|a| a.others.is_empty())`) → oldest `recorded_start` (`Some` before `None`) → oldest `pr.since` (`Some` before `None`) → `is_first_open_multi_layer` → `pr.key` ascending.
   - **Wording:**
     - Section: `*Best next action*\nReview <url|repo#N> · {listed_title}` (or `Re-review ...` when `owed.rereview`).
     - Muted `context`: optional stack label + optional `waiting {age}` (only when `recorded_start` is present), followed by one approval/re-review sentence:
       - When `owed.rereview`: `"Your objection needs re-review or resolution."` (or if sole approver for some areas: `"Your objection needs re-review, and you are the sole approver for {sole_areas}."`).
       - Otherwise, if `sole_areas` (`owed.areas` where `a.others.is_empty()`) is non-empty: `"You are the sole approver for {sole_areas}."` (naming ONLY the sole areas, never shared areas).
       - Else if all `owed.areas` share the same `others` list: `"You or {others} can approve."` (capped at 3 names + `(+K more)`).
       - Else: `"You can approve {areas}."` (capped at 2 areas + `(+K more)`).
       - All area names are bounded (e.g. `shorten(area, 64)`) and cleaned so escaped text cannot exceed block limits.
2. **Concrete authored fallback (`Your move`):** Only when no owed review qualifies. Consider PRs in `mine` (`board_owner == Some(Owner::Author)`), excluding `cur_raw.closed`, stale repos, and overlay-invalidated stacks:
   - For `Stage::Mergeable`: require `!pr.ci_failing && !pr.merge_conflict && pr.engine_state.as_deref() == Some("ready-to-merge")`, and if stacked require proven lower-layer order AND zero open lower layers in `view.prs` (an upper layer cannot merge while a lower layer is open).
   - For other `Owner::Author` stages: require a **concrete, recognized** signal. Because pushed verdicts do not carry GitHub's `merge_conflict` or `changes_requested` booleans, `View` tracks `verdict_overlaid` (`#[serde(skip)]`) in `overlay()`: authoritative engine blockers (`is_self_review_action`, `"Author response is required after the latest human objection"`) and overlay-refreshed `pr.ci_failing` always take precedence over stale snapshot flags, while `pr.merge_conflict` and `pr.changes_requested` are trusted only when `!view.verdict_overlaid.contains(pr.key)` (preserving fresh non-overlaid conflict resolution before self-review). Omit vague/unrecognized author states rather than emitting a generic `"Move"` action. If stacked, require proven lower-layer order and skip if any strictly lower open layer of the same stack is also in `mine`.
   - **Ranking:** `Priority::Critical` → `Stage::Mergeable` → `is_first_open_multi_layer` → oldest `recorded_start` → oldest `pr.since` → `pr.key` ascending.
   - **Wording:** `*Best next action*\n{verb} <url|repo#N> · {listed_title}` (`Merge`, `Resolve conflicts on`, `Fix CI on`, `Address feedback on`, or `Self-review`) plus muted `context` with optional stack label, optional `waiting {age}`, and concrete action sentence.

## Block Kit layout, budgets, and API

### Exact block order (zero dividers)

1. **Block 0:** Native 4×3 `table` (`Personal queue | Now | Change`; rows `Reviews you owe`, `Your move`, `Waiting on others`; `column_settings: [{"is_wrapped":true},{"align":"right"},{"align":"right"}]`; `raw_text` cells). No greeting before the table.
2. **Block 1:** Muted `context` block with interval and merged progress wording (and optional second element for stale-repository caveats when degraded).
3. **Optional `Best next action`:** One `section` (`*Best next action*\n...`) + one muted `context` block (omitted when no action qualifies).
4. **Existing work lists:** `Reviews you owe`, `Your move`, `Waiting on others`, and (when non-empty) `Your PRs queued for review` — reusing existing ordering, author bylines, stack containers, up-to-3 previews, separate collapsible overflow disclosures (`N more ...`), wait/approval details, and `[critical]` marker budget rules, with **zero `divider` blocks** anywhere (top-level or nested).
5. **Footer:** Optional slot-capacity `context` block (bounded/summarized if cleaned text would exceed section or fallback budget even with zero PR rows) + `section` with `<{board}/#/people/{login}|Open your page →>`.

Every `mrkdwn` object sets `"verbatim": true`; every `section` sets `"expand": true`; all untrusted strings pass through `digest::clean`; all URLs are built strictly from audience or `https://github.com/{repo}/pull/{number}`.

### Budgets and fallback `text`

- Enforce Slack limits: `<= 50` total blocks including nested `child_blocks`, `<= 10` non-container children per container, `<= 3,000` chars per section/context text object (measured after `clean()`), `<= 150` chars per container title, `<= 40,000` total visible chars including fallback `text` and table cells, exactly `1` table, and `0` dividers.
- Bound escaped area names, alternate-approver lists in v2 owed rows (up to 3 areas, 64-char area names, and 3 alternate approvers per area via `review_names`, leaving legacy v1 unchanged), stale notes, and slot notes before layout so oversized metadata never causes `layout_with_chrome` to drop the 4×3 table or exceed `3,000` chars per block / `3,900` chars of fallback `text`. As a final guard, if layout returns empty blocks, preserve the top summary blocks plus footer.
- Reserve fixed top blocks, visible previews, and footer before allocating overflow slots/chars (falling back from native to packed/flat disclosures and ungrouped previews if needed).
- Accessible fallback `text` (`<= 3,900` chars): includes queue counts/changes, interval/merged line, optional stale caveat, optional `Best next action`, work lists (all rows if <= 3,900 chars, else up to 3 rows per list trimming row count gracefully down to 0 and summarizing stale/slot notes if needed so summary, headings/counts, and dashboard link always fit `<= 3,900`).

### Versioned API contract

- `GET /api/v1/people/{login}?format=slack-blocks-v2`: returns `200 application/json` (`{ "text": "...", "blocks": [...] }`) with strong ETag, `If-None-Match` 304, `public_headers`, and CORS. Unknown login returns 404 JSON; invalid login returns 400.
- `GET /api/v1/people/{login}?format=slack-blocks`, `?format=slack`, `?format=text`, and JSON remain **unchanged**.
- `GET /api/v1/digest?format=slack-blocks-v2` (and `?format=json`) returns **HTTP 400** before loading the view (even on an empty database).
- Scheduler eligibility (`GET /api/v1/people/{login}` + `waits_on` in `slack_digest.py`) is **unchanged**: queue stats or merged counts alone never trigger a scheduled DM.

## Pilot-gated delivery and isolation

Add an isolated single-recipient personal pilot mode reusing the strict delivery guardrails of `--team-blocks-pilot`:

- **Workflow (`.github/workflows/slack-digest.yml`):**
  - Add `personal_blocks_pilot` (`boolean`, default `false`) input under `workflow_dispatch`.
  - Normal step (`Post what is due`) skips when `workflow_dispatch` sets `team_blocks_pilot` OR `personal_blocks_pilot`.
  - Concurrency groups stay isolated at admission: rejected pilot combinations (`team_blocks_pilot && personal_blocks_pilot`, conflicting `force`/`blocks`/`only`, and refused live personal reruns `personal_blocks_pilot && send && github.run_attempt != '1'`) enter a unique run-scoped group (`slack-digest-rejected-${run_id}-${run_attempt}`) so they cannot displace a pending valid pilot; valid personal pilot uses `slack-digest-personal-pilot`, valid team pilot stays on `slack-digest-pilot`, and scheduled/normal runs stay on `slack-digest` (`cancel-in-progress: false`).
  - Dedicated `Post personal Blocks pilot DM to shumkov` step runs only on `workflow_dispatch && inputs.personal_blocks_pilot`, rejects `force == true`, `blocks == true`, `team_blocks_pilot == true`, or `only` other than `''`/`'shumkov'` (matched case-insensitively to stay aligned with GitHub Actions' admission expression while always invoking the hardcoded canonical `shumkov` pilot without `--only`), pins default production service URL, passes `--run-attempt "${{ github.run_attempt }}"`, and runs `python3 .github/scripts/slack_digest.py --personal-blocks-pilot --pilot-artifact pilot-personal-blocks.json --run-attempt "$RUN_ATTEMPT"` (plus `--send` only when `inputs.send == true`). Existing `team_blocks_pilot` step applies the same case-insensitive `'shumkov'` guard and rejects `personal_blocks_pilot == true`.
  - Upload non-secret artifact `personal-blocks-pilot` (`pilot-personal-blocks.json`, `retention-days: 7`, `if-no-files-found: error`) with `if: ${{ always() && !cancelled() && github.event_name == 'workflow_dispatch' && inputs.personal_blocks_pilot && !inputs.team_blocks_pilot }}`.
- **Sender (`.github/scripts/slack_digest.py`):**
  - Branch for `--personal-blocks-pilot` **before** full `load_config`: validate `--service` as an `http(s)` origin (rejecting embedded credentials, query, fragment, or invalid port before any GET), parse `policies/slack.json`, and validate **only** `users['shumkov']` as a valid `USER_ID` (never touching `channel_id` or other users). Reject `--team-blocks-pilot`, `--force`, and `--only` unless `None` or `'shumkov'`.
  - Require `--pilot-artifact` to be a non-empty path whenever `--personal-blocks-pilot --send` is used (never silently skipping persistence). Fail immediately (exit 1) and persist an error artifact if `--send` runs on a workflow rerun (`--run-attempt > 1`, preventing a duplicate live post without inspecting attempt 1 and Slack) or lacks a non-empty `PR_REVIEW_SLACK_BOT_TOKEN`.
  - Fetches **only** `/api/v1/people/shumkov?format=slack-blocks-v2`; never touches `channel_id`, `/api/v1/digest*`, `users.info`, or any other user.
  - Construct the outbound Slack payload strictly locally (`{**message(recipient_uid, text), 'blocks': blocks}`), ignoring any extra fields returned by the service.
  - Pre-send validator checks: non-empty `text` with `len(text) <= 3900` (fail loudly rather than silently truncating), `blocks[0]` is a 4×3 `table` (`Personal queue | Now | Change`, `Reviews you owe`, `Your move`, `Waiting on others`), `blocks[1]` is `context`, exactly 1 table total (none nested), **zero `divider` blocks** (top-level or nested), `<= 50` total blocks, `<= 10` non-container children per container, `<= 3,000` chars per section/context text object, `<= 150` chars per container title, `<= 40,000` total visible chars.
  - Zero fallback and zero retries on any HTTP/transport/validation/`BlocksRejected`/rate-limit/ambiguous error.
  - Redact secrets (strip URL userinfo/query/fragment from `service` and scrub non-empty bot token from any `service`, `error`, or `receipt` string before truncation) before persisting the artifact or writing logs/summary.
  - Persist the sanitized non-secret artifact (`mode: "personal-blocks-pilot"`, `sent`, `service`, `endpoint`, `recipient_login`, `payload`, allowlisted `receipt`, sanitized `error`) atomically **before** calling `chat.postMessage`; verify `ok is True`, non-empty raw `ts`, raw untruncated `DM_CHANNEL_ID` (`D...`) before sanitization/truncation, and `confirmed_blocks` (non-empty `message.blocks` containing `table`) in Slack's receipt; on incomplete receipt, ambiguous post-send error, or post-send write error, never resend, preserve pre-send payload, log sanitized receipt with `do not resend`, and exit 1.

## Rejected alternatives

- **Mutating `?format=slack-blocks` in place:** Would immediately change scheduled personal DMs for all recipients whenever `PR_REVIEW_SLACK_DM_BLOCKS=true` is set, violating the pilot gate.
- **Reusing `--only=shumkov`:** Sends both team and personal DMs and allows text fallbacks; does not satisfy single-message personal-only pilot isolation.
- **Per-login history cache on `AppState`:** Unbounded memory on a public endpoint; caching snapshot-level `PersonalHistory` by `view.version` gives O(1) memory while sharing SQLite reads and JSON parsing across all logins.

## Verification plan

1. **Unit & API tests (`service`):** First-block 4×3 table, muted interval/merged context (including folded stale data), zero dividers, count parity with rendered lists (excluding `cur_raw.closed` and `prev_cutoff.closed`), honest deltas/coverage (first run, stale repo, repo-set change, removed repo, partial `closed_error`, truncated `closed_since`, unproven empty legacy `closed: []`, duplicate closed keys, Monday→Friday, missing-morning fallback), `Best next action` eligibility and ranking (sole approver naming only sole areas, own re-review vs other person's objection, CI failing, merge conflict, incomplete stack position > 1, overlay-invalidated stack, broken/conflicted `Mergeable` lower layer, authored fallback `Mergeable`/conflict/CI/feedback/self-review, vague author state omitted), 50-block/10-child/3,000-char/40,000-char/3,900-text stress tests including zero-row hostile escaped area/stale/slot bounds, ETag/304, push overlay freshness, legacy `?format=slack-blocks`/`?format=slack`/team routes unchanged, `/api/v1/digest?format=slack-blocks-v2` returns 400.
2. **Historic replay (`/tmp/team-story-102/start.json` & `end.json`, local verification without hard-coding `/tmp` in committed tests):** Confirm `shumkov` queues `5/1/0 -> 10/8/0`, changes `+5/+7/0`, `17 of your PRs merged`, `Best next action` = `tenderdash#1705` (first open layer of stack #1693, `14h`, `You or lklimek can approve.`), `platform#6466` excluded due to red CI, zero dividers, 1 table, `<= 50` blocks.
3. **Sender & synthetic transport tests (`pr_review/tests/test_slack_digest.py` + `service/tests/slack_delivery.py`):** Exercise real Rust router responses through `slack_digest.py` for `--personal-blocks-pilot` (dry run, live send, strict isolation with unrelated/bad `channel_id` or other users ignored, conflicting flags, missing token, missing `--pilot-artifact` on `--send`, pre-send validator failures including `text > 3900`, nested/top-level divider, wrong first/second block, limits, zero fallback/retry, incomplete receipt `do not resend`, artifact write failures, secret redaction in `service`/error/receipt), plus verify regular scheduled DMs stay on legacy layout and stats alone never trigger a DM.
4. **Headless browser dry-run preview (900 px & 390 px):** Render actual dry-run pilot artifact via reusable Playwright script confirming table first, zero dividers, zero horizontal overflow, and working disclosure toggles at both widths.
5. **Workspace checks:** `cargo fmt --all -- --check`, `cargo clippy --workspace --all-targets --locked -- -D warnings`, `cargo test --workspace --locked`, `python3 -m unittest pr_review/tests/test_slack_digest.py`.
