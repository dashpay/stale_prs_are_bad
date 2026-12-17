//! What the API serves: every repository's latest good data, assembled into
//! one view when a snapshot is stored.
//!
//! A run that could not read a repository must not blank it. Each
//! repository's part of a snapshot — its PRs, and each person's part in it —
//! is kept as the last good data for that repository, and the view is put
//! together from those parts.
//!
//! People are recomputed by merging their per-repository parts rather than
//! by re-deriving them from the PRs. Every part of a person is keyed by
//! repository in the analyzer's output (an owed review and an authored PR by
//! their `owner/name#n` key; `wip` and `areas` by repository), so a part is
//! a filter and a merge is a union. Nothing the snapshot lacks is needed — no
//! engine reviewer list, no policies — and nothing of the engine's "your part"
//! rule is reimplemented here: when every repository is read, the merged
//! people equal the analyzer's own. A failed repository's owed reviews,
//! authored PRs, open-slot counts and areas all come from the same snapshot
//! as its PRs, so they agree with each other.

use chrono::{DateTime, TimeDelta, Utc};
use pr_hygiene::dashboard::{Dashboard, Kind, PersonOut, PrOut, RepoOut, Role, StageOut};
use serde::{Deserialize, Serialize};
use std::collections::btree_map::Entry;
use std::collections::{BTreeMap, HashMap, HashSet};

/// Retention window for repository-scoped closure and open-activity evidence
/// held for PR keys absent from `RepoData.prs` (matches the 30-day analyzer
/// `closed_since` and `store::RAW_RETENTION` horizon).
pub const RECENT_EVIDENCE_RETENTION: TimeDelta = TimeDelta::days(30);

/// A repository counts as read only when both its PRs and the engine's
/// verdicts were: without either, its stages are unknown.
pub fn is_good(r: &RepoOut) -> bool {
    r.fetch_error.is_none() && r.engine_state_available
}

fn is_false(v: &bool) -> bool {
    !*v
}

/// One repository's part of a snapshot.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct RepoData {
    pub status: RepoOut,
    pub prs: Vec<PrOut>,
    /// Each person's part in this repository only.
    pub people: Vec<PersonOut>,
    /// True once closure evidence has been reconciled by the current store
    /// writer, distinguishing a reconciled empty `closed_overlap` from a
    /// pre-upgrade row that predates closure tracking.
    #[serde(default, skip_serializing_if = "is_false")]
    pub closures_reconciled: bool,
    /// Keys in `prs` known to be closed when this repository part was captured
    /// or while retained across stale snapshots, until superseded by a fresh
    /// GitHub open observation or the PR's disappearance from `prs`.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub closed_overlap: Vec<String>,
    /// Subset of `closed_overlap` confirmed merged (`merged_at.is_some()`).
    /// Because GitHub merges cannot reopen, these stay excluded for as long as
    /// the key still appears in `prs`.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub merged_overlap: Vec<String>,
    /// Newest unmerged `closed_at` timestamp observed per key in
    /// `closed_overlap` (excluding confirmed merges). Used so only a strictly
    /// newer GitHub open observation (`open_activity_at(pr) > closed_at`) can
    /// clear an unmerged closure.
    #[serde(default, skip_serializing_if = "BTreeMap::is_empty")]
    pub closed_overlap_at: BTreeMap<String, DateTime<Utc>>,
    /// Newest GitHub-open activity timestamp observed for keys in `prs` when
    /// strictly newer than the retained `PrOut` itself, or for keys observed
    /// open in partial snapshots before entering `prs` (bounded by
    /// `RECENT_EVIDENCE_RETENTION`), so older unmerged closures cannot override
    /// an accepted reopen.
    #[serde(default, skip_serializing_if = "BTreeMap::is_empty")]
    pub open_observed_at: BTreeMap<String, DateTime<Utc>>,
    /// Bounded repository-scoped closure evidence (merged or unmerged) observed
    /// for keys absent from `prs` (including during empty-PR or partial
    /// ingests and pre-upgrade recovery), pruned past
    /// `RECENT_EVIDENCE_RETENTION` so overlapping healthy/partial refreshes
    /// cannot re-expose recently closed or merged PRs.
    #[serde(default, skip_serializing_if = "BTreeMap::is_empty")]
    pub recent_closures: BTreeMap<String, RecordedClosure>,
}

/// Persisted closure evidence for one PR key absent from `RepoData.prs`.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct RecordedClosure {
    /// True when `merged_at.is_some()` (irreversible on GitHub).
    #[serde(default, skip_serializing_if = "is_false")]
    pub merged: bool,
    /// Newest `closed_at` timestamp observed for this PR.
    pub closed_at: DateTime<Utc>,
}

/// Closure evidence extracted from a snapshot's `closed` list for one PR.
#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
pub struct ClosureEvidence {
    pub key: String,
    #[serde(default)]
    pub merged_at: Option<DateTime<Utc>>,
    pub closed_at: DateTime<Utc>,
}

