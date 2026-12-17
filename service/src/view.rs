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
    /// Derived keys in `prs` currently excluded by `pr_evidence` under the
    /// closure-vs-open precedence rule.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub closed_overlap: Vec<String>,
    /// Unified repository-scoped closure and confirmed GitHub-open evidence
    /// keyed by PR key (`owner/name#n`). Entries for keys present in `prs`
    /// persist while the key remains in `prs`; absent-key entries are pruned
    /// past `RECENT_EVIDENCE_RETENTION`.
    #[serde(default, skip_serializing_if = "BTreeMap::is_empty")]
    pub pr_evidence: BTreeMap<String, PrEvidence>,
}

/// Persisted closure evidence for one PR key.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct RecordedClosure {
    /// True when `merged_at.is_some()` (irreversible on GitHub).
    #[serde(default, skip_serializing_if = "is_false")]
    pub merged: bool,
    /// Newest `closed_at` timestamp observed for this PR.
    pub closed_at: DateTime<Utc>,
}

/// Canonical repository-scoped evidence for one PR key.
///
/// After normalization the two fields are mutually exclusive: a confirmed
/// merge absorbs all open observations, a strictly newer confirmed GitHub-open
/// observation clears an unmerged closure, and any older or same-second open
/// observation is dominated by the closure.
#[derive(Debug, Clone, PartialEq, Eq, Default, Serialize, Deserialize)]
pub struct PrEvidence {
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub closed: Option<RecordedClosure>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub open_at: Option<DateTime<Utc>>,
}

impl PrEvidence {
    pub fn is_empty(&self) -> bool {
        self.closed.is_none() && self.open_at.is_none()
    }

    pub fn timestamp(&self) -> Option<DateTime<Utc>> {
        self.closed.as_ref().map(|c| c.closed_at).or(self.open_at)
    }

    fn normalize(&mut self) {
        if let Some(rc) = &self.closed {
            if rc.merged {
                self.open_at = None;
            } else if let Some(open_at) = self.open_at {
                if open_at > rc.closed_at {
                    self.closed = None;
                } else {
                    self.open_at = None;
                }
            }
        }
    }

    fn observe_closure(&mut self, merged: bool, closed_at: DateTime<Utc>) {
        self.normalize();
        if merged {
            let next_at = self
                .closed
                .as_ref()
                .map_or(closed_at, |prev| prev.closed_at.max(closed_at));
            self.closed = Some(RecordedClosure {
                merged: true,
                closed_at: next_at,
            });
            self.open_at = None;
            return;
        }
        if let Some(prev) = &mut self.closed {
            if closed_at > prev.closed_at {
                prev.closed_at = closed_at;
            }
            self.open_at = None;
            return;
        }
        if self.open_at.is_some_and(|open_at| open_at > closed_at) {
            return;
        }
        self.closed = Some(RecordedClosure {
            merged: false,
            closed_at,
        });
        self.open_at = None;
    }

    fn observe_open(&mut self, at: DateTime<Utc>) {
        self.normalize();
        if let Some(prev) = &self.closed {
            if prev.merged || at <= prev.closed_at {
                return;
            }
            self.closed = None;
            self.open_at = Some(at);
            return;
        }
        self.open_at = Some(self.open_at.map_or(at, |prev| prev.max(at)));
    }

