//! Shared team progress digest: delivery counts and turnaround from stored
//! public snapshots, team queue movement with a seven-morning review trend,
//! one actionable queue and PR, a collapsible list of newly overdue PRs, and
//! a review-queue footer.
//!
//! Reads only public stored snapshots (`snapshots.raw`) and the live overlaid
//! `View`. Never touches private Speed tables (`merges`, `reviews`, `asks`,
//! `turns`, `pr_authors`, `opt_outs`) and never calls GitHub.

use crate::digest::{area_name, board_owner, clean};
use crate::slack::{
    block_chars, block_count, board, container, context_block, link, pr_link, recorded_start,
    review_names, short_title, shorten, text_block, FALLBACK_CHARS, NEXT_CHARS, SECTION_CHARS,
};
use crate::store::Reader;
use crate::view::{self, View};
use anyhow::Context;
use chrono::{DateTime, Datelike, Days, NaiveDate, TimeDelta, Timelike, Utc, Weekday};
use pr_hygiene::dashboard::{
    Ask, Kind, Lateness, Owner, PrOut, Priority, RepoOut, SinceBasis, Stage, StageOut,
};
use pr_hygiene::stacks::Stack;
use serde::Deserialize;
use serde_json::{json, Value};
use std::collections::{BTreeSet, HashMap, HashSet};

const MIN_TURNAROUND_MERGES: usize = 3;
const MAX_TOTAL_BLOCKS: usize = 50;
const MAX_CONTAINER_CHILDREN: usize = 10;
const MAX_MESSAGE_CHARS: usize = 40_000;

/// Lightweight view of the current raw snapshot: skips `people`, `reviews` and
/// `review_evidence`.
#[derive(Debug, Clone, Deserialize)]
pub(crate) struct RawCurrent {
    pub generated_at: DateTime<Utc>,
    pub repos: Vec<RepoOut>,
    pub prs: Vec<RawOpenPr>,
    #[serde(default)]
    pub closed: Vec<RawClosedPr>,
    #[serde(default)]
    pub closed_since: Option<DateTime<Utc>>,
}

#[derive(Debug, Clone, Deserialize)]
pub(crate) struct RawOpenPr {
    pub key: String,
    pub repo: String,
    pub created_at: Option<DateTime<Utc>>,
}

#[derive(Debug, Clone, Deserialize)]
pub(crate) struct RawClosedPr {
    pub key: String,
    pub repo: String,
    pub created_at: DateTime<Utc>,
    pub ready_at: Option<DateTime<Utc>>,
    pub merged_at: Option<DateTime<Utc>>,
    pub closed_at: DateTime<Utc>,
}

#[derive(Debug, Clone, Deserialize)]
pub(crate) struct RawClosedKey {
    pub key: String,
}

/// Lightweight view of the prior cutoff snapshot for queue deltas, repeat
/// detection and newly-overdue diffing.
#[derive(Debug, Clone, Deserialize)]
pub(crate) struct RawPrior {
    pub generated_at: DateTime<Utc>,
    pub repos: Vec<RepoOut>,
    pub stages: Vec<StageOut>,
    pub prs: Vec<RawPriorPr>,
    #[serde(default)]
    pub closed: Vec<RawClosedKey>,
}

#[derive(Debug, Clone, Deserialize)]
pub(crate) struct RawPriorPr {
    pub key: String,
    pub repo: String,
    pub author_kind: Kind,
    pub stage: Stage,
    pub engine_state: Option<String>,
    pub next_action: Option<String>,
    pub since_basis: Option<SinceBasis>,
    pub lateness: Option<Lateness>,
    pub asks: Vec<Ask>,
    pub objectors: Vec<String>,
    pub ci_failing: bool,
    pub merge_conflict: bool,
    pub changes_requested: bool,
}

/// Minimal view of an older morning snapshot for the 7-morning review trend.
#[derive(Debug, Clone, Deserialize)]
pub(crate) struct RawMorning {
    pub repos: Vec<RepoOut>,
    pub stages: Vec<StageOut>,
    pub prs: Vec<RawMorningPr>,
    #[serde(default)]
    pub closed: Vec<RawClosedKey>,
}

#[derive(Debug, Clone, Deserialize)]
pub(crate) struct RawMorningPr {
    pub key: String,
    pub stage: Stage,
}

/// Raw JSON strings fetched from SQLite under the reader lock, to be parsed
/// outside the lock.
#[derive(Debug, Clone, Default)]
pub(crate) struct RawHistory {
    pub cur_raw: Option<String>,
    /// Separate delivery upper-cutoff raw snapshot when today's canonical
    /// morning (`[06:00, 08:00)`) precedes `view.version`.
    pub delivery_raw: Option<String>,
    pub prev_cutoff: Option<String>,
    pub expected_morning_missing: Option<NaiveDate>,
    pub prior_six_mornings: [Option<String>; 6],
}

/// Historical snapshots parsed for `view`.
#[derive(Debug, Clone, Default)]
pub(crate) struct History {
    pub cur_raw: Option<RawCurrent>,
    /// Upper cutoff snapshot for delivery aggregates so consecutive days tile
    /// as `(canon(D_prev), canon(D_cur)]`; falls back to `cur_raw` when today
    /// has no canonical morning snapshot yet.
    pub delivery_raw: Option<RawCurrent>,
    pub prev_cutoff: Option<RawPrior>,
    pub expected_morning_missing: Option<NaiveDate>,
    /// The 6 consecutive prior calendar mornings (oldest to newest), each
    /// `None` if that morning's snapshot is missing.
    pub prior_six_mornings: [Option<RawMorning>; 6],
}

fn in_morning_window(at: DateTime<Utc>) -> bool {
    (6..9).contains(&at.hour())
}

/// Select the canonical morning snapshot for UTC date `day` from `headers`
/// with `id <= max_id_inclusive`:
/// 1. Primary slot: latest snapshot in `[06:00, 08:00)` UTC (already ingested
///    before the `08:00 UTC` digest fires and stable when `08:1x` lands).
/// 2. Fallback slot (only when `[06:00, 08:00)` is empty, e.g. missed `07:00`
///    run or `08:0x`-only replay): snapshot in `[08:00, 09:00)` UTC closest to
///    `08:00:00Z`, ties broken by higher `id`.
pub(crate) fn pick_morning_for_date(
    headers: &[(i64, DateTime<Utc>)],
    max_id_inclusive: i64,
    day: NaiveDate,
) -> Option<(i64, DateTime<Utc>)> {
    let primary = headers
        .iter()
        .copied()
        .filter(|&(id, at)| {
            id <= max_id_inclusive && at.date_naive() == day && (6..8).contains(&at.hour())
        })
        .max_by_key(|&(id, at)| (at, id));
    if primary.is_some() {
        return primary;
    }
    let target = day.and_hms_opt(8, 0, 0)?.and_utc();
    headers
        .iter()
        .copied()
        .filter(|&(id, at)| id <= max_id_inclusive && at.date_naive() == day && at.hour() == 8)
        .min_by_key(|&(id, at)| {
            let dist = (at - target)
                .num_nanoseconds()
                .map_or(i64::MAX, i64::saturating_abs);
            (dist, std::cmp::Reverse(id))
        })
}

pub(crate) fn sub_days(day: NaiveDate, n: u64) -> Option<NaiveDate> {
    day.checked_sub_days(Days::new(n))
}

/// Select the prior canonical UTC morning snapshot ID for `cur_date` from
/// `headers` with `id <= prev_max_id`, returning the matched `(id, at)` and
/// the expected UTC date if a fallback morning was used instead.
pub(crate) fn pick_prev_morning_id(
    headers: &[(i64, DateTime<Utc>)],
    prev_max_id: i64,
    cur_date: NaiveDate,
) -> (Option<(i64, DateTime<Utc>)>, Option<NaiveDate>) {
    let expected_days = if cur_date.weekday() == Weekday::Mon {
        3
    } else {
        1
    };
    let expected_date = sub_days(cur_date, expected_days);
    let mut prev_id = expected_date.and_then(|d| pick_morning_for_date(headers, prev_max_id, d));
    let mut expected_morning_missing = None;
    if prev_id.is_none() {
        // Prefer earlier mornings (`expected_days + 1 ..= 7`) before later ones
        // (`1 .. expected_days`) so weekend/gap work is not dropped.
        for offset in ((expected_days + 1)..=7).chain(1..expected_days) {
            if let Some(day) = sub_days(cur_date, offset) {
                if let Some(found) = pick_morning_for_date(headers, prev_max_id, day) {
                    prev_id = Some(found);
                    expected_morning_missing = expected_date;
                    break;
                }
            }
        }
    }
    (prev_id, expected_morning_missing)
}

/// Fetch only the raw JSON strings needed for `view` (at most 8 SQLite rows)
/// while holding the read-only connection lock.
pub(crate) fn fetch_raw_history(reader: &Reader, view: &View) -> anyhow::Result<RawHistory> {
    let since = view.generated_at - TimeDelta::days(8);
    let headers = reader.snapshot_headers_since(view.version, since)?;
    let mut raw_cache: HashMap<i64, String> = HashMap::new();
    let mut load_raw = |id: i64| -> anyhow::Result<Option<String>> {
        if let Some(cached) = raw_cache.get(&id) {
            return Ok(Some(cached.clone()));
        }
        let fetched = reader.snapshot_raw(id)?;
        if let Some(ref s) = fetched {
            raw_cache.insert(id, s.clone());
        }
        Ok(fetched)
    };

    let cur_raw = load_raw(view.version)?;
    let cur_date = view.generated_at.date_naive();
    let delivery_raw = match pick_morning_for_date(&headers, view.version, cur_date) {
        Some((id, _)) if id != view.version => load_raw(id)?,
        _ => None,
    };

    let prev_max_id = view.version - 1;
    let (prev_id, expected_morning_missing) = pick_prev_morning_id(&headers, prev_max_id, cur_date);

    let prev_cutoff = match prev_id {
        Some((id, _)) => load_raw(id)?,
        None => None,
    };

    let mut prior_six_mornings: [Option<String>; 6] = Default::default();
    for (slot, offset) in (1u64..=6).rev().enumerate() {
        if let Some(day) = sub_days(cur_date, offset) {
            if let Some((id, _)) = pick_morning_for_date(&headers, prev_max_id, day) {
                prior_six_mornings[slot] = load_raw(id)?;
            }
        }
    }

    Ok(RawHistory {
        cur_raw,
        delivery_raw,
        prev_cutoff,
        expected_morning_missing,
        prior_six_mornings,
    })
}

/// Parse the fetched snapshot strings outside the SQLite reader lock.
pub(crate) fn parse_raw_history(raw: RawHistory) -> anyhow::Result<History> {
    let cur_raw = raw
        .cur_raw
        .as_deref()
        .map(|s| serde_json::from_str::<RawCurrent>(s).context("current raw snapshot"))
        .transpose()?;
    let delivery_raw = raw
        .delivery_raw
        .as_deref()
        .map(|s| serde_json::from_str::<RawCurrent>(s).context("canonical morning raw snapshot"))
        .transpose()?;
    let prev_cutoff = raw
        .prev_cutoff
        .as_deref()
        .map(|s| serde_json::from_str::<RawPrior>(s).context("prior raw snapshot"))
        .transpose()?;
    let mut prior_six_mornings: [Option<RawMorning>; 6] = Default::default();
    for (slot, entry) in raw.prior_six_mornings.iter().enumerate() {
        if let Some(s) = entry.as_deref() {
            prior_six_mornings[slot] =
                Some(serde_json::from_str::<RawMorning>(s).context("morning raw snapshot")?);
        }
    }
    Ok(History {
        cur_raw,
        delivery_raw,
        prev_cutoff,
        expected_morning_missing: raw.expected_morning_missing,
        prior_six_mornings,
    })
}

#[cfg(test)]
pub(crate) fn load_history(reader: &Reader, view: &View) -> anyhow::Result<History> {
    parse_raw_history(fetch_raw_history(reader, view)?)
}

/// Build the `{ "text": ..., "blocks": [...] }` payload for
/// `GET /api/v1/digest?format=slack-blocks`.
pub(crate) fn team_blocks(view: &View, history: &History, dashboard: &str) -> Value {
    let report = build_report(view, history, dashboard);
    render_payload(&report)
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum FocusQueue {
    Reviewers,
    Author,
    Maintainers,
    Ci,
}

impl FocusQueue {
    const ALL: [FocusQueue; 4] = [
        FocusQueue::Reviewers,
        FocusQueue::Author,
        FocusQueue::Maintainers,
        FocusQueue::Ci,
    ];

    fn matches_stage(self, stages: &[StageOut], stage: Stage, author_kind: Kind) -> bool {
        let owner = stage_owner(stages, stage);
        let people = author_kind == Kind::Human
            || matches!(owner, Some(Owner::Reviewers | Owner::Maintainers));
        if !people {
            return false;
        }
        match self {
            FocusQueue::Reviewers => owner == Some(Owner::Reviewers),
            FocusQueue::Author => owner == Some(Owner::Author),
            FocusQueue::Maintainers => owner == Some(Owner::Maintainers),
            FocusQueue::Ci => stage == Stage::Ci && owner.is_some(),
        }
    }

    fn label(self) -> &'static str {
        match self {
            FocusQueue::Reviewers => "review queue",
            FocusQueue::Author => "author queue",
            FocusQueue::Maintainers => "blocked queue",
            FocusQueue::Ci => "CI queue",
        }
    }

    fn url(self, dashboard: &str, repo: &str) -> String {
        let base = board(dashboard);
        let filter = match self {
            FocusQueue::Reviewers => "stage=review",
            FocusQueue::Author => "owner=author",
            FocusQueue::Maintainers => "stage=blocked",
            FocusQueue::Ci => "stage=ci",
        };
        format!("{base}/#/?repo={repo}&{filter}")
    }
}

struct Report {
    header: String,
    delivery_line: String,
    turnaround_line: Option<String>,
    prev7_line: Option<String>,
    coverage_notes: Vec<String>,
    open_now: usize,
    open_delta: Option<isize>,
    review_now: usize,
    review_delta: Option<isize>,
    overdue_now: usize,
    overdue_delta: Option<isize>,
    trend_line: Option<String>,
    help_queue_line: String,
    help_pr_line: Option<String>,
    newly_overdue: Vec<String>,
    footer_link: String,
    dashboard_review_url: String,
}

pub(crate) fn stage_owner(stages: &[StageOut], stage: Stage) -> Option<Owner> {
    stages
        .iter()
        .find(|s| s.stage == stage && s.in_flow)
        .map(|s| s.owner)
}

/// Whether a PR on the board counts as overdue under the shared team/personal
/// scorecard rule: an in-flow stage waiting on people (any human-authored PR,
/// or a bot-authored PR awaiting reviewers or maintainers) with a recorded
/// engine stage start that is `Late` or `VeryLate`.
pub(crate) fn is_stage_overdue(
    stages: &[StageOut],
    stage: Stage,
    author_kind: Kind,
    since_basis: Option<SinceBasis>,
    lateness: Option<Lateness>,
) -> bool {
    let owner = stage_owner(stages, stage);
    let people =
        author_kind == Kind::Human || matches!(owner, Some(Owner::Reviewers | Owner::Maintainers));
    owner.is_some()
        && people
        && since_basis == Some(SinceBasis::Engine)
        && matches!(lateness, Some(Lateness::Late | Lateness::VeryLate))
}