/// True when `pr` was observed open in GitHub's open-PR fetch rather than
/// synthesized solely from a review-engine export.
pub fn github_open_observed(pr: &PrOut) -> bool {
    pr.tracked
        || pr.created_at.is_some()
        || pr.updated_at.is_some()
        || pr.milestone.is_some()
        || pr.priority.is_some()
        || pr.author_id.is_some()
}

/// Newest GitHub activity timestamp carried on an open `PrOut`, if any.
pub fn open_activity_at(pr: &PrOut) -> Option<DateTime<Utc>> {
    pr.updated_at
        .into_iter()
        .chain(pr.created_at)
        .chain(pr.reviews.iter().map(|r| r.at))
        .max()
}

/// Newest GitHub activity timestamp known for an open `PrOut`, combining the
/// row's own GitHub fields with any newer partial-snapshot open observation.
pub fn effective_open_activity_at(
    pr: &PrOut,
    observed_open: Option<DateTime<Utc>>,
) -> Option<DateTime<Utc>> {
    open_activity_at(pr).into_iter().chain(observed_open).max()
}

/// Whether a closed-PR observation (`merged_at`, `closed_at`) supersedes `pr`,
/// accounting for an optional newer partial-snapshot `observed_open` timestamp.
///
/// A merge is irreversible on GitHub and always supersedes an open row. An
/// unmerged closure does not supersede a GitHub-observed open row (or a row
/// with a newer GitHub-open observation) whose recorded GitHub activity is
/// strictly newer than `closed_at` (confirmed reopen). An engine-only row with
/// no GitHub-open observation is superseded by any closure.
pub fn closure_supersedes_open_at(
    pr: &PrOut,
    observed_open: Option<DateTime<Utc>>,
    merged_at: Option<DateTime<Utc>>,
    closed_at: DateTime<Utc>,
) -> bool {
    if merged_at.is_some() || (!github_open_observed(pr) && observed_open.is_none()) {
        return true;
    }
    !effective_open_activity_at(pr, observed_open).is_some_and(|open_at| open_at > closed_at)
}

/// Whether a closed-PR observation (`merged_at`, `closed_at`) supersedes `pr`.
pub fn closure_supersedes_open(
    pr: &PrOut,
    merged_at: Option<DateTime<Utc>>,
    closed_at: DateTime<Utc>,
) -> bool {
    closure_supersedes_open_at(pr, None, merged_at, closed_at)
}

fn index_closures<'a>(
    closed: impl IntoIterator<Item = (&'a str, Option<DateTime<Utc>>, DateTime<Utc>)>,
) -> HashMap<&'a str, (Option<DateTime<Utc>>, DateTime<Utc>)> {
    let mut by_key: HashMap<&'a str, (Option<DateTime<Utc>>, DateTime<Utc>)> = HashMap::new();
    for (key, merged_at, closed_at) in closed {
        by_key
            .entry(key)
            .and_modify(|(prev_merged, prev_closed)| {
                if prev_merged.is_none() {
                    *prev_merged = merged_at;
                }
                if closed_at > *prev_closed {
                    *prev_closed = closed_at;
                }
            })
            .or_insert((merged_at, closed_at));
    }
    by_key
}

fn upsert_recent_closure(
    map: &mut BTreeMap<String, RecordedClosure>,
    key: String,
    merged: bool,
    closed_at: DateTime<Utc>,
) {
    map.entry(key)
        .and_modify(|prev| {
            prev.merged |= merged;
            if closed_at > prev.closed_at {
                prev.closed_at = closed_at;
            }
        })
        .or_insert(RecordedClosure { merged, closed_at });
}

fn merge_closures_into<'a>(
    data: &mut RepoData,
    closed: impl IntoIterator<Item = (&'a str, Option<DateTime<Utc>>, DateTime<Utc>)>,
    as_of: DateTime<Utc>,
) -> bool {
    let cutoff = as_of - RECENT_EVIDENCE_RETENTION;
    let repo = data.status.repo.as_str();
    let by_key = index_closures(closed);
    let pr_keys: HashSet<&str> = data.prs.iter().map(|p| p.key.as_str()).collect();
    let mut next_closed = data.closed_overlap.clone();
    let mut next_merged = data.merged_overlap.clone();
    let mut next_closed_at = data.closed_overlap_at.clone();
    let mut next_recent = data.recent_closures.clone();
    for pr in &data.prs {
        if let Some(&(merged_at, closed_at)) = by_key.get(pr.key.as_str()) {
            let observed_open = data.open_observed_at.get(&pr.key).copied();
            if closure_supersedes_open_at(pr, observed_open, merged_at, closed_at) {
                next_closed.push(pr.key.clone());
                if merged_at.is_some() {
                    next_merged.push(pr.key.clone());
                    next_closed_at.remove(&pr.key);
                } else if !next_merged.contains(&pr.key) {
                    next_closed_at
                        .entry(pr.key.clone())
                        .and_modify(|prev| {
                            if closed_at > *prev {
                                *prev = closed_at;
                            }
                        })
                        .or_insert(closed_at);
                }
            }
        }
    }
    for (key, &(merged_at, closed_at)) in &by_key {
        if repo_of(key) != repo || pr_keys.contains(key) || closed_at < cutoff {
            continue;
        }
        let merged = merged_at.is_some();
        if !merged
            && data
                .open_observed_at
                .get(*key)
                .is_some_and(|&open_at| open_at > closed_at)
        {
            continue;
        }
        upsert_recent_closure(&mut next_recent, (*key).to_string(), merged, closed_at);
    }
    next_recent.retain(|k, rc| {
        repo_of(k) == repo && !pr_keys.contains(k.as_str()) && rc.closed_at >= cutoff
    });
    next_closed.sort();
    next_closed.dedup();
    next_merged.sort();
    next_merged.dedup();
    if next_closed == data.closed_overlap
        && next_merged == data.merged_overlap
        && next_closed_at == data.closed_overlap_at
        && next_recent == data.recent_closures
    {
        return false;
    }
    data.closed_overlap = next_closed;
    data.merged_overlap = next_merged;
    data.closed_overlap_at = next_closed_at;
    data.recent_closures = next_recent;
    true
}

