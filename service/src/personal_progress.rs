//! Personal morning Slack digest v2 (`?format=slack-blocks-v2`):
//! native 4×3 `Your PRs` scorecard first, muted interval & authored-merge
//! summary second (with stale-repository and incomplete stage-timing caveats
//! folded into the same context block), one eligible linked `Best next action`
//! when clear, followed by the existing personal work lists, review-slot
//! capacity (excluding reconciled closed overlaps), and dashboard link with
//! zero divider blocks.
//!
//! Reads only public stored snapshots (`snapshots.raw`) and the live overlaid
//! `View`. Never queries private Speed tables or GitHub.

use crate::digest::{awaiting_review, clean};
use crate::slack::{
    board, build_personal_lists, context_block, fallback_texts, is_critical, link, listed_title,
    pr_link, recorded_start, review_names, shorten, stage_age, text_block, PersonalDigest,
    FALLBACK_CHARS, SECTION_CHARS,
};
use crate::store::Reader;
use crate::team_progress::{
    format_delta, format_utc_stamp, is_first_open_multi_layer, is_stage_overdue,
    pick_prev_morning_id, repo_set, repo_word, stack_summaries, stage_owner, sub_days, table_cell,
    view_repo_set, StackSummary,
};
use crate::view::{self, View};
use anyhow::Context;
use chrono::{DateTime, Datelike, NaiveDate, TimeDelta, Utc, Weekday};
use pr_hygiene::dashboard::{
    refresh_review_slots, Kind, Lateness, Owed, Owner, PersonOut, PrOut, RepoOut, ReviewSlots,
    SinceBasis, Stage, StageOut,
};
use pr_hygiene::stacks::Stack;
use serde::Deserialize;
use serde_json::{json, Value};
use std::collections::{BTreeMap, HashMap, HashSet};

const MAX_STALE_NOTE_CHARS: usize = 300;
const MAX_AREA_NAME_CHARS: usize = 64;

/// Lightweight projection of the current raw snapshot for personal v2 digests:
/// skips `people`, `reviews`, and `review_evidence`.
#[derive(Debug, Clone, Deserialize)]
pub(crate) struct RawPersonalCurrent {
    pub generated_at: DateTime<Utc>,
    pub repos: Vec<RepoOut>,
    #[serde(default)]
    pub prs: Vec<RawPersonalOpenPr>,
    #[serde(default)]
    pub closed: Vec<RawPersonalClosedPr>,
    #[serde(default)]
    pub closed_since: Option<DateTime<Utc>>,
}

#[derive(Debug, Clone, Deserialize)]
pub(crate) struct RawPersonalOpenPr {
    pub key: String,
    #[serde(default, deserialize_with = "pr_hygiene::stacks::deserialize_stack")]
    pub stack: Option<Stack>,
}

#[derive(Debug, Clone, Deserialize)]
pub(crate) struct RawPersonalClosedPr {
    pub key: String,
    pub repo: String,
    #[serde(default)]
    pub author: Option<String>,
    pub merged_at: Option<DateTime<Utc>>,
    pub closed_at: DateTime<Utc>,
}

/// Lightweight projection of the prior canonical morning snapshot for personal
/// authored-PR deltas.
#[derive(Debug, Clone, Deserialize)]
pub(crate) struct RawPersonalPrior {
    pub generated_at: DateTime<Utc>,
    pub repos: Vec<RepoOut>,
    pub stages: Vec<StageOut>,
    pub prs: Vec<RawPersonalPriorPr>,
}

#[derive(Debug, Clone, Deserialize)]
pub(crate) struct RawPersonalPriorPr {
    pub key: String,
    #[serde(default)]
    pub author: Option<String>,
    pub author_kind: Kind,
    pub stage: Stage,
    #[serde(default)]
    pub since_basis: Option<SinceBasis>,
    #[serde(default)]
    pub lateness: Option<Lateness>,
}

fn is_authored_by(author: Option<&str>, login: &str) -> bool {
    author.is_some_and(|a| a.eq_ignore_ascii_case(login))
}

/// Raw snapshot strings fetched under the SQLite reader lock, parsed outside it.
#[derive(Debug, Clone, Default)]
pub(crate) struct RawPersonalHistory {
    pub cur_raw: Option<String>,
    pub prev_cutoff_id: Option<i64>,
    pub prev_cutoff: Option<String>,
    pub expected_morning_missing: Option<NaiveDate>,
    /// Deduplicated `(data_as_of, snapshot_id, raw)` rows for stale repos
    /// resolved against immutable `snapshots` strictly before `view.version`.
    pub stale_repo_raws: Vec<(DateTime<Utc>, i64, String)>,
}

/// Parsed snapshot-level history shared across all logins for `view.version`.
#[derive(Debug, Clone, Default)]
pub(crate) struct PersonalHistory {
    pub cur_raw: Option<RawPersonalCurrent>,
    pub prev_cutoff_id: Option<i64>,
    pub prev_cutoff: Option<RawPersonalPrior>,
    pub expected_morning_missing: Option<NaiveDate>,
    /// Recovered closure evidence keyed by distinct stale `data_as_of`
    /// timestamp (parsed once and shared across all stale repos from that
    /// snapshot).
    pub stale_closed_by_as_of: HashMap<DateTime<Utc>, Vec<view::ClosureEvidence>>,
}

/// Fetch at most two raw snapshot JSON strings (`cur_raw` and prior canonical
/// UTC morning `prev_cutoff`) plus one deduplicated retained raw snapshot per
/// distinct stale `data_as_of` while holding the read-only SQLite lock.
pub(crate) fn fetch_raw_personal_history(
    reader: &Reader,
    view: &View,
) -> anyhow::Result<RawPersonalHistory> {
    let since = view.generated_at - TimeDelta::days(8);
    let headers = reader.snapshot_headers_since(view.version, since)?;
    let cur_raw = reader.snapshot_raw(view.version)?;
    let cur_date = view.generated_at.date_naive();
    let (prev_id, expected_morning_missing) =
        pick_prev_morning_id(&headers, view.version - 1, cur_date);
    let prev_cutoff_id = prev_id.map(|(id, _)| id);
    let prev_cutoff = match prev_cutoff_id {
        Some(id) => reader.snapshot_raw(id)?,
        None => None,
    };
    let stale_repo_raws = if view.closures_reconciled {
        vec![]
    } else {
        let stale_as_of: Vec<DateTime<Utc>> = view
            .repos
            .iter()
            .filter(|r| r.stale)
            .filter_map(|r| r.data_as_of)
            .collect();
        reader.stale_repo_raw_snapshots(&stale_as_of, view.version)?
    };
    Ok(RawPersonalHistory {
        cur_raw,
        prev_cutoff_id,
        prev_cutoff,
        expected_morning_missing,
        stale_repo_raws,
    })
}

#[derive(Deserialize)]
struct RawClosedSnapshot {
    #[serde(default)]
    closed: Vec<view::ClosureEvidence>,
}

/// Parse fetched personal history outside the SQLite reader lock.
pub(crate) fn parse_raw_personal_history(
    raw: RawPersonalHistory,
) -> anyhow::Result<PersonalHistory> {
    let cur_raw = raw
        .cur_raw
        .as_deref()
        .map(|s| serde_json::from_str::<RawPersonalCurrent>(s).context("current raw snapshot"))
        .transpose()?;
    let prev_cutoff = raw
        .prev_cutoff
        .as_deref()
        .map(|s| serde_json::from_str::<RawPersonalPrior>(s).context("prior raw snapshot"))
        .transpose()?;
    let mut stale_closed_by_as_of = HashMap::with_capacity(raw.stale_repo_raws.len());
    for (as_of, snapshot_id, body) in raw.stale_repo_raws {
        let parsed: RawClosedSnapshot = serde_json::from_str(&body)
            .with_context(|| format!("retained raw snapshot {snapshot_id}"))?;
        stale_closed_by_as_of.insert(as_of, parsed.closed);
    }
    Ok(PersonalHistory {
        cur_raw,
        prev_cutoff_id: raw.prev_cutoff_id,
        prev_cutoff,
        expected_morning_missing: raw.expected_morning_missing,
        stale_closed_by_as_of,
    })
}

fn personal_table(
    open_now: usize,
    open_delta: Option<isize>,
    review_now: usize,
    review_delta: Option<isize>,
    overdue_now: usize,
    overdue_delta: Option<isize>,
) -> Value {
    let rows = [
        [
            "Your PRs".to_string(),
            "Now".to_string(),
            "Change".to_string(),
        ],
        [
            "Open on board".into(),
            open_now.to_string(),
            format_delta(open_delta),
        ],
        [
            "Awaiting review".into(),
            review_now.to_string(),
            format_delta(review_delta),
        ],
        [
            "Overdue PRs".into(),
            overdue_now.to_string(),
            format_delta(overdue_delta),
        ],
    ];
    json!({
        "type": "table",
        "column_settings": [
            {"is_wrapped": true},
            {"align": "right"},
            {"align": "right"}
        ],
        "rows": rows
            .iter()
            .map(|row| row.iter().map(|c| table_cell(c)).collect::<Vec<_>>())
            .collect::<Vec<_>>()
    })
}

fn bounded_area_name(area: &str) -> String {
    if area == "fallback" {
        "files with no dedicated owner".to_string()
    } else {
        format!("`{}`", shorten(area, MAX_AREA_NAME_CHARS))
    }
}

fn format_area_list(areas: &[&str]) -> String {
    let mut unique: Vec<&str> = Vec::new();
    for &a in areas {
        if !unique.contains(&a) {
            unique.push(a);
        }
    }
    match unique.len() {
        0 => String::new(),
        1 => bounded_area_name(unique[0]),
        2 => format!(
            "{} and {}",
            bounded_area_name(unique[0]),
            bounded_area_name(unique[1])
        ),
        n => format!(
            "{}, {} (+{} more)",
            bounded_area_name(unique[0]),
            bounded_area_name(unique[1]),
            n - 2
        ),
    }
}

fn is_self_review_action(next: &str) -> bool {
    next.starts_with("Author must tick the Self-review box or post /self-reviewed ")
        || next.starts_with("Author must post /self-reviewed ")
}

fn self_review_sentence(next: &str) -> &'static str {
    if next.ends_with(" after bot completion") {
        "Tick the Self-review checkbox on GitHub after the bots finish."
    } else {
        "Tick the Self-review checkbox on GitHub."
    }
}

fn is_clean_mergeable(pr: &PrOut) -> bool {
    pr.stage == Stage::Mergeable
        && !pr.ci_failing
        && !pr.merge_conflict
        && pr.engine_state.as_deref() == Some("ready-to-merge")
}

/// Confirm stack lower-layer visibility before recommending a PR.
///
/// `Stack.closed` counts closures anywhere in the stack (not only lower
/// layers), so an incomplete stack with `position > 1` can hide an open lower
/// layer. A PR whose stack metadata was stripped by an `open_lists` overlay
/// push also has unknown stack order until the next snapshot.
fn proven_lower_order(
    pr: &PrOut,
    stacks: &HashMap<(&str, u32), StackSummary>,
    overlay_invalidated: &HashSet<&str>,
) -> bool {
    if overlay_invalidated.contains(pr.key.as_str()) {
        return false;
    }
    let Some(s) = pr.stack else {
        return true;
    };
    let Some(summary) = stacks.get(&(pr.repo.as_str(), s.number)) else {
        return false;
    };
    summary.is_complete() || s.position == 1
}

fn stack_context_label(pr: &PrOut, stacks: &HashMap<(&str, u32), StackSummary>) -> Option<String> {
    let s = pr.stack?;
    if s.size <= 1 {
        return None;
    }
    let is_first = s.position == 1
        || stacks
            .get(&(pr.repo.as_str(), s.number))
            .is_some_and(|sum| sum.is_complete() && s.position == sum.min_open_position);
    if is_first {
        Some(format!("First open layer of stack #{}", s.number))
    } else {
        Some(format!(
            "Layer {} of {} in stack #{}",
            s.position, s.size, s.number
        ))
    }
}

fn capitalize_first(s: &str) -> String {
    let mut chars = s.chars();
    match chars.next() {
        None => String::new(),
        Some(c) => format!("{}{}", c.to_uppercase(), chars.as_str()),
    }
}

