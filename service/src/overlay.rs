//! The verdicts pushed since a snapshot, shown over it.
//!
//! The snapshot view is kept as stored; what is served is that view with,
//! for each repository, what was pushed after its data was read. A pushed
//! verdict replaces only what the engine's verdict decides — the PR's
//! stage, engine state, draft flag, blockers, asks and objectors, the
//! reviews owed on it, and its author's open-slot count — through the
//! analyzer's own functions. A PR missing from a newer list of open PRs is
//! hidden. Everything else, and every PR nothing newer was pushed for,
//! stays as the snapshot has it. A newer snapshot needs no clean-up: what
//! was pushed before it is simply older.

use crate::view::View;
use chrono::{DateTime, Utc};
use pr_hygiene::dashboard::{self as board, Owed, PersonOut, PrOut, SinceBasis, Stage};
use pr_hygiene::model::PolicyState;
use std::collections::{HashMap, HashSet};

/// The newest verdict pushed for one PR.
#[derive(Debug, Clone)]
pub struct StoredVerdict {
    pub repo: String,
    pub number: u64,
    pub read_at: DateTime<Utc>,
    pub verdict: PolicyState,
    /// When a push first showed the PR in its current stage, unless that
    /// was the PR's first push.
    pub stage_seen_at: Option<DateTime<Utc>>,
}

/// One repository's open PRs as of the newest push.
#[derive(Debug, Clone)]
pub struct OpenList {
    pub repo: String,
    pub read_at: DateTime<Utc>,
    pub numbers: HashSet<u64>,
}

/// `view` with what was pushed after each repository's data was read,
/// with lateness as of `now`.
pub fn overlay(
    view: &View,
    verdicts: &[StoredVerdict],
    open: &[OpenList],
    now: DateTime<Utc>,
) -> View {
    let data_as_of: HashMap<&str, DateTime<Utc>> = view
        .repos
        .iter()
        .filter_map(|r| Some((r.repo.as_str(), r.data_as_of?)))
        .collect();
    let newer = |repo: &str, read_at: DateTime<Utc>| {
        data_as_of.get(repo).is_some_and(|as_of| read_at > *as_of)
    };
    let open: HashMap<&str, &HashSet<u64>> = open
        .iter()
        .filter(|o| newer(&o.repo, o.read_at))
        .map(|o| (o.repo.as_str(), &o.numbers))
        .collect();
    // By the PR's key, `owner/name#number`.
    let verdicts: HashMap<String, &StoredVerdict> = verdicts
        .iter()
        .filter(|v| newer(&v.repo, v.read_at))
        .map(|v| (format!("{}#{}", v.repo, v.number), v))
        .collect();
    let mut out = view.clone();
    if open.is_empty() && verdicts.is_empty() {
        return out;
    }

    let mut hidden = vec![];
    let mut changed = vec![];
    out.prs.retain_mut(|p| {
        if open
            .get(p.repo.as_str())
            .is_some_and(|numbers| !numbers.contains(&p.number))
        {
            hidden.push(p.clone());
            return false;
        }
        let pushed = verdicts.get(&p.key);
        if let (Some(v), Some(as_of)) = (pushed, data_as_of.get(p.repo.as_str())) {
            let was = p.stage;
            apply(p, v, *as_of, &view.stages, now);
            out.verdict_overlaid.insert(p.key.clone());
            changed.push((was, p.clone(), *v));
        }
        true
    });

    let changed_stacks: HashSet<_> = hidden
        .iter()
        .filter_map(|p| Some((p.repo.as_str(), p.stack?.number)))
        .collect();
    for p in &mut out.prs {
        if p.stack
            .is_some_and(|s| changed_stacks.contains(&(p.repo.as_str(), s.number)))
        {
            p.stack = None;
            out.stack_invalidated.insert(p.key.clone());
        }
    }

    for p in &hidden {
        forget_owed(&mut out.people, &p.key);
        if let Some(author) = person(&mut out.people, p.author.as_deref()) {
            author.authored.retain(|k| *k != p.key);
            if holds_slot(p.stage) {
                take_slot(author, &p.repo);
            }
        }
    }
    for (was, p, v) in changed {
        forget_owed(&mut out.people, &p.key);
        for reviewer in &v.verdict.reviewers {
            let Some((areas, rereview)) = board::part(&v.verdict, reviewer) else {
                continue;
            };
            if let Some(person) = person(&mut out.people, Some(reviewer)) {
                person.owes.push(Owed {
                    pr: p.key.clone(),
                    areas,
                    rereview,
                });
                person.owes.sort_by(|a, b| a.pr.cmp(&b.pr));
            }
        }
        if holds_slot(was) != holds_slot(p.stage) {
            if let Some(author) = person(&mut out.people, p.author.as_deref()) {
                if holds_slot(p.stage) {
                    *author.wip.entry(p.repo.clone()).or_default() += 1;
                } else {
                    take_slot(author, &p.repo);
                }
            }
        }
    }
    board::refresh_review_slots(&mut out.people, &out.prs);
    out
}