pub(crate) fn repo_set(repos: &[RepoOut]) -> Option<BTreeSet<&str>> {
    if repos.is_empty() || repos.iter().any(|r| !view::is_good(r)) {
        return None;
    }
    Some(repos.iter().map(|r| r.repo.as_str()).collect())
}

pub(crate) fn view_repo_set(view: &View) -> Option<BTreeSet<&str>> {
    if view.repos.is_empty() || view.repos.iter().any(|r| r.stale) {
        return None;
    }
    Some(view.repos.iter().map(|r| r.repo.as_str()).collect())
}

fn short_repo_name(repo: &str) -> &str {
    repo.rsplit_once('/').map_or(repo, |(_, name)| name)
}

fn repo_label(repo: &str) -> String {
    let name = short_repo_name(repo);
    if !name.contains(['-', '_']) && name.chars().all(|c| c.is_ascii_lowercase()) {
        let mut chars = name.chars();
        if let Some(first) = chars.next() {
            return format!("{}{}", first.to_ascii_uppercase(), chars.as_str());
        }
    }
    clean(name)
}

fn pr_word(n: usize) -> &'static str {
    if n == 1 {
        "PR"
    } else {
        "PRs"
    }
}

pub(crate) fn repo_word(n: usize) -> &'static str {
    if n == 1 {
        "repository"
    } else {
        "repositories"
    }
}

pub(crate) fn format_delta(delta: Option<isize>) -> String {
    match delta {
        None => "—".into(),
        Some(0) => "0".into(),
        Some(n) if n > 0 => format!("+{n}"),
        Some(n) => format!("−{}", n.unsigned_abs()),
    }
}

fn median_secs(sorted: &[i64]) -> i64 {
    let n = sorted.len();
    debug_assert!(n > 0);
    if n % 2 == 1 {
        sorted[n / 2]
    } else {
        let a = sorted[n / 2 - 1] as i128;
        let b = sorted[n / 2] as i128;
        ((a + b) / 2) as i64
    }
}

fn median_usize(values: &[usize]) -> usize {
    let mut sorted = values.to_vec();
    sorted.sort_unstable();
    sorted[sorted.len() / 2]
}

pub(crate) fn format_duration(secs: i64) -> String {
    let secs = secs.max(0);
    let total_mins = (secs + 30) / 60;
    if total_mins == 0 {
        return "< 1 min".into();
    }
    if total_mins < 60 {
        return format!("{total_mins} min");
    }
    if total_mins < 24 * 60 {
        let h = total_mins / 60;
        let m = total_mins % 60;
        return if m == 0 {
            format!("{h} h")
        } else {
            format!("{h} h {m} min")
        };
    }
    let total_hours = (total_mins + 30) / 60;
    let d = total_hours / 24;
    let h = total_hours % 24;
    if h == 0 {
        format!("{d} d")
    } else {
        format!("{d} d {h} h")
    }
}

pub(crate) fn format_utc_stamp(at: DateTime<Utc>) -> String {
    at.format("%Y-%m-%d %H:%M UTC").to_string()
}

fn window_labels(
    cur_at: DateTime<Utc>,
    prev: Option<&RawPrior>,
    fallback: bool,
) -> (String, Option<String>) {
    let Some(prev) = prev else {
        return ("Delivery".into(), None);
    };
    let cur_date = cur_at.date_naive();
    let prev_date = prev.generated_at.date_naive();
    if fallback {
        let date_str = prev_date.format("%a %-d %b").to_string();
        return (
            format!("Delivery since {date_str}"),
            Some(format!("since {date_str}")),
        );
    }
    if sub_days(cur_date, 1) == Some(prev_date) {
        (
            "Delivery since yesterday".into(),
            Some("since yesterday".into()),
        )
    } else if cur_date.weekday() == Weekday::Mon && sub_days(cur_date, 3) == Some(prev_date) {
        ("Delivery since Friday".into(), Some("since Friday".into()))
    } else {
        let date_str = prev_date.format("%a %-d %b").to_string();
        (
            format!("Delivery since {date_str}"),
            Some(format!("since {date_str}")),
        )
    }
}

fn is_repeated_unchanged(pr: &PrOut, prev: &RawPriorPr) -> bool {
    pr.stage == prev.stage
        && pr.engine_state == prev.engine_state
        && pr.asks == prev.asks
        && pr.objectors == prev.objectors
        && pr.next_action == prev.next_action
        && pr.ci_failing == prev.ci_failing
        && pr.merge_conflict == prev.merge_conflict
        && pr.changes_requested == prev.changes_requested
}

fn is_review_ready(pr: &PrOut) -> bool {
    !pr.ci_failing
        && !pr.merge_conflict
        && (!pr.objectors.is_empty() || pr.asks.iter().any(|a| !a.approvers.is_empty()))
}

fn normalize_author_action(next: &str) -> String {
    if next.starts_with("Author must tick the Self-review box or post /self-reviewed ")
        || next.starts_with("Author must post /self-reviewed ")
    {
        if next.ends_with(" after bot completion") {
            "tick the Self-review checkbox on GitHub after the bots finish".into()
        } else {
            "tick the Self-review checkbox on GitHub".into()
        }
    } else {
        shorten(next, NEXT_CHARS)
    }
}

fn format_approver_list(approvers: &[String]) -> String {
    match approvers.len() {
        0 => String::new(),
        1 => clean(&approvers[0]),
        2 => format!("{} or {}", clean(&approvers[0]), clean(&approvers[1])),
        3 => format!(
            "{}, {} or {}",
            clean(&approvers[0]),
            clean(&approvers[1]),
            clean(&approvers[2])
        ),
        _ => review_names(approvers, ", "),
    }
}

fn format_approver_sentence(asks: &[Ask]) -> String {
    if asks.is_empty() || !asks.iter().any(|a| !a.approvers.is_empty()) {
        return String::new();
    }
    let all_assigned = asks.iter().all(|a| !a.approvers.is_empty());
    let first = &asks[0].approvers;
    if all_assigned && asks.iter().all(|a| a.approvers == *first) {
        return match first.len() {
            1 => format!("{} can approve it.", clean(&first[0])),
            2 => format!(
                "Either {} or {} can approve it.",
                clean(&first[0]),
                clean(&first[1])
            ),
            _ => format!("{} can approve it.", format_approver_list(first)),
        };
    }
    let mut parts: Vec<String> = asks
        .iter()
        .take(2)
        .map(|a| {
            if a.approvers.is_empty() {
                format!("{} (no eligible approver)", area_name(&a.area))
            } else {
                format!(
                    "{} ({})",
                    area_name(&a.area),
                    format_approver_list(&a.approvers)
                )
            }
        })
        .collect();
    if asks.len() > 2 {
        let more = asks.len() - 2;
        parts.push(format!(
            "+{more} more area{}",
            if more == 1 { "" } else { "s" }
        ));
    }
    format!("Needs approval for {}.", parts.join(" and "))
}

fn format_overdue_reason(pr: &PrOut) -> String {
    match pr.stage {
        Stage::Review => {
            let named_areas: Vec<String> = pr
                .asks
                .iter()
                .filter(|a| a.area != "fallback")
                .map(|a| area_name(&a.area))
                .collect();
            if !pr.objectors.is_empty() && pr.asks.is_empty() {
                format!(
                    "re-review or resolve ({})",
                    review_names(&pr.objectors, ", ")
                )
            } else if named_areas.is_empty() {
                if pr.objectors.is_empty() {
                    "human review".into()
                } else {
                    format!(
                        "human review · re-review or resolve ({})",
                        review_names(&pr.objectors, ", ")
                    )
                }
            } else {
                let areas_text = match named_areas.len() {
                    1 => named_areas[0].clone(),
                    2 => format!("{} and {}", named_areas[0], named_areas[1]),
                    _ => format!(
                        "{}, {} (+{} more)",
                        named_areas[0],
                        named_areas[1],
                        named_areas.len() - 2
                    ),
                };
                format!("human review for {areas_text}")
            }
        }
        Stage::SelfReview => {
            if pr.ci_failing {
                "failing CI".into()
            } else if pr.changes_requested {
                "address review feedback".into()
            } else {
                "author self-review".into()
            }
        }
        Stage::Mergeable => "ready to merge".into(),
        Stage::Bots => "waiting on bots".into(),
        Stage::Blocked => "blocked for maintainers".into(),
        Stage::Queued => "queued for review".into(),
        _ => crate::stack_rows::stage_label(pr).into(),
    }
}

pub(crate) struct StackSummary {
    pub(crate) min_open_position: u32,
    pub(crate) observed_open: usize,
    pub(crate) size: u32,
    pub(crate) closed: u32,
}

impl StackSummary {
    pub(crate) fn is_complete(&self) -> bool {
        self.observed_open == self.size.saturating_sub(self.closed) as usize
    }

    pub(crate) fn is_multi_open(&self) -> bool {
        self.size.saturating_sub(self.closed) > 1
    }
}

pub(crate) fn stack_summaries<'a>(
    view: &'a View,
    closed_keys: &HashSet<&str>,
) -> HashMap<(&'a str, u32), StackSummary> {
    let mut map: HashMap<(&'a str, u32), StackSummary> = HashMap::new();
    for pr in &view.prs {
        if closed_keys.contains(pr.key.as_str()) {
            continue;
        }
        let Some(s) = pr.stack else { continue };
        map.entry((pr.repo.as_str(), s.number))
            .and_modify(|e| {
                e.min_open_position = e.min_open_position.min(s.position);
                e.observed_open += 1;
            })
            .or_insert(StackSummary {
                min_open_position: s.position,
                observed_open: 1,
                size: s.size,
                closed: s.closed,
            });
    }
    map
}

fn stack_clause(pr: &PrOut, stacks: &HashMap<(&str, u32), StackSummary>) -> Option<String> {
    let s = pr.stack?;
    let summary = stacks.get(&(pr.repo.as_str(), s.number))?;
    if summary.is_complete() && s.position == summary.min_open_position && s.size > 1 {
        Some(format!(", the first open layer of stack #{}", s.number))
    } else if s.size > 1 {
        Some(format!(
            ", layer {} of {} in stack #{}",
            s.position, s.size, s.number
        ))
    } else {
        None
    }
}

pub(crate) fn is_first_open_multi_layer(
    pr: &PrOut,
    stacks: &HashMap<(&str, u32), StackSummary>,
) -> bool {
    let Some(s) = pr.stack else {
        return false;
    };
    stacks
        .get(&(pr.repo.as_str(), s.number))
        .is_some_and(|sum| {
            sum.is_complete() && s.position == sum.min_open_position && sum.is_multi_open()
        })
}

fn select_actionable_pr<'a>(
    repo: &str,
    queue: FocusQueue,
    view: &'a View,
    closed_keys: &HashSet<&str>,
    prev_prs: Option<&HashMap<&str, &RawPriorPr>>,
    stacks: &HashMap<(&str, u32), StackSummary>,
) -> Option<&'a PrOut> {
    // 1. Collect all open PRs in this (repo, queue), excluding already-closed
    // PRs and (for Review) PRs that are not review-ready.
    let mut pool: Vec<&PrOut> = view
        .prs
        .iter()
        .filter(|pr| {
            pr.repo == repo
                && !closed_keys.contains(pr.key.as_str())
                && queue.matches_stage(&view.stages, pr.stage, pr.author_kind)
        })
        .filter(|pr| queue != FocusQueue::Reviewers || is_review_ready(pr))
        .collect();

    // 2. Stack lower-layer check BEFORE repeat filtering: never pitch an upper
    // layer while a strictly lower open layer of that stack is in the pool
    // (even if that lower layer is repeated unchanged).
    let mut min_in_pool: HashMap<u32, u32> = HashMap::new();
    for pr in &pool {
        if let Some(Stack {
            number, position, ..
        }) = pr.stack
        {
            min_in_pool
                .entry(number)
                .and_modify(|m| *m = (*m).min(position))
                .or_insert(position);
        }
    }
    pool.retain(|pr| match pr.stack {
        Some(s) => min_in_pool.get(&s.number).is_none_or(|&m| s.position <= m),
        None => true,
    });

    // 3. Repeat filter: repeated unchanged PRs add no new call to action.
    if let Some(prev_map) = prev_prs {
        pool.retain(|pr| {
            prev_map
                .get(pr.key.as_str())
                .is_none_or(|prev| !is_repeated_unchanged(pr, prev))
        });
    }

    // 4. Rank remaining candidates: critical first, then lowest open layer of
    // a multi-PR stack, then oldest recorded stage start, then tracked, then key.
    pool.sort_by(|a, b| {
        let a_crit = a.priority == Some(Some(Priority::Critical));
        let b_crit = b.priority == Some(Some(Priority::Critical));
        let a_stack = is_first_open_multi_layer(a, stacks);
        let b_stack = is_first_open_multi_layer(b, stacks);
        let a_start = recorded_start(a);
        let b_start = recorded_start(b);
        b_crit
            .cmp(&a_crit)
            .then_with(|| b_stack.cmp(&a_stack))
            .then_with(|| a_start.is_none().cmp(&b_start.is_none()))
            .then_with(|| a_start.cmp(&b_start))
            .then_with(|| b.tracked.cmp(&a.tracked))
            .then_with(|| a.key.cmp(&b.key))
    });

    pool.into_iter().next()
}

fn format_actionable_pr(
    pr: &PrOut,
    queue: FocusQueue,
    stacks: &HashMap<(&str, u32), StackSummary>,
) -> String {
    let link = pr_link(pr);
    let clause = stack_clause(pr, stacks);
    match queue {
        FocusQueue::Reviewers => {
            if !pr.objectors.is_empty() {
                let who = review_names(&pr.objectors, ", ");
                return match clause {
                    Some(c) => format!("Re-review or resolve the objection on {link}{c} ({who})."),
                    None => format!("Re-review or resolve the objection on {link} ({who})."),
                };
            }
            let lead = match clause {
                Some(c) => format!("Review {link}{c}."),
                None => format!("Review {link} ({}).", short_title(&pr.title)),
            };
            let approvers = format_approver_sentence(&pr.asks);
            if approvers.is_empty() {
                lead
            } else {
                format!("{lead} {approvers}")
            }
        }
        FocusQueue::Author => {
            let author = pr.author.as_deref().map_or("author".to_string(), clean);
            if pr.stage == Stage::Mergeable {
                format!("{link} ({author}) is ready to merge.")
            } else if let Some(next) = pr.next_action.as_deref() {
                format!("{link} ({author}): {}.", normalize_author_action(next))
            } else {
                format!("{link} waits on {author}.")
            }
        }
        FocusQueue::Maintainers => {
            if let Some(next) = pr.next_action.as_deref() {
                format!(
                    "{link} is blocked for maintainers: {}.",
                    shorten(next, NEXT_CHARS)
                )
            } else {
                format!("{link} is blocked for maintainers.")
            }
        }
        FocusQueue::Ci => {
            let author = pr.author.as_deref().map_or("author".to_string(), clean);
            format!("{link} is waiting on CI ({author}).")
        }
    }
}