    fn merge_with(&mut self, other: &PrEvidence) {
        let mut norm = other.clone();
        norm.normalize();
        if let Some(rc) = norm.closed {
            self.observe_closure(rc.merged, rc.closed_at);
        }
        if let Some(open_at) = norm.open_at {
            self.observe_open(open_at);
        }
    }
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

fn pr_open_observation(pr: &PrOut) -> Option<DateTime<Utc>> {
    github_open_observed(pr)
        .then(|| open_activity_at(pr))
        .flatten()
}

/// Newest confirmed GitHub activity timestamp known for an open `PrOut`,
/// combining the row's own GitHub fields (when observed open by GitHub) with
/// any newer retained open observation.
pub fn effective_open_activity_at(
    pr: &PrOut,
    observed_open: Option<DateTime<Utc>>,
) -> Option<DateTime<Utc>> {
    pr_open_observation(pr)
        .into_iter()
        .chain(observed_open)
        .max()
}

/// Whether a closed-PR observation (`merged_at`, `closed_at`) supersedes `pr`,
/// accounting for an optional newer confirmed GitHub-open observation.
///
/// A merge is irreversible on GitHub and always supersedes an open row. An
/// unmerged closure does not supersede a GitHub-observed open row (or a row
/// with a newer confirmed GitHub-open observation) whose recorded GitHub
/// activity is strictly newer than `closed_at` (confirmed reopen). An
/// engine-only row with no confirmed GitHub-open observation is superseded by
/// any closure.
pub fn closure_supersedes_open_at(
    pr: &PrOut,
    observed_open: Option<DateTime<Utc>>,
    merged_at: Option<DateTime<Utc>>,
    closed_at: DateTime<Utc>,
) -> bool {
    let mut ev = PrEvidence::default();
    if let Some(open_at) = effective_open_activity_at(pr, observed_open) {
        ev.observe_open(open_at);
    }
    ev.observe_closure(merged_at.is_some(), closed_at);
    ev.closed.is_some()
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

/// Extract valid repository-scoped evidence from `data` as of `as_of`:
/// - Present keys (`data.prs`) retain their persisted evidence unconditionally
///   and contribute their confirmed GitHub-open activity timestamps.
/// - Absent keys (`!data.prs`) are filtered by `as_of - RECENT_EVIDENCE_RETENTION`
///   before any merge or promotion so expired absent evidence can never be
///   re-promoted onto a later replacement row.
fn extract_evidence(data: &RepoData, as_of: DateTime<Utc>) -> BTreeMap<String, PrEvidence> {
    let cutoff = as_of - RECENT_EVIDENCE_RETENTION;
    let repo = data.status.repo.as_str();
    let pr_keys: HashSet<&str> = data
        .prs
        .iter()
        .filter(|p| p.repo == repo)
        .map(|p| p.key.as_str())
        .collect();
    let mut out: BTreeMap<String, PrEvidence> = BTreeMap::new();
    for (k, ev) in &data.pr_evidence {
        if repo_of(k) != repo {
            continue;
        }
        let mut norm = ev.clone();
        norm.normalize();
        if norm.is_empty() {
            continue;
        }
        if !pr_keys.contains(k.as_str()) && norm.timestamp().is_none_or(|ts| ts < cutoff) {
            continue;
        }
        out.entry(k.clone()).or_default().merge_with(&norm);
    }
    for pr in &data.prs {
        if pr.repo != repo {
            continue;
        }
        if let Some(at) = pr_open_observation(pr) {
            out.entry(pr.key.clone()).or_default().observe_open(at);
        }
    }
    out
}

/// Reconcile `evidence` against `data.prs`, apply the single prune rule for
/// matched vs absent keys, and derive `data.closed_overlap` from
/// `(data.prs, data.pr_evidence)`. Returns `true` when `data` changed.
fn finalize_evidence(
    data: &mut RepoData,
    mut evidence: BTreeMap<String, PrEvidence>,
    as_of: DateTime<Utc>,
) -> bool {
    let cutoff = as_of - RECENT_EVIDENCE_RETENTION;
    let repo = data.status.repo.as_str();
    let pr_open_by_key: HashMap<&str, Option<DateTime<Utc>>> = data
        .prs
        .iter()
        .filter(|p| p.repo == repo)
        .map(|p| (p.key.as_str(), pr_open_observation(p)))
        .collect();

    for (&key, &opt_open) in &pr_open_by_key {
        if let Some(at) = opt_open {
            if let Some(ev) = evidence.get_mut(key) {
                ev.observe_open(at);
            }
        }
    }

    evidence.retain(|k, ev| {
        if repo_of(k) != repo {
            return false;
        }
        ev.normalize();
        if ev.is_empty() {
            return false;
        }
        if let Some(&pr_open) = pr_open_by_key.get(k.as_str()) {
            if ev.closed.is_some() {
                true
            } else if let Some(open_at) = ev.open_at {
                pr_open.is_none_or(|p_at| open_at > p_at)
            } else {
                false
            }
        } else {
            ev.timestamp().is_some_and(|ts| ts >= cutoff)
        }
    });

    let mut next_closed: Vec<String> = data
        .prs
        .iter()
        .filter(|p| p.repo == repo && evidence.get(&p.key).is_some_and(|ev| ev.closed.is_some()))
        .map(|p| p.key.clone())
        .collect();
    next_closed.sort();
    next_closed.dedup();

    if next_closed == data.closed_overlap && evidence == data.pr_evidence {
        return false;
    }
    data.closed_overlap = next_closed;
    data.pr_evidence = evidence;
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
        pr_evidence: BTreeMap::new(),
    };
    record_closed_overlap(&mut data, d);
    data
}

/// Reconcile retained `data` against an incoming snapshot `d` without
/// replacing `data`'s last-good PR/person payloads or advancing `good_at`:
/// observes any confirmed GitHub-open activity (when `fetch_error.is_none()`)
/// and any closures in `d.closed` for `data.status.repo` under the unified
/// `PrEvidence` precedence, pruning, and `closed_overlap` derivation rule.
///
/// Returns `true` when `data` changed.
pub fn record_closed_overlap(data: &mut RepoData, d: &Dashboard) -> bool {
    let mut changed = !data.closures_reconciled;
    data.closures_reconciled = true;

    let repo = data.status.repo.as_str();
    let mut evidence = extract_evidence(data, d.generated_at);

    let open_fetched = d
        .repos
        .iter()
        .find(|r| r.repo == repo)
        .is_some_and(|r| r.fetch_error.is_none());
    if open_fetched {
        for pr in d.prs.iter().filter(|p| p.repo == repo) {
            if let Some(at) = pr_open_observation(pr) {
                evidence.entry(pr.key.clone()).or_default().observe_open(at);
            }
        }
    }

    for c in &d.closed {
        if repo_of(&c.key) != repo {
            continue;
        }
        evidence
            .entry(c.key.clone())
            .or_default()
            .observe_closure(c.merged_at.is_some(), c.closed_at);
    }

    changed |= finalize_evidence(data, evidence, d.generated_at);
    changed
}

/// Record closure evidence parsed from a retained raw snapshot into `data`
/// under the unified `PrEvidence` rule and mark `data.closures_reconciled = true`.
/// Returns `true` when `data` changed.
pub fn record_closure_evidence(
    data: &mut RepoData,
    closed: &[ClosureEvidence],
    as_of: DateTime<Utc>,
) -> bool {
    let mut changed = !data.closures_reconciled;
    data.closures_reconciled = true;
    let repo = data.status.repo.as_str();
    let mut evidence = extract_evidence(data, as_of);
    for c in closed {
        if repo_of(&c.key) != repo {
            continue;
        }
        evidence
            .entry(c.key.clone())
            .or_default()
            .observe_closure(c.merged_at.is_some(), c.closed_at);
    }
    changed |= finalize_evidence(data, evidence, as_of);
    changed
}

/// Carry previously known repository-scoped closure and confirmed GitHub-open
/// evidence from `prev` onto a refreshed `RepoData` using the unified
/// `PrEvidence` merge, 30-day absent-key cutoff, and `closed_overlap`
/// derivation rule.
pub fn carry_forward_closed_overlap(data: &mut RepoData, prev: &RepoData, as_of: DateTime<Utc>) {
    if prev.prs.is_empty() && prev.pr_evidence.is_empty() {
        return;
    }
    let repo = data.status.repo.as_str();
    let mut evidence = extract_evidence(data, as_of);
    for (k, ev) in extract_evidence(prev, as_of) {
        if repo_of(&k) != repo {
            continue;
        }
        evidence.entry(k).or_default().merge_with(&ev);
    }
    finalize_evidence(data, evidence, as_of);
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
                    .filter(|key| repo_of(key) == status.repo)
                    .map(String::as_str),
            );
            for (key, ev) in &k.data.pr_evidence {
                if repo_of(key) == status.repo {
                    if let Some(at) = ev.open_at {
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