/// Replace what the engine's verdict decides on `p`, whose repository's
/// data was read at `data_as_of`.
fn apply(
    p: &mut PrOut,
    v: &StoredVerdict,
    data_as_of: DateTime<Utc>,
    stages: &[board::StageOut],
    now: DateTime<Utc>,
) {
    let state = &v.verdict;
    // Not the snapshot's draft flag: the verdict is newer, and a draft
    // marked ready since must leave Draft. The engine only rules on PRs to
    // governed branches.
    let stage = board::stage(false, true, true, Some(state));
    // Entered its stage after the snapshot: at the push that first showed
    // it there. Still in the snapshot's stage: when the snapshot says. Moved
    // since, but first seen there by this PR's first push: at that push.
    let recorded = match stage {
        Stage::Review => board::review_started(state),
        Stage::Queued => state
            .ready_since
            .as_ref()
            .and_then(|s| DateTime::parse_from_rfc3339(s).ok())
            .map(|t| t.with_timezone(&Utc)),
        _ => None,
    };
    let entry = v.stage_seen_at.filter(|at| *at > data_as_of);
    let legacy = state.slot_occupied.is_none();
    let keep_confirmed = legacy
        && stage == p.stage
        && entry.is_none()
        && p.since.is_some()
        && p.since_basis == Some(SinceBasis::Engine);
    let since = if keep_confirmed {
        None
    } else {
        let known = if legacy {
            entry.or(recorded)
        } else {
            recorded.or(entry)
        };
        known.or_else(|| (stage != p.stage).then_some(v.read_at))
    };
    let out = stages.iter().find(|s| s.stage == stage);
    if keep_confirmed {
        p.lateness =
            board::lateness_at(p.since, p.since_basis, out.and_then(|s| s.late_hours), now);
    }
    if let Some(since) = since {
        if out.is_some_and(|s| s.entry_recorded) {
            p.since = Some(since);
            p.since_basis = Some(SinceBasis::Engine);
            p.lateness =
                board::lateness_at(p.since, p.since_basis, out.and_then(|s| s.late_hours), now);
        } else {
            // A stage whose entry is never recorded, such as a running
            // build: dated from the PR's opening and never late, as the
            // analyzer has it.
            p.since = p.created_at;
            p.since_basis = p.created_at.map(|_| SinceBasis::Opened);
            p.lateness = None;
        }
    }
    p.stage = stage;
    p.engine_state = Some(state.state.clone());
    p.slot_occupied = state.slot_occupied;
    p.draft = state.state == "draft";
    if let Some(build) = state.build() {
        p.ci_failing = build == "failed";
    }
    p.next_action = state.blockers.first().cloned();
    p.blockers = state.blockers.clone();
    p.asks = if stage == Stage::Review {
        board::asks(state)
    } else {
        vec![]
    };
    p.objectors = state.objectors.clone();
}

/// Whether a PR in `stage` counts against its author's open-slot limit.
fn holds_slot(stage: Stage) -> bool {
    !matches!(stage, Stage::NotGoverned | Stage::Draft)
}

fn take_slot(person: &mut PersonOut, repo: &str) {
    if let Some(n) = person.wip.get_mut(repo) {
        *n = n.saturating_sub(1);
        if *n == 0 {
            person.wip.remove(repo);
        }
    }
}

fn forget_owed(people: &mut [PersonOut], key: &str) {
    for person in people {
        person.owes.retain(|o| o.pr != key);
    }
}