fn build_report(view: &View, history: &History, dashboard: &str) -> Report {
    let prev = history.prev_cutoff.as_ref();
    let cur_raw = history.cur_raw.as_ref();
    let delivery_raw = history.delivery_raw.as_ref().or(cur_raw);
    let (header, since_label) = window_labels(
        view.generated_at,
        prev,
        history.expected_morning_missing.is_some(),
    );
    let mut coverage_notes: Vec<String> = Vec::new();

    // Date any stale repositories in `view`.
    let view_stale_repos: HashSet<&str> = view
        .repos
        .iter()
        .filter(|r| r.stale)
        .map(|r| r.repo.as_str())
        .collect();
    let stale_parts: Vec<String> = view
        .repos
        .iter()
        .filter(|r| r.stale)
        .map(|r| match r.data_as_of {
            Some(at) => format!("{} (data from {})", clean(&r.repo), format_utc_stamp(at)),
            None => format!("{} (no data yet)", clean(&r.repo)),
        })
        .collect();
    if !stale_parts.is_empty() {
        coverage_notes.push(format!("Stale data: {}.", stale_parts.join("; ")));
    }

    if let (Some(missing_day), Some(prev_snap)) = (history.expected_morning_missing, prev) {
        coverage_notes.push(format!(
            "Morning snapshot for {} was unavailable; using {} cutoff.",
            missing_day.format("%a %-d %b"),
            prev_snap.generated_at.date_naive().format("%a %-d %b")
        ));
    }

    // Closed-PR keys from the latest snapshot to exclude already-closed PRs from Section 3 picks.
    let closed_keys: HashSet<&str> = cur_raw
        .map(|raw| raw.closed.iter().map(|c| c.key.as_str()).collect())
        .unwrap_or_default();

    // --- Section 1: Delivery & Turnaround ---
    let mut turnaround_line = None;
    let mut prev7_line = None;
    let delivery_line = match (prev, delivery_raw) {
        (None, _) => {
            "First morning snapshot — daily delivery counts and changes start after the next morning snapshot."
                .into()
        }
        (Some(_), None) => {
            coverage_notes.push("Raw snapshot payload unavailable for delivery aggregates.".into());
            "Delivery counts unavailable (missing or incomplete snapshot data).".into()
        }
        (Some(prev_snap), Some(raw)) => {
            let t_prev = prev_snap.generated_at;
            let t_cur = raw.generated_at;
            let delivery_horizon_ok = t_prev < t_cur
                && match raw.closed_since {
                    Some(s) => s <= t_prev,
                    None => {
                        let span = t_cur - t_prev;
                        span <= TimeDelta::days(7)
                            && (span <= TimeDelta::days(1)
                                || raw.closed.iter().any(|c| c.closed_at <= t_prev))
                    }
                };
            let prev7_start = t_prev - TimeDelta::days(7);
            let prev7_horizon_ok = delivery_horizon_ok
                && match raw.closed_since {
                    Some(s) => s <= prev7_start,
                    None => {
                        (t_cur - t_prev) <= TimeDelta::days(7)
                            && raw.closed.iter().any(|c| c.closed_at <= prev7_start)
                    }
                };

            let delivery_unhealthy_repos: Vec<String> = raw
                .repos
                .iter()
                .filter(|r| !view::is_good(r) && !view_stale_repos.contains(r.repo.as_str()))
                .map(|r| clean(&r.repo))
                .collect();
            if !delivery_unhealthy_repos.is_empty() {
                coverage_notes.push(format!(
                    "Delivery counts exclude {} (unavailable in morning cutoff snapshot).",
                    delivery_unhealthy_repos.join(", ")
                ));
            }

            let closed_err_repos: Vec<String> = raw
                .repos
                .iter()
                .filter(|r| view::is_good(r) && r.closed_error.is_some())
                .map(|r| clean(&r.repo))
                .collect();
            if !closed_err_repos.is_empty() {
                coverage_notes.push(format!(
                    "Closed PRs unavailable for {}.",
                    closed_err_repos.join(", ")
                ));
            }
            if !delivery_horizon_ok {
                coverage_notes.push("Closure read window does not reach the prior cutoff.".into());
            }

            let delivery_healthy: HashSet<&str> = if delivery_horizon_ok {
                raw.repos
                    .iter()
                    .filter(|r| view::is_good(r) && r.closed_error.is_none())
                    .map(|r| r.repo.as_str())
                    .collect()
            } else {
                HashSet::new()
            };
            let all_delivery_healthy =
                delivery_horizon_ok && !raw.repos.is_empty() && delivery_healthy.len() == raw.repos.len();

            if delivery_healthy.is_empty() {
                "Delivery counts unavailable (missing or incomplete snapshot data).".into()
            } else {
                // Deduplicate closed ∪ open by PR key (`closed` takes precedence).
                let mut seen_created: HashMap<&str, Option<DateTime<Utc>>> = HashMap::new();
                for c in &raw.closed {
                    if delivery_healthy.contains(c.repo.as_str()) {
                        seen_created.insert(c.key.as_str(), Some(c.created_at));
                    }
                }
                let prev_open_keys: HashSet<&str> =
                    prev_snap.prs.iter().map(|p| p.key.as_str()).collect();
                let mut missing_opened_timestamps = 0usize;
                for p in &raw.prs {
                    if !delivery_healthy.contains(p.repo.as_str()) {
                        continue;
                    }
                    if seen_created.contains_key(p.key.as_str()) {
                        continue;
                    }
                    if p.created_at.is_none() && !prev_open_keys.contains(p.key.as_str()) {
                        missing_opened_timestamps += 1;
                    }
                    seen_created.insert(p.key.as_str(), p.created_at);
                }
                if missing_opened_timestamps > 0 {
                    coverage_notes.push(format!(
                        "{missing_opened_timestamps} newly seen {} lacked creation timestamps and {} excluded from opened.",
                        pr_word(missing_opened_timestamps),
                        if missing_opened_timestamps == 1 { "is" } else { "are" }
                    ));
                }

                let opened = seen_created
                    .values()
                    .filter(|at| at.is_some_and(|t| t > t_prev && t <= t_cur))
                    .count();
                let merged_prs: Vec<&RawClosedPr> = raw
                    .closed
                    .iter()
                    .filter(|c| {
                        delivery_healthy.contains(c.repo.as_str())
                            && c.merged_at.is_some_and(|t| t > t_prev && t <= t_cur)
                    })
                    .collect();
                let merged = merged_prs.len();
                let closed_unmerged = raw
                    .closed
                    .iter()
                    .filter(|c| {
                        delivery_healthy.contains(c.repo.as_str())
                            && c.merged_at.is_none()
                            && c.closed_at > t_prev
                            && c.closed_at <= t_cur
                    })
                    .count();

                // Turnaround requires complete closure reads across all governed repos.
                if all_delivery_healthy {
                    let mut cur_durs: Vec<i64> = merged_prs
                        .iter()
                        .filter_map(|c| {
                            let ready = c.ready_at?;
                            let m = c.merged_at?;
                            (ready <= m).then(|| (m - ready).num_seconds())
                        })
                        .collect();
                    cur_durs.sort_unstable();
                    if cur_durs.len() >= MIN_TURNAROUND_MERGES {
                        let med = format_duration(median_secs(&cur_durs));
                        let sample = if cur_durs.len() == merged {
                            format!("across {} {}", cur_durs.len(), pr_word(cur_durs.len()))
                        } else {
                            format!(
                                "across {} timed of {} merged {}",
                                cur_durs.len(),
                                merged,
                                pr_word(merged)
                            )
                        };
                        turnaround_line = Some(format!(
                            "Median from ready for review to merge: *{med}* {sample}."
                        ));
                        if prev7_horizon_ok {
                            let prev7_merges: Vec<&RawClosedPr> = raw
                                .closed
                                .iter()
                                .filter(|c| {
                                    c.merged_at
                                        .is_some_and(|t| t > prev7_start && t <= t_prev)
                                })
                                .collect();
                            let mut prev7_durs: Vec<i64> = prev7_merges
                                .iter()
                                .filter_map(|c| {
                                    let ready = c.ready_at?;
                                    let m = c.merged_at?;
                                    (ready <= m).then(|| (m - ready).num_seconds())
                                })
                                .collect();
                            prev7_durs.sort_unstable();
                            if prev7_durs.len() >= MIN_TURNAROUND_MERGES {
                                let p7_med = format_duration(median_secs(&prev7_durs));
                                let p7_sample = if prev7_durs.len() == prev7_merges.len() {
                                    format!("across {} merged {}", prev7_durs.len(), pr_word(prev7_durs.len()))
                                } else {
                                    format!(
                                        "across {} timed merges",
                                        prev7_durs.len()
                                    )
                                };
                                prev7_line = Some(format!("Previous 7 days: {p7_med} {p7_sample}."));
                            }
                        }
                    }
                }

                let mut parts = Vec::new();
                if opened > 0 {
                    parts.push(format!("*{opened}* opened"));
                }
                if merged > 0 {
                    parts.push(format!("*{merged}* merged"));
                }
                if closed_unmerged > 0 {
                    parts.push(format!("*{closed_unmerged}* closed"));
                }
                if !parts.is_empty() {
                    parts.join(" · ")
                } else if all_delivery_healthy && missing_opened_timestamps == 0 {
                    format!(
                        "No PRs opened, merged, or closed {}.",
                        since_label.as_deref().unwrap_or("in this window")
                    )
                } else {
                    format!(
                        "No opened, merged, or closed PRs in the {} covered {}.",
                        delivery_healthy.len(),
                        repo_word(delivery_healthy.len())
                    )
                }
            }
        }
    };

    // Stage-times completeness coverage notes.
    let stage_err_repos: Vec<String> = view
        .repos
        .iter()
        .filter(|r| !r.stale && r.stage_times_error.is_some())
        .map(|r| clean(&r.repo))
        .collect();
    if !stage_err_repos.is_empty() {
        coverage_notes.push(format!(
            "Stage entry times incomplete for {}; overdue counts may be understated.",
            stage_err_repos.join(", ")
        ));
    }
    if let Some(prev_snap) = prev {
        let prev_stage_err_repos: Vec<String> = prev_snap
            .repos
            .iter()
            .filter(|r| view::is_good(r) && r.stage_times_error.is_some())
            .map(|r| clean(&r.repo))
            .collect();
        if !prev_stage_err_repos.is_empty() {
            coverage_notes.push(format!(
                "Prior stage entry times incomplete for {}; overdue changes omitted.",
                prev_stage_err_repos.join(", ")
            ));
        }
    }

    // --- Section 2: Team queue & 7-morning review trend ---
    let prev_closed_keys: HashSet<&str> = prev
        .map(|p| p.closed.iter().map(|c| c.key.as_str()).collect())
        .unwrap_or_default();

    let open_now = view
        .prs
        .iter()
        .filter(|pr| !closed_keys.contains(pr.key.as_str()))
        .count();
    let review_now = view
        .prs
        .iter()
        .filter(|pr| {
            !closed_keys.contains(pr.key.as_str())
                && board_owner(view, pr) == Some(Owner::Reviewers)
        })
        .count();
    let overdue_now = view
        .prs
        .iter()
        .filter(|pr| {
            !closed_keys.contains(pr.key.as_str())
                && is_stage_overdue(
                    &view.stages,
                    pr.stage,
                    pr.author_kind,
                    pr.since_basis,
                    pr.lateness,
                )
        })
        .count();

    let cur_repos = view_repo_set(view);
    let queue_comparable = match (prev, &cur_repos) {
        (Some(prev_snap), Some(cur_set)) => repo_set(&prev_snap.repos).as_ref() == Some(cur_set),
        _ => false,
    };
    let stage_times_complete_both = queue_comparable
        && view.repos.iter().all(|r| r.stage_times_error.is_none())
        && prev.is_some_and(|p| p.repos.iter().all(|r| r.stage_times_error.is_none()));

    let (open_delta, review_delta, overdue_delta, prev_review_total) =
        if let Some(prev_snap) = prev.filter(|_| queue_comparable) {
            let prev_open = prev_snap
                .prs
                .iter()
                .filter(|pr| !prev_closed_keys.contains(pr.key.as_str()))
                .count();
            let prev_rev = prev_snap
                .prs
                .iter()
                .filter(|pr| {
                    !prev_closed_keys.contains(pr.key.as_str())
                        && stage_owner(&prev_snap.stages, pr.stage) == Some(Owner::Reviewers)
                })
                .count();
            let prev_overdue = prev_snap
                .prs
                .iter()
                .filter(|pr| {
                    !prev_closed_keys.contains(pr.key.as_str())
                        && is_stage_overdue(
                            &prev_snap.stages,
                            pr.stage,
                            pr.author_kind,
                            pr.since_basis,
                            pr.lateness,
                        )
                })
                .count();
            (
                Some(open_now as isize - prev_open as isize),
                Some(review_now as isize - prev_rev as isize),
                stage_times_complete_both.then_some(overdue_now as isize - prev_overdue as isize),
                Some(prev_rev),
            )
        } else {
            (None, None, None, None)
        };

    // 7-morning review trend: requires current view in morning window [06:00, 09:00) UTC,
    // all 6 prior mornings present, and identical healthy repo sets across all 7.
    let trend_line = if in_morning_window(view.generated_at) {
        cur_repos.as_ref().and_then(|cur_set| {
            let mut prior_counts = Vec::with_capacity(6);
            for morning in &history.prior_six_mornings {
                let m = morning.as_ref()?;
                if repo_set(&m.repos).as_ref() != Some(cur_set) {
                    return None;
                }
                let m_closed: HashSet<&str> = m.closed.iter().map(|c| c.key.as_str()).collect();
                let rev = m
                    .prs
                    .iter()
                    .filter(|pr| {
                        !m_closed.contains(pr.key.as_str())
                            && stage_owner(&m.stages, pr.stage) == Some(Owner::Reviewers)
                    })
                    .count();
                prior_counts.push(rev);
            }
            let mut all_seven = prior_counts.clone();
            all_seven.push(review_now);
            let med = median_usize(&all_seven);
            let prior_max = *prior_counts.iter().max()?;
            let prior_min = *prior_counts.iter().min()?;
            let all_min = *all_seven.iter().min()?;
            let all_max = *all_seven.iter().max()?;
            if review_now > prior_max {
                Some(format!(
                    "Review queue: highest in 7 mornings. Median: {med} {}.",
                    pr_word(med)
                ))
            } else if review_now < prior_min {
                Some(format!(
                    "Review queue: lowest in 7 mornings. Median: {med} {}.",
                    pr_word(med)
                ))
            } else {
                Some(format!(
                    "7-morning review queue: median {med} {} (range {all_min}–{all_max}).",
                    pr_word(med)
                ))
            }
        })
    } else {
        None
    };

    // --- Section 3: Where to help today & newly overdue PRs ---
    let healthy_repos: Vec<&str> = view
        .repos
        .iter()
        .filter(|r| !r.stale)
        .map(|r| r.repo.as_str())
        .collect();
    let prev_healthy_repos: HashSet<&str> = prev
        .map(|p| {
            p.repos
                .iter()
                .filter(|r| view::is_good(r))
                .map(|r| r.repo.as_str())
                .collect()
        })
        .unwrap_or_default();
    let comparable_repos: HashSet<&str> = healthy_repos
        .iter()
        .copied()
        .filter(|r| prev_healthy_repos.contains(r))
        .collect();

    let prev_prs_by_key: HashMap<&str, &RawPriorPr> = prev
        .map(|p| {
            p.prs
                .iter()
                .filter(|pr| !prev_closed_keys.contains(pr.key.as_str()))
                .map(|pr| (pr.key.as_str(), pr))
                .collect()
        })
        .unwrap_or_default();

    let stacks = stack_summaries(view, &closed_keys);

    let count_now = |repo: &str, queue: FocusQueue| -> usize {
        view.prs
            .iter()
            .filter(|pr| {
                !closed_keys.contains(pr.key.as_str())
                    && pr.repo == repo
                    && queue.matches_stage(&view.stages, pr.stage, pr.author_kind)
            })
            .count()
    };
    let count_prev = |repo: &str, queue: FocusQueue| -> usize {
        prev.map_or(0, |p| {
            p.prs
                .iter()
                .filter(|pr| {
                    !prev_closed_keys.contains(pr.key.as_str())
                        && pr.repo == repo
                        && queue.matches_stage(&p.stages, pr.stage, pr.author_kind)
                })
                .count()
        })
    };

    let (help_queue_line, help_pr_line) = if healthy_repos.is_empty() {
        (
            "All repositories are currently stale; check freshness on the dashboard.".into(),
            None,
        )
    } else {
        // Look for growing queues across repositories with a comparable baseline.
        let mut growing: Option<(&str, FocusQueue, usize, usize, Option<&PrOut>)> = None;
        for &queue in &FocusQueue::ALL {
            let mut best_in_kind: Option<(&str, usize, usize, Option<&PrOut>)> = None;
            for &repo in &healthy_repos {
                if !comparable_repos.contains(repo) {
                    continue;
                }
                let now_c = count_now(repo, queue);
                let prev_c = count_prev(repo, queue);
                if now_c <= prev_c {
                    continue;
                }
                let delta = now_c - prev_c;
                let pick = select_actionable_pr(
                    repo,
                    queue,
                    view,
                    &closed_keys,
                    Some(&prev_prs_by_key),
                    &stacks,
                );
                let better = match best_in_kind {
                    None => true,
                    Some((b_repo, b_prev, b_now, b_pick)) => {
                        let b_delta = b_now - b_prev;
                        (pick.is_some(), delta, now_c, std::cmp::Reverse(repo))
                            > (b_pick.is_some(), b_delta, b_now, std::cmp::Reverse(b_repo))
                    }
                };
                if better {
                    best_in_kind = Some((repo, prev_c, now_c, pick));
                }
            }
            if let Some((repo, prev_c, now_c, pick)) = best_in_kind {
                growing = Some((repo, queue, prev_c, now_c, pick));
                break;
            }
        }

        if let Some((repo, queue, prev_c, now_c, pick)) = growing {
            let q_link = link(
                &queue.url(dashboard, repo),
                &format!("{} {}", repo_label(repo), queue.label()),
            );
            let line = format!("{q_link} grew from {prev_c} to {now_c} {}.", pr_word(now_c));
            let pr_line = pick.map(|pr| format_actionable_pr(pr, queue, &stacks));
            (line, pr_line)
        } else if let Some(prev_rev) = prev_review_total {
            // Quiet day with full comparable baseline.
            let line = if review_now < prev_rev {
                format!(
                    "Review queue fell from {prev_rev} to {review_now} {}.",
                    pr_word(review_now)
                )
            } else if review_now > 0 {
                format!(
                    "Review queue held steady at {review_now} {}.",
                    pr_word(review_now)
                )
            } else {
                "No PRs await human review and no queues grew.".into()
            };
            // On a quiet day, recommend a fresh (non-repeated-unchanged) PR
            // from the highest-priority queue kind that has one (largest healthy
            // queue within that kind); repeated unchanged PRs add no new CTA.
            let mut best_quiet: Option<(&str, FocusQueue, usize, &PrOut)> = None;
            for &queue in &FocusQueue::ALL {
                let mut best_in_kind: Option<(&str, usize, &PrOut)> = None;
                for &repo in &healthy_repos {
                    let now_c = count_now(repo, queue);
                    if now_c == 0 {
                        continue;
                    }
                    if let Some(pick) = select_actionable_pr(
                        repo,
                        queue,
                        view,
                        &closed_keys,
                        Some(&prev_prs_by_key),
                        &stacks,
                    ) {
                        let better = match best_in_kind {
                            None => true,
                            Some((b_repo, b_now, _)) => {
                                (now_c, std::cmp::Reverse(repo))
                                    > (b_now, std::cmp::Reverse(b_repo))
                            }
                        };
                        if better {
                            best_in_kind = Some((repo, now_c, pick));
                        }
                    }
                }
                if let Some((repo, now_c, pick)) = best_in_kind {
                    best_quiet = Some((repo, queue, now_c, pick));
                    break;
                }
            }
            let pr_line =
                best_quiet.map(|(_, queue, _, pr)| format_actionable_pr(pr, queue, &stacks));
            (line, pr_line)
        } else {
            // First run or incomparable full baseline: healthy current counts only.
            let mut busiest: Option<(&str, FocusQueue, usize, Option<&PrOut>)> = None;
            for &queue in &FocusQueue::ALL {
                let mut best_in_kind: Option<(&str, usize, Option<&PrOut>)> = None;
                for &repo in &healthy_repos {
                    let now_c = count_now(repo, queue);
                    if now_c == 0 {
                        continue;
                    }
                    let repo_prev = comparable_repos.contains(repo).then_some(&prev_prs_by_key);
                    let pick =
                        select_actionable_pr(repo, queue, view, &closed_keys, repo_prev, &stacks);
                    let better = match best_in_kind {
                        None => true,
                        Some((b_repo, b_now, _)) => {
                            (now_c, std::cmp::Reverse(repo)) > (b_now, std::cmp::Reverse(b_repo))
                        }
                    };
                    if better {
                        best_in_kind = Some((repo, now_c, pick));
                    }
                }
                if let Some((repo, now_c, pick)) = best_in_kind {
                    busiest = Some((repo, queue, now_c, pick));
                    break;
                }
            }
            if let Some((repo, queue, now_c, pick)) = busiest {
                let q_link = link(
                    &queue.url(dashboard, repo),
                    &format!("{} {}", repo_label(repo), queue.label()),
                );
                let line = format!("{q_link} has {now_c} {}.", pr_word(now_c));
                let pr_line = pick.map(|pr| format_actionable_pr(pr, queue, &stacks));
                (line, pr_line)
            } else {
                ("No PRs await action in healthy repositories.".into(), None)
            }
        }
    };

    // Newly overdue PRs (only across repos healthy with complete stage times in both snapshots).
    let mut newly_overdue_prs: Vec<&PrOut> = Vec::new();
    if let Some(prev_snap) = prev {
        let prev_timed_repos: HashSet<&str> = prev_snap
            .repos
            .iter()
            .filter(|r| view::is_good(r) && r.stage_times_error.is_none())
            .map(|r| r.repo.as_str())
            .collect();
        let cur_timed_repos: HashSet<&str> = view
            .repos
            .iter()
            .filter(|r| !r.stale && r.stage_times_error.is_none())
            .map(|r| r.repo.as_str())
            .collect();
        let prev_late_keys: HashSet<&str> = prev_snap
            .prs
            .iter()
            .filter(|pr| {
                !prev_closed_keys.contains(pr.key.as_str())
                    && is_stage_overdue(
                        &prev_snap.stages,
                        pr.stage,
                        pr.author_kind,
                        pr.since_basis,
                        pr.lateness,
                    )
            })
            .map(|pr| pr.key.as_str())
            .collect();
        for pr in &view.prs {
            if closed_keys.contains(pr.key.as_str()) {
                continue;
            }
            if !cur_timed_repos.contains(pr.repo.as_str())
                || !prev_timed_repos.contains(pr.repo.as_str())
            {
                continue;
            }
            if is_stage_overdue(
                &view.stages,
                pr.stage,
                pr.author_kind,
                pr.since_basis,
                pr.lateness,
            ) && !prev_late_keys.contains(pr.key.as_str())
            {
                newly_overdue_prs.push(pr);
            }
        }
        newly_overdue_prs.sort_by(|a, b| {
            let a_start = recorded_start(a);
            let b_start = recorded_start(b);
            a_start
                .is_none()
                .cmp(&b_start.is_none())
                .then_with(|| a_start.cmp(&b_start))
                .then_with(|| a.key.cmp(&b.key))
        });
    }
    let newly_overdue: Vec<String> = newly_overdue_prs
        .into_iter()
        .map(|pr| format!("{} · {}", pr_link(pr), format_overdue_reason(pr)))
        .collect();

    let dashboard_review_url = format!("{}/#/?stage=review", board(dashboard));
    let footer_link = link(&dashboard_review_url, "Open review queue →");

    Report {
        header,
        delivery_line,
        turnaround_line,
        prev7_line,
        coverage_notes,
        open_now,
        open_delta,
        review_now,
        review_delta,
        overdue_now,
        overdue_delta,
        trend_line,
        help_queue_line,
        help_pr_line,
        newly_overdue,
        footer_link,
        dashboard_review_url,
    }
}

