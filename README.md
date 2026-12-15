# PR Hygiene

**PR Hygiene** is the review suite for Dash Platform and its sibling
repositories: Platform, rust-dashcore, Tenderdash, GroveDB and Dash Evo Tool.
It has two halves, both living here.

1. **The policy and its engine** — `policies/` says who owns and reviews what,
   and the Python evaluator `pr_review/` decides when a pull request is ready
   for human review. Each repository calls it through
   `.github/workflows/pr-review-reusable.yml`, which publishes the `PR Hygiene`
   commit status and requests the right reviewers; the Slack digest is
   posted from the dashboard service's data. See [guides/PR_REVIEW_ARCHITECTURE.md](guides/PR_REVIEW_ARCHITECTURE.md)
   and [guides/PR_REVIEW_OPERATIONS.md](guides/PR_REVIEW_OPERATIONS.md).
2. **The dashboard** described below, which reads the same policy.

The repository is named `stale_prs_are_bad` for historical reasons; the suite
is PR Hygiene.

## Dashboard

Nightly dashboard for every repository registered in
[`policies/repositories.json`](policies/repositories.json). Surfaces who has the
most open PRs with unresolved review feedback — CodeRabbit and human reviewers
both — so social pressure replaces 1:1 nagging, and shows the shared review
engine's verdict for each PR next to it.

The deliverable is an interactive GitHub Pages site — the static page in
`site/` reading `dashboard.json`, which the analyzer writes with `--json-out` —
regenerated and re-deployed every 6 hours. It shows where each PR is late and
whose move it is (Team), what every person and bot owes and holds (People),
and one person's own queue with the areas they are asked to review (Me). Each
view can be narrowed to one GitHub milestone, or to PRs with none
(`?milestone=v5.0.0`, `?milestone=none`). Team can also be narrowed to a
priority from the PR's exact `priority: critical|high|medium|low` label
(`?priority=critical`, `?priority=none`), and each PR row shows its level.
URL pattern:

```
https://<owner>.github.io/<repo>/
```

For this repo, after the first workflow run that's
`https://dashpay.github.io/stale_prs_are_bad/`.

## What it does

For every open PR in every registered repository:

1. Fetches PR metadata, review state, merge state, and every review thread via
   the GitHub GraphQL API.
2. Classifies each thread as **unresolved** when it is open, not outdated, has
   at least one non-author comment, and the last comment is from a reviewer.
3. Tags each unresolved thread as `coderabbit` / `bot` / `human` and assigns a
   severity (`high` / `medium` / `low`) — CodeRabbit severity comes from the
   `⚠️ / 🛠️ / 🧹 / 🔵` markers in the first comment, human threads default to
   `medium` and escalate to `high` when any reviewer has `CHANGES_REQUESTED`.
   Review bots whose threads block merge in the shared engine (`thepastaclaw`)
   are graded like CodeRabbit; other bots are `low`.
4. Scores each PR:
   `score = high*5 + medium*2 + low*0.5`, then `score *= max(1, ln(oldest+1))`.
5. Routes review duty from the repository's policy in `policies/`: the owners
   and reviewers of every area the changed files fall into (or the repository
   fallback for files no area claims), combined with GitHub's explicit review
   requests. Areas whose ownership the policy still lists as unresolved are
   flagged on the PR.
6. Joins the review engine's exported state (`waiting-bots`, `ready-for-human`,
   …) and its blockers onto each PR. A repository whose export is missing is
   reported as "engine state unavailable", never as clean.
7. Rolls up per author and ranks "top offenders".

Fairness guards (all in [`.pr-hygiene.yml`](.pr-hygiene.yml)):

- Bots and CI authors are excluded by default.
- PRs tagged `wip`, `blocked`, `do-not-merge`, `help-wanted` are skipped.
- Brand-new contributors (first PR < 14 days ago) are skipped — controlled by
  `grace_period_days`. Tenure is tracked locally in `.pr-hygiene/authors.json`.
- `count_nitpicks: false` (default) drops `low`-severity threads.
- `maintainer_only: true` filters out threads with no maintainer or CodeRabbit
  involvement (drive-by review noise).

## Quick start

```bash
cargo run --release -- --token "$GITHUB_TOKEN"
```

Useful flags:

- `--repo dashpay/platform` — analyze only this registered repository
- `--policies-root ./policies` — directory holding `repositories.json` and the policy files
- `--policy-state ./policy-state` — directory of review-engine exports (`<name>.json` per repository)
- `--config ./alt.yml` — alternate config path
- `--out docs/index.md` — output path
- `--json-out dashboard.json` — also write the dashboard page's data (written even with `--dry-run`)
- `--dry-run` — skip writing files; print the report to stdout

`GITHUB_TOKEN` can also be supplied via the `--token` flag, or any other env var
your shell sets it from.

### Required token scopes

| Setting          | Scope                                           |
|------------------|-------------------------------------------------|
| Read public repo | `public_repo` (classic) or read PRs (fine-grained) |
| Read private repo| `repo` (classic) or read PRs (fine-grained)     |