struct BestAction {
    action_line: String,
    context_line: String,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum AuthorAction {
    Merge,
    ResolveConflicts,
    FixCi,
    AddressFeedback,
    SelfReview,
}

fn select_best_next_action(
    view: &View,
    owed_items: &[(&Owed, &PrOut)],
    mine_items: &[&PrOut],
    closed_keys: &HashSet<&str>,
    overlay_invalidated: &HashSet<&str>,
) -> Option<BestAction> {
    let now = view.generated_at;
    let stale_repos: HashSet<&str> = view
        .repos
        .iter()
        .filter(|r| r.stale)
        .map(|r| r.repo.as_str())
        .collect();
    let stacks = stack_summaries(view, closed_keys);

    // 1. Eligible owed reviews (preferred).
    let mut reviews: Vec<(&Owed, &PrOut)> = owed_items
        .iter()
        .copied()
        .filter(|&(owed, pr)| {
            if stale_repos.contains(pr.repo.as_str()) {
                return false;
            }
            if !awaiting_review(view, pr) || pr.ci_failing || pr.merge_conflict {
                return false;
            }
            if !pr.objectors.is_empty() {
                if !owed.rereview {
                    return false;
                }
            } else if owed.areas.is_empty() && !owed.rereview {
                return false;
            }
            if !proven_lower_order(pr, &stacks, overlay_invalidated) {
                return false;
            }
            if let Some(s) = pr.stack {
                let blocked_by_lower = view.prs.iter().any(|other| {
                    !closed_keys.contains(other.key.as_str())
                        && other.repo == pr.repo
                        && other
                            .stack
                            .is_some_and(|os| os.number == s.number && os.position < s.position)
                        && !is_clean_mergeable(other)
                });
                if blocked_by_lower {
                    return false;
                }
            }
            true
        })
        .collect();

    let is_sole_actor = |o: &Owed| o.rereview || o.areas.iter().any(|a| a.others.is_empty());
    reviews.sort_by(|&(ao, ap), &(bo, bp)| {
        let a_rec = recorded_start(ap);
        let b_rec = recorded_start(bp);
        is_critical(bp)
            .cmp(&is_critical(ap))
            .then_with(|| is_sole_actor(bo).cmp(&is_sole_actor(ao)))
            .then_with(|| a_rec.is_none().cmp(&b_rec.is_none()))
            .then_with(|| a_rec.cmp(&b_rec))
            .then_with(|| ap.since.is_none().cmp(&bp.since.is_none()))
            .then_with(|| ap.since.cmp(&bp.since))
            .then_with(|| {
                is_first_open_multi_layer(bp, &stacks).cmp(&is_first_open_multi_layer(ap, &stacks))
            })
            .then_with(|| ap.key.cmp(&bp.key))
    });

    if let Some((owed, pr)) = reviews.into_iter().next() {
        let verb = if owed.rereview { "Re-review" } else { "Review" };
        let action_line = format!("{verb} {} · {}", pr_link(pr), listed_title(pr));

        let mut meta: Vec<String> = Vec::new();
        if let Some(label) = stack_context_label(pr, &stacks) {
            meta.push(label);
        }
        if let Some(age) = stage_age(pr, now) {
            meta.push(format!("waiting {age}"));
        }
        let meta_sentence = if meta.is_empty() {
            String::new()
        } else {
            format!("{}.", capitalize_first(&meta.join(" · ")))
        };

        let sole_areas: Vec<&str> = owed
            .areas
            .iter()
            .filter(|a| a.others.is_empty())
            .map(|a| a.area.as_str())
            .collect();
        let eligibility = if owed.rereview {
            if !sole_areas.is_empty() {
                format!(
                    "Your objection needs re-review, and you are the sole approver for {}.",
                    format_area_list(&sole_areas)
                )
            } else {
                "Your objection needs re-review or resolution.".to_string()
            }
        } else if !sole_areas.is_empty() {
            format!(
                "You are the sole approver for {}.",
                format_area_list(&sole_areas)
            )
        } else if !owed.areas.is_empty()
            && owed.areas.iter().all(|a| a.others == owed.areas[0].others)
        {
            format!(
                "You or {} can approve.",
                review_names(&owed.areas[0].others, " or ")
            )
        } else {
            let all_areas: Vec<&str> = owed.areas.iter().map(|a| a.area.as_str()).collect();
            format!("You can approve {}.", format_area_list(&all_areas))
        };

        let context_line = if meta_sentence.is_empty() {
            eligibility
        } else {
            format!("{meta_sentence} {eligibility}")
        };
        return Some(BestAction {
            action_line,
            context_line,
        });
    }

    // 2. Concrete authored fallback when no owed review qualifies.
    let mut authored_candidates: Vec<(&PrOut, AuthorAction)> = mine_items
        .iter()
        .copied()
        .filter_map(|pr| {
            if stale_repos.contains(pr.repo.as_str()) {
                return None;
            }
            if !proven_lower_order(pr, &stacks, overlay_invalidated) {
                return None;
            }
            if pr.stage == Stage::Mergeable {
                if !is_clean_mergeable(pr) {
                    return None;
                }
                if let Some(s) = pr.stack {
                    let has_lower_open = view.prs.iter().any(|other| {
                        !closed_keys.contains(other.key.as_str())
                            && other.repo == pr.repo
                            && other
                                .stack
                                .is_some_and(|os| os.number == s.number && os.position < s.position)
                    });
                    if has_lower_open {
                        return None;
                    }
                }
                return Some((pr, AuthorAction::Merge));
            }
            let overlaid = view.verdict_overlaid.contains(pr.key.as_str());
            let action = if !overlaid && pr.merge_conflict {
                AuthorAction::ResolveConflicts
            } else if pr.next_action.as_deref().is_some_and(is_self_review_action) {
                AuthorAction::SelfReview
            } else if pr.next_action.as_deref()
                == Some("Author response is required after the latest human objection")
            {
                AuthorAction::AddressFeedback
            } else if pr.ci_failing {
                AuthorAction::FixCi
            } else if !overlaid && pr.changes_requested {
                AuthorAction::AddressFeedback
            } else {
                return None;
            };
            if let Some(s) = pr.stack {
                let lower_in_mine = mine_items.iter().any(|other| {
                    other.repo == pr.repo
                        && other
                            .stack
                            .is_some_and(|os| os.number == s.number && os.position < s.position)
                });
                if lower_in_mine {
                    return None;
                }
            }
            Some((pr, action))
        })
        .collect();

    authored_candidates.sort_by(|&(ap, aa), &(bp, ba)| {
        let a_rec = recorded_start(ap);
        let b_rec = recorded_start(bp);
        is_critical(bp)
            .cmp(&is_critical(ap))
            .then_with(|| (ba == AuthorAction::Merge).cmp(&(aa == AuthorAction::Merge)))
            .then_with(|| {
                is_first_open_multi_layer(bp, &stacks).cmp(&is_first_open_multi_layer(ap, &stacks))
            })
            .then_with(|| a_rec.is_none().cmp(&b_rec.is_none()))
            .then_with(|| a_rec.cmp(&b_rec))
            .then_with(|| ap.since.is_none().cmp(&bp.since.is_none()))
            .then_with(|| ap.since.cmp(&bp.since))
            .then_with(|| ap.key.cmp(&bp.key))
    });

    let (pr, action) = authored_candidates.into_iter().next()?;
    let verb = match action {
        AuthorAction::Merge => "Merge",
        AuthorAction::ResolveConflicts => "Resolve conflicts on",
        AuthorAction::FixCi => "Fix CI on",
        AuthorAction::AddressFeedback => "Address feedback on",
        AuthorAction::SelfReview => "Self-review",
    };
    let action_line = format!("{verb} {} · {}", pr_link(pr), listed_title(pr));

    let mut meta: Vec<String> = Vec::new();
    if let Some(label) = stack_context_label(pr, &stacks) {
        meta.push(label);
    }
    if let Some(age) = stage_age(pr, now) {
        meta.push(format!("waiting {age}"));
    }
    let meta_sentence = if meta.is_empty() {
        String::new()
    } else {
        format!("{}.", capitalize_first(&meta.join(" · ")))
    };

    let detail = match action {
        AuthorAction::Merge => "Ready to merge.".to_string(),
        AuthorAction::ResolveConflicts => "Resolve the merge conflict to continue.".to_string(),
        AuthorAction::FixCi => "Failing CI checks need a fix.".to_string(),
        AuthorAction::AddressFeedback => "Address the requested review feedback.".to_string(),
        AuthorAction::SelfReview => pr
            .next_action
            .as_deref()
            .map(self_review_sentence)
            .unwrap_or("Tick the Self-review checkbox on GitHub.")
            .to_string(),
    };
    let context_line = if meta_sentence.is_empty() {
        detail
    } else {
        format!("{meta_sentence} {detail}")
    };
    Some(BestAction {
        action_line,
        context_line,
    })
}

fn stale_context_note(view: &View) -> Option<String> {
    let stale_parts: Vec<String> = view
        .repos
        .iter()
        .filter(|r| r.stale)
        .map(|r| match r.data_as_of {
            Some(at) => format!("{} (data from {})", clean(&r.repo), format_utc_stamp(at)),
            None => format!("{} (no data yet)", clean(&r.repo)),
        })
        .collect();
    if stale_parts.is_empty() {
        return None;
    }
    let detailed = format!("Stale data: {}.", stale_parts.join("; "));
    if detailed.chars().count() <= MAX_STALE_NOTE_CHARS {
        Some(detailed)
    } else {
        Some(format!(
            "Stale data for {} {}.",
            stale_parts.len(),
            repo_word(stale_parts.len())
        ))
    }
}

fn timing_context_note(
    view: &View,
    prev: Option<&RawPersonalPrior>,
    queue_comparable: bool,
) -> Option<String> {
    let cur_err: Vec<String> = view
        .repos
        .iter()
        .filter(|r| !r.stale && r.stage_times_error.is_some())
        .map(|r| clean(&r.repo))
        .collect();
    let prev_err: Vec<String> = if queue_comparable {
        prev.map(|p| {
            p.repos
                .iter()
                .filter(|r| view::is_good(r) && r.stage_times_error.is_some())
                .map(|r| clean(&r.repo))
                .collect()
        })
        .unwrap_or_default()
    } else {
        vec![]
    };
    let (detailed, fallback) = match (cur_err.is_empty(), prev_err.is_empty()) {
        (true, true) => return None,
        (false, false) => (
            format!(
                "Stage entry times incomplete for {} (current) and {} (prior); overdue counts may be understated and overdue changes omitted.",
                cur_err.join(", "),
                prev_err.join(", ")
            ),
            "Stage entry times incomplete for current and prior snapshots; overdue counts may be understated and overdue changes omitted."
                .to_string(),
        ),
        (false, true) => {
            let tail = if queue_comparable {
                "overdue counts may be understated and overdue changes omitted."
            } else {
                "overdue counts may be understated."
            };
            (
                format!(
                    "Stage entry times incomplete for {}; {tail}",
                    cur_err.join(", ")
                ),
                format!(
                    "Stage entry times incomplete for {} {}; {tail}",
                    cur_err.len(),
                    repo_word(cur_err.len())
                ),
            )
        }
        (true, false) => (
            format!(
                "Prior stage entry times incomplete for {}; overdue changes omitted.",
                prev_err.join(", ")
            ),
            format!(
                "Prior stage entry times incomplete for {} {}; overdue changes omitted.",
                prev_err.len(),
                repo_word(prev_err.len())
            ),
        ),
    };
    if detailed.chars().count() <= MAX_STALE_NOTE_CHARS {
        Some(detailed)
    } else {
        Some(fallback)
    }
}

fn window_phrase(
    cur_date: NaiveDate,
    prev: &RawPersonalPrior,
    expected_missing: Option<NaiveDate>,
) -> String {
    let prev_date = prev.generated_at.date_naive();
    if let Some(missing_day) = expected_missing {
        return format!(
            "{} morning ({} snapshot unavailable)",
            prev_date.format("%a %-d %b"),
            missing_day.format("%a %-d %b")
        );
    }
    if sub_days(cur_date, 1) == Some(prev_date) {
        "yesterday morning".to_string()
    } else if cur_date.weekday() == Weekday::Mon && sub_days(cur_date, 3) == Some(prev_date) {
        "Friday morning".to_string()
    } else {
        format!("{} morning", prev_date.format("%a %-d %b"))
    }
}

fn changes_and_merges_line(
    view: &View,
    person: &PersonOut,
    history: &PersonalHistory,
    queue_comparable: bool,
) -> String {
    let Some(prev_snap) = history.prev_cutoff.as_ref() else {
        return "No prior morning snapshot yet — daily changes and merged counts start after the next morning snapshot.".to_string();
    };
    let window = window_phrase(
        view.generated_at.date_naive(),
        prev_snap,
        history.expected_morning_missing,
    );
    let left = if queue_comparable {
        format!("Changes since {window}")
    } else {
        format!("Queue changes unavailable since {window} (incomplete snapshot coverage)")
    };

    let right = match history.cur_raw.as_ref() {
        None => "merged PRs unavailable".to_string(),
        Some(raw) => {
            let t_prev = prev_snap.generated_at;
            let t_cur = raw.generated_at;
            // Require proven closure horizon: explicit `closed_since <= t_prev`,
            // or for legacy snapshots without `closed_since`, an actual closed
            // PR on or before `t_prev` (so empty legacy `closed: []` is never
            // mistaken for verified zero merges).
            let horizon_ok = t_prev < t_cur
                && match raw.closed_since {
                    Some(s) => s <= t_prev,
                    None => {
                        (t_cur - t_prev) <= TimeDelta::days(7)
                            && raw.closed.iter().any(|c| c.closed_at <= t_prev)
                    }
                };
            let delivery_healthy: HashSet<&str> = if horizon_ok {
                raw.repos
                    .iter()
                    .filter(|r| view::is_good(r) && r.closed_error.is_none())
                    .map(|r| r.repo.as_str())
                    .collect()
            } else {
                HashSet::new()
            };
            let cur_repo_names: HashSet<&str> = raw.repos.iter().map(|r| r.repo.as_str()).collect();
            let removed_repos = prev_snap
                .repos
                .iter()
                .filter(|r| !cur_repo_names.contains(r.repo.as_str()))
                .count();

            if delivery_healthy.is_empty() {
                "merged PRs unavailable".to_string()
            } else {
                let merged_keys: HashSet<&str> = raw
                    .closed
                    .iter()
                    .filter(|c| {
                        delivery_healthy.contains(c.repo.as_str())
                            && is_authored_by(c.author.as_deref(), &person.login)
                            && c.merged_at.is_some_and(|m| m > t_prev && m <= t_cur)
                    })
                    .map(|c| c.key.as_str())
                    .collect();
                let merged = merged_keys.len();
                let total = raw.repos.len();
                if delivery_healthy.len() == total && removed_repos == 0 {
                    format!("{merged} of your PRs merged")
                } else {
                    let removed_note = if removed_repos > 0 {
                        "; removed repositories excluded"
                    } else {
                        ""
                    };
                    if merged > 0 {
                        format!(
                            "{merged} of your PRs merged across {} of {total} {}{removed_note}",
                            delivery_healthy.len(),
                            repo_word(total)
                        )
                    } else {
                        format!(
                            "no merged PRs seen in {} of {total} {} (partial coverage{removed_note})",
                            delivery_healthy.len(),
                            repo_word(total)
                        )
                    }
                }
            }
        }
    };

    format!("{left} · {right}.")
}

/// Build the personal morning digest v2 (`?format=slack-blocks-v2`):
/// `{ "text": "...", "blocks": [...] }` with zero divider blocks and the
/// native 4×3 queue table as block 0.
pub(crate) fn personal_blocks_v2(
    view: &View,
    person: &PersonOut,
    history: &PersonalHistory,
    dashboard: &str,
) -> Value {
    let view_prs_by_key: HashMap<&str, &PrOut> =
        view.prs.iter().map(|p| (p.key.as_str(), p)).collect();
    let mut closed_keys: HashSet<&str> = view.closed_overlap.iter().map(String::as_str).collect();
    if !view.closures_reconciled {
        if let Some(raw) = history.cur_raw.as_ref() {
            for c in &raw.closed {
                if view_prs_by_key
                    .get(c.key.as_str())
                    .is_some_and(|pr| view::closure_supersedes_open(pr, c.merged_at, c.closed_at))
                {
                    closed_keys.insert(c.key.as_str());
                }
            }
        }
        for r in view.repos.iter().filter(|r| r.stale) {
            if let Some(closed_list) = r
                .data_as_of
                .and_then(|as_of| history.stale_closed_by_as_of.get(&as_of))
            {
                for c in closed_list {
                    if view_prs_by_key.get(c.key.as_str()).is_some_and(|pr| {
                        pr.repo == r.repo
                            && view::closure_supersedes_open(pr, c.merged_at, c.closed_at)
                    }) {
                        closed_keys.insert(c.key.as_str());
                    }
                }
            }
        }
    }
    let mut overlay_invalidated: HashSet<&str> =
        view.stack_invalidated.iter().map(String::as_str).collect();
    if let Some(raw) = history.cur_raw.as_ref() {
        for rp in &raw.prs {
            if rp.stack.is_some()
                && view_prs_by_key
                    .get(rp.key.as_str())
                    .is_some_and(|vp| vp.stack.is_none())
            {
                overlay_invalidated.insert(rp.key.as_str());
            }
        }
    }

    let lists = build_personal_lists(view, person, &closed_keys, true);
    let authored_now: Vec<&PrOut> = view
        .prs
        .iter()
        .filter(|pr| {
            !closed_keys.contains(pr.key.as_str())
                && is_authored_by(pr.author.as_deref(), &person.login)
        })
        .collect();
    let open_now = authored_now.len();
    let review_now = authored_now
        .iter()
        .filter(|pr| stage_owner(&view.stages, pr.stage) == Some(Owner::Reviewers))
        .count();
    let overdue_now = authored_now
        .iter()
        .filter(|pr| {
            is_stage_overdue(
                &view.stages,
                pr.stage,
                pr.author_kind,
                pr.since_basis,
                pr.lateness,
            )
        })
        .count();

    let cur_repos = view_repo_set(view);
    let prior_baseline = history.prev_cutoff.as_ref().and_then(|prev_snap| {
        let cur_set = cur_repos.as_ref()?;
        if !prev_snap.repos.iter().all(|r| r.closed_error.is_none())
            || repo_set(&prev_snap.repos).as_ref() != Some(cur_set)
        {
            return None;
        }
        // Require the recorded effective exclusions for the selected prior
        // morning snapshot (including an explicitly empty list). If absent
        // (pre-upgrade morning or lost during a base-writer rollback), do not
        // infer a numeric baseline from raw `closed` alone — degrade honestly
        // to "—".
        let effective_closed = history
            .prev_cutoff_id
            .and_then(|id| view.snapshot_closed_overlap.get(&id))?;
        let excluded: HashSet<&str> = effective_closed.iter().map(String::as_str).collect();
        let prev_authored: Vec<&RawPersonalPriorPr> = prev_snap
            .prs
            .iter()
            .filter(|pr| {
                !excluded.contains(pr.key.as_str())
                    && is_authored_by(pr.author.as_deref(), &person.login)
            })
            .collect();
        let prev_open = prev_authored.len();
        let prev_review = prev_authored
            .iter()
            .filter(|pr| stage_owner(&prev_snap.stages, pr.stage) == Some(Owner::Reviewers))
            .count();
        let prev_overdue = prev_authored
            .iter()
            .filter(|pr| {
                is_stage_overdue(
                    &prev_snap.stages,
                    pr.stage,
                    pr.author_kind,
                    pr.since_basis,
                    pr.lateness,
                )
            })
            .count();
        Some((prev_open, prev_review, prev_overdue))
    });
    let queue_comparable = prior_baseline.is_some();
    let stage_times_complete_both = queue_comparable
        && view.repos.iter().all(|r| r.stage_times_error.is_none())
        && history
            .prev_cutoff
            .as_ref()
            .is_some_and(|p| p.repos.iter().all(|r| r.stage_times_error.is_none()));

    let (open_delta, review_delta, overdue_delta) = match prior_baseline {
        Some((prev_open, prev_review, prev_overdue)) => (
            Some(open_now as isize - prev_open as isize),
            Some(review_now as isize - prev_review as isize),
            stage_times_complete_both.then_some(overdue_now as isize - prev_overdue as isize),
        ),
        None => (None, None, None),
    };

    let table = personal_table(
        open_now,
        open_delta,
        review_now,
        review_delta,
        overdue_now,
        overdue_delta,
    );
    let changes_line = changes_and_merges_line(view, person, history, queue_comparable);
    let stale_note = stale_context_note(view);
    let timing_note = timing_context_note(view, history.prev_cutoff.as_ref(), queue_comparable);
    let mut ctx_elements: Vec<&str> = vec![&changes_line];
    if let Some(ref stale) = stale_note {
        ctx_elements.push(stale);
    }
    if let Some(ref timing) = timing_note {
        ctx_elements.push(timing);
    }
    let changes_block = context_block(&ctx_elements);

    let best_action = select_best_next_action(
        view,
        &lists.owed,
        &lists.mine,
        &closed_keys,
        &overlay_invalidated,
    )
    .filter(|action| {
        let section_text = format!("*Best next action*\n{}", action.action_line);
        section_text.chars().count() <= SECTION_CHARS
            && action.context_line.chars().count() <= SECTION_CHARS
    });

    let mut top_blocks = vec![table, changes_block];
    if let Some(ref action) = best_action {
        let section_text = format!("*Best next action*\n{}", action.action_line);
        top_blocks.push(text_block(&section_text));
        top_blocks.push(context_block(&[&action.context_line]));
    }

    let mut head_text = format!(
        "*Your PRs*\n\
         Open on board: {open_now} ({})\n\
         Awaiting review: {review_now} ({})\n\
         Overdue PRs: {overdue_now} ({})\n\
         {changes_line}\n",
        format_delta(open_delta),
        format_delta(review_delta),
        format_delta(overdue_delta),
    );
    if let Some(ref stale) = stale_note {
        head_text.push_str(stale);
        head_text.push('\n');
    }
    if let Some(ref timing) = timing_note {
        head_text.push_str(timing);
        head_text.push('\n');
    }
    if let Some(ref action) = best_action {
        head_text.push_str(&format!(
            "\n*Best next action*\n{}\n{}\n",
            action.action_line, action.context_line
        ));
    }

    let page_link = link(
        &format!("{}/#/people/{}", board(dashboard), person.login),
        "Open your page →",
    );
    let foot_link = format!("\n{page_link}\n");
    let headings_chars: usize = lists
        .lists
        .iter()
        .map(|l| l.heading.chars().count() + 16)
        .sum();
    let review_slots = effective_review_slots(view, person, &closed_keys);
    let mut notes = String::new();
    for (repo, slots) in &review_slots {
        let limit = view.repo(repo).map_or(5, |r| r.slot_limit);
        let qualifier = if slots.complete {
            ""
        } else {
            " (observed; partial evidence)"
        };
        notes.push_str(&format!(
            "\n{}: {} of {limit} review slots occupied; {} queued{qualifier}\n",
            clean(repo),
            slots.occupied,
            slots.queued
        ));
    }
    if !notes.is_empty()
        && (notes.trim().chars().count() > SECTION_CHARS
            || head_text.chars().count()
                + headings_chars
                + notes.chars().count()
                + foot_link.chars().count()
                > FALLBACK_CHARS - 300)
    {
        notes = format!(
            "\nReview slot details for {} {} are on your dashboard.\n",
            review_slots.len(),
            repo_word(review_slots.len())
        );
    }

    let mut footer_blocks = Vec::new();
    if !notes.trim().is_empty() {
        footer_blocks.push(context_block(&[notes.trim()]));
    }
    footer_blocks.push(text_block(&page_link));

    let foot_text = format!("{notes}{foot_link}");
    let has_qualifying_work = lists.lists.iter().any(|l| !l.items.is_empty());
    let has_stacks = lists
        .lists
        .iter()
        .flat_map(|l| &l.items)
        .any(|e| e.pr.stack.is_some());

    let plain = PersonalDigest {
        grouped: false,
        head: head_text.clone(),
        lists: lists.lists,
        foot: foot_text.clone(),
    };

    let (blocks, text) = if !has_stacks {
        let (text, plain_text) = fallback_texts(&plain, None);
        plain.layout_with_chrome(
            top_blocks.clone(),
            footer_blocks.clone(),
            false,
            &text,
            &plain_text,
        )
    } else {
        let grouped = PersonalDigest {
            grouped: true,
            head: head_text,
            lists: build_personal_lists(view, person, &closed_keys, true).lists,
            foot: foot_text,
        };
        let (text, plain_text) = fallback_texts(&plain, Some(&grouped));
        let (blocks, out_text) = grouped.layout_with_chrome(
            top_blocks.clone(),
            footer_blocks.clone(),
            false,
            &text,
            &plain_text,
        );
        if !blocks.is_empty() {
            (blocks, out_text)
        } else {
            let (text, plain_text) = fallback_texts(&plain, None);
            plain.layout_with_chrome(
                top_blocks.clone(),
                footer_blocks.clone(),
                false,
                &text,
                &plain_text,
            )
        }
    };

    let blocks = if blocks.is_empty() {
        let mut minimal = top_blocks;
        minimal.extend(footer_blocks);
        minimal
    } else {
        blocks
    };
    let text = bound_fallback_text(&text, &page_link);
    json!({
        "blocks": blocks,
        "text": text,
        "has_qualifying_work": has_qualifying_work,
    })
}

/// Recompute v2 review-slot counts for repositories where `closed_keys`
/// excludes one or more of `person`'s non-draft governed PRs, reusing
/// `refresh_review_slots` semantics while keeping `View.people` unchanged for
/// legacy endpoints.
fn effective_review_slots(
    view: &View,
    person: &PersonOut,
    closed_keys: &HashSet<&str>,
) -> BTreeMap<String, ReviewSlots> {
    if closed_keys.is_empty() {
        return person.review_slots.clone();
    }
    let affected_repos: HashSet<&str> = view
        .prs
        .iter()
        .filter(|p| {
            closed_keys.contains(p.key.as_str())
                && is_authored_by(p.author.as_deref(), &person.login)
                && !matches!(p.stage, Stage::Draft | Stage::NotGoverned)
        })
        .map(|p| p.repo.as_str())
        .collect();
    if affected_repos.is_empty() {
        return person.review_slots.clone();
    }
    let open_affected_prs: Vec<PrOut> = view
        .prs
        .iter()
        .filter(|p| {
            affected_repos.contains(p.repo.as_str()) && !closed_keys.contains(p.key.as_str())
        })
        .cloned()
        .collect();
    let mut recomputed = [person.clone()];
    refresh_review_slots(&mut recomputed, &open_affected_prs);
    let mut slots = person.review_slots.clone();
    for repo in affected_repos {
        match recomputed[0].review_slots.remove(repo) {
            Some(updated) => {
                slots.insert(repo.to_string(), updated);
            }
            None => {
                slots.remove(repo);
            }
        }
    }
    slots
}

fn bound_fallback_text(text: &str, page_link: &str) -> String {
    if text.chars().count() <= FALLBACK_CHARS {
        return text.to_string();
    }
    let suffix = format!("\n{page_link}\n");
    let room = FALLBACK_CHARS.saturating_sub(suffix.chars().count());
    let mut kept = String::new();
    for line in text.lines() {
        let add = line.chars().count() + usize::from(!kept.is_empty());
        if kept.chars().count() + add > room {
            break;
        }
        if !kept.is_empty() {
            kept.push('\n');
        }
        kept.push_str(line);
    }
    let out = format!("{kept}{suffix}");
    if out.chars().count() <= FALLBACK_CHARS {
        out
    } else {
        // Ultimate defensive bound: keep the prefix within FALLBACK_CHARS on a
        // char boundary (never reachable with valid logins/audience URLs).
        out.chars().take(FALLBACK_CHARS).collect()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::slack::{block_chars, block_count};
    use crate::view::{assemble, is_good, repo_part, Kept};
    use pr_hygiene::dashboard::{AreaPart, ClosedPr, Dashboard, Priority, ReviewSlots, SinceBasis};
    use std::collections::BTreeMap;

    const BOARD: &str = "https://pr-hygiene.services.dash.org";
    const PLATFORM: &str = "dashpay/platform";

    fn ts(s: &str) -> DateTime<Utc> {
        s.parse::<DateTime<Utc>>().unwrap()
    }

    fn all_good(mut d: Dashboard) -> Dashboard {
        for r in &mut d.repos {
            r.engine_state_available = true;
            r.fetch_error = None;
            r.stage_times_error = None;
            r.closed_error = None;
        }
        d
    }

    fn build_view(d: &Dashboard, version: i64) -> View {
        let kept = d
            .repos
            .iter()
            .filter(|r| is_good(r))
            .map(|r| {
                (
                    r.repo.clone(),
                    Kept {
                        good_at: d.generated_at,
                        data: repo_part(d, r),
                    },
                )
            })
            .collect();
        assemble(d, version, d.generated_at, &kept)
    }

    fn build_view_with_prior(d: &Dashboard, version: i64, prev: &Dashboard) -> View {
        let mut v = build_view(d, version);
        let prev_v = build_view(prev, 1);
        v.snapshot_closed_overlap.insert(1, prev_v.closed_overlap);
        v
    }

    fn history_from(
        cur: Option<&Dashboard>,
        prev: Option<&Dashboard>,
        missing: Option<NaiveDate>,
    ) -> PersonalHistory {
        parse_raw_personal_history(RawPersonalHistory {
            cur_raw: cur.map(|d| serde_json::to_string(d).unwrap()),
            prev_cutoff_id: prev.map(|_| 1),
            prev_cutoff: prev.map(|d| serde_json::to_string(d).unwrap()),
            expected_morning_missing: missing,
            stale_repo_raws: vec![],
        })
        .unwrap()
    }

    fn assert_v2_invariants(payload: &Value) {
        let text = payload["text"].as_str().expect("text");
        assert!(!text.is_empty());
        assert!(
            text.chars().count() <= FALLBACK_CHARS,
            "fallback text too long: {}",
            text.chars().count()
        );
        let blocks = payload["blocks"].as_array().expect("blocks array");
        assert!(blocks.len() >= 2, "must have table + context: {blocks:?}");
        assert_eq!(blocks[0]["type"], "table", "first block must be table");
        assert_eq!(blocks[1]["type"], "context", "second block must be context");

        let rows = blocks[0]["rows"].as_array().unwrap();
        assert_eq!(rows.len(), 4);
        assert_eq!(rows[0][0]["text"], "Your PRs");
        assert_eq!(rows[0][1]["text"], "Now");
        assert_eq!(rows[0][2]["text"], "Change");
        assert_eq!(rows[1][0]["text"], "Open on board");
        assert_eq!(rows[2][0]["text"], "Awaiting review");
        assert_eq!(rows[3][0]["text"], "Overdue PRs");
        assert!(
            text.starts_with("*Your PRs*\nOpen on board: "),
            "fallback text must start with Your PRs scorecard: {text}"
        );

        fn walk(b: &Value, in_container: bool, tables: &mut usize) {
            let btype = b["type"].as_str().unwrap();
            assert_ne!(btype, "divider", "zero divider blocks allowed: {b:?}");
            if btype == "table" {
                assert!(!in_container, "table must not be nested");
                *tables += 1;
            }
            if btype == "section" {
                assert_eq!(b["expand"], true);
                assert_eq!(b["text"]["verbatim"], true);
                let s = b["text"]["text"].as_str().unwrap();
                assert!(s.chars().count() <= SECTION_CHARS, "section too long");
            }
            if btype == "context" {
                let elems = b["elements"].as_array().unwrap();
                assert!(!elems.is_empty());
                for e in elems {
                    assert_eq!(e["verbatim"], true);
                    let s = e["text"]["text"]
                        .as_str()
                        .or_else(|| e["text"].as_str())
                        .unwrap();
                    assert!(s.chars().count() <= SECTION_CHARS, "context too long");
                }
            }
            if btype == "container" {
                assert!(!in_container, "containers must not nest");
                assert!(b["title"]["text"].as_str().unwrap().chars().count() <= 150);
                let children = b["child_blocks"].as_array().unwrap();
                assert!(
                    children.len() <= 10,
                    "container has {} children",
                    children.len()
                );
                for c in children {
                    walk(c, true, tables);
                }
            }
        }

        let mut tables = 0;
        for b in blocks {
            walk(b, false, &mut tables);
        }
        assert_eq!(tables, 1);

        let total_blocks: usize = blocks.iter().map(block_count).sum();
        assert!(total_blocks <= 50, "total blocks {total_blocks} > 50");
        let total_chars: usize =
            text.chars().count() + blocks.iter().map(block_chars).sum::<usize>();
        assert!(total_chars <= 40_000, "total chars {total_chars} > 40000");
    }

    fn sample_pr(template: &PrOut, repo: &str, number: u64) -> PrOut {
        let mut pr = template.clone();
        pr.key = format!("{repo}#{number}");
        pr.repo = repo.into();
        pr.number = number;
        pr.title = format!("feat(core): change {number}");
        pr.stack = None;
        pr.ci_failing = false;
        pr.merge_conflict = false;
        pr.changes_requested = false;
        pr.objectors.clear();
        pr.priority = Some(None);
        pr
    }

    #[test]
    fn first_block_table_second_context_zero_dividers_and_exact_deltas() {
        let mut prev = all_good(crate::testdata::fixture());
        prev.generated_at = ts("2026-12-15T07:05:00Z");
        prev.closed_since = Some(prev.generated_at - TimeDelta::days(30));

        let mut cur = prev.clone();
        cur.generated_at = ts("2026-12-16T07:05:00Z");
        cur.closed_since = Some(cur.generated_at - TimeDelta::days(30));

        // Add one owed review on carol's PR (#3050, must NOT affect alice's Your PRs table),
        // one new overdue authored PR in Review for alice (#3051 -> +1/+1/+1), and 2 distinct
        // authored merges (with a duplicate key entry to prove deduplication).
        let template = cur.prs.iter().find(|p| p.number == 3000).unwrap().clone();
        let mut extra = sample_pr(&template, PLATFORM, 3050);
        extra.author = Some("carol".into());
        extra.since = Some(ts("2026-12-15T20:00:00Z"));
        extra.since_basis = Some(SinceBasis::Engine);
        extra.stage = Stage::Review;
        extra.asks = vec![pr_hygiene::dashboard::Ask {
            area: "dpp".into(),
            approvers: vec!["alice".into(), "bob".into()],
        }];
        let mut extra_authored = sample_pr(&template, PLATFORM, 3051);
        extra_authored.author = Some("ALICE".into());
        extra_authored.author_kind = Kind::Human;
        extra_authored.since = Some(ts("2026-12-10T00:00:00Z"));
        extra_authored.since_basis = Some(SinceBasis::Engine);
        extra_authored.lateness = Some(Lateness::Late);
        extra_authored.stage = Stage::Review;
        cur.prs.push(extra);
        cur.prs.push(extra_authored);
        let alice_mut = cur.people.iter_mut().find(|p| p.login == "alice").unwrap();
        alice_mut.authored.push(format!("{PLATFORM}#3051"));
        alice_mut.owes.push(Owed {
            pr: format!("{PLATFORM}#3050"),
            areas: vec![AreaPart {
                area: "dpp".into(),
                others: vec!["bob".into()],
            }],
            rereview: false,
        });
        cur.closed = vec![
            ClosedPr {
                key: format!("{PLATFORM}#9901"),
                repo: PLATFORM.into(),
                number: 9901,
                author: Some("ALICE".into()),
                author_id: Some(1),
                created_at: ts("2026-12-14T10:00:00Z"),
                ready_at: Some(ts("2026-12-14T10:00:00Z")),
                merged_at: Some(ts("2026-12-15T12:00:00Z")),
                closed_at: ts("2026-12-15T12:00:00Z"),
                reviews: vec![],
            },
            // Duplicate key must count once.
            ClosedPr {
                key: format!("{PLATFORM}#9901"),
                repo: PLATFORM.into(),
                number: 9901,
                author: Some("alice".into()),
                author_id: Some(1),
                created_at: ts("2026-12-14T10:00:00Z"),
                ready_at: Some(ts("2026-12-14T10:00:00Z")),
                merged_at: Some(ts("2026-12-15T12:00:00Z")),
                closed_at: ts("2026-12-15T12:00:00Z"),
                reviews: vec![],
            },
            ClosedPr {
                key: format!("{PLATFORM}#9902"),
                repo: PLATFORM.into(),
                number: 9902,
                author: Some("alice".into()),
                author_id: Some(1),
                created_at: ts("2026-12-14T10:00:00Z"),
                ready_at: Some(ts("2026-12-14T10:00:00Z")),
                merged_at: Some(ts("2026-12-16T06:00:00Z")),
                closed_at: ts("2026-12-16T06:00:00Z"),
                reviews: vec![],
            },
            // Outside window (at T_prev) must not count.
            ClosedPr {
                key: format!("{PLATFORM}#9900"),
                repo: PLATFORM.into(),
                number: 9900,
                author: Some("alice".into()),
                author_id: Some(1),
                created_at: ts("2026-12-13T10:00:00Z"),
                ready_at: Some(ts("2026-12-13T10:00:00Z")),
                merged_at: Some(ts("2026-12-15T07:05:00Z")),
                closed_at: ts("2026-12-15T07:05:00Z"),
                reviews: vec![],
            },
        ];

        let view = build_view_with_prior(&cur, 2, &prev);
        let person = view.person("alice").unwrap();
        let history = history_from(Some(&cur), Some(&prev), None);
        let payload = personal_blocks_v2(&view, person, &history, BOARD);
        assert_v2_invariants(&payload);

        let blocks = payload["blocks"].as_array().unwrap();
        let text = payload["text"].as_str().unwrap();
        assert!(!text.contains("Good morning"));
        let rows = blocks[0]["rows"].as_array().unwrap();
        // Fixture starts with 4 authored PRs for alice (0 awaiting review, 0 overdue);
        // adding #3051 (Review, Late) yields 5/1/1 (+1/+1/+1), while carol's #3050 only
        // appears in Reviews you owe (2).
        assert_eq!(rows[1][1]["text"], "5");
        assert_eq!(rows[1][2]["text"], "+1");
        assert_eq!(rows[2][1]["text"], "1");
        assert_eq!(rows[2][2]["text"], "+1");
        assert_eq!(rows[3][1]["text"], "1");
        assert_eq!(rows[3][2]["text"], "+1");
        assert!(text.contains("*Reviews you owe (2)*"), "{text}");
        assert_eq!(
            blocks[1]["elements"][0]["text"],
            "Changes since yesterday morning · 2 of your PRs merged."
        );
    }

    #[test]
    fn closed_keys_are_excluded_from_v2_counts_lists_and_best_action() {
        let mut cur = all_good(crate::testdata::fixture());
        cur.generated_at = ts("2026-12-16T07:05:00Z");
        cur.closed_since = Some(cur.generated_at - TimeDelta::days(30));
        // Mark #3000 (alice's only owed review, by carol) and #1234 (one of alice's 4 authored PRs)
        // as already closed in cur.closed.
        cur.closed.push(ClosedPr {
            key: format!("{PLATFORM}#3000"),
            repo: PLATFORM.into(),
            number: 3000,
            author: Some("carol".into()),
            author_id: Some(2),
            created_at: ts("2026-12-10T00:00:00Z"),
            ready_at: Some(ts("2026-12-10T00:00:00Z")),
            merged_at: Some(ts("2026-12-16T07:04:00Z")),
            closed_at: ts("2026-12-16T07:04:00Z"),
            reviews: vec![],
        });
        cur.closed.push(ClosedPr {
            key: format!("{PLATFORM}#1234"),
            repo: PLATFORM.into(),
            number: 1234,
            author: Some("alice".into()),
            author_id: Some(1),
            created_at: ts("2026-12-10T00:00:00Z"),
            ready_at: Some(ts("2026-12-10T00:00:00Z")),
            merged_at: Some(ts("2026-12-16T07:04:00Z")),
            closed_at: ts("2026-12-16T07:04:00Z"),
            reviews: vec![],
        });

        let view = build_view(&cur, 1);
        let alice = view.person("alice").unwrap();
        let history = history_from(Some(&cur), None, None);
        let payload = personal_blocks_v2(&view, alice, &history, BOARD);
        assert_v2_invariants(&payload);

        let rows = payload["blocks"][0]["rows"].as_array().unwrap();
        assert_eq!(
            rows[1][1]["text"], "3",
            "closed authored PR #1234 must be excluded from Open on board (4 -> 3)"
        );
        let blocks_str = payload["blocks"].to_string();
        assert!(
            blocks_str.contains("*Reviews you owe (0)*"),
            "closed owed PR #3000 must be excluded from Reviews you owe list: {blocks_str}"
        );
        assert!(
            !blocks_str.contains("platform#3000") && !blocks_str.contains("platform#1234"),
            "closed PRs must not render in v2 lists or Best next action: {blocks_str}"
        );
    }

    #[test]
    fn incomplete_history_and_coverage_never_fabricate_zeros() {
        let mut prev = all_good(crate::testdata::fixture());
        prev.generated_at = ts("2026-12-15T07:05:00Z");
        let mut cur = prev.clone();
        cur.generated_at = ts("2026-12-16T07:05:00Z");

        // 1. First run (no prev_cutoff) -> em dashes and honest first-run message.
        let view = build_view(&cur, 1);
        let alice = view.person("alice").unwrap();
        let first = personal_blocks_v2(&view, alice, &history_from(Some(&cur), None, None), BOARD);
        assert_v2_invariants(&first);
        let rows = first["blocks"][0]["rows"].as_array().unwrap();
        assert_eq!(rows[1][2]["text"], "—");
        assert_eq!(rows[2][2]["text"], "—");
        assert_eq!(rows[3][2]["text"], "—");
        assert!(first["blocks"][1]["elements"][0]["text"]
            .as_str()
            .unwrap()
            .contains("No prior morning snapshot yet"));

        // 2. Legacy snapshot without closed_since and empty closed:[] -> merged PRs unavailable (not 0).
        cur.closed_since = None;
        cur.closed.clear();
        let u_view = build_view_with_prior(&cur, 2, &prev);
        let u_alice = u_view.person("alice").unwrap();
        let unproven = personal_blocks_v2(
            &u_view,
            u_alice,
            &history_from(Some(&cur), Some(&prev), None),
            BOARD,
        );
        assert_v2_invariants(&unproven);
        assert_eq!(
            unproven["blocks"][1]["elements"][0]["text"],
            "Changes since yesterday morning · merged PRs unavailable."
        );

        // 2b. Truncated closed_since (after T_prev) -> merged PRs unavailable (not 0).
        let mut trunc_cur = cur.clone();
        trunc_cur.closed_since = Some(prev.generated_at + TimeDelta::hours(1));
        let t_view = build_view_with_prior(&trunc_cur, 2, &prev);
        let t_alice = t_view.person("alice").unwrap();
        let trunc = personal_blocks_v2(
            &t_view,
            t_alice,
            &history_from(Some(&trunc_cur), Some(&prev), None),
            BOARD,
        );
        assert_v2_invariants(&trunc);
        assert_eq!(
            trunc["blocks"][1]["elements"][0]["text"],
            "Changes since yesterday morning · merged PRs unavailable."
        );

        // 3. Partial closed_error on 1 of 2 repos with 0 seen merges -> partial coverage, never bare 0.
        let mut partial_cur = cur.clone();
        partial_cur.closed_since = Some(ts("2026-12-01T00:00:00Z"));
        partial_cur.repos[1].closed_error = Some("rate limited".into());
        let p_view = build_view_with_prior(&partial_cur, 2, &prev);
        let p_alice = p_view.person("alice").unwrap();
        let partial = personal_blocks_v2(
            &p_view,
            p_alice,
            &history_from(Some(&partial_cur), Some(&prev), None),
            BOARD,
        );
        assert_v2_invariants(&partial);
        assert_eq!(
            partial["blocks"][1]["elements"][0]["text"],
            "Changes since yesterday morning · no merged PRs seen in 1 of 2 repositories (partial coverage)."
        );

        // 4. Stale repo in view -> em dashes, stale data folded into Block 1 element 1, and queue changes unavailable.
        let mut stale_cur = cur.clone();
        stale_cur.closed_since = Some(ts("2026-12-01T00:00:00Z"));
        stale_cur.repos[1].fetch_error = Some("timeout".into());
        let kept: HashMap<String, Kept> = prev
            .repos
            .iter()
            .map(|r| {
                (
                    r.repo.clone(),
                    Kept {
                        good_at: prev.generated_at,
                        data: repo_part(&prev, r),
                    },
                )
            })
            .collect();
        let s_view = assemble(&stale_cur, 2, stale_cur.generated_at, &kept);
        let s_alice = s_view.person("alice").unwrap();
        let stale_payload = personal_blocks_v2(
            &s_view,
            s_alice,
            &history_from(Some(&stale_cur), Some(&prev), None),
            BOARD,
        );
        assert_v2_invariants(&stale_payload);
        let s_rows = stale_payload["blocks"][0]["rows"].as_array().unwrap();
        assert_eq!(s_rows[1][2]["text"], "—");
        let ctx = stale_payload["blocks"][1]["elements"].as_array().unwrap();
        assert_eq!(ctx.len(), 2, "stale caveat must fold into block 1");
        assert!(ctx[0]["text"]
            .as_str()
            .unwrap()
            .starts_with("Queue changes unavailable since yesterday morning"));
        assert!(ctx[1]["text"]
            .as_str()
            .unwrap()
            .contains("2026-12-15 07:05 UTC"));

        // 5. Removed repository since prev_cutoff -> em dashes + removed repositories excluded.
        let mut removed_cur = cur.clone();
        removed_cur.closed_since = Some(ts("2026-12-01T00:00:00Z"));
        removed_cur.repos.retain(|r| r.repo == PLATFORM);
        removed_cur.prs.retain(|p| p.repo == PLATFORM);
        let r_view = build_view(&removed_cur, 2);
        let r_alice = r_view.person("alice").unwrap();
        let rem_payload = personal_blocks_v2(
            &r_view,
            r_alice,
            &history_from(Some(&removed_cur), Some(&prev), None),
            BOARD,
        );
        assert_v2_invariants(&rem_payload);
        assert_eq!(rem_payload["blocks"][0]["rows"][1][2]["text"], "—");
        assert!(rem_payload["blocks"][1]["elements"][0]["text"]
            .as_str()
            .unwrap()
            .contains("removed repositories excluded"));

        // 5b. Added repository since prev_cutoff -> em dashes (repo set changed).
        let mut added_cur = cur.clone();
        added_cur.closed_since = Some(ts("2026-12-01T00:00:00Z"));
        added_cur.repos.push(RepoOut {
            repo: "dashpay/grovedb".into(),
            engine_state_available: true,
            fetch_error: None,
            stage_times_error: None,
            slot_limit: 5,
            closed_error: None,
        });
        let a_view = build_view(&added_cur, 2);
        let a_alice = a_view.person("alice").unwrap();
        let add_payload = personal_blocks_v2(
            &a_view,
            a_alice,
            &history_from(Some(&added_cur), Some(&prev), None),
            BOARD,
        );
        assert_v2_invariants(&add_payload);
        assert_eq!(add_payload["blocks"][0]["rows"][1][2]["text"], "—");
        assert!(add_payload["blocks"][1]["elements"][0]["text"]
            .as_str()
            .unwrap()
            .starts_with("Queue changes unavailable since yesterday morning"));

        // 6. Monday -> Friday window and missing-morning fallback.
        let mut fri = prev.clone();
        fri.generated_at = ts("2026-12-11T07:05:00Z");
        let mut mon = cur.clone();
        mon.generated_at = ts("2026-12-14T07:05:00Z");
        mon.closed_since = Some(ts("2026-12-01T00:00:00Z"));
        let m_view = build_view_with_prior(&mon, 2, &fri);
        let m_alice = m_view.person("alice").unwrap();
        let monday = personal_blocks_v2(
            &m_view,
            m_alice,
            &history_from(Some(&mon), Some(&fri), None),
            BOARD,
        );
        assert_eq!(
            monday["blocks"][1]["elements"][0]["text"],
            "Changes since Friday morning · 0 of your PRs merged."
        );
        let fallback = personal_blocks_v2(
            &m_view,
            m_alice,
            &history_from(
                Some(&mon),
                Some(&fri),
                Some(NaiveDate::from_ymd_opt(2026, 12, 13).unwrap()),
            ),
            BOARD,
        );
        assert!(fallback["blocks"][1]["elements"][0]["text"]
            .as_str()
            .unwrap()
            .contains("Fri 11 Dec morning (Sun 13 Dec snapshot unavailable)"));
    }

    #[test]
    fn best_next_action_filters_conflicts_ci_objections_stacks_and_prefers_sole_approver() {
        let mut d = all_good(crate::testdata::fixture());
        d.generated_at = ts("2026-12-16T08:00:00Z");
        d.closed_since = Some(ts("2026-12-01T00:00:00Z"));
        let template = d.prs.iter().find(|p| p.number == 3000).unwrap().clone();
        d.prs.clear();

        // 1. Oldest: merge conflict -> ineligible.
        let mut p1 = sample_pr(&template, PLATFORM, 101);
        p1.since = Some(ts("2026-12-10T08:00:00Z"));
        p1.since_basis = Some(SinceBasis::Engine);
        p1.merge_conflict = true;

        // 2. Failing CI even though sole approver -> ineligible.
        let mut p2 = sample_pr(&template, PLATFORM, 102);
        p2.since = Some(ts("2026-12-11T08:00:00Z"));
        p2.since_basis = Some(SinceBasis::Engine);
        p2.ci_failing = true;

        // 3. Another person's objection (rereview=false) -> ineligible.
        let mut p3 = sample_pr(&template, PLATFORM, 103);
        p3.since = Some(ts("2026-12-12T08:00:00Z"));
        p3.since_basis = Some(SinceBasis::Engine);
        p3.objectors = vec!["lklimek".into()];

        // 4. Incomplete stack with position 2 of 3 (closed: 1 could be layer 3!) -> ineligible.
        let mut p4 = sample_pr(&template, PLATFORM, 104);
        p4.since = Some(ts("2026-12-13T08:00:00Z"));
        p4.since_basis = Some(SinceBasis::Engine);
        p4.stack = Some(Stack {
            number: 500,
            position: 2,
            size: 3,
            closed: 1,
        });

        // 5. Complete stack where lower layer is broken Mergeable (ci_failing=true) -> upper ineligible.
        let mut p5_low = sample_pr(&template, PLATFORM, 105);
        p5_low.stage = Stage::Mergeable;
        p5_low.engine_state = Some("ready-to-merge".into());
        p5_low.ci_failing = true;
        p5_low.stack = Some(Stack {
            number: 600,
            position: 1,
            size: 2,
            closed: 0,
        });
        let mut p5_hi = sample_pr(&template, PLATFORM, 106);
        p5_hi.since = Some(ts("2026-12-13T10:00:00Z"));
        p5_hi.since_basis = Some(SinceBasis::Engine);
        p5_hi.stack = Some(Stack {
            number: 600,
            position: 2,
            size: 2,
            closed: 0,
        });

        // 6. Overlay-invalidated stack (raw had stack, view has stack=None) -> ineligible.
        let mut p6 = sample_pr(&template, PLATFORM, 107);
        p6.since = Some(ts("2026-12-13T12:00:00Z"));
        p6.since_basis = Some(SinceBasis::Engine);

        // 7. Older shared eligible review (waiting 24h).
        let mut p7 = sample_pr(&template, PLATFORM, 108);
        p7.since = Some(ts("2026-12-15T08:00:00Z"));
        p7.since_basis = Some(SinceBasis::Engine);

        // 8. Younger sole-approver eligible review (waiting 10h) with BOTH a sole area and a shared area -> WINS and names ONLY sole area!
        let mut p8 = sample_pr(&template, PLATFORM, 109);
        p8.since = Some(ts("2026-12-15T22:00:00Z"));
        p8.since_basis = Some(SinceBasis::Engine);

        d.prs = vec![p1, p2, p3, p4, p5_low, p5_hi, p6, p7, p8];
        let alice = d.people.iter_mut().find(|p| p.login == "alice").unwrap();
        alice.authored.clear();
        alice.owes = vec![
            Owed {
                pr: format!("{PLATFORM}#101"),
                areas: vec![AreaPart {
                    area: "dpp".into(),
                    others: vec!["bob".into()],
                }],
                rereview: false,
            },
            Owed {
                pr: format!("{PLATFORM}#102"),
                areas: vec![AreaPart {
                    area: "wasm".into(),
                    others: vec![],
                }],
                rereview: false,
            },
            Owed {
                pr: format!("{PLATFORM}#103"),
                areas: vec![AreaPart {
                    area: "fallback".into(),
                    others: vec!["lklimek".into()],
                }],
                rereview: false,
            },
            Owed {
                pr: format!("{PLATFORM}#104"),
                areas: vec![AreaPart {
                    area: "dpp".into(),
                    others: vec![],
                }],
                rereview: false,
            },
            Owed {
                pr: format!("{PLATFORM}#106"),
                areas: vec![AreaPart {
                    area: "dpp".into(),
                    others: vec![],
                }],
                rereview: false,
            },
            Owed {
                pr: format!("{PLATFORM}#107"),
                areas: vec![AreaPart {
                    area: "dpp".into(),
                    others: vec![],
                }],
                rereview: false,
            },
            Owed {
                pr: format!("{PLATFORM}#108"),
                areas: vec![AreaPart {
                    area: "dpp".into(),
                    others: vec!["bob".into()],
                }],
                rereview: false,
            },
            Owed {
                pr: format!("{PLATFORM}#109"),
                areas: vec![
                    AreaPart {
                        area: "js-wasm-sdk".into(),
                        others: vec![],
                    },
                    AreaPart {
                        area: "shared-area".into(),
                        others: vec!["bob".into()],
                    },
                ],
                rereview: false,
            },
        ];

        // Mark #107 as having had a stack in cur_raw (simulating overlay invalidation).
        let mut raw_d = d.clone();
        raw_d
            .prs
            .iter_mut()
            .find(|p| p.number == 107)
            .unwrap()
            .stack = Some(Stack {
            number: 700,
            position: 2,
            size: 2,
            closed: 0,
        });

        let view = build_view(&d, 1);
        let person = view.person("alice").unwrap();
        let payload = personal_blocks_v2(
            &view,
            person,
            &history_from(Some(&raw_d), None, None),
            BOARD,
        );
        assert_v2_invariants(&payload);

        let blocks = payload["blocks"].as_array().unwrap();
        let action_sec = blocks[2]["text"]["text"].as_str().unwrap();
        let action_ctx = blocks[3]["elements"][0]["text"].as_str().unwrap();
        assert!(
            action_sec
                .contains("Review <https://github.com/dashpay/platform/pull/109|platform#109>"),
            "{action_sec}"
        );
        assert_eq!(
            action_ctx,
            "Waiting 10h. You are the sole approver for `js-wasm-sdk`."
        );
        assert!(!action_ctx.contains("shared-area"));

        // 9. Own re-review (rereview=true with alice in objectors) is eligible and worded clearly.
        let mut rr_d = d.clone();
        rr_d.prs.retain(|p| p.number == 103);
        rr_d.prs[0].objectors = vec!["alice".into()];
        let rr_alice = rr_d.people.iter_mut().find(|p| p.login == "alice").unwrap();
        rr_alice.owes = vec![Owed {
            pr: format!("{PLATFORM}#103"),
            areas: vec![AreaPart {
                area: "fallback".into(),
                others: vec!["lklimek".into()],
            }],
            rereview: true,
        }];
        let rr_view = build_view(&rr_d, 1);
        let rr_payload = personal_blocks_v2(
            &rr_view,
            rr_view.person("alice").unwrap(),
            &history_from(Some(&rr_d), None, None),
            BOARD,
        );
        assert_v2_invariants(&rr_payload);
        let rr_sec = rr_payload["blocks"][2]["text"]["text"].as_str().unwrap();
        let rr_ctx = rr_payload["blocks"][3]["elements"][0]["text"]
            .as_str()
            .unwrap();
        assert!(
            rr_sec
                .contains("Re-review <https://github.com/dashpay/platform/pull/103|platform#103>"),
            "{rr_sec}"
        );
        assert!(
            rr_ctx.ends_with("Your objection needs re-review or resolution."),
            "{rr_ctx}"
        );

        // 10. Shared approver wording ("You or bob can approve.") and multi-area wording ("You can approve ...").
        let mut sh_d = d.clone();
        sh_d.prs.retain(|p| p.number == 108);
        let sh_alice = sh_d.people.iter_mut().find(|p| p.login == "alice").unwrap();
        sh_alice.owes = vec![Owed {
            pr: format!("{PLATFORM}#108"),
            areas: vec![AreaPart {
                area: "dpp".into(),
                others: vec!["bob".into()],
            }],
            rereview: false,
        }];
        let sh_view = build_view(&sh_d, 1);
        let sh_payload = personal_blocks_v2(
            &sh_view,
            sh_view.person("alice").unwrap(),
            &history_from(Some(&sh_d), None, None),
            BOARD,
        );
        assert_eq!(
            sh_payload["blocks"][3]["elements"][0]["text"],
            "Waiting 1d. You or bob can approve."
        );

        sh_d.people
            .iter_mut()
            .find(|p| p.login == "alice")
            .unwrap()
            .owes[0]
            .areas
            .push(AreaPart {
                area: "drive".into(),
                others: vec!["carol".into()],
            });
        let sh_view2 = build_view(&sh_d, 1);
        let sh_payload2 = personal_blocks_v2(
            &sh_view2,
            sh_view2.person("alice").unwrap(),
            &history_from(Some(&sh_d), None, None),
            BOARD,
        );
        assert_eq!(
            sh_payload2["blocks"][3]["elements"][0]["text"],
            "Waiting 1d. You can approve `dpp` and `drive`."
        );
    }

    #[test]
    fn best_next_action_authored_fallback_and_omits_vague_actions() {
        let mut d = all_good(crate::testdata::fixture());
        d.generated_at = ts("2026-12-16T08:00:00Z");
        let template = d.prs.iter().find(|p| p.number == 3000).unwrap().clone();

        // 1. Vague Owner::Author PR with no concrete signal -> Best next action omitted.
        let mut vague = sample_pr(&template, PLATFORM, 401);
        vague.author = Some("alice".into());
        vague.stage = Stage::SelfReview;
        vague.next_action = Some("Something custom and unrecognized".into());
        d.prs = vec![vague];
        let alice = d.people.iter_mut().find(|p| p.login == "alice").unwrap();
        alice.owes.clear();
        alice.authored = vec![format!("{PLATFORM}#401")];

        let view = build_view(&d, 1);
        let payload = personal_blocks_v2(
            &view,
            view.person("alice").unwrap(),
            &history_from(Some(&d), None, None),
            BOARD,
        );
        assert_v2_invariants(&payload);
        assert!(!payload["blocks"].to_string().contains("*Best next action*"));

        // 2. Concrete self-review stack (layers 1 & 2) -> recommends layer 1, not layer 2.
        let mut l2 = sample_pr(&template, PLATFORM, 402);
        l2.author = Some("alice".into());
        l2.stage = Stage::SelfReview;
        l2.since = Some(ts("2026-12-14T08:00:00Z"));
        l2.since_basis = Some(SinceBasis::Engine);
        l2.next_action =
            Some("Author must tick the Self-review box or post /self-reviewed abc".into());
        l2.stack = Some(Stack {
            number: 800,
            position: 2,
            size: 2,
            closed: 0,
        });

        let mut l1 = sample_pr(&template, PLATFORM, 401);
        l1.author = Some("alice".into());
        l1.stage = Stage::SelfReview;
        l1.since = Some(ts("2026-12-15T08:00:00Z"));
        l1.since_basis = Some(SinceBasis::Engine);
        l1.next_action =
            Some("Author must tick the Self-review box or post /self-reviewed def".into());
        l1.stack = Some(Stack {
            number: 800,
            position: 1,
            size: 2,
            closed: 0,
        });

        d.prs = vec![l2, l1];
        let alice = d.people.iter_mut().find(|p| p.login == "alice").unwrap();
        alice.authored = vec![format!("{PLATFORM}#402"), format!("{PLATFORM}#401")];

        let view2 = build_view(&d, 1);
        let payload2 = personal_blocks_v2(
            &view2,
            view2.person("alice").unwrap(),
            &history_from(Some(&d), None, None),
            BOARD,
        );
        assert_v2_invariants(&payload2);
        let sec = payload2["blocks"][2]["text"]["text"].as_str().unwrap();
        let ctx = payload2["blocks"][3]["elements"][0]["text"]
            .as_str()
            .unwrap();
        assert!(
            sec.contains("Self-review <https://github.com/dashpay/platform/pull/401|platform#401>"),
            "{sec}"
        );
        assert_eq!(
            ctx,
            "First open layer of stack #800 · waiting 1d. Tick the Self-review checkbox on GitHub."
        );

        // 3. Clean Mergeable layer 2 with open lower layer 1 in Review must NOT suggest Merge;
        // once layer 1 is closed, layer 2 recommends Merge with "Ready to merge.".
        let mut lower_open = sample_pr(&template, PLATFORM, 501);
        lower_open.author = Some("alice".into());
        lower_open.stage = Stage::Review;
        lower_open.stack = Some(Stack {
            number: 850,
            position: 1,
            size: 2,
            closed: 0,
        });
        let mut upper_merge = sample_pr(&template, PLATFORM, 502);
        upper_merge.author = Some("alice".into());
        upper_merge.stage = Stage::Mergeable;
        upper_merge.engine_state = Some("ready-to-merge".into());
        upper_merge.since = Some(ts("2026-12-15T20:00:00Z"));
        upper_merge.since_basis = Some(SinceBasis::Engine);
        upper_merge.stack = Some(Stack {
            number: 850,
            position: 2,
            size: 2,
            closed: 0,
        });

        d.prs = vec![lower_open, upper_merge.clone()];
        let alice = d.people.iter_mut().find(|p| p.login == "alice").unwrap();
        alice.owes.clear();
        alice.authored = vec![format!("{PLATFORM}#501"), format!("{PLATFORM}#502")];

        let view3 = build_view(&d, 1);
        let payload3 = personal_blocks_v2(
            &view3,
            view3.person("alice").unwrap(),
            &history_from(Some(&d), None, None),
            BOARD,
        );
        assert_v2_invariants(&payload3);
        assert!(
            !payload3["blocks"]
                .to_string()
                .contains("*Best next action*"),
            "Mergeable upper layer must not be suggested while lower layer is still open"
        );

        // Close layer 1 -> layer 2 becomes first open layer and recommends Merge.
        upper_merge.stack = Some(Stack {
            number: 850,
            position: 2,
            size: 2,
            closed: 1,
        });
        d.prs = vec![upper_merge];
        let alice = d.people.iter_mut().find(|p| p.login == "alice").unwrap();
        alice.authored = vec![format!("{PLATFORM}#502")];
        let view4 = build_view(&d, 2);
        let payload4 = personal_blocks_v2(
            &view4,
            view4.person("alice").unwrap(),
            &history_from(Some(&d), None, None),
            BOARD,
        );
        assert_v2_invariants(&payload4);
        let m_sec = payload4["blocks"][2]["text"]["text"].as_str().unwrap();
        let m_ctx = payload4["blocks"][3]["elements"][0]["text"]
            .as_str()
            .unwrap();
        assert!(
            m_sec.contains("Merge <https://github.com/dashpay/platform/pull/502|platform#502>"),
            "{m_sec}"
        );
        assert_eq!(
            m_ctx,
            "First open layer of stack #850 · waiting 12h. Ready to merge."
        );

        // 4. Concrete conflict, CI failure, and changes-requested author verbs.
        for (kind, expected_verb, expected_detail) in [
            (
                "conflict",
                "Resolve conflicts on",
                "Resolve the merge conflict to continue.",
            ),
            ("ci", "Fix CI on", "Failing CI checks need a fix."),
            (
                "feedback",
                "Address feedback on",
                "Address the requested review feedback.",
            ),
        ] {
            let mut pr = sample_pr(&template, PLATFORM, 510);
            pr.author = Some("alice".into());
            pr.stage = Stage::SelfReview;
            pr.since = None;
            pr.since_basis = None;
            pr.merge_conflict = kind == "conflict";
            pr.ci_failing = kind == "ci";
            pr.changes_requested = kind == "feedback";
            d.prs = vec![pr];
            let alice = d.people.iter_mut().find(|p| p.login == "alice").unwrap();
            alice.authored = vec![format!("{PLATFORM}#510")];
            let v = build_view(&d, 3);
            let p = personal_blocks_v2(
                &v,
                v.person("alice").unwrap(),
                &history_from(Some(&d), None, None),
                BOARD,
            );
            assert_v2_invariants(&p);
            assert!(
                p["blocks"][2]["text"]["text"]
                    .as_str()
                    .unwrap()
                    .contains(expected_verb),
                "{kind}: {:?}",
                p["blocks"][2]
            );
            assert_eq!(p["blocks"][3]["elements"][0]["text"], expected_detail);
        }
    }

    #[test]
    fn stress_long_lists_and_zero_row_hostile_metadata_fit_all_slack_limits() {
        let mut d = all_good(crate::testdata::fixture());
        d.generated_at = ts("2026-12-16T08:00:00Z");
        let template = d.prs.iter().find(|p| p.number == 3000).unwrap().clone();
        d.prs.clear();

        let alice = d.people.iter_mut().find(|p| p.login == "alice").unwrap();
        alice.owes.clear();
        alice.authored.clear();

        // 20 owed reviews, 15 author moves, 15 waiting on others, 10 queued with stacks & hostile strings.
        for n in 1..=60u64 {
            let mut pr = sample_pr(&template, PLATFORM, n);
            pr.title = format!(
                "Fix <!channel> & <https://evil.example|p> #{n} {}",
                "x".repeat(80)
            );
            pr.since = Some(d.generated_at - TimeDelta::hours(n as i64));
            pr.since_basis = Some(SinceBasis::Engine);
            if n <= 20 {
                pr.stage = Stage::Review;
                if n <= 6 {
                    pr.stack = Some(Stack {
                        number: 9001,
                        position: n as u32,
                        size: 6,
                        closed: 0,
                    });
                }
                if n == 1 || n == 5 {
                    pr.priority = Some(Some(Priority::Critical));
                }
                alice.owes.push(Owed {
                    pr: pr.key.clone(),
                    areas: vec![AreaPart {
                        area: format!("area&<>{}", "a".repeat(120)),
                        others: vec!["bob".into(), "carol".into(), "dave".into(), "eve".into()],
                    }],
                    rereview: false,
                });
            } else if n <= 35 {
                pr.author = Some("alice".into());
                pr.stage = Stage::SelfReview;
                pr.next_action =
                    Some("Author must tick the Self-review box or post /self-reviewed abc".into());
                alice.authored.push(pr.key.clone());
            } else if n <= 50 {
                pr.author = Some("alice".into());
                pr.stage = Stage::Review;
                alice.authored.push(pr.key.clone());
            } else {
                pr.author = Some("alice".into());
                pr.stage = Stage::Queued;
                alice.authored.push(pr.key.clone());
            }
            d.prs.push(pr);
        }

        let view = build_view(&d, 1);
        let payload = personal_blocks_v2(
            &view,
            view.person("alice").unwrap(),
            &history_from(Some(&d), None, None),
            BOARD,
        );
        assert_v2_invariants(&payload);
        assert!(!payload.to_string().contains("<!channel>"));

        // Zero-row hostile metadata: 80 stale repos + 80 review-slot repos.
        let mut zero_d = all_good(crate::testdata::fixture());
        zero_d.prs.clear();
        zero_d.repos.clear();
        let mut slots = BTreeMap::new();
        for i in 0..80 {
            let repo = format!("dashpay/repo-{i}-{}", "r".repeat(40));
            zero_d.repos.push(RepoOut {
                repo: repo.clone(),
                engine_state_available: false,
                fetch_error: Some("err".into()),
                stage_times_error: None,
                slot_limit: 5,
                closed_error: None,
            });
            slots.insert(
                repo,
                ReviewSlots {
                    occupied: 1,
                    queued: 0,
                    complete: true,
                },
            );
        }
        let z_alice = zero_d
            .people
            .iter_mut()
            .find(|p| p.login == "alice")
            .unwrap();
        z_alice.owes.clear();
        z_alice.authored.clear();
        z_alice.review_slots = slots;

        let z_view = assemble(&zero_d, 1, zero_d.generated_at, &HashMap::new());
        let z_alice = zero_d.people.iter().find(|p| p.login == "alice").unwrap();
        let z_payload = personal_blocks_v2(
            &z_view,
            z_alice,
            &history_from(Some(&zero_d), None, None),
            BOARD,
        );
        assert_v2_invariants(&z_payload);
        assert!(z_payload["blocks"][1]["elements"][1]["text"]
            .as_str()
            .unwrap()
            .contains("Stale data for 80 repositories."));

        // Zero-row hostile timing caveat: 80 healthy repos all missing stage entry times.
        let mut timing_d = zero_d.clone();
        for r in &mut timing_d.repos {
            r.fetch_error = None;
            r.engine_state_available = true;
            r.stage_times_error = Some("timeline rate limit".into());
        }
        let t_view = build_view(&timing_d, 1);
        let t_alice = timing_d.people.iter().find(|p| p.login == "alice").unwrap();
        let t_payload = personal_blocks_v2(
            &t_view,
            t_alice,
            &history_from(Some(&timing_d), None, None),
            BOARD,
        );
        assert_v2_invariants(&t_payload);
        assert!(t_payload["blocks"][1]["elements"][1]["text"]
            .as_str()
            .unwrap()
            .contains("Stage entry times incomplete for 80 repositories;"));
    }

    #[test]
    fn newer_self_review_verdict_supersedes_stale_conflict_and_changes_requested_flags() {
        use crate::overlay::{overlay, StoredVerdict};
        use pr_hygiene::model::PolicyState;

        let mut d = all_good(crate::testdata::fixture());
        d.generated_at = ts("2026-12-16T08:00:00Z");
        let template = d.prs.iter().find(|p| p.number == 3000).unwrap().clone();
        let mut pr = sample_pr(&template, PLATFORM, 601);
        pr.author = Some("alice".into());
        pr.stage = Stage::SelfReview;
        pr.engine_state = Some("waiting-author".into());
        pr.merge_conflict = true;
        pr.changes_requested = true;
        pr.next_action =
            Some("Author response is required after the latest human objection".into());
        pr.since = Some(ts("2026-12-15T20:00:00Z"));
        pr.since_basis = Some(SinceBasis::Engine);
        d.prs = vec![pr];
        let alice = d.people.iter_mut().find(|p| p.login == "alice").unwrap();
        alice.owes.clear();
        alice.authored = vec![format!("{PLATFORM}#601")];

        let base_view = build_view(&d, 1);
        let verdict: PolicyState = serde_json::from_value(json!({
            "version": 1,
            "state": "waiting-self-review",
            "blockers": ["Author must tick the Self-review box or post /self-reviewed abc1234"],
            "reviewers": [],
            "approvals": [],
            "objectors": [],
            "build": "green",
            "slot_occupied": true
        }))
        .unwrap();
        let overlaid = overlay(
            &base_view,
            &[StoredVerdict {
                repo: PLATFORM.into(),
                number: 601,
                read_at: d.generated_at + TimeDelta::minutes(5),
                verdict,
                stage_seen_at: None,
            }],
            &[],
            d.generated_at + TimeDelta::minutes(5),
        );

        let payload = personal_blocks_v2(
            &overlaid,
            overlaid.person("alice").unwrap(),
            &history_from(Some(&d), None, None),
            BOARD,
        );
        assert_v2_invariants(&payload);
        let sec = payload["blocks"][2]["text"]["text"].as_str().unwrap();
        let ctx = payload["blocks"][3]["elements"][0]["text"]
            .as_str()
            .unwrap();
        assert!(
            sec.contains("Self-review <https://github.com/dashpay/platform/pull/601|platform#601>"),
            "newer waiting-self-review verdict must win over stale flags: {sec}"
        );
        assert!(
            ctx.ends_with("Tick the Self-review checkbox on GitHub."),
            "{ctx}"
        );
    }

    #[test]
    fn missing_cur_raw_still_suppresses_overlay_invalidated_stack_recommendation() {
        use crate::overlay::{overlay, OpenList};

        let mut d = all_good(crate::testdata::fixture());
        d.generated_at = ts("2026-12-16T08:00:00Z");
        let template = d.prs.iter().find(|p| p.number == 3000).unwrap().clone();

        let mut l1 = sample_pr(&template, PLATFORM, 701);
        l1.author = Some("alice".into());
        l1.stage = Stage::Review;
        l1.stack = Some(Stack {
            number: 950,
            position: 1,
            size: 3,
            closed: 0,
        });
        let mut l2 = sample_pr(&template, PLATFORM, 702);
        l2.author = Some("alice".into());
        l2.stage = Stage::Mergeable;
        l2.engine_state = Some("ready-to-merge".into());
        l2.stack = Some(Stack {
            number: 950,
            position: 2,
            size: 3,
            closed: 0,
        });
        let mut l3 = sample_pr(&template, PLATFORM, 703);
        l3.author = Some("alice".into());
        l3.stage = Stage::Draft;
        l3.stack = Some(Stack {
            number: 950,
            position: 3,
            size: 3,
            closed: 0,
        });

        d.prs = vec![l1, l2, l3];
        let alice = d.people.iter_mut().find(|p| p.login == "alice").unwrap();
        alice.owes.clear();
        alice.authored = vec![
            format!("{PLATFORM}#701"),
            format!("{PLATFORM}#702"),
            format!("{PLATFORM}#703"),
        ];

        let base_view = build_view(&d, 1);
        // Open-list push hides layer 3, so overlay clears stack metadata on layers 1 & 2.
        let overlaid = overlay(
            &base_view,
            &[],
            &[OpenList {
                repo: PLATFORM.into(),
                read_at: d.generated_at + TimeDelta::minutes(5),
                numbers: HashSet::from([701, 702]),
            }],
            d.generated_at + TimeDelta::minutes(5),
        );
        assert!(overlaid
            .pr(&format!("{PLATFORM}#702"))
            .unwrap()
            .stack
            .is_none());

        // Even when cur_raw is missing (purged), layer 2 must not be recommended to merge
        // while layer 1 remains open.
        let payload = personal_blocks_v2(
            &overlaid,
            overlaid.person("alice").unwrap(),
            &PersonalHistory::default(),
            BOARD,
        );
        assert_v2_invariants(&payload);
        assert!(
            !payload["blocks"].to_string().contains("*Best next action*"),
            "layer 2 with overlay-stripped stack must not be suggested when cur_raw is absent: {payload}"
        );
    }

    #[test]
    fn oversized_alternate_approvers_list_keeps_table_and_pr_link_in_v2() {
        let mut d = all_good(crate::testdata::fixture());
        d.generated_at = ts("2026-12-16T08:00:00Z");
        let template = d.prs.iter().find(|p| p.number == 3000).unwrap().clone();
        let mut pr = sample_pr(&template, PLATFORM, 801);
        pr.stage = Stage::Review;
        pr.since = Some(ts("2026-12-15T18:00:00Z"));
        pr.since_basis = Some(SinceBasis::Engine);
        let others: Vec<String> = (0..80)
            .map(|i| format!("reviewer-{i:02}-{}", "a".repeat(27)))
            .collect();
        d.prs = vec![pr];
        let alice = d.people.iter_mut().find(|p| p.login == "alice").unwrap();
        alice.authored.clear();
        alice.owes = vec![Owed {
            pr: format!("{PLATFORM}#801"),
            areas: vec![AreaPart {
                area: "dpp".into(),
                others,
            }],
            rereview: false,
        }];

        let view = build_view(&d, 1);
        let person = view.person("alice").unwrap();
        let payload = personal_blocks_v2(&view, person, &history_from(Some(&d), None, None), BOARD);
        assert_v2_invariants(&payload);
        let blocks_json = payload["blocks"].to_string();
        assert!(blocks_json.contains("platform#801"), "{blocks_json}");
        assert!(blocks_json.contains("(+77 more)"), "{blocks_json}");
    }

    #[test]
    fn review_slot_footer_excludes_admitted_and_queued_closed_overlaps() {
        use pr_hygiene::dashboard::{refresh_review_slots, ClosedPr};

        let mut d = all_good(crate::testdata::fixture());
        d.generated_at = ts("2026-12-16T08:00:00Z");
        d.closed_since = Some(d.generated_at - TimeDelta::days(30));
        let template = d.prs.iter().find(|p| p.number == 3000).unwrap().clone();

        // Ensure tenderdash and dash exist as healthy repos in this fixture.
        for repo in ["dashpay/tenderdash", "dashpay/dash"] {
            if !d.repos.iter().any(|r| r.repo == repo) {
                d.repos.push(pr_hygiene::dashboard::RepoOut {
                    repo: repo.into(),
                    engine_state_available: true,
                    fetch_error: None,
                    stage_times_error: None,
                    slot_limit: 5,
                    closed_error: None,
                });
            }
        }

        let mut p501 = sample_pr(&template, PLATFORM, 501);
        p501.author = Some("alice".into());
        p501.stage = Stage::Review;
        p501.slot_occupied = Some(true);

        let mut p502 = sample_pr(&template, PLATFORM, 502);
        p502.author = Some("alice".into());
        p502.stage = Stage::Review;
        p502.slot_occupied = Some(true);

        let mut p503 = sample_pr(&template, PLATFORM, 503);
        p503.author = Some("alice".into());
        p503.stage = Stage::Queued;
        p503.slot_occupied = Some(false);

        let mut p504 = sample_pr(&template, PLATFORM, 504);
        p504.author = Some("alice".into());
        p504.stage = Stage::Review;
        p504.slot_occupied = None;

        let mut t601 = sample_pr(&template, "dashpay/tenderdash", 601);
        t601.author = Some("alice".into());
        t601.stage = Stage::Review;
        t601.slot_occupied = Some(true);

        let mut d701 = sample_pr(&template, "dashpay/dash", 701);
        d701.author = Some("alice".into());
        d701.stage = Stage::Review;
        d701.slot_occupied = Some(true);

        d.prs = vec![p501, p502, p503, p504, t601, d701];
        d.closed = vec![
            ClosedPr {
                key: format!("{PLATFORM}#501"),
                repo: PLATFORM.into(),
                number: 501,
                author: Some("alice".into()),
                author_id: Some(1),
                created_at: ts("2026-12-10T08:00:00Z"),
                ready_at: Some(ts("2026-12-10T08:00:00Z")),
                merged_at: Some(ts("2026-12-16T07:59:00Z")),
                closed_at: ts("2026-12-16T07:59:00Z"),
                reviews: vec![],
            },
            ClosedPr {
                key: format!("{PLATFORM}#503"),
                repo: PLATFORM.into(),
                number: 503,
                author: Some("alice".into()),
                author_id: Some(1),
                created_at: ts("2026-12-10T08:00:00Z"),
                ready_at: Some(ts("2026-12-10T08:00:00Z")),
                merged_at: None,
                closed_at: ts("2026-12-16T07:59:00Z"),
                reviews: vec![],
            },
            ClosedPr {
                key: format!("{PLATFORM}#504"),
                repo: PLATFORM.into(),
                number: 504,
                author: Some("alice".into()),
                author_id: Some(1),
                created_at: ts("2026-12-10T08:00:00Z"),
                ready_at: Some(ts("2026-12-10T08:00:00Z")),
                merged_at: None,
                closed_at: ts("2026-12-16T07:59:00Z"),
                reviews: vec![],
            },
            ClosedPr {
                key: "dashpay/tenderdash#601".into(),
                repo: "dashpay/tenderdash".into(),
                number: 601,
                author: Some("alice".into()),
                author_id: Some(1),
                created_at: ts("2026-12-10T08:00:00Z"),
                ready_at: Some(ts("2026-12-10T08:00:00Z")),
                merged_at: Some(ts("2026-12-16T07:59:00Z")),
                closed_at: ts("2026-12-16T07:59:00Z"),
                reviews: vec![],
            },
        ];
        let alice = d.people.iter_mut().find(|p| p.login == "alice").unwrap();
        alice.owes.clear();
        alice.authored = d.prs.iter().map(|p| p.key.clone()).collect();
        refresh_review_slots(&mut d.people, &d.prs);

        let view = build_view(&d, 1);
        let person = view.person("alice").unwrap();
        // Raw View.people keeps pre-exclusion counts for legacy endpoints.
        assert_eq!(person.review_slots[PLATFORM].occupied, 2);
        assert_eq!(person.review_slots[PLATFORM].queued, 1);
        assert!(!person.review_slots[PLATFORM].complete);
        assert_eq!(person.review_slots["dashpay/tenderdash"].occupied, 1);

        let payload = personal_blocks_v2(&view, person, &history_from(Some(&d), None, None), BOARD);
        assert_v2_invariants(&payload);
        let blocks_json = payload["blocks"].to_string();
        let text = payload["text"].as_str().unwrap();

        for rendered in [blocks_json.as_str(), text] {
            assert!(
                rendered.contains("dashpay/platform: 1 of 5 review slots occupied; 0 queued"),
                "platform slots must exclude merged #501, queued-closed #503, and incomplete-closed #504: {rendered}"
            );
            assert!(
                !rendered.contains("(observed; partial evidence)"),
                "closing the only slot_occupied:None PR must restore complete evidence: {rendered}"
            );
            assert!(
                !rendered.contains("dashpay/tenderdash:"),
                "repo whose only governed PR closed must be omitted from v2 slot footer: {rendered}"
            );
            assert!(
                rendered.contains("dashpay/dash: 1 of 5 review slots occupied; 0 queued"),
                "unaffected repo slot line must stay intact: {rendered}"
            );
        }
    }

    #[test]
    fn has_qualifying_work_reflects_closure_filtered_lists() {
        use pr_hygiene::dashboard::ClosedPr;

        let mut d = all_good(crate::testdata::fixture());
        d.generated_at = ts("2026-12-16T08:00:00Z");
        d.closed_since = Some(d.generated_at - TimeDelta::days(30));
        let template = d.prs.iter().find(|p| p.number == 3000).unwrap().clone();

        let mut closed_queued = sample_pr(&template, PLATFORM, 910);
        closed_queued.author = Some("alice".into());
        closed_queued.stage = Stage::Queued;
        closed_queued.slot_occupied = Some(false);

        let mut open_draft = sample_pr(&template, PLATFORM, 911);
        open_draft.author = Some("alice".into());
        open_draft.stage = Stage::Draft;

        d.prs = vec![closed_queued.clone(), open_draft.clone()];
        d.closed = vec![ClosedPr {
            key: closed_queued.key.clone(),
            repo: PLATFORM.into(),
            number: 910,
            author: Some("alice".into()),
            author_id: Some(1),
            created_at: ts("2026-12-10T08:00:00Z"),
            ready_at: Some(ts("2026-12-10T08:00:00Z")),
            merged_at: Some(ts("2026-12-16T07:59:00Z")),
            closed_at: ts("2026-12-16T07:59:00Z"),
            reviews: vec![],
        }];
        let alice = d.people.iter_mut().find(|p| p.login == "alice").unwrap();
        alice.owes.clear();
        alice.authored = vec![closed_queued.key.clone(), open_draft.key.clone()];

        let view = build_view(&d, 1);
        let person = view.person("alice").unwrap();
        let closed_only =
            personal_blocks_v2(&view, person, &history_from(Some(&d), None, None), BOARD);
        assert_v2_invariants(&closed_only);
        assert_eq!(
            closed_only["has_qualifying_work"],
            json!(false),
            "closing the only queued PR leaves zero qualifying work: {closed_only}"
        );

        // Positive control: an open queued PR keeps has_qualifying_work true.
        let mut open_queued = sample_pr(&template, PLATFORM, 912);
        open_queued.author = Some("alice".into());
        open_queued.stage = Stage::Queued;
        open_queued.slot_occupied = Some(false);
        d.prs.push(open_queued.clone());
        d.people
            .iter_mut()
            .find(|p| p.login == "alice")
            .unwrap()
            .authored
            .push(open_queued.key.clone());

        let view_pos = build_view(&d, 2);
        let person_pos = view_pos.person("alice").unwrap();
        let positive = personal_blocks_v2(
            &view_pos,
            person_pos,
            &history_from(Some(&d), None, None),
            BOARD,
        );
        assert_v2_invariants(&positive);
        assert_eq!(
            positive["has_qualifying_work"],
            json!(true),
            "open queued PR must report qualifying work: {positive}"
        );
    }
}