/// The repository named by a PR key, `owner/name#n`.
pub fn repo_of(key: &str) -> &str {
    key.rsplit_once('#').map_or(key, |(repo, _)| repo)
}

pub fn repo_part(d: &Dashboard, status: &RepoOut) -> RepoData {
    let repo = status.repo.as_str();
    let prs: Vec<PrOut> = d.prs.iter().filter(|p| p.repo == repo).cloned().collect();
    let mut data = RepoData {
        status: status.clone(),
        prs,
        people: d
            .people
            .iter()
            .filter_map(|p| person_part(p, repo))
            .collect(),
        closures_reconciled: true,
        closed_overlap: vec![],
        merged_overlap: vec![],
        closed_overlap_at: BTreeMap::new(),
        open_observed_at: BTreeMap::new(),
        recent_closures: BTreeMap::new(),
    };
    record_closed_overlap(&mut data, d);
    data
}

/// Reconcile retained `data` against an incoming snapshot `d` without
/// replacing `data`'s last-good PR/person payloads or advancing `good_at`:
/// 1. When `d` fetched GitHub open PRs for this repository (`fetch_error.is_none()`),
///    record any strictly newer GitHub-open activity for both retained PRs and
///    absent repository PRs (bounded by `RECENT_EVIDENCE_RETENTION`) in
///    `data.open_observed_at` (even when no closure exists to clear).
/// 2. Apply any closures in `d.closed` for this repository against both
///    `data.prs` and `data.recent_closures` under `closure_supersedes_open_at`.
/// 3. Clear any unmerged closure in `data.closed_overlap` or
///    `data.recent_closures` superseded by newer GitHub-open activity (never
///    clearing confirmed merges), and prune expired absent-key evidence.
///
/// Returns `true` when `data` changed.
pub fn record_closed_overlap(data: &mut RepoData, d: &Dashboard) -> bool {
    let mut changed = !data.closures_reconciled;
    data.closures_reconciled = true;

    let cutoff = d.generated_at - RECENT_EVIDENCE_RETENTION;
    let repo = data.status.repo.as_str();
    let open_fetched = d
        .repos
        .iter()
        .find(|r| r.repo == repo)
        .is_some_and(|r| r.fetch_error.is_none());
    let retained_by_key: HashMap<&str, &PrOut> =
        data.prs.iter().map(|p| (p.key.as_str(), p)).collect();
    if open_fetched {
        for pr in d.prs.iter().filter(|p| p.repo == repo) {
            if !github_open_observed(pr) {
                continue;
            }
            let Some(incoming_open) = open_activity_at(pr) else {
                continue;
            };
            if let Some(&retained) = retained_by_key.get(pr.key.as_str()) {
                let current_open = effective_open_activity_at(
                    retained,
                    data.open_observed_at.get(&pr.key).copied(),
                );
                if current_open.is_none_or(|cur| incoming_open > cur) {
                    data.open_observed_at.insert(pr.key.clone(), incoming_open);
                    changed = true;
                }
            } else if incoming_open >= cutoff
                && data
                    .open_observed_at
                    .get(&pr.key)
                    .is_none_or(|&cur| incoming_open > cur)
            {
                data.open_observed_at.insert(pr.key.clone(), incoming_open);
                changed = true;
            }
        }
    }

    changed |= merge_closures_into(
        data,
        d.closed
            .iter()
            .map(|c| (c.key.as_str(), c.merged_at, c.closed_at)),
        d.generated_at,
    );

    if open_fetched && (!data.closed_overlap_at.is_empty() || !data.recent_closures.is_empty()) {
        let closed_in_d = index_closures(
            d.closed
                .iter()
                .map(|c| (c.key.as_str(), c.merged_at, c.closed_at)),
        );
        if !data.closed_overlap_at.is_empty() {
            let merged: HashSet<&str> = data.merged_overlap.iter().map(String::as_str).collect();
            let mut cleared: HashSet<String> = HashSet::new();
            for pr in &data.prs {
                if merged.contains(pr.key.as_str()) {
                    continue;
                }
                let Some(&prev_closed_at) = data.closed_overlap_at.get(&pr.key) else {
                    continue;
                };
                let observed_open = data.open_observed_at.get(&pr.key).copied();
                let superseded_by_d = closed_in_d
                    .get(pr.key.as_str())
                    .is_some_and(|&(m, c)| closure_supersedes_open_at(pr, observed_open, m, c));
                if !superseded_by_d
                    && !closure_supersedes_open_at(pr, observed_open, None, prev_closed_at)
                {
                    cleared.insert(pr.key.clone());
                }
            }
            if !cleared.is_empty() {
                data.closed_overlap.retain(|k| !cleared.contains(k));
                for k in &cleared {
                    data.closed_overlap_at.remove(k);
                }
                changed = true;
            }
        }
        if !data.recent_closures.is_empty() {
            let before = data.recent_closures.len();
            data.recent_closures.retain(|k, rc| {
                if rc.merged {
                    return true;
                }
                let Some(&open_at) = data.open_observed_at.get(k) else {
                    return true;
                };
                let superseded_by_d = closed_in_d
                    .get(k.as_str())
                    .is_some_and(|&(m, c)| m.is_some() || !(open_at > c));
                superseded_by_d || !(open_at > rc.closed_at)
            });
            if data.recent_closures.len() != before {
                changed = true;
            }
        }
    }

    let pr_keys: HashSet<String> = data.prs.iter().map(|p| p.key.clone()).collect();
    let repo_name = data.status.repo.clone();
    let before_open = data.open_observed_at.len();
    data.open_observed_at.retain(|k, &mut at| {
        pr_keys.contains(k)
            || (repo_of(k) == repo_name
                && at >= cutoff
                && !data.recent_closures.get(k).is_some_and(|rc| rc.merged))
    });
    if data.open_observed_at.len() != before_open {
        changed = true;
    }
    changed
}