pub(crate) fn table_cell(text: &str) -> Value {
    json!({"type": "raw_text", "text": text})
}

fn queue_table(r: &Report) -> Value {
    let rows = [
        [
            "Team queue".to_string(),
            "Now".to_string(),
            "Change".to_string(),
        ],
        [
            "Open on board".into(),
            r.open_now.to_string(),
            format_delta(r.open_delta),
        ],
        [
            "Awaiting review".into(),
            r.review_now.to_string(),
            format_delta(r.review_delta),
        ],
        [
            "Overdue PRs".into(),
            r.overdue_now.to_string(),
            format_delta(r.overdue_delta),
        ],
    ];
    json!({
        "type": "table",
        "column_settings": [
            {"is_wrapped": true},
            {"align": "right"},
            {"align": "right"}
        ],
        "rows": rows.iter().map(|row| row.iter().map(|c| table_cell(c)).collect::<Vec<_>>()).collect::<Vec<_>>()
    })
}

fn pack_overdue_rows(rows: &[String], room: usize, children_limit: usize) -> (Vec<Value>, usize) {
    if rows.is_empty() || children_limit == 0 {
        return (vec![], 0);
    }
    // Prefer one section per PR when all rows fit individually.
    if rows.len() <= children_limit
        && rows.iter().all(|r| r.chars().count() <= SECTION_CHARS)
        && rows.iter().map(|r| r.chars().count()).sum::<usize>() <= room
    {
        return (rows.iter().map(|r| text_block(r)).collect(), rows.len());
    }
    // Otherwise pack multiple rows per section joined by newlines.
    let mut children = Vec::new();
    let mut buf = String::new();
    let mut buf_chars = 0usize;
    let mut used = 0usize;
    let mut included = 0usize;
    for row in rows {
        let len = row.chars().count();
        if len > SECTION_CHARS || len > room.saturating_sub(used) {
            break;
        }
        let sep = usize::from(!buf.is_empty());
        if !buf.is_empty() && (buf_chars + sep + len > SECTION_CHARS || used + sep + len > room) {
            children.push(text_block(&buf));
            buf.clear();
            buf_chars = 0;
            if children.len() == children_limit {
                return (children, included);
            }
        }
        if !buf.is_empty() {
            buf.push('\n');
            buf_chars += 1;
            used += 1;
        }
        buf.push_str(row);
        buf_chars += len;
        used += len;
        included += 1;
    }
    if !buf.is_empty() && children.len() < children_limit {
        children.push(text_block(&buf));
    }
    (children, included)
}

fn plain_text(r: &Report) -> String {
    let mut delivery_lines = vec![format!("*{}*", r.header), r.delivery_line.clone()];
    if let Some(t) = &r.turnaround_line {
        delivery_lines.push(t.clone());
    }
    if let Some(p7) = &r.prev7_line {
        delivery_lines.push(p7.clone());
    }
    let delivery_core = delivery_lines.join("\n");

    let mut middle_lines = vec![
        String::new(),
        "*Team queue*".into(),
        format!(
            "Open on board: {} ({}) · Awaiting review: {} ({}) · Overdue PRs: {} ({})",
            r.open_now,
            format_delta(r.open_delta),
            r.review_now,
            format_delta(r.review_delta),
            r.overdue_now,
            format_delta(r.overdue_delta)
        ),
    ];
    if let Some(trend) = &r.trend_line {
        middle_lines.push(trend.clone());
    }
    middle_lines.push(String::new());
    middle_lines.push("*Where to help today*".into());
    middle_lines.push(r.help_queue_line.clone());
    if let Some(pr_line) = &r.help_pr_line {
        middle_lines.push(pr_line.clone());
    }
    let middle_core = middle_lines.join("\n");

    let foot = format!("\n{}", r.footer_link);
    // Budget all four required sections first, then fit optional coverage notes
    // into the remaining room so oversized notes never crowd out Team queue or
    // Where to help today.
    let core_chars =
        delivery_core.chars().count() + 1 + middle_core.chars().count() + foot.chars().count();
    let notes_room = FALLBACK_CHARS.saturating_sub(core_chars);
    let coverage_part = if r.coverage_notes.is_empty() {
        String::new()
    } else {
        let full = format!("\n{}", r.coverage_notes.join(" "));
        if full.chars().count() <= notes_room {
            full
        } else {
            let concise = "\nPartial coverage (see dashboard for details).";
            if concise.chars().count() <= notes_room {
                concise.into()
            } else {
                String::new()
            }
        }
    };

    let mut out = format!("{delivery_core}{coverage_part}\n{middle_core}");

    if !r.newly_overdue.is_empty() {
        let label = format!(
            "\n{} {} became late:",
            r.newly_overdue.len(),
            pr_word(r.newly_overdue.len())
        );
        let mut added = 0usize;
        let mut section = label;
        for row in &r.newly_overdue {
            let next_line = format!("\n• {row}");
            let rem_after = r.newly_overdue.len() - added - 1;
            let reserve = if rem_after > 0 {
                format!("\n+{rem_after} more overdue on the dashboard")
                    .chars()
                    .count()
            } else {
                0
            };
            if out.chars().count()
                + section.chars().count()
                + next_line.chars().count()
                + reserve
                + foot.chars().count()
                > FALLBACK_CHARS
            {
                break;
            }
            section.push_str(&next_line);
            added += 1;
        }
        if added > 0 {
            out.push_str(&section);
            if added < r.newly_overdue.len() {
                out.push_str(&format!(
                    "\n+{} more overdue on the dashboard",
                    r.newly_overdue.len() - added
                ));
            }
        } else {
            let note = format!(
                "\n{} {} became late (see dashboard).",
                r.newly_overdue.len(),
                pr_word(r.newly_overdue.len())
            );
            if out.chars().count() + note.chars().count() + foot.chars().count() <= FALLBACK_CHARS {
                out.push_str(&note);
            }
        }
    }

    if out.chars().count() + foot.chars().count() <= FALLBACK_CHARS {
        out.push_str(&foot);
    } else {
        let room = FALLBACK_CHARS.saturating_sub(foot.chars().count() + 1);
        let truncated: String = out.chars().take(room).collect();
        let cut = truncated.rfind('\n').unwrap_or(truncated.len());
        out = format!("{}\n{}", &truncated[..cut], r.footer_link);
    }
    out
}

