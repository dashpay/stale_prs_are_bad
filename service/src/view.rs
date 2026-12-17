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

use chrono::{DateTime, Utc};
use pr_hygiene::dashboard::{Dashboard, Kind, PersonOut, PrOut, RepoOut, Role, StageOut};
use serde::{Deserialize, Serialize};
use std::collections::btree_map::Entry;
use std::collections::{BTreeMap, HashMap, HashSet};

/// A repository counts as read only when both its PRs and the engine's
/// verdicts were: without either, its stages are unknown.
pub fn is_good(r: &RepoOut) -> bool {
    r.fetch_error.is_none() && r.engine_state_available
}

/// One repository's part of a snapshot.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct RepoData {
    pub status: RepoOut,
    pub prs: Vec<PrOut>,
    /// Each person's part in this repository only.
    pub people: Vec<PersonOut>,
    /// Keys present in both `prs` and `d.closed` when this repository part was
    /// captured, retained across failed fetches until the next healthy refresh.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub closed_overlap: Vec<String>,
}

/// The repository named by a PR key, `owner/name#n`.
pub fn repo_of(key: &str) -> &str {
    key.rsplit_once('#').map_or(key, |(repo, _)| repo)
}

pub fn repo_part(d: &Dashboard, status: &RepoOut) -> RepoData {
    let repo = status.repo.as_str();
    let prs: Vec<PrOut> = d.prs.iter().filter(|p| p.repo == repo).cloned().collect();
    let closed_in_snapshot: HashSet<&str> = d.closed.iter().map(|c| c.key.as_str()).collect();
    let mut closed_overlap: Vec<String> = prs
        .iter()
        .filter(|p| closed_in_snapshot.contains(p.key.as_str()))
        .map(|p| p.key.clone())
        .collect();
    closed_overlap.sort();
    closed_overlap.dedup();
    RepoData {
        status: status.clone(),
        prs,
        people: d
            .people
            .iter()
            .filter_map(|p| person_part(p, repo))
            .collect(),
        closed_overlap,
    }
}

/// Record any PRs retained in `data.prs` that `d.closed` now reports as closed.
/// Returns `true` when `data.closed_overlap` changed.
pub fn record_closed_overlap(data: &mut RepoData, d: &Dashboard) -> bool {
    if d.closed.is_empty() || data.prs.is_empty() {
        return false;
    }
    let closed_in_snapshot: HashSet<&str> = d.closed.iter().map(|c| c.key.as_str()).collect();
    let mut next = data.closed_overlap.clone();
    for pr in &data.prs {
        if closed_in_snapshot.contains(pr.key.as_str()) {
            next.push(pr.key.clone());
        }
    }
    next.sort();
    next.dedup();
    if next == data.closed_overlap {
        return false;
    }
    data.closed_overlap = next;
    true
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
    /// Keys in `prs` reported closed by `d.closed` or by retained stale-repository
    /// overlap when this view was assembled, persisted so v2 exclusion survives
    /// raw-snapshot retention purges.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub closed_overlap: Vec<String>,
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
            if !is_good(status) {
                retained_closed.extend(
                    k.data
                        .closed_overlap
                        .iter()
                        .filter(|key| repo_of(key) == status.repo)
                        .map(String::as_str),
                );
            }
        }
    }
    prs.sort_by(|a, b| a.repo.cmp(&b.repo).then(a.number.cmp(&b.number)));
    let closed_in_snapshot: HashSet<&str> = d.closed.iter().map(|c| c.key.as_str()).collect();
    let mut closed_overlap: Vec<String> = prs
        .iter()
        .filter(|p| {
            closed_in_snapshot.contains(p.key.as_str()) || retained_closed.contains(p.key.as_str())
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
        closed_overlap,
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