fn person<'a>(people: &'a mut [PersonOut], login: Option<&str>) -> Option<&'a mut PersonOut> {
    let login = login?;
    people
        .iter_mut()
        .find(|p| p.login.eq_ignore_ascii_case(login))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::testdata::fixture;
    use crate::view::{assemble, is_good, repo_part, Kept};

    fn view() -> View {
        let mut d = fixture();
        for r in &mut d.repos {
            r.engine_state_available = true;
        }
        let kept = d
            .repos
            .iter()
            .filter(|r| is_good(r))
            .map(|r| {
                (
                    r.repo.clone(),
                    Kept {
                        good_at: d.generated_at,
                        data: repo_part(&d, r),
                    },
                )
            })
            .collect();
        assemble(&d, 1, d.generated_at, &kept)
    }

    fn mergeable(read_at: DateTime<Utc>) -> StoredVerdict {
        StoredVerdict {
            repo: "dashpay/platform".into(),
            number: 3000,
            read_at,
            verdict: PolicyState {
                state: "ready-to-merge".into(),
                ..PolicyState::default()
            },
            stage_seen_at: None,
        }
    }

    /// Deployed before anything is pushed, the service serves what it
    /// served before, to the byte.
    #[test]
    fn with_nothing_pushed_the_view_is_unchanged() {
        let v = view();
        let out = overlay(&v, &[], &[], Utc::now());
        assert_eq!(
            serde_json::to_string(&out).unwrap(),
            serde_json::to_string(&v).unwrap()
        );
    }

    /// What was read before the snapshot's data is already in it.
    #[test]
    fn a_push_not_newer_than_the_data_changes_nothing() {
        let v = view();
        let as_of = v.repos[0].data_as_of.unwrap();
        let open = OpenList {
            repo: "dashpay/platform".into(),
            read_at: as_of,
            numbers: HashSet::new(),
        };
        let out = overlay(&v, &[mergeable(as_of)], &[open], Utc::now());
        assert_eq!(out, v);
    }

    #[test]
    fn pushed_occupancy_is_separate_from_wip_and_queue_wait() {
        let v = view();
        let mut pushed = mergeable(v.generated_at + chrono::Duration::hours(1));
        pushed.verdict.state = "ready-for-human".into();
        pushed.verdict.slot_occupied = Some(true);
        pushed.verdict.ready_since =
            Some((v.generated_at - chrono::Duration::days(2)).to_rfc3339());
        pushed.verdict.admitted_at = Some(pushed.read_at.to_rfc3339());
        let out = overlay(&v, &[pushed.clone()], &[], pushed.read_at);
        let pr = out.prs.iter().find(|p| p.number == 3000).unwrap();
        assert_eq!(pr.since, Some(pushed.read_at));
        let author = out
            .people
            .iter()
            .find(|p| Some(p.login.as_str()) == pr.author.as_deref())
            .unwrap();
        assert_eq!(author.review_slots[&pushed.repo].occupied, 1);
        assert_eq!(
            author.wip,
            v.people
                .iter()
                .find(|p| p.login == author.login)
                .unwrap()
                .wip
        );
        pushed.verdict.state = "too-many-open-prs".into();
        pushed.verdict.slot_occupied = Some(false);
        pushed.verdict.admitted_at = None;
        let out = overlay(&v, &[pushed.clone()], &[], pushed.read_at);
        let author = out.people.iter().find(|p| p.login == author.login).unwrap();
        assert_eq!(author.review_slots[&pushed.repo].occupied, 0);
        assert_eq!(author.review_slots[&pushed.repo].queued, 1);
    }

    #[test]
    fn legacy_and_exempt_pushes_preserve_the_known_human_review_start() {
        for occupied in [None, Some(false)] {
            let mut v = view();
            let start = v.generated_at - chrono::Duration::hours(2);
            let pr = v.prs.iter_mut().find(|p| p.number == 3000).unwrap();
            pr.since = None;
            pr.since_basis = None;
            let mut pushed = mergeable(v.generated_at + chrono::Duration::hours(1));
            pushed.verdict.state = "ready-for-human".into();
            pushed.verdict.ready_since = Some(start.to_rfc3339());
            pushed.verdict.admitted_at = occupied
                .is_none()
                .then(|| (start - chrono::Duration::days(7)).to_rfc3339());
            pushed.verdict.slot_occupied = occupied;
            let out = overlay(&v, &[pushed.clone()], &[], pushed.read_at);
            assert_eq!(out.pr("dashpay/platform#3000").unwrap().since, Some(start));
        }
    }

    #[test]
    fn legacy_evaluation_time_cannot_replace_a_confirmed_unchanged_review_entry() {
        let mut v = view();
        let start = v.generated_at - chrono::Duration::days(7);
        let pr = v.prs.iter_mut().find(|p| p.number == 3000).unwrap();
        pr.stage = Stage::Review;
        pr.since = Some(start);
        pr.since_basis = Some(SinceBasis::Engine);
        let mut pushed = mergeable(v.generated_at + chrono::Duration::hours(1));
        pushed.verdict.state = "ready-for-human".into();
        pushed.verdict.ready_since = Some(pushed.read_at.to_rfc3339());
        let out = overlay(&v, &[pushed.clone()], &[], pushed.read_at);
        assert_eq!(out.pr("dashpay/platform#3000").unwrap().since, Some(start));
        let new_entry = v.generated_at + chrono::Duration::minutes(30);
        pushed.stage_seen_at = Some(new_entry);
        let out = overlay(&v, &[pushed.clone()], &[], pushed.read_at);
        assert_eq!(
            out.pr("dashpay/platform#3000").unwrap().since,
            Some(new_entry)
        );
    }

    #[test]
    fn preserving_a_legacy_review_start_still_refreshes_lateness() {
        let mut v = view();
        let start = v.generated_at - chrono::Duration::hours(23);
        let pr = v.prs.iter_mut().find(|p| p.number == 3000).unwrap();
        pr.stage = Stage::Review;
        pr.since = Some(start);
        pr.since_basis = Some(SinceBasis::Engine);
        pr.lateness = Some(board::Lateness::Ok);
        let mut pushed = mergeable(v.generated_at + chrono::Duration::hours(2));
        pushed.verdict.state = "ready-for-human".into();
        pushed.verdict.ready_since = Some(pushed.read_at.to_rfc3339());
        let out = overlay(&v, &[pushed.clone()], &[], pushed.read_at);
        let pr = out.pr("dashpay/platform#3000").unwrap();
        assert_eq!(pr.since, Some(start));
        assert_eq!(pr.lateness, Some(board::Lateness::Late));
    }

    /// Thresholds come from the view's stages and time runs to `now`.
    #[test]
    fn a_moved_pr_is_late_by_its_new_stage_from_the_push() {
        let v = view();
        let as_of = v.repos[0].data_as_of.unwrap();
        let read_at = as_of + chrono::TimeDelta::hours(1);
        let now = read_at + chrono::TimeDelta::hours(30);
        let out = overlay(&v, &[mergeable(read_at)], &[], now);
        let p = out.pr("dashpay/platform#3000").unwrap();
        assert_eq!(p.stage, Stage::Mergeable);
        assert_eq!(p.since, Some(read_at));
        assert_eq!(p.lateness, Some(board::Lateness::Late), "mergeable: 24h");
    }

    #[test]
    fn pushed_verdict_refreshes_ci_failing_from_engine_build_state() {
        let mut v = view();
        v.prs
            .iter_mut()
            .find(|p| p.number == 3000)
            .unwrap()
            .ci_failing = true;
        let read_at = v.generated_at + chrono::Duration::hours(1);
        let mut pushed = mergeable(read_at);
        pushed.verdict.state = "ready-for-human".into();
        pushed.verdict.checklist = vec![pr_hygiene::model::ChecklistItem {
            item: "build".into(),
            state: Some(serde_json::Value::String("green".into())),
        }];
        let out = overlay(&v, &[pushed.clone()], &[], read_at);
        assert!(!out.pr("dashpay/platform#3000").unwrap().ci_failing);

        pushed.verdict.checklist[0].state = Some(serde_json::Value::String("failed".into()));
        let out2 = overlay(&v, &[pushed], &[], read_at);
        assert!(out2.pr("dashpay/platform#3000").unwrap().ci_failing);
    }
}