fn render_payload(r: &Report) -> Value {
    let text = plain_text(r);
    let mut blocks: Vec<Value> = Vec::new();

    // Section 1: Delivery
    blocks.push(json!({
        "type": "header",
        "text": {"type": "plain_text", "text": r.header}
    }));
    blocks.push(text_block(&r.delivery_line));
    if let Some(t) = &r.turnaround_line {
        blocks.push(text_block(t));
    }
    if let Some(p7) = &r.prev7_line {
        blocks.push(context_block(&[p7]));
    }
    if !r.coverage_notes.is_empty() {
        let note = shorten(&r.coverage_notes.join(" "), SECTION_CHARS.saturating_sub(1));
        blocks.push(context_block(&[&note]));
    }

    // Section 2: Team queue
    blocks.push(queue_table(r));
    if let Some(trend) = &r.trend_line {
        blocks.push(context_block(&[trend]));
    }

    // Section 3: Where to help today
    let help_head = format!("*Where to help today*\n{}", r.help_queue_line);
    blocks.push(text_block(&help_head));
    if let Some(pr_line) = &r.help_pr_line {
        blocks.push(text_block(pr_line));
    }

    // Reserve footer before adding collapsible newly-overdue disclosure.
    let footer = context_block(&[&r.footer_link]);
    let used_blocks: usize = blocks.iter().map(block_count).sum::<usize>() + block_count(&footer);
    let used_chars: usize =
        blocks.iter().map(block_chars).sum::<usize>() + block_chars(&footer) + text.chars().count();

    if !r.newly_overdue.is_empty() {
        let free_blocks = MAX_TOTAL_BLOCKS.saturating_sub(used_blocks);
        let free_chars = MAX_MESSAGE_CHARS.saturating_sub(used_chars + 160);
        // Need at least 2 block slots for container + 1 child.
        if free_blocks >= 2 && free_chars > 0 {
            let max_children = (free_blocks - 1).min(MAX_CONTAINER_CHILDREN);
            let (mut children, mut included) =
                pack_overdue_rows(&r.newly_overdue, free_chars, max_children);
            if included < r.newly_overdue.len()
                && !children.is_empty()
                && children.len() + 1 >= free_blocks
            {
                // Leave 1 block slot for the trailing overflow context note.
                (children, included) =
                    pack_overdue_rows(&r.newly_overdue, free_chars, max_children.saturating_sub(1));
            }
            if included > 0 {
                let title = format!("{included} {} became late", pr_word(included));
                blocks.push(container(title, children));
                if included < r.newly_overdue.len() {
                    let rem = r.newly_overdue.len() - included;
                    blocks.push(context_block(&[&format!(
                        "{rem} more overdue on the dashboard"
                    )]));
                }
            } else {
                blocks.push(context_block(&[&format!(
                    "{} {} became late (see {})",
                    r.newly_overdue.len(),
                    pr_word(r.newly_overdue.len()),
                    link(&r.dashboard_review_url, "dashboard")
                )]));
            }
        }
    }

    // Section 4: Footer
    blocks.push(footer);

    json!({
        "text": text,
        "blocks": blocks,
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::store::Store;
    use pr_hygiene::dashboard::{ClosedPr, Dashboard, RepoOut};

    const PLATFORM: &str = "dashpay/platform";
    const TENDERDASH: &str = "dashpay/tenderdash";
    const AUDIENCE: &str = "https://pr-hygiene.services.dash.org";

    fn ts(s: &str) -> DateTime<Utc> {
        s.parse().unwrap()
    }

    fn base_stages() -> Vec<StageOut> {
        crate::testdata::fixture().stages
    }

    fn good_repo(name: &str) -> RepoOut {
        RepoOut {
            repo: name.into(),
            engine_state_available: true,
            fetch_error: None,
            stage_times_error: None,
            slot_limit: 5,
            closed_error: None,
        }
    }

    fn mk_pr(repo: &str, number: u64, stage: Stage) -> PrOut {
        let mut pr = crate::testdata::fixture().prs[0].clone();
        pr.key = format!("{repo}#{number}");
        pr.repo = repo.into();
        pr.number = number;
        pr.title = format!("feat: PR {number}");
        pr.author = Some("alice".into());
        pr.author_kind = Kind::Human;
        pr.stage = stage;
        pr.engine_state = Some(
            match stage {
                Stage::Review => "ready-for-human",
                Stage::SelfReview => "waiting-author",
                Stage::Mergeable => "ready-to-merge",
                Stage::Blocked => "configuration-error",
                Stage::Ci => "waiting-build",
                Stage::Bots => "waiting-bots",
                Stage::Queued => "too-many-open-prs",
                Stage::Draft => "draft",
                Stage::NotGoverned => "not-governed",
                Stage::Unknown => "unknown",
            }
            .into(),
        );
        pr.created_at = Some(ts("2026-12-10T00:00:00Z"));
        pr.since = Some(ts("2026-12-15T12:00:00Z"));
        pr.since_basis = Some(SinceBasis::Engine);
        pr.lateness = Some(Lateness::Ok);
        pr.asks = if stage == Stage::Review {
            vec![Ask {
                area: "fallback".into(),
                approvers: vec!["lklimek".into(), "shumkov".into()],
            }]
        } else {
            vec![]
        };
        pr.objectors = vec![];
        pr.areas = vec!["fallback".into()];
        pr.ci_failing = false;
        pr.merge_conflict = false;
        pr.changes_requested = false;
        pr.tracked = true;
        pr.stack = None;
        pr.priority = Some(None);
        pr.next_action = None;
        pr.blockers = vec![];
        pr.reviews = vec![];
        pr.review_evidence = None;
        pr
    }

    fn mk_closed(
        repo: &str,
        number: u64,
        created: &str,
        ready: Option<&str>,
        merged: Option<&str>,
        closed: &str,
    ) -> ClosedPr {
        ClosedPr {
            key: format!("{repo}#{number}"),
            repo: repo.into(),
            number,
            author: Some("alice".into()),
            author_id: Some(1),
            created_at: ts(created),
            ready_at: ready.map(ts),
            merged_at: merged.map(ts),
            closed_at: ts(closed),
            reviews: vec![],
        }
    }

    fn mk_snap(at: &str, repos: Vec<RepoOut>, prs: Vec<PrOut>, closed: Vec<ClosedPr>) -> Dashboard {
        let generated_at = ts(at);
        Dashboard {
            schema_version: pr_hygiene::dashboard::SCHEMA_VERSION,
            generated_at,
            commit: Some("abcdef1".into()),
            repos,
            idle_days: 14,
            stages: base_stages(),
            prs,
            people: vec![],
            closed,
            closed_since: Some(generated_at - TimeDelta::days(30)),
        }
    }

    fn ingest_all(snaps: &[Dashboard]) -> (tempfile::TempDir, Store, Reader, View) {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("test.sqlite3");
        let mut store = Store::open(&path).unwrap();
        let reader = Reader::open(&path).unwrap();
        for d in snaps {
            let raw = serde_json::to_string(d).unwrap();
            store.ingest(d, &raw, None, d.generated_at).unwrap();
        }
        let view = reader.view().unwrap().unwrap();
        (dir, store, reader, view)
    }

    fn assert_slack_limits(payload: &Value) {
        let text = payload["text"].as_str().unwrap();
        assert!(!text.is_empty());
        assert!(
            text.chars().count() <= FALLBACK_CHARS,
            "text too long: {}",
            text.len()
        );
        let blocks = payload["blocks"].as_array().unwrap();
        assert_eq!(blocks.iter().filter(|b| b["type"] == "table").count(), 1);
        assert_eq!(blocks.iter().filter(|b| b["type"] == "divider").count(), 0);
        let total_blocks: usize = blocks.iter().map(block_count).sum();
        assert!(
            total_blocks <= MAX_TOTAL_BLOCKS,
            "total_blocks={total_blocks}"
        );
        let total_chars: usize =
            blocks.iter().map(block_chars).sum::<usize>() + text.chars().count();
        assert!(
            total_chars <= MAX_MESSAGE_CHARS,
            "total_chars={total_chars}"
        );
        for b in blocks {
            if b["type"] == "header" {
                assert!(b["text"]["text"].as_str().unwrap().chars().count() <= 150);
            }
            if b["type"] == "section" {
                assert_eq!(b["expand"], true);
                assert_eq!(b["text"]["verbatim"], true);
                assert!(b["text"]["text"].as_str().unwrap().chars().count() <= SECTION_CHARS);
            }
            if b["type"] == "context" {
                for el in b["elements"].as_array().unwrap() {
                    assert_eq!(el["verbatim"], true);
                    assert!(el["text"].as_str().unwrap().chars().count() <= SECTION_CHARS);
                }
            }
            if b["type"] == "container" {
                assert!(b["title"]["text"].as_str().unwrap().chars().count() <= 150);
                let children = b["child_blocks"].as_array().unwrap();
                assert!(children.len() <= MAX_CONTAINER_CHILDREN);
                for c in children {
                    assert_ne!(c["type"], "container");
                    if c["type"] == "section" {
                        assert_eq!(c["expand"], true);
                        assert_eq!(c["text"]["verbatim"], true);
                        assert!(
                            c["text"]["text"].as_str().unwrap().chars().count() <= SECTION_CHARS
                        );
                    }
                }
            }
        }
    }

    #[test]
    fn stable_cutoff_prefers_pre_08_canonical_slot_and_falls_back_to_08_hour() {
        let day = NaiveDate::from_ymd_opt(2026, 12, 15).unwrap();
        let with_pre08 = vec![
            (3, ts("2026-12-15T08:11:00Z")),
            (2, ts("2026-12-15T07:06:00Z")),
            (1, ts("2026-12-15T06:05:00Z")),
        ];
        // Primary canonical slot picks latest in [06:00, 08:00) -> 07:06 (id 2),
        // unaffected when 08:11 arrives later.
        assert_eq!(pick_morning_for_date(&with_pre08, 10, day).unwrap().0, 2);

        // When [06:00, 08:00) is absent (e.g., 08:0x-only replay), falls back to [08:00, 09:00).
        let only_08 = vec![
            (5, ts("2026-12-15T08:50:00Z")),
            (4, ts("2026-12-15T08:11:00Z")),
        ];
        assert_eq!(pick_morning_for_date(&only_08, 10, day).unwrap().0, 4);
    }

    #[test]
    fn delivery_windows_tile_when_08_snapshot_lands_after_07_canonical_morning() {
        let tue_07 = mk_snap(
            "2026-12-15T07:06:00Z",
            vec![good_repo(PLATFORM)],
            vec![],
            vec![],
        );
        let tue_08 = mk_snap(
            "2026-12-15T08:11:00Z",
            vec![good_repo(PLATFORM)],
            vec![],
            vec![],
        );
        // Merged at 07:30 on Tue (between Tue 07:06 and Tue 08:11): must appear in Wed's tiled window!
        // Merged at 07:45 on Wed (after Wed 07:06, before Wed 08:13): must NOT appear in Wed's tiled window
        // (it belongs to Thu's window starting at Wed 07:06)!
        let m_tue_gap = mk_closed(
            PLATFORM,
            100,
            "2026-12-15T07:20:00Z",
            Some("2026-12-15T07:20:00Z"),
            Some("2026-12-15T07:30:00Z"),
            "2026-12-15T07:30:00Z",
        );
        let m_wed_after_07 = mk_closed(
            PLATFORM,
            101,
            "2026-12-16T07:30:00Z",
            Some("2026-12-16T07:30:00Z"),
            Some("2026-12-16T07:45:00Z"),
            "2026-12-16T07:45:00Z",
        );
        let wed_07 = mk_snap(
            "2026-12-16T07:06:00Z",
            vec![good_repo(PLATFORM)],
            vec![],
            vec![m_tue_gap.clone()],
        );
        let wed_08 = mk_snap(
            "2026-12-16T08:13:00Z",
            vec![good_repo(PLATFORM)],
            vec![],
            vec![m_tue_gap, m_wed_after_07],
        );
        let (_dir, _store, reader, view) = ingest_all(&[tue_07, tue_08, wed_07, wed_08]);
        let payload = team_blocks(&view, &load_history(&reader, &view).unwrap(), AUDIENCE);
        assert_slack_limits(&payload);
        // Only #100 falls in (Tue 07:06, Wed 07:06]; #101 is deferred to Thursday's window.
        assert_eq!(
            payload["blocks"][1]["text"]["text"],
            "*1* opened · *1* merged"
        );
    }

    #[test]
    fn monday_missing_friday_falls_back_to_earlier_thursday_before_sunday_and_labels_explicit_date()
    {
        // Case 1: Thursday and Sunday exist, Friday is missing -> picks earlier Thursday!
        let thu = mk_snap(
            "2026-12-10T07:05:00Z",
            vec![good_repo(PLATFORM)],
            vec![],
            vec![],
        );
        let sun = mk_snap(
            "2026-12-13T07:05:00Z",
            vec![good_repo(PLATFORM)],
            vec![],
            vec![],
        );
        let mon = mk_snap(
            "2026-12-14T07:05:00Z",
            vec![good_repo(PLATFORM)],
            vec![],
            vec![mk_closed(
                PLATFORM,
                200,
                "2026-12-11T15:00:00Z",
                Some("2026-12-11T15:00:00Z"),
                Some("2026-12-11T18:00:00Z"),
                "2026-12-11T18:00:00Z",
            )],
        );
        let (_d1, _s1, r1, v1) = ingest_all(&[thu, sun.clone(), mon.clone()]);
        let p1 = team_blocks(&v1, &load_history(&r1, &v1).unwrap(), AUDIENCE);
        assert_slack_limits(&p1);
        assert_eq!(p1["blocks"][0]["text"]["text"], "Delivery since Thu 10 Dec");
        assert_eq!(p1["blocks"][1]["text"]["text"], "*1* opened · *1* merged");
        assert!(p1["text"]
            .as_str()
            .unwrap()
            .contains("Morning snapshot for Fri 11 Dec was unavailable; using Thu 10 Dec cutoff."));

        // Case 2: Only Sunday exists (no earlier mornings) -> uses Sunday with explicit date, NEVER "yesterday".
        let (_d2, _s2, r2, v2) = ingest_all(&[sun, mon]);
        let p2 = team_blocks(&v2, &load_history(&r2, &v2).unwrap(), AUDIENCE);
        assert_slack_limits(&p2);
        assert_eq!(p2["blocks"][0]["text"]["text"], "Delivery since Sun 13 Dec");
        assert!(!p2["text"].as_str().unwrap().contains("since yesterday"));
        assert!(p2["text"]
            .as_str()
            .unwrap()
            .contains("Morning snapshot for Fri 11 Dec was unavailable; using Sun 13 Dec cutoff."));
    }

    #[test]
    fn duration_formatting_matches_approved_display() {
        assert_eq!(format_duration(0), "< 1 min");
        assert_eq!(format_duration(29), "< 1 min");
        assert_eq!(format_duration(30), "1 min");
        assert_eq!(format_duration(7 * 3600 + 47 * 60), "7 h 47 min");
        assert_eq!(format_duration(16 * 3600 + 43 * 60), "16 h 43 min");
        assert_eq!(format_duration(3 * 3600), "3 h");
        assert_eq!(format_duration(26 * 3600), "1 d 2 h");
        assert_eq!(format_duration(48 * 3600), "2 d");
    }

    #[test]
    fn full_seven_morning_story_renders_four_sections_in_order() {
        // 7 mornings: Thu Dec 10 .. Wed Dec 16, review counts 2,3,2,4,3,1,5 (median 3, today highest).
        let dates = [
            ("2026-12-10T08:06:00Z", 2),
            ("2026-12-11T08:05:00Z", 3),
            ("2026-12-12T08:05:00Z", 2),
            ("2026-12-13T08:05:00Z", 4),
            ("2026-12-14T08:07:00Z", 3),
        ];
        let mut snaps: Vec<Dashboard> = dates
            .iter()
            .map(|(at, rev_n)| {
                let prs = (1..=*rev_n)
                    .map(|i| mk_pr(PLATFORM, i, Stage::Review))
                    .collect();
                mk_snap(
                    at,
                    vec![good_repo(PLATFORM), good_repo(TENDERDASH)],
                    prs,
                    vec![],
                )
            })
            .collect();

        // Yesterday (Tue Dec 15): 1 review PR in tenderdash (#1673 repeated unchanged with objection).
        let mut repeated = mk_pr(TENDERDASH, 1673, Stage::Review);
        repeated.objectors = vec!["lklimek".into()];
        repeated.lateness = Some(Lateness::VeryLate);
        repeated.since = Some(ts("2026-12-12T10:11:49Z"));
        let mut plat_ok = mk_pr(PLATFORM, 6466, Stage::Review);
        plat_ok.asks = vec![
            Ask {
                area: "js-wasm-sdk".into(),
                approvers: vec!["shumkov".into()],
            },
            Ask {
                area: "rs-drive-abci".into(),
                approvers: vec!["QuantumExplorer".into(), "shumkov".into()],
            },
        ];
        plat_ok.lateness = Some(Lateness::Ok);
        snaps.push(mk_snap(
            "2026-12-15T08:11:00Z",
            vec![good_repo(PLATFORM), good_repo(TENDERDASH)],
            vec![repeated.clone()],
            vec![],
        ));

        // Today (Wed Dec 16): tenderdash grew from 1 to 3 review PRs (#1673 unchanged + #1705/#1706 stack),
        // platform has 2 review PRs (#6466 newly late + #6467 ok) -> total 5 review PRs (highest in 7 mornings!).
        let mut s1705 = mk_pr(TENDERDASH, 1705, Stage::Review);
        s1705.created_at = Some(ts("2026-12-15T15:00:00Z"));
        s1705.since = Some(ts("2026-12-15T17:13:43Z"));
        s1705.stack = Some(Stack {
            number: 1693,
            position: 9,
            size: 10,
            closed: 8,
        });
        let mut s1706 = mk_pr(TENDERDASH, 1706, Stage::Review);
        s1706.created_at = Some(ts("2026-12-15T15:05:00Z"));
        s1706.since = Some(ts("2026-12-15T17:54:25Z"));
        s1706.stack = Some(Stack {
            number: 1693,
            position: 10,
            size: 10,
            closed: 8,
        });

        let mut plat_late = plat_ok;
        plat_late.lateness = Some(Lateness::Late);
        let plat_2 = mk_pr(PLATFORM, 6467, Stage::Review);

        // 3 merged PRs in delivery window + 1 closed without merge + 3 merged PRs in prev 7 days.
        // One merged PR was opened & merged same day!
        let closed = vec![
            mk_closed(
                PLATFORM,
                7001,
                "2026-12-15T10:00:00Z",
                Some("2026-12-15T10:00:00Z"),
                Some("2026-12-15T14:00:00Z"),
                "2026-12-15T14:00:00Z",
            ), // 4h (opened today)
            mk_closed(
                PLATFORM,
                7002,
                "2026-12-14T10:00:00Z",
                Some("2026-12-15T10:00:00Z"),
                Some("2026-12-15T16:00:00Z"),
                "2026-12-15T16:00:00Z",
            ), // 6h
            mk_closed(
                PLATFORM,
                7003,
                "2026-12-14T10:00:00Z",
                Some("2026-12-15T10:00:00Z"),
                Some("2026-12-15T20:00:00Z"),
                "2026-12-15T20:00:00Z",
            ), // 10h -> median 6h
            mk_closed(
                PLATFORM,
                7004,
                "2026-12-14T10:00:00Z",
                Some("2026-12-14T10:00:00Z"),
                None,
                "2026-12-15T22:00:00Z",
            ), // closed without merge
            mk_closed(
                PLATFORM,
                6901,
                "2026-12-10T00:00:00Z",
                Some("2026-12-10T00:00:00Z"),
                Some("2026-12-10T10:00:00Z"),
                "2026-12-10T10:00:00Z",
            ), // 10h
            mk_closed(
                PLATFORM,
                6902,
                "2026-12-11T00:00:00Z",
                Some("2026-12-11T00:00:00Z"),
                Some("2026-12-11T12:00:00Z"),
                "2026-12-11T12:00:00Z",
            ), // 12h
            mk_closed(
                PLATFORM,
                6903,
                "2026-12-12T00:00:00Z",
                Some("2026-12-12T00:00:00Z"),
                Some("2026-12-12T20:00:00Z"),
                "2026-12-12T20:00:00Z",
            ), // 20h -> median 12h
        ];
        snaps.push(mk_snap(
            "2026-12-16T08:13:00Z",
            vec![good_repo(PLATFORM), good_repo(TENDERDASH)],
            vec![repeated, s1705, s1706, plat_late, plat_2],
            closed,
        ));

        let (_dir, _store, reader, view) = ingest_all(&snaps);
        let history = load_history(&reader, &view).unwrap();
        let payload = team_blocks(&view, &history, AUDIENCE);
        assert_slack_limits(&payload);

        let blocks = payload["blocks"].as_array().unwrap();
        assert_eq!(blocks[0]["type"], "header");
        assert_eq!(blocks[0]["text"]["text"], "Delivery since yesterday");
        // Opened: s1705 + s1706 + same-day closed #7001 = 3 opened; 3 merged; 1 unmerged closure.
        assert_eq!(
            blocks[1]["text"]["text"],
            "*3* opened · *3* merged · *1* closed"
        );
        assert_eq!(
            payload["text"].as_str().unwrap().lines().nth(1),
            Some("*3* opened · *3* merged · *1* closed")
        );
        assert_eq!(
            blocks[2]["text"]["text"],
            "Median from ready for review to merge: *6 h* across 3 PRs."
        );
        assert_eq!(
            blocks[3]["elements"][0]["text"],
            "Previous 7 days: 12 h across 3 merged PRs."
        );
        assert_eq!(
            blocks.iter().filter(|b| b["type"] == "divider").count(),
            0,
            "team progress blocks must not include full-width dividers"
        );
        assert_eq!(blocks[4]["type"], "table");
        assert_eq!(blocks[4]["rows"][2][1]["text"], "5");
        assert_eq!(blocks[4]["rows"][2][2]["text"], "+4");
        assert_eq!(
            blocks[5]["elements"][0]["text"],
            "Review queue: highest in 7 mornings. Median: 3 PRs."
        );
        assert!(blocks[6]["text"]["text"]
            .as_str()
            .unwrap()
            .contains("Tenderdash review queue> grew from 1 to 3 PRs."));
        // Must pick #1705 (first open layer of stack #1693), skipping repeated #1673 and upper #1706.
        let pr_cta = blocks[7]["text"]["text"].as_str().unwrap();
        assert!(
            pr_cta.contains("tenderdash#1705>, the first open layer of stack #1693"),
            "{pr_cta}"
        );
        assert!(
            pr_cta.contains("Either lklimek or shumkov can approve it."),
            "{pr_cta}"
        );
        assert_eq!(blocks[8]["type"], "container");
        assert_eq!(blocks[8]["title"]["text"], "1 PR became late");
        assert!(blocks[8]["child_blocks"][0]["text"]["text"]
            .as_str()
            .unwrap()
            .contains("platform#6466> · human review for `js-wasm-sdk` and `rs-drive-abci`"));
        assert!(blocks[9]["elements"][0]["text"]
            .as_str()
            .unwrap()
            .contains("#/?stage=review|Open review queue →>"));
    }

    #[test]
    fn off_hours_live_view_suppresses_seven_morning_trend() {
        let mut snaps: Vec<Dashboard> = (10..=15)
            .map(|d| {
                mk_snap(
                    &format!("2026-12-{d:02}T08:06:00Z"),
                    vec![good_repo(PLATFORM)],
                    vec![mk_pr(PLATFORM, 1, Stage::Review)],
                    vec![],
                )
            })
            .collect();
        // Afternoon snapshot at 15:00 UTC must NOT claim "highest in 7 mornings".
        snaps.push(mk_snap(
            "2026-12-16T15:00:00Z",
            vec![good_repo(PLATFORM)],
            vec![
                mk_pr(PLATFORM, 1, Stage::Review),
                mk_pr(PLATFORM, 2, Stage::Review),
            ],
            vec![],
        ));
        let (_dir, _store, reader, view) = ingest_all(&snaps);
        let history = load_history(&reader, &view).unwrap();
        let payload = team_blocks(&view, &history, AUDIENCE);
        assert_slack_limits(&payload);
        assert!(!payload.to_string().contains("7 mornings"));
    }

    #[test]
    fn monday_uses_friday_cutoff_and_labels_multi_day_window() {
        let fri = mk_snap(
            "2026-12-11T08:05:00Z",
            vec![good_repo(PLATFORM)],
            vec![],
            vec![],
        );
        // Sat & Sun exist too, but Monday delivery cutoff must be Friday!
        let sat = mk_snap(
            "2026-12-12T08:05:00Z",
            vec![good_repo(PLATFORM)],
            vec![],
            vec![],
        );
        let sun = mk_snap(
            "2026-12-13T08:05:00Z",
            vec![good_repo(PLATFORM)],
            vec![],
            vec![],
        );
        let mon = mk_snap(
            "2026-12-14T08:07:00Z",
            vec![good_repo(PLATFORM)],
            vec![],
            vec![mk_closed(
                PLATFORM,
                50,
                "2026-12-11T20:00:00Z",
                Some("2026-12-11T20:00:00Z"),
                Some("2026-12-12T01:00:00Z"),
                "2026-12-12T01:00:00Z",
            )],
        );
        let (_dir, _store, reader, view) = ingest_all(&[fri, sat, sun, mon]);
        let history = load_history(&reader, &view).unwrap();
        let payload = team_blocks(&view, &history, AUDIENCE);
        assert_slack_limits(&payload);
        assert_eq!(
            payload["blocks"][0]["text"]["text"],
            "Delivery since Friday"
        );
        assert_eq!(
            payload["blocks"][1]["text"]["text"],
            "*1* opened · *1* merged"
        );
    }

    #[test]
    fn first_run_and_empty_day_vs_unavailable_are_distinct() {
        // First run: only one snapshot.
        let first = mk_snap(
            "2026-12-16T08:13:00Z",
            vec![good_repo(PLATFORM)],
            vec![],
            vec![],
        );
        let (_d1, _s1, r1, v1) = ingest_all(&[first]);
        let p1 = team_blocks(&v1, &load_history(&r1, &v1).unwrap(), AUDIENCE);
        assert_slack_limits(&p1);
        assert_eq!(p1["blocks"][0]["text"]["text"], "Delivery");
        assert!(p1["blocks"][1]["text"]["text"]
            .as_str()
            .unwrap()
            .contains("First morning snapshot"));
        assert_eq!(p1["blocks"][2]["rows"][1][2]["text"], "—");

        // Healthy empty day: 0 opened, 0 merged, 0 closed.
        let y = mk_snap(
            "2026-12-15T08:10:00Z",
            vec![good_repo(PLATFORM)],
            vec![],
            vec![],
        );
        let t = mk_snap(
            "2026-12-16T08:10:00Z",
            vec![good_repo(PLATFORM)],
            vec![],
            vec![],
        );
        let (_d2, _s2, r2, v2) = ingest_all(&[y.clone(), t]);
        let p2 = team_blocks(&v2, &load_history(&r2, &v2).unwrap(), AUDIENCE);
        assert_slack_limits(&p2);
        assert_eq!(
            p2["blocks"][1]["text"]["text"],
            "No PRs opened, merged, or closed since yesterday."
        );

        // Unavailable delivery (closed_error on sole repo): must NOT say "No PRs...".
        let mut unavail = mk_snap(
            "2026-12-16T08:10:00Z",
            vec![good_repo(PLATFORM)],
            vec![],
            vec![],
        );
        unavail.repos[0].closed_error = Some("HTTP 502".into());
        let (_d3, _s3, r3, v3) = ingest_all(&[y.clone(), unavail]);
        let p3 = team_blocks(&v3, &load_history(&r3, &v3).unwrap(), AUDIENCE);
        assert_slack_limits(&p3);
        assert!(p3["blocks"][1]["text"]["text"]
            .as_str()
            .unwrap()
            .contains("Delivery counts unavailable"));

        // Truncated closed_since (--closed-days 1 on Monday 3-day window): unavailable.
        let fri = mk_snap(
            "2026-12-11T08:05:00Z",
            vec![good_repo(PLATFORM)],
            vec![],
            vec![],
        );
        let mut mon = mk_snap(
            "2026-12-14T08:05:00Z",
            vec![good_repo(PLATFORM)],
            vec![],
            vec![],
        );
        mon.closed_since = Some(mon.generated_at - TimeDelta::days(1));
        let (_d4, _s4, r4, v4) = ingest_all(&[fri, mon]);
        let p4 = team_blocks(&v4, &load_history(&r4, &v4).unwrap(), AUDIENCE);
        assert_slack_limits(&p4);
        assert!(p4["blocks"][1]["text"]["text"]
            .as_str()
            .unwrap()
            .contains("Delivery counts unavailable"));
    }

    #[test]
    fn incomplete_stage_times_suppress_overdue_delta_and_newly_overdue_disclosure() {
        let mut prev_repo = good_repo(PLATFORM);
        prev_repo.stage_times_error = Some("timeout".into());
        let y = mk_snap(
            "2026-12-15T08:10:00Z",
            vec![prev_repo],
            vec![mk_pr(PLATFORM, 1, Stage::Review)],
            vec![],
        );
        let mut late_pr = mk_pr(PLATFORM, 1, Stage::Review);
        late_pr.lateness = Some(Lateness::Late);
        let t = mk_snap(
            "2026-12-16T08:10:00Z",
            vec![good_repo(PLATFORM)],
            vec![late_pr],
            vec![],
        );
        let (_dir, _store, reader, view) = ingest_all(&[y, t]);
        let payload = team_blocks(&view, &load_history(&reader, &view).unwrap(), AUDIENCE);
        assert_slack_limits(&payload);
        let table = payload["blocks"]
            .as_array()
            .unwrap()
            .iter()
            .find(|b| b["type"] == "table")
            .unwrap();
        // Open & review deltas are comparable, but Overdue PRs delta must be "—".
        assert_eq!(table["rows"][1][2]["text"], "0");
        assert_eq!(table["rows"][2][2]["text"], "0");
        assert_eq!(table["rows"][3][2]["text"], "—");
        // No newly overdue disclosure container!
        assert!(!payload["blocks"]
            .as_array()
            .unwrap()
            .iter()
            .any(|b| b["type"] == "container"));
    }

    #[test]
    fn review_readiness_filters_before_priority_and_lower_layer_checked_before_repeat() {
        // Yesterday: layer 1 (#10) was already in review (repeated unchanged).
        let mut layer1 = mk_pr(PLATFORM, 10, Stage::Review);
        layer1.stack = Some(Stack {
            number: 50,
            position: 1,
            size: 2,
            closed: 0,
        });
        let y = mk_snap(
            "2026-12-15T08:10:00Z",
            vec![good_repo(PLATFORM)],
            vec![layer1.clone()],
            vec![],
        );

        // Today: layer 1 (#10) unchanged, layer 2 (#11) new in review -> must NOT pitch #11 ahead of #10!
        // Also #12 is Critical but ci_failing, #13 is Critical but merge_conflict, #14 is Critical but unassigned,
        // #15 is already in closed, and #16 is clean and reviewable -> #16 MUST be picked!
        let mut layer2 = mk_pr(PLATFORM, 11, Stage::Review);
        layer2.stack = Some(Stack {
            number: 50,
            position: 2,
            size: 2,
            closed: 0,
        });

        let mut bad_ci = mk_pr(PLATFORM, 12, Stage::Review);
        bad_ci.priority = Some(Some(Priority::Critical));
        bad_ci.ci_failing = true;

        let mut bad_conflict = mk_pr(PLATFORM, 13, Stage::Review);
        bad_conflict.priority = Some(Some(Priority::Critical));
        bad_conflict.merge_conflict = true;

        let mut bad_unassigned = mk_pr(PLATFORM, 14, Stage::Review);
        bad_unassigned.priority = Some(Some(Priority::Critical));
        bad_unassigned.asks = vec![Ask {
            area: "dpp".into(),
            approvers: vec![],
        }];

        let mut already_closed = mk_pr(PLATFORM, 15, Stage::Review);
        already_closed.priority = Some(Some(Priority::Critical));

        let clean_pick = mk_pr(PLATFORM, 16, Stage::Review);

        let closed = vec![mk_closed(
            PLATFORM,
            15,
            "2026-12-10T00:00:00Z",
            Some("2026-12-10T00:00:00Z"),
            Some("2026-12-16T08:09:00Z"),
            "2026-12-16T08:09:00Z",
        )];

        let t = mk_snap(
            "2026-12-16T08:10:00Z",
            vec![good_repo(PLATFORM)],
            vec![
                layer1,
                layer2,
                bad_ci,
                bad_conflict,
                bad_unassigned,
                already_closed,
                clean_pick,
            ],
            closed,
        );
        let (_dir, _store, reader, view) = ingest_all(&[y, t]);
        let payload = team_blocks(&view, &load_history(&reader, &view).unwrap(), AUDIENCE);
        assert_slack_limits(&payload);
        let text = payload["text"].as_str().unwrap();
        assert!(
            text.contains("Review <https://github.com/dashpay/platform/pull/16|platform#16>"),
            "{text}"
        );
        assert!(!text.contains("platform#11"));
        assert!(!text.contains("platform#12"));
        assert!(!text.contains("platform#13"));
        assert!(!text.contains("platform#14"));
        assert!(!text.contains("platform#15"));
    }

    #[test]
    fn incomplete_stack_membership_never_claims_first_open_layer() {
        let y = mk_snap(
            "2026-12-15T08:10:00Z",
            vec![good_repo(PLATFORM)],
            vec![],
            vec![],
        );
        // Stack has size=4, closed=0 -> expects 4 open PRs, but only 1 (#20 at pos 2) is in view.prs!
        let mut partial = mk_pr(PLATFORM, 20, Stage::Review);
        partial.stack = Some(Stack {
            number: 99,
            position: 2,
            size: 4,
            closed: 0,
        });
        let t = mk_snap(
            "2026-12-16T08:10:00Z",
            vec![good_repo(PLATFORM)],
            vec![partial],
            vec![],
        );
        let (_dir, _store, reader, view) = ingest_all(&[y, t]);
        let payload = team_blocks(&view, &load_history(&reader, &view).unwrap(), AUDIENCE);
        assert_slack_limits(&payload);
        let text = payload["text"].as_str().unwrap();
        assert!(!text.contains("first open layer"), "{text}");
        assert!(text.contains("layer 2 of 4 in stack #99"), "{text}");
    }

    #[test]
    fn objection_is_surfaced_and_overdue_overflow_packs_within_slack_limits() {
        let y = mk_snap(
            "2026-12-15T08:10:00Z",
            vec![good_repo(PLATFORM)],
            vec![],
            vec![],
        );
        let mut prs = Vec::new();
        for n in 1..=25 {
            let mut pr = mk_pr(PLATFORM, n, Stage::Review);
            pr.lateness = Some(Lateness::Late);
            pr.since = Some(ts("2026-12-14T00:00:00Z") + TimeDelta::minutes(n as i64));
            if n == 1 {
                pr.objectors = vec!["alice".into()];
            }
            prs.push(pr);
        }
        let t = mk_snap(
            "2026-12-16T08:10:00Z",
            vec![good_repo(PLATFORM)],
            prs,
            vec![],
        );
        let (_dir, _store, reader, view) = ingest_all(&[y, t]);
        let payload = team_blocks(&view, &load_history(&reader, &view).unwrap(), AUDIENCE);
        assert_slack_limits(&payload);
        let text = payload["text"].as_str().unwrap();
        assert!(text.contains("Re-review or resolve the objection on <https://github.com/dashpay/platform/pull/1|platform#1> (alice)."), "{text}");
        let container = payload["blocks"]
            .as_array()
            .unwrap()
            .iter()
            .find(|b| b["type"] == "container")
            .unwrap();
        assert_eq!(container["title"]["text"], "25 PRs became late");
        assert!(container["child_blocks"].as_array().unwrap().len() <= MAX_CONTAINER_CHILDREN);
    }

    #[test]
    fn stale_repo_is_dated_and_incomparable_baseline_uses_healthy_current_counts() {
        let y = mk_snap(
            "2026-12-15T08:10:00Z",
            vec![good_repo(PLATFORM), good_repo(TENDERDASH)],
            vec![mk_pr(PLATFORM, 1, Stage::Review)],
            vec![],
        );
        let mut failed_platform = good_repo(PLATFORM);
        failed_platform.fetch_error = Some("HTTP 502".into());
        let mut author_pr = mk_pr(TENDERDASH, 5, Stage::SelfReview);
        author_pr.next_action =
            Some("Author must tick the Self-review box or post /self-reviewed on GitHub".into());
        let t = mk_snap(
            "2026-12-16T08:10:00Z",
            vec![failed_platform, good_repo(TENDERDASH)],
            vec![author_pr],
            vec![],
        );
        let (_dir, _store, reader, view) = ingest_all(&[y, t]);
        let payload = team_blocks(&view, &load_history(&reader, &view).unwrap(), AUDIENCE);
        assert_slack_limits(&payload);
        let text = payload["text"].as_str().unwrap();
        assert!(
            text.contains("Stale data: dashpay/platform (data from 2026-12-15 08:10 UTC)."),
            "{text}"
        );
        assert!(
            text.contains("Tenderdash author queue> grew from 0 to 1 PR."),
            "{text}"
        );
        assert!(
            text.contains("tick the Self-review checkbox on GitHub."),
            "{text}"
        );
        let table = payload["blocks"]
            .as_array()
            .unwrap()
            .iter()
            .find(|b| b["type"] == "table")
            .unwrap();
        assert_eq!(table["rows"][1][2]["text"], "—");
    }

    #[test]
    fn hostile_github_strings_are_cleaned() {
        let y = mk_snap(
            "2026-12-15T08:10:00Z",
            vec![good_repo(PLATFORM)],
            vec![],
            vec![],
        );
        let mut pr = mk_pr(PLATFORM, 77, Stage::Review);
        pr.title = "Fix <!channel> & <https://evil.example|link>\nfake".into();
        let t = mk_snap(
            "2026-12-16T08:10:00Z",
            vec![good_repo(PLATFORM)],
            vec![pr],
            vec![],
        );
        let (_dir, _store, reader, view) = ingest_all(&[y, t]);
        let payload = team_blocks(&view, &load_history(&reader, &view).unwrap(), AUDIENCE);
        assert_slack_limits(&payload);
        let serialized = payload.to_string();
        assert!(!serialized.contains("<!channel>"));
        assert!(!serialized.contains("<https://evil.example|link>"));
        assert!(serialized.contains("&lt;!channel&gt;"));
    }

    #[test]
    fn missing_engine_only_created_at_is_reported_and_not_fabricated() {
        let y = mk_snap(
            "2026-12-15T08:10:00Z",
            vec![good_repo(PLATFORM)],
            vec![],
            vec![],
        );
        let mut engine_only = mk_pr(PLATFORM, 88, Stage::Review);
        engine_only.tracked = false;
        engine_only.created_at = None;
        let t = mk_snap(
            "2026-12-16T08:10:00Z",
            vec![good_repo(PLATFORM)],
            vec![engine_only],
            vec![],
        );
        let (_dir, _store, reader, view) = ingest_all(&[y, t]);
        let payload = team_blocks(&view, &load_history(&reader, &view).unwrap(), AUDIENCE);
        assert_slack_limits(&payload);
        let text = payload["text"].as_str().unwrap();
        assert!(
            text.contains(
                "1 newly seen PR lacked creation timestamps and is excluded from opened."
            ),
            "{text}"
        );
    }

    #[test]
    fn quiet_day_lines_cover_fell_steady_and_none() {
        // Fell: 2 -> 1 (unchanged PR adds no CTA).
        let p1 = mk_pr(PLATFORM, 1, Stage::Review);
        let p2 = mk_pr(PLATFORM, 2, Stage::Review);
        let y_fell = mk_snap(
            "2026-12-15T07:05:00Z",
            vec![good_repo(PLATFORM)],
            vec![p1.clone(), p2],
            vec![],
        );
        let t_fell = mk_snap(
            "2026-12-16T07:05:00Z",
            vec![good_repo(PLATFORM)],
            vec![p1.clone()],
            vec![],
        );
        let (_d1, _s1, r1, v1) = ingest_all(&[y_fell, t_fell]);
        let out1 = team_blocks(&v1, &load_history(&r1, &v1).unwrap(), AUDIENCE);
        assert_slack_limits(&out1);
        let t1 = out1["text"].as_str().unwrap();
        assert!(t1.contains("Review queue fell from 2 to 1 PR."), "{t1}");
        assert!(
            !t1.contains("Review <"),
            "repeated unchanged PR must not add a CTA: {t1}"
        );

        // Held steady: 1 -> 1 (unchanged).
        let y_steady = mk_snap(
            "2026-12-15T07:05:00Z",
            vec![good_repo(PLATFORM)],
            vec![p1.clone()],
            vec![],
        );
        let t_steady = mk_snap(
            "2026-12-16T07:05:00Z",
            vec![good_repo(PLATFORM)],
            vec![p1],
            vec![],
        );
        let (_d2, _s2, r2, v2) = ingest_all(&[y_steady, t_steady]);
        let out2 = team_blocks(&v2, &load_history(&r2, &v2).unwrap(), AUDIENCE);
        assert_slack_limits(&out2);
        assert!(out2["text"]
            .as_str()
            .unwrap()
            .contains("Review queue held steady at 1 PR."));

        // None: 0 -> 0.
        let y_none = mk_snap(
            "2026-12-15T07:05:00Z",
            vec![good_repo(PLATFORM)],
            vec![],
            vec![],
        );
        let t_none = mk_snap(
            "2026-12-16T07:05:00Z",
            vec![good_repo(PLATFORM)],
            vec![],
            vec![],
        );
        let (_d3, _s3, r3, v3) = ingest_all(&[y_none, t_none]);
        let out3 = team_blocks(&v3, &load_history(&r3, &v3).unwrap(), AUDIENCE);
        assert_slack_limits(&out3);
        assert!(out3["text"]
            .as_str()
            .unwrap()
            .contains("No PRs await human review and no queues grew."));
    }

    #[test]
    fn blocked_and_ci_focus_queues_partial_counts_sub_threshold_merges_and_closed_error_note() {
        let y = mk_snap(
            "2026-12-15T07:05:00Z",
            vec![good_repo(PLATFORM), good_repo(TENDERDASH)],
            vec![],
            vec![],
        );

        // Blocked queue grew on platform, only 2 timed merges (<3 suppresses turnaround),
        // 1 closed without merge, and closed_error on tenderdash!
        let mut blocked_pr = mk_pr(PLATFORM, 30, Stage::Blocked);
        blocked_pr.next_action = Some("Invalid area config".into());
        let mut td_repo = good_repo(TENDERDASH);
        td_repo.closed_error = Some("HTTP 502".into());
        let closed = vec![
            mk_closed(
                PLATFORM,
                40,
                "2026-12-10T00:00:00Z",
                Some("2026-12-15T08:00:00Z"),
                Some("2026-12-15T10:00:00Z"),
                "2026-12-15T10:00:00Z",
            ),
            mk_closed(
                PLATFORM,
                41,
                "2026-12-10T00:00:00Z",
                Some("2026-12-15T08:00:00Z"),
                Some("2026-12-15T12:00:00Z"),
                "2026-12-15T12:00:00Z",
            ),
            mk_closed(
                PLATFORM,
                42,
                "2026-12-10T00:00:00Z",
                None,
                None,
                "2026-12-15T13:00:00Z",
            ),
        ];
        let t_blocked = mk_snap(
            "2026-12-16T07:05:00Z",
            vec![good_repo(PLATFORM), td_repo],
            vec![blocked_pr],
            closed,
        );
        let (_d1, _s1, r1, v1) = ingest_all(&[y.clone(), t_blocked]);
        let out1 = team_blocks(&v1, &load_history(&r1, &v1).unwrap(), AUDIENCE);
        assert_slack_limits(&out1);
        let txt1 = out1["text"].as_str().unwrap();
        assert_eq!(out1["blocks"][1]["text"]["text"], "*2* merged · *1* closed");
        assert!(txt1.contains("*2* merged · *1* closed"), "{txt1}");
        assert!(!txt1.contains("opened"), "{txt1}");
        assert!(!txt1.contains("Median from ready for review"), "{txt1}");
        assert!(
            txt1.contains("Closed PRs unavailable for dashpay/tenderdash."),
            "{txt1}"
        );
        assert!(
            txt1.contains("Platform blocked queue> grew from 0 to 1 PR."),
            "{txt1}"
        );
        assert!(
            txt1.contains("platform#30> is blocked for maintainers: Invalid area config."),
            "{txt1}"
        );

        // CI queue grew on platform (no review/author/blocked growth), and 2 timed merges (<3) with complete reads still suppresses turnaround.
        let ci_pr = mk_pr(PLATFORM, 31, Stage::Ci);
        let closed_two = vec![
            mk_closed(
                PLATFORM,
                50,
                "2026-12-10T00:00:00Z",
                Some("2026-12-15T08:00:00Z"),
                Some("2026-12-15T10:00:00Z"),
                "2026-12-15T10:00:00Z",
            ),
            mk_closed(
                PLATFORM,
                51,
                "2026-12-10T00:00:00Z",
                Some("2026-12-15T08:00:00Z"),
                Some("2026-12-15T12:00:00Z"),
                "2026-12-15T12:00:00Z",
            ),
        ];
        let t_ci = mk_snap(
            "2026-12-16T07:05:00Z",
            vec![good_repo(PLATFORM), good_repo(TENDERDASH)],
            vec![ci_pr],
            closed_two,
        );
        let (_d2, _s2, r2, v2) = ingest_all(&[y, t_ci]);
        let out2 = team_blocks(&v2, &load_history(&r2, &v2).unwrap(), AUDIENCE);
        assert_slack_limits(&out2);
        let txt2 = out2["text"].as_str().unwrap();
        assert_eq!(out2["blocks"][1]["text"]["text"], "*2* merged");
        assert!(!txt2.contains("Median from ready for review"), "{txt2}");
        assert!(
            txt2.contains("Platform CI queue> grew from 0 to 1 PR."),
            "{txt2}"
        );
        assert!(
            txt2.contains("platform#31> is waiting on CI (alice)."),
            "{txt2}"
        );
    }

    #[test]
    fn partial_unassigned_area_is_not_hidden_by_shorthand_approver_sentence() {
        let mut pr = mk_pr(PLATFORM, 60, Stage::Review);
        pr.asks = vec![
            Ask {
                area: "dpp".into(),
                approvers: vec!["alice".into()],
            },
            Ask {
                area: "drive".into(),
                approvers: vec![],
            },
        ];
        let sentence = format_approver_sentence(&pr.asks);
        assert!(sentence.contains("`dpp` (alice)"), "{sentence}");
        assert!(
            sentence.contains("`drive` (no eligible approver)"),
            "{sentence}"
        );
    }

    #[test]
    fn incomplete_stack_does_not_get_first_open_layer_rank_boost() {
        let mut older_regular = mk_pr(PLATFORM, 10, Stage::Review);
        older_regular.since = Some(ts("2026-12-14T00:00:00Z"));
        let mut incomplete_stack_a = mk_pr(PLATFORM, 20, Stage::Review);
        incomplete_stack_a.since = Some(ts("2026-12-15T12:00:00Z"));
        incomplete_stack_a.stack = Some(pr_hygiene::stacks::Stack {
            number: 7,
            position: 2,
            size: 3,
            closed: 0,
        });
        let mut incomplete_stack_b = mk_pr(PLATFORM, 21, Stage::Review);
        incomplete_stack_b.since = Some(ts("2026-12-15T13:00:00Z"));
        incomplete_stack_b.stack = Some(pr_hygiene::stacks::Stack {
            number: 7,
            position: 3,
            size: 3,
            closed: 0,
        });

        let y = mk_snap(
            "2026-12-15T07:05:00Z",
            vec![good_repo(PLATFORM)],
            vec![],
            vec![],
        );
        let t = mk_snap(
            "2026-12-16T07:05:00Z",
            vec![good_repo(PLATFORM)],
            vec![older_regular, incomplete_stack_a, incomplete_stack_b],
            vec![],
        );
        let (_d, _s, r, v) = ingest_all(&[y, t]);
        let out = team_blocks(&v, &load_history(&r, &v).unwrap(), AUDIENCE);
        let txt = out["text"].as_str().unwrap();
        assert!(txt.contains("platform#10>"), "{txt}");
        assert!(!txt.contains("platform#20>"), "{txt}");
    }

    #[test]
    fn legacy_snapshot_without_closed_since_does_not_assume_seven_day_coverage() {
        let mut prev = mk_snap(
            "2026-12-13T07:05:00Z",
            vec![good_repo(PLATFORM)],
            vec![],
            vec![],
        );
        prev.closed_since = None;
        let mut cur_short = mk_snap(
            "2026-12-16T07:05:00Z",
            vec![good_repo(PLATFORM)],
            vec![],
            vec![mk_closed(
                PLATFORM,
                70,
                "2026-12-10T00:00:00Z",
                Some("2026-12-15T09:00:00Z"),
                Some("2026-12-15T15:00:00Z"),
                "2026-12-15T15:00:00Z",
            )],
        );
        cur_short.closed_since = None;
        let (_d1, _s1, r1, v1) = ingest_all(&[prev.clone(), cur_short]);
        let out1 = team_blocks(&v1, &load_history(&r1, &v1).unwrap(), AUDIENCE);
        let txt1 = out1["text"].as_str().unwrap();
        assert!(txt1.contains("Delivery counts unavailable"), "{txt1}");
        assert!(
            txt1.contains("Closure read window does not reach the prior cutoff."),
            "{txt1}"
        );
        assert!(!txt1.contains("*1* merged"), "{txt1}");

        // With an observed closed PR at or before t_prev, legacy coverage back to t_prev is evidenced.
        let mut cur_proven = mk_snap(
            "2026-12-16T07:05:00Z",
            vec![good_repo(PLATFORM)],
            vec![],
            vec![
                mk_closed(
                    PLATFORM,
                    69,
                    "2026-12-01T00:00:00Z",
                    Some("2026-12-12T09:00:00Z"),
                    Some("2026-12-12T15:00:00Z"),
                    "2026-12-12T15:00:00Z",
                ),
                mk_closed(
                    PLATFORM,
                    70,
                    "2026-12-10T00:00:00Z",
                    Some("2026-12-15T09:00:00Z"),
                    Some("2026-12-15T15:00:00Z"),
                    "2026-12-15T15:00:00Z",
                ),
            ],
        );
        cur_proven.closed_since = None;
        let (_d2, _s2, r2, v2) = ingest_all(&[prev, cur_proven]);
        let out2 = team_blocks(&v2, &load_history(&r2, &v2).unwrap(), AUDIENCE);
        let txt2 = out2["text"].as_str().unwrap();
        assert!(txt2.contains("*1* merged"), "{txt2}");
    }

    #[test]
    fn delivery_exclusion_is_reported_when_repo_failed_in_canonical_snapshot_but_recovered_live() {
        let y = mk_snap(
            "2026-12-15T07:05:00Z",
            vec![good_repo(PLATFORM), good_repo(TENDERDASH)],
            vec![],
            vec![],
        );
        let mut td_failed = good_repo(TENDERDASH);
        td_failed.fetch_error = Some("rate limit".into());
        let canon = mk_snap(
            "2026-12-16T07:05:00Z",
            vec![good_repo(PLATFORM), td_failed],
            vec![],
            vec![mk_closed(
                PLATFORM,
                81,
                "2026-12-10T00:00:00Z",
                Some("2026-12-15T09:00:00Z"),
                Some("2026-12-15T15:00:00Z"),
                "2026-12-15T15:00:00Z",
            )],
        );
        let live = mk_snap(
            "2026-12-16T08:11:00Z",
            vec![good_repo(PLATFORM), good_repo(TENDERDASH)],
            vec![],
            vec![],
        );
        let (_d, _s, r, v) = ingest_all(&[y, canon, live]);
        let out = team_blocks(&v, &load_history(&r, &v).unwrap(), AUDIENCE);
        let txt = out["text"].as_str().unwrap();
        assert!(
            txt.contains("Delivery counts exclude dashpay/tenderdash (unavailable in morning cutoff snapshot)."),
            "{txt}"
        );
    }

    #[test]
    fn incomplete_prior_stage_times_explains_suppressed_overdue_comparison() {
        let mut p_prev = good_repo(PLATFORM);
        p_prev.stage_times_error = Some("timeline timeout".into());
        let y = mk_snap("2026-12-15T07:05:00Z", vec![p_prev], vec![], vec![]);

        let mut late_pr = mk_pr(PLATFORM, 91, Stage::Review);
        late_pr.lateness = Some(Lateness::Late);
        let t = mk_snap(
            "2026-12-16T07:05:00Z",
            vec![good_repo(PLATFORM)],
            vec![late_pr],
            vec![],
        );
        let (_d, _s, r, v) = ingest_all(&[y, t]);
        let out = team_blocks(&v, &load_history(&r, &v).unwrap(), AUDIENCE);
        let txt = out["text"].as_str().unwrap();
        assert!(
            txt.contains(
                "Prior stage entry times incomplete for dashpay/platform; overdue changes omitted."
            ),
            "{txt}"
        );
        assert!(!txt.contains("became late"), "{txt}");
    }

    #[test]
    fn already_closed_pr_in_open_list_is_excluded_from_queue_and_focus_counts() {
        let open_pr = mk_pr(PLATFORM, 10, Stage::Review);
        let prev_ghost = mk_pr(PLATFORM, 99, Stage::Review);
        let cur_ghost = mk_pr(PLATFORM, 100, Stage::Review);

        let y = mk_snap(
            "2026-12-15T07:05:00Z",
            vec![good_repo(PLATFORM)],
            vec![open_pr.clone(), prev_ghost],
            vec![mk_closed(
                PLATFORM,
                99,
                "2026-12-10T00:00:00Z",
                Some("2026-12-14T09:00:00Z"),
                Some("2026-12-15T07:04:00Z"),
                "2026-12-15T07:04:00Z",
            )],
        );
        let t = mk_snap(
            "2026-12-16T07:05:00Z",
            vec![good_repo(PLATFORM)],
            vec![open_pr, cur_ghost],
            vec![mk_closed(
                PLATFORM,
                100,
                "2026-12-10T00:00:00Z",
                Some("2026-12-15T09:00:00Z"),
                Some("2026-12-16T07:04:00Z"),
                "2026-12-16T07:04:00Z",
            )],
        );
        let (_d, _s, r, v) = ingest_all(&[y, t]);
        let out = team_blocks(&v, &load_history(&r, &v).unwrap(), AUDIENCE);
        let txt = out["text"].as_str().unwrap();
        assert!(txt.contains("Open on board: 1 (0)"), "{txt}");
        assert!(txt.contains("Awaiting review: 1 (0)"), "{txt}");
        assert!(txt.contains("Review queue held steady at 1 PR."), "{txt}");
        assert!(!txt.contains("platform#100"), "{txt}");
    }

    #[test]
    fn quiet_day_recommends_fresh_author_pr_when_review_queue_is_empty() {
        let prev_author_pr = mk_pr(PLATFORM, 43, Stage::SelfReview);
        let fresh_author_pr = mk_pr(PLATFORM, 44, Stage::SelfReview);
        let y = mk_snap(
            "2026-12-15T07:05:00Z",
            vec![good_repo(PLATFORM)],
            vec![prev_author_pr],
            vec![],
        );
        let t = mk_snap(
            "2026-12-16T07:05:00Z",
            vec![good_repo(PLATFORM)],
            vec![fresh_author_pr],
            vec![],
        );
        let (_d, _s, r, v) = ingest_all(&[y, t]);
        let out = team_blocks(&v, &load_history(&r, &v).unwrap(), AUDIENCE);
        let txt = out["text"].as_str().unwrap();
        assert!(
            txt.contains("No PRs await human review and no queues grew."),
            "{txt}"
        );
        assert!(txt.contains("platform#44> waits on alice."), "{txt}");
    }

    #[test]
    fn no_baseline_selects_largest_review_queue_even_when_unassigned() {
        let mut p1 = mk_pr(PLATFORM, 1, Stage::Review);
        p1.asks = vec![Ask {
            area: "dpp".into(),
            approvers: vec![],
        }];
        let mut p2 = mk_pr(PLATFORM, 2, Stage::Review);
        p2.asks = vec![Ask {
            area: "dpp".into(),
            approvers: vec![],
        }];
        let td1 = mk_pr(TENDERDASH, 3, Stage::Review);
        let t = mk_snap(
            "2026-12-16T07:05:00Z",
            vec![good_repo(PLATFORM), good_repo(TENDERDASH)],
            vec![p1, p2, td1],
            vec![],
        );
        let (_d, _s, r, v) = ingest_all(&[t]);
        let out = team_blocks(&v, &load_history(&r, &v).unwrap(), AUDIENCE);
        let txt = out["text"].as_str().unwrap();
        assert!(txt.contains("Platform review queue> has 2 PRs."), "{txt}");
        assert!(!txt.contains("tenderdash#3>"), "{txt}");
    }

    #[test]
    fn long_coverage_notes_preserve_all_four_sections_in_fallback_text() {
        let mut repos = vec![good_repo(PLATFORM)];
        for i in 0..45 {
            let mut r = good_repo(&format!(
                "dashpay/very-long-repository-name-with-many-segments-for-budget-testing-{i:02}"
            ));
            r.fetch_error = Some("upstream outage".into());
            repos.push(r);
        }
        let pr = mk_pr(PLATFORM, 5, Stage::Review);
        let t = mk_snap("2026-12-16T07:05:00Z", repos, vec![pr], vec![]);
        let (_d, _s, r, v) = ingest_all(&[t]);
        let out = team_blocks(&v, &load_history(&r, &v).unwrap(), AUDIENCE);
        assert_slack_limits(&out);
        let txt = out["text"].as_str().unwrap();
        assert!(
            txt.chars().count() <= FALLBACK_CHARS,
            "len={}",
            txt.chars().count()
        );
        assert!(txt.contains("*Delivery"), "{txt}");
        assert!(txt.contains("*Team queue*"), "{txt}");
        assert!(txt.contains("*Where to help today*"), "{txt}");
        assert!(txt.contains("Open review queue →"), "{txt}");
    }
}