The dashboard only reads. The review engine is the single writer per repository.

## GitHub Action + Pages

The included [`.github/workflows/pr-hygiene.yml`](.github/workflows/pr-hygiene.yml)
runs every 6 hours (00:00 / 06:00 / 12:00 / 18:00 UTC) and on `workflow_dispatch`. It has two jobs:

1. **`analyze`** — checks out `master` (code) and the `data` branch (generated
   output), builds the analyzer, exports the review engine's state for each
   registered repository with the read-only GitHub App token (skipped when
   `PR_REVIEW_APP_ID` is unset — the board then says "engine state unavailable"),
   runs the analyzer from inside the `data` checkout, pushes `index.md` +
   `.pr-hygiene/` to `data`, and hands `dashboard.json` to the next job as an
   artifact (it is published, never committed).
2. **`publish`** — runs `site/check.sh`, assembles the page from `site/` (no
   fixtures, no check script) with `dashboard.json` beside it, and deploys it to
   GitHub Pages as plain files, without Jekyll.

`master` holds only code and configuration and never receives bot commits, so it
can be branch-protected. The `data` branch is written only by the workflow; do
not open PRs against it.

### One-time setup

**One-time manual setup: seed the `data` branch.** The workflow checks out
`data` before anything else, so it must exist:

```bash
git checkout --orphan data
git rm -rf --cached .
printf '# PR Hygiene Report\n' > index.md
mkdir -p .pr-hygiene/history && echo '{}' > .pr-hygiene/authors.json
git add index.md .pr-hygiene && git commit -m "chore(pr-hygiene): seed data branch"
git push origin data
```

Pages itself needs no setup: the workflow auto-enables it on the first run via
`actions/configure-pages` with `enablement: true`. After the first successful
run, Settings → Pages will show "Your site is live at
`https://<owner>.github.io/<repo>/`".

Caveats:

- The repo must be public, **or** your account/org plan allows private Pages.
- If your org has Pages administratively disabled, the workflow can't override
  that — an admin needs to allow Pages first.

## Configuration reference

See [`.pr-hygiene.yml`](.pr-hygiene.yml) — every key has an inline comment.
The keys apply to every registered repository; which repositories exist and
who owns what in them is defined in `policies/`. Highlights:

| Key                       | Default          | Effect                                           |
|---------------------------|------------------|--------------------------------------------------|
| `grace_period_days`       | `14`             | Skip authors first seen within this window       |
| `count_nitpicks`          | `false`          | Whether `low`-severity threads count             |
| `maintainer_only`         | `false`          | Filter out drive-by review noise                 |
| `weights.{high,medium,low}` | `5/2/0.5`      | Severity weights for scoring                     |
| `age_multiplier`          | `ln`             | `ln`, `log10`, or `none`                         |
| `history_retention_days`  | `90`             | Daily snapshots older than this are pruned       |

Unknown keys are rejected with an error, so typos surface immediately.

## What gets committed each run

- `index.md` — the Markdown report, still committed to the `data` branch (only
  when changed) but no longer published; it goes away with its renderer.
- `.pr-hygiene/history/YYYY-MM-DD.json` — full snapshot for week-over-week deltas
- `.pr-hygiene/authors.json` — per-author "first seen" cache for grace periods

Old snapshots beyond `history_retention_days` are deleted in the same run.

## Local development

```bash
cargo fmt
cargo clippy -- -D warnings
cargo test
# update insta snapshots after intentional renderer changes:
INSTA_UPDATE=always cargo test --test end_to_end
```

The fixture-based end-to-end test in [`tests/end_to_end.rs`](tests/end_to_end.rs)
exercises the full parse → analyze → route → score → render pipeline against
two fixture repositories ([`tests/fixtures/`](tests/fixtures/)), a temporary
policy registry and a review-engine export for only one of them, and snapshots
the output, so any regression in the renderer, routing or scoring shows up as a
diff.

## Project layout

```
src/
  config.rs    — YAML loading + defaults
  fetcher.rs   — GraphQL client, pagination, retry
  analyzer.rs  — thread classification, severity, grace period
  scorer.rs    — per-PR scoring, policy routing, per-author rollup, deltas
  policy.rs    — policy registry, area routing, review-engine state export
  history.rs   — snapshot persistence + pruning
  renderer.rs  — markdown report
  model.rs     — shared types
  main.rs      — CLI wiring
  lib.rs       — re-exports for integration tests
tests/
  end_to_end.rs
  fixtures/sample_prs.json
  fixtures/sample_prs_rust_dashcore.json
site/
  index.html, app.js, js/, style.css — the dashboard page (no build step)
  vendor/      — pinned d3 and Observable Plot, checksums in VERSIONS
  check.sh     — refuses HTML-from-string APIs and checksum drift (CI)
  fixtures/    — synthetic data, hostile strings included, for local checks
.github/workflows/pr-hygiene.yml
.github/workflows/rust.yml
.pr-hygiene.yml
```