/// Record closure evidence parsed from a retained raw snapshot into `data`
/// (both matching `data.prs` and bounded unmatched `data.recent_closures` for
/// `data.status.repo`) and mark `data.closures_reconciled = true`. Returns
/// `true` when `data` changed.
pub fn record_closure_evidence(
    data: &mut RepoData,
    closed: &[ClosureEvidence],
    as_of: DateTime<Utc>,
) -> bool {
    let mut changed = !data.closures_reconciled;
    data.closures_reconciled = true;
    changed |= merge_closures_into(
        data,
        closed
            .iter()
            .map(|c| (c.key.as_str(), c.merged_at, c.closed_at)),
        as_of,
    );
    changed
}

/// Carry previously known closure and open-activity evidence forward onto a
/// refreshed `RepoData` when the replacement row cannot refute it: confirmed
/// merges are irreversible, engine-only rows (not observed open by GitHub)
/// never clear a known closure, an unmerged closure with a recorded `closed_at`
/// stays excluded until superseded by a strictly newer GitHub open observation,
/// any strictly newer confirmed GitHub open activity from `prev.open_observed_at`
/// or active `prev.prs` is applied before reconciling the replacement's closures,
/// and bounded unmatched closures/open observations for absent keys survive
/// across healthy and failed refreshes until `RECENT_EVIDENCE_RETENTION`.
pub fn carry_forward_closed_overlap(data: &mut RepoData, prev: &RepoData, as_of: DateTime<Utc>) {
    if prev.prs.is_empty()
        && prev.closed_overlap.is_empty()
        && prev.merged_overlap.is_empty()
        && prev.recent_closures.is_empty()
        && prev.open_observed_at.is_empty()
    {
        return;
    }
    let cutoff = as_of - RECENT_EVIDENCE_RETENTION;
    let repo = data.status.repo.as_str();
    let prev_closed_in_prs: HashSet<&str> =
        prev.closed_overlap.iter().map(String::as_str).collect();
    let prev_merged: HashSet<&str> = prev
        .merged_overlap
        .iter()
        .map(String::as_str)
        .chain(
            prev.recent_closures
                .iter()
                .filter(|(k, rc)| rc.merged && repo_of(k) == repo)
                .map(|(k, _)| k.as_str()),
        )
        .collect();
    let mut prev_unmerged_at: HashMap<&str, DateTime<Utc>> = prev
        .closed_overlap_at
        .iter()
        .map(|(k, &at)| (k.as_str(), at))
        .collect();
    for (k, rc) in &prev.recent_closures {
        if !rc.merged && repo_of(k) == repo {
            prev_unmerged_at
                .entry(k.as_str())
                .and_modify(|cur| {
                    if rc.closed_at > *cur {
                        *cur = rc.closed_at;
                    }
                })
                .or_insert(rc.closed_at);
        }
    }
    let prev_closed_keys: HashSet<&str> = prev_closed_in_prs
        .iter()
        .copied()
        .chain(
            prev.recent_closures
                .keys()
                .filter(|k| repo_of(k) == repo)
                .map(String::as_str),
        )
        .collect();
    let mut prev_open_by_key: HashMap<&str, DateTime<Utc>> = prev
        .open_observed_at
        .iter()
        .filter(|(k, _)| repo_of(k) == repo)
        .map(|(k, &at)| (k.as_str(), at))
        .collect();
    for prev_pr in &prev.prs {
        if github_open_observed(prev_pr)
            && !prev_closed_in_prs.contains(prev_pr.key.as_str())
            && !prev_merged.contains(prev_pr.key.as_str())
        {
            if let Some(at) = open_activity_at(prev_pr) {
                prev_open_by_key
                    .entry(prev_pr.key.as_str())
                    .and_modify(|cur| {
                        if at > *cur {
                            *cur = at;
                        }
                    })
                    .or_insert(at);
            }
        }
    }
    let data_pr_keys: HashSet<String> = data.prs.iter().map(|p| p.key.clone()).collect();
    for pr in &data.prs {
        if let Some(&po) = prev_open_by_key.get(pr.key.as_str()) {
            let cur_open =
                effective_open_activity_at(pr, data.open_observed_at.get(&pr.key).copied());
            if cur_open.is_none_or(|cur| po > cur) {
                data.open_observed_at.insert(pr.key.clone(), po);
            }
        }
        let observed_open = data.open_observed_at.get(&pr.key).copied();
        if !data.merged_overlap.contains(&pr.key) {
            if let Some(&new_closed_at) = data.closed_overlap_at.get(&pr.key) {
                if !closure_supersedes_open_at(pr, observed_open, None, new_closed_at) {
                    data.closed_overlap.retain(|k| k != &pr.key);
                    data.closed_overlap_at.remove(&pr.key);
                }
            }
        }
        if prev_merged.contains(pr.key.as_str()) {
            data.closed_overlap.push(pr.key.clone());
            data.merged_overlap.push(pr.key.clone());
            data.closed_overlap_at.remove(&pr.key);
        } else if prev_closed_keys.contains(pr.key.as_str()) {
            let keep = if !github_open_observed(pr) && observed_open.is_none() {
                true
            } else if let Some(&prev_closed_at) = prev_unmerged_at.get(pr.key.as_str()) {
                closure_supersedes_open_at(pr, observed_open, None, prev_closed_at)
            } else {
                false
            };
            if keep {
                data.closed_overlap.push(pr.key.clone());
                if !data.merged_overlap.contains(&pr.key) {
                    if let Some(&prev_closed_at) = prev_unmerged_at.get(pr.key.as_str()) {
                        data.closed_overlap_at
                            .entry(pr.key.clone())
                            .and_modify(|t| {
                                if prev_closed_at > *t {
                                    *t = prev_closed_at;
                                }
                            })
                            .or_insert(prev_closed_at);
                    }
                }
            }
        }
        data.recent_closures.remove(&pr.key);
    }

    // Carry forward bounded open observations for absent keys (from partial
    // snapshots) before reconciling unmatched closures.
    for (k, &at) in &prev.open_observed_at {
        if repo_of(k) != repo || data_pr_keys.contains(k) || at < cutoff {
            continue;
        }
        if prev_merged.contains(k.as_str())
            || data.recent_closures.get(k).is_some_and(|rc| rc.merged)
        {
            continue;
        }
        data.open_observed_at
            .entry(k.clone())
            .and_modify(|cur| {
                if at > *cur {
                    *cur = at;
                }
            })
            .or_insert(at);
    }

    // Reconcile incoming unmatched unmerged closures against prior open activity.
    let mut superseded_recent: Vec<(String, DateTime<Utc>)> = Vec::new();
    data.recent_closures.retain(|k, rc| {
        if rc.merged {
            return true;
        }
        if let Some(&po) = prev_open_by_key.get(k.as_str()) {
            if po > rc.closed_at {
                superseded_recent.push((k.clone(), po));
                return false;
            }
        }
        true
    });
    for (k, po) in superseded_recent {
        if po >= cutoff && !data_pr_keys.contains(&k) {
            data.open_observed_at
                .entry(k)
                .and_modify(|cur| {
                    if po > *cur {
                        *cur = po;
                    }
                })
                .or_insert(po);
        }
    }

    // Carry forward bounded unmatched closures from `prev.recent_closures`.
    for (k, rc) in &prev.recent_closures {
        if repo_of(k) != repo || data_pr_keys.contains(k) || rc.closed_at < cutoff {
            continue;
        }
        if rc.merged {
            upsert_recent_closure(&mut data.recent_closures, k.clone(), true, rc.closed_at);
            data.open_observed_at.remove(k);
        } else {
            let newer_open = data
                .open_observed_at
                .get(k)
                .copied()
                .into_iter()
                .chain(prev_open_by_key.get(k.as_str()).copied())
                .max();
            if !newer_open.is_some_and(|open_at| open_at > rc.closed_at) {
                upsert_recent_closure(&mut data.recent_closures, k.clone(), false, rc.closed_at);
            }
        }
    }

    data.recent_closures
        .retain(|k, rc| repo_of(k) == repo && !data_pr_keys.contains(k) && rc.closed_at >= cutoff);
    data.open_observed_at.retain(|k, &mut at| {
        data_pr_keys.contains(k)
            || (repo_of(k) == repo
                && at >= cutoff
                && !data.recent_closures.get(k).is_some_and(|rc| rc.merged))
    });
    data.closed_overlap.sort();
    data.closed_overlap.dedup();
    data.merged_overlap.sort();
    data.merged_overlap.dedup();
}

fn person_part(p: &PersonOut, repo: &str) -> Option<PersonOut> {
    let part = PersonOut {
        login: p.login.clone(),
        kind: p.kind,
        roles: p.roles.clone(),
        owes: p
            .owes
            .iter()
            .filter(|o| repo_of(&o.pr) == repo)
            .cloned()
            .collect(),
        authored: p
            .authored
            .iter()
            .filter(|k| repo_of(k) == repo)
            .cloned()
            .collect(),
        wip: p
            .wip
            .get(repo)
            .map(|n| (repo.to_string(), *n))
            .into_iter()
            .collect(),
        areas: p
            .areas
            .get(repo)
            .map(|a| (repo.to_string(), a.clone()))
            .into_iter()
            .collect(),
        review_slots: p
            .review_slots
            .get(repo)
            .map(|s| (repo.to_string(), s.clone()))
            .into_iter()
            .collect(),
    };
    let empty = part.owes.is_empty()
        && part.authored.is_empty()
        && part.wip.is_empty()
        && part.review_slots.is_empty()
        && part.areas.is_empty();
    (!empty).then_some(part)
}

/// People over the kept parts. Who is a bot, and how a login is spelled,
/// come from the latest snapshot when it knows the person: it reflects the
/// current policies. `author-bot` follows from the merged authored PRs.
pub fn merge_people(
    latest: &[PersonOut],
    parts: impl IntoIterator<Item = PersonOut>,
) -> Vec<PersonOut> {
    let mut by_login: BTreeMap<String, PersonOut> = BTreeMap::new();
    for part in parts {
        match by_login.entry(part.login.to_ascii_lowercase()) {
            Entry::Vacant(e) => {
                e.insert(part);
            }
            Entry::Occupied(mut e) => {
                let p = e.get_mut();
                p.owes.extend(part.owes);
                p.authored.extend(part.authored);
                p.wip.extend(part.wip);
                p.review_slots.extend(part.review_slots);
                p.areas.extend(part.areas);
                for role in part.roles {
                    if !p.roles.contains(&role) {
                        p.roles.push(role);
                    }
                }
            }
        }
    }
    let latest: HashMap<String, &PersonOut> = latest
        .iter()
        .map(|p| (p.login.to_ascii_lowercase(), p))
        .collect();
    let mut out: Vec<PersonOut> = by_login
        .into_iter()
        .map(|(key, mut p)| {
            if let Some(now) = latest.get(&key) {
                p.login.clone_from(&now.login);
                p.kind = now.kind;
            }
            // A review bot is one by its login, which every part shares.
            let review_bot = p.roles.contains(&Role::ReviewBot);
            p.roles.clear();
            if p.kind == Kind::Bot {
                if !p.authored.is_empty() {
                    p.roles.push(Role::AuthorBot);
                }
                if review_bot {
                    p.roles.push(Role::ReviewBot);
                }
            }
            p.owes.sort_by(|a, b| a.pr.cmp(&b.pr));
            p.authored.sort();
            p
        })
        .collect();
    out.sort_by_key(|p| p.login.to_ascii_lowercase());
    out
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum Mode {
    /// The verdicts shown are the engine's, as it posted them on each PR;
    /// this service writes nothing to GitHub.
    Shadow,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct RepoView {
    pub repo: String,
    pub mode: Mode,
    /// The latest run could not read this repository: what is shown is its
    /// last good data, from `data_as_of`.
    pub stale: bool,
    /// When the data shown was generated; `null` when it never was.
    pub data_as_of: Option<DateTime<Utc>>,
    /// When the latest run, good or not, was generated.
    pub checked_at: DateTime<Utc>,
    /// Why the latest run could not read the PRs.
    pub fetch_error: Option<String>,
    /// Whether the latest run had the engine's verdicts.
    pub engine_state_available: bool,
    /// Why some stage entry times in the data shown could not be read.
    pub stage_times_error: Option<String>,
    pub slot_limit: u32,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct View {
    /// The id of the snapshot this view was assembled at.
    pub version: i64,
    pub generated_at: DateTime<Utc>,
    pub received_at: DateTime<Utc>,
    pub commit: Option<String>,
    pub idle_days: i64,
    pub stages: Vec<StageOut>,
    pub repos: Vec<RepoView>,
    pub prs: Vec<PrOut>,
    pub people: Vec<PersonOut>,
    /// True once `closed_overlap` was reconciled by `view::assemble`, so
    /// readers do not re-apply pre-upgrade raw-snapshot closure recovery over
    /// an already-reconciled view (e.g. after a partial reopen cleared the
    /// last unmerged closure).
    #[serde(default, skip_serializing_if = "is_false")]
    pub closures_reconciled: bool,
    /// Keys in `prs` excluded under the closure-vs-open precedence rule from
    /// `d.closed`, retained stale-repository overlap, or carried-forward
    /// healthy-repository overlap when this view was assembled, persisted so
    /// v2 exclusion survives raw-snapshot retention purges.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub closed_overlap: Vec<String>,
    /// Effective `closed_overlap` recorded at ingest time for recent snapshots
    /// (keyed by snapshot id, pruned to the recent morning comparison window),
    /// so `Change` compares against the prior morning's exact effective
    /// exclusions rather than raw unmerged `closed` entries.
    #[serde(default, skip_serializing_if = "BTreeMap::is_empty")]
    pub snapshot_closed_overlap: BTreeMap<i64, Vec<String>>,
    /// PR keys whose stack metadata was cleared by an `open_lists` overlay push.
    #[serde(skip)]
    pub stack_invalidated: HashSet<String>,
    /// PR keys whose verdict was updated by a newer pushed verdict in `overlay`.
    #[serde(skip)]
    pub verdict_overlaid: HashSet<String>,
}

impl View {
    pub fn stale_repos(&self) -> Vec<&str> {
        self.repos
            .iter()
            .filter(|r| r.stale)
            .map(|r| r.repo.as_str())
            .collect()
    }

    pub fn person(&self, login: &str) -> Option<&PersonOut> {
        self.people
            .iter()
            .find(|p| p.login.eq_ignore_ascii_case(login))
    }

    pub fn pr(&self, key: &str) -> Option<&PrOut> {
        self.prs.iter().find(|p| p.key == key)
    }

    pub fn repo(&self, repo: &str) -> Option<&RepoView> {
        self.repos.iter().find(|r| r.repo == repo)
    }
}

/// The last good data kept for one repository.
#[derive(Debug, Clone)]
pub struct Kept {
    pub good_at: DateTime<Utc>,
    pub data: RepoData,
}

/// The view as of snapshot `d`: its repositories, each shown from `kept`.
pub fn assemble(
    d: &Dashboard,
    version: i64,
    received_at: DateTime<Utc>,
    kept: &HashMap<String, Kept>,
) -> View {
    let mut prs = vec![];
    let mut parts = vec![];
    let mut repos = vec![];
    let mut retained_closed: HashSet<&str> = HashSet::new();
    let mut observed_open_by_key: HashMap<&str, DateTime<Utc>> = HashMap::new();
    for status in &d.repos {
        let shown = kept.get(&status.repo);
        repos.push(RepoView {
            repo: status.repo.clone(),
            mode: Mode::Shadow,
            stale: !is_good(status),
            data_as_of: shown.map(|k| k.good_at),
            checked_at: d.generated_at,
            fetch_error: status.fetch_error.clone(),
            engine_state_available: status.engine_state_available,
            stage_times_error: shown.and_then(|k| k.data.status.stage_times_error.clone()),
            slot_limit: status.slot_limit,
        });
        if let Some(k) = shown {
            prs.extend(k.data.prs.iter().cloned().map(|mut p| {
                if !is_good(status) {
                    p.stack = None;
                }
                p
            }));
            parts.extend(k.data.people.iter().cloned());
            retained_closed.extend(
                k.data
                    .closed_overlap
                    .iter()
                    .chain(k.data.merged_overlap.iter())
                    .filter(|key| repo_of(key) == status.repo)
                    .map(String::as_str),
            );
            for (key, &at) in &k.data.open_observed_at {
                if repo_of(key) == status.repo {
                    observed_open_by_key
                        .entry(key.as_str())
                        .and_modify(|cur| {
                            if at > *cur {
                                *cur = at;
                            }
                        })
                        .or_insert(at);
                }
            }
        }
    }
    prs.sort_by(|a, b| a.repo.cmp(&b.repo).then(a.number.cmp(&b.number)));
    let closed_in_snapshot = index_closures(
        d.closed
            .iter()
            .map(|c| (c.key.as_str(), c.merged_at, c.closed_at)),
    );
    let mut closed_overlap: Vec<String> = prs
        .iter()
        .filter(|p| {
            retained_closed.contains(p.key.as_str())
                || closed_in_snapshot
                    .get(p.key.as_str())
                    .is_some_and(|&(merged_at, closed_at)| {
                        closure_supersedes_open_at(
                            p,
                            observed_open_by_key.get(p.key.as_str()).copied(),
                            merged_at,
                            closed_at,
                        )
                    })
        })
        .map(|p| p.key.clone())
        .collect();
    closed_overlap.dedup();
    View {
        version,
        generated_at: d.generated_at,
        received_at,
        commit: d.commit.clone(),
        idle_days: d.idle_days,
        stages: d.stages.clone(),
        repos,
        prs,
        people: merge_people(&d.people, parts),
        closures_reconciled: true,
        closed_overlap,
        snapshot_closed_overlap: BTreeMap::new(),
        stack_invalidated: HashSet::new(),
        verdict_overlaid: HashSet::new(),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::testdata::fixture;

    fn all_good(mut d: Dashboard) -> Dashboard {
        for r in &mut d.repos {
            r.engine_state_available = true;
            r.fetch_error = None;
        }
        d
    }

    fn kept_from(d: &Dashboard) -> HashMap<String, Kept> {
        d.repos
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
            .collect()
    }

    /// The merge must not be a second opinion: with every repository read,
    /// the people and PRs served are exactly the analyzer's.
    #[test]
    fn with_every_repository_read_the_view_is_the_analyzers_own() {
        let mut d = all_good(fixture());
        for person in &mut d.people {
            for repo in person.areas.keys().chain(person.wip.keys()) {
                person.review_slots.insert(
                    repo.clone(),
                    pr_hygiene::dashboard::ReviewSlots {
                        occupied: 1,
                        queued: 2,
                        complete: true,
                    },
                );
            }
        }
        let view = assemble(&d, 1, d.generated_at, &kept_from(&d));
        assert_eq!(view.people, d.people);
        assert_eq!(view.prs, d.prs);
        assert!(view.stale_repos().is_empty());
    }

    #[test]
    fn a_persons_part_is_only_what_lives_in_that_repository() {
        let d = all_good(fixture());
        let someone = d
            .people
            .iter()
            .find(|p| p.areas.len() > 1 || p.authored.len() > 1)
            .expect("the fixture has someone in more than one place");
        for r in &d.repos {
            if let Some(part) = person_part(someone, &r.repo) {
                assert!(part.owes.iter().all(|o| repo_of(&o.pr) == r.repo));
                assert!(part.authored.iter().all(|k| repo_of(k) == r.repo));
                assert!(part
                    .wip
                    .keys()
                    .chain(part.areas.keys())
                    .all(|k| *k == r.repo));
            }
        }
    }

    #[test]
    fn a_bot_is_an_author_bot_only_while_it_holds_a_pr() {
        let bot = |authored: Vec<&str>| PersonOut {
            login: "thepastaclaw".into(),
            kind: Kind::Bot,
            roles: vec![Role::AuthorBot, Role::ReviewBot],
            owes: vec![],
            authored: authored.into_iter().map(String::from).collect(),
            wip: BTreeMap::new(),
            review_slots: BTreeMap::new(),
            areas: BTreeMap::new(),
        };
        let merged = merge_people(&[], vec![bot(vec![])]);
        assert_eq!(merged[0].roles, vec![Role::ReviewBot]);
        let merged = merge_people(&[], vec![bot(vec!["dashpay/platform#1"])]);
        assert_eq!(merged[0].roles, vec![Role::AuthorBot, Role::ReviewBot]);
    }

    #[test]
    fn repo_data_closed_overlap_is_serde_compatible_and_retained_only_while_stale() {
        use pr_hygiene::dashboard::ClosedPr;

        let mut d = all_good(fixture());
        let first_pr = d.prs[0].clone();
        let repo = first_pr.repo.clone();
        let status = d.repos.iter().find(|r| r.repo == repo).unwrap().clone();

        // Empty overlap omits the field from JSON, and persisted JSON without it deserializes cleanly.
        let clean_part = repo_part(&d, &status);
        assert!(clean_part.closed_overlap.is_empty());
        let clean_json = serde_json::to_string(&clean_part).unwrap();
        assert!(
            !clean_json.contains("closed_overlap"),
            "empty closed_overlap should be omitted for compatibility: {clean_json}"
        );
        let decoded: RepoData = serde_json::from_str(&clean_json).unwrap();
        assert_eq!(decoded, clean_part);

        // With an overlapping closed entry, repo_part captures it and stale assemble retains it.
        d.closed.push(ClosedPr {
            key: first_pr.key.clone(),
            repo: repo.clone(),
            number: first_pr.number,
            author: first_pr.author.clone(),
            author_id: None,
            created_at: d.generated_at,
            ready_at: Some(d.generated_at),
            merged_at: Some(d.generated_at),
            closed_at: d.generated_at,
            reviews: vec![],
        });
        let kept = kept_from(&d);
        assert_eq!(kept[&repo].data.closed_overlap, vec![first_pr.key.clone()]);

        let mut failed = d.clone();
        failed.closed.clear();
        failed.prs.retain(|p| p.repo != repo);
        for r in &mut failed.repos {
            if r.repo == repo {
                r.fetch_error = Some("timeout".into());
                r.engine_state_available = false;
            }
        }
        let stale_view = assemble(&failed, 2, failed.generated_at, &kept);
        assert_eq!(stale_view.closed_overlap, vec![first_pr.key.clone()]);
        assert!(stale_view.prs.iter().any(|p| p.key == first_pr.key));

        // Once the repository refreshes cleanly without the overlap, closed_overlap clears.
        let mut refreshed = d.clone();
        refreshed.closed.clear();
        let refreshed_kept = kept_from(&refreshed);
        assert!(refreshed_kept[&repo].data.closed_overlap.is_empty());
        let fresh_view = assemble(&refreshed, 3, refreshed.generated_at, &refreshed_kept);
        assert!(fresh_view.closed_overlap.is_empty());
    }
}
