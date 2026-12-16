//! What a snapshot must look like to be stored: the analyzer's schema, with
//! every name in a known format and every text bounded; and, when it
//! arrives with a token, bound to the run that minted the token.

use crate::oidc::{Verified, CLOCK_SKEW};
use chrono::{DateTime, TimeDelta, Utc};
use pr_hygiene::dashboard::{
    ClosedPr, Dashboard, DecisiveReview, PersonOut, PrOut, SCHEMA_VERSION,
};
use std::collections::HashSet;
use std::time::Duration;

/// No time in a snapshot predates GitHub's pull requests.
const EARLIEST: DateTime<Utc> = DateTime::from_timestamp(946_684_800, 0).expect("2000-01-01");

/// How long after `generated_at` — stamped when the analyzer starts — the
/// times it reads may lie: a PR can be updated, or move stage, while the
/// run is still reading. Longer than any run (the analyze job times out
/// after 20 minutes); nothing later is data.
const RUN_ALLOWANCE: TimeDelta = TimeDelta::hours(1);

const MAX_REPOS: usize = 64;
/// Open PRs, and PRs closed within the analyzer's window: a year of closed
/// PRs across five repositories measured 4 152.
const MAX_PRS: usize = 10_000;
const MAX_PEOPLE: usize = 10_000;
/// Per-PR and per-person lists: approvers, blockers, areas, owed reviews.
pub(crate) const MAX_LIST: usize = 1_000;
/// GitHub caps a title at 256 characters.
pub(crate) const MAX_TITLE: usize = 1_024;
/// The engine's blockers and next actions.
pub(crate) const MAX_TEXT: usize = 4_096;
/// Diagnostics (`fetch_error`, `stage_times_error`, `closed_error`) carry whatever an HTTP
/// error body said; they are cut to this rather than refused, so a long
/// error page cannot cost the whole snapshot.
const MAX_DIAGNOSTIC: usize = 500;

#[derive(Debug, thiserror::Error)]
#[error("{0}")]
pub struct Invalid(pub String);

pub(crate) fn invalid<T>(why: impl Into<String>) -> Result<T, Invalid> {
    Err(Invalid(why.into()))
}

/// Read and check a snapshot received at `now`. Diagnostics are shortened;
/// nothing else is changed.
pub fn parse(body: &[u8], now: DateTime<Utc>) -> Result<Dashboard, Invalid> {
    if body.is_empty() {
        return invalid("empty body");
    }
    let mut d: Dashboard =
        serde_json::from_slice(body).map_err(|e| Invalid(format!("not a snapshot: {e}")))?;
    shorten_diagnostics(&mut d);
    pr_hygiene::stacks::normalize(&mut d.prs);
    validate(&d, now)?;
    Ok(d)
}

/// Every time in range: none before 2000, none after the run that read it
/// (and `generated_at` itself not after `now`). Besides being nonsense, a
/// time past year 9999 cannot be stored and read back, and one stored PR
/// would fail every read of it from then on.
fn times(d: &Dashboard, now: DateTime<Utc>) -> Result<(), Invalid> {
    let skew = TimeDelta::from_std(CLOCK_SKEW).expect("a minute fits");
    if d.generated_at < EARLIEST || d.generated_at > now + skew {
        return invalid("generated_at is out of range");
    }
    if d.closed_since
        .is_some_and(|at| at < EARLIEST || at > d.generated_at)
    {
        return invalid("closed_since is out of range");
    }
    let latest = d.generated_at + RUN_ALLOWANCE;
    for p in &d.prs {
        for (field, at) in [
            ("created_at", p.created_at),
            ("updated_at", p.updated_at),
            ("since", p.since),
        ] {
            if at.is_some_and(|at| at < EARLIEST || at > latest) {
                return invalid(format!("prs[{}]: {field} is out of range", p.key));
            }
        }
        if p.review_evidence
            .as_ref()
            .is_some_and(|o| o.observed_at < EARLIEST || o.observed_at > latest)
        {
            return invalid(format!("prs[{}]: evidence time out of range", p.key));
        }
        if p.reviews.iter().any(|r| r.at < EARLIEST || r.at > latest) {
            return invalid(format!("prs[{}]: a review's time is out of range", p.key));
        }
    }
    for c in &d.closed {
        for (field, at) in [
            ("created_at", Some(c.created_at)),
            ("ready_at", c.ready_at),
            ("merged_at", c.merged_at),
            ("closed_at", Some(c.closed_at)),
        ] {
            if at.is_some_and(|at| at < EARLIEST || at > latest) {
                return invalid(format!("closed[{}]: {field} is out of range", c.key));
            }
        }
        if c.reviews.iter().any(|r| r.at < EARLIEST || r.at > latest) {
            return invalid(format!(
                "closed[{}]: a review's time is out of range",
                c.key
            ));
        }
    }
    Ok(())
}

fn shorten_diagnostics(d: &mut Dashboard) {
    for r in &mut d.repos {
        for text in [
            &mut r.fetch_error,
            &mut r.stage_times_error,
            &mut r.closed_error,
        ]
        .into_iter()
        .flatten()
        {
            if text.chars().count() > MAX_DIAGNOSTIC {
                *text = text.chars().take(MAX_DIAGNOSTIC).collect::<String>() + "…";
            }
        }
    }
}

/// The token's run produced this snapshot: the same commit, generated
/// during that run — no earlier than the job could have started, no later
/// than the token was minted. A captured snapshot replayed with a later
/// token fails the first; a future-dated one, which would make every honest
/// snapshot after it "not newer", fails the second.
pub fn bind(d: &Dashboard, token: &Verified, job_timeout: Duration) -> Result<(), Invalid> {
    match &d.commit {
        Some(commit) if commit.eq_ignore_ascii_case(&token.sha) => {}
        Some(_) => return invalid("snapshot commit is not the commit of the posting run"),
        None => return invalid("snapshot names no commit"),
    }
    // Checked: a configured timeout too long to subtract leaves no lower
    // bound rather than overflowing.
    let earliest = TimeDelta::from_std(job_timeout)
        .ok()
        .and_then(|timeout| token.issued_at.checked_sub_signed(timeout));
    if earliest.is_some_and(|earliest| d.generated_at < earliest) {
        return invalid("snapshot was generated before the posting run's job could have started");
    }
    let skew = TimeDelta::from_std(CLOCK_SKEW).expect("a minute fits");
    if d.generated_at > token.issued_at + skew {
        return invalid("snapshot is dated after its token was minted");
    }
    Ok(())
}

pub fn validate(d: &Dashboard, now: DateTime<Utc>) -> Result<(), Invalid> {
    if d.schema_version != SCHEMA_VERSION {
        return invalid(format!(
            "schema_version {} is not {SCHEMA_VERSION}",
            d.schema_version
        ));
    }
    times(d, now)?;
    if let Some(commit) = &d.commit {
        // A full id when posted (it must equal the token's); an abbreviated
        // one is accepted from a local import.
        if !(7..=64).contains(&commit.len()) || !commit.bytes().all(|b| b.is_ascii_hexdigit()) {
            return invalid("commit is not a commit id");
        }
    }
    if !(0..=3_650).contains(&d.idle_days) {
        return invalid("idle_days out of range");
    }
    if d.repos.is_empty() || d.repos.len() > MAX_REPOS {
        return invalid("repos: expected 1 to 64");
    }
    let mut spellings = HashSet::new();
    for r in &d.repos {
        if !is_repo(&r.repo) {
            return invalid(format!("repos: {:?} is not owner/name", r.repo));
        }
        if !spellings.insert(r.repo.to_ascii_lowercase()) {
            return invalid(format!("repos: {} listed twice", r.repo));
        }
    }
    // Exactly as listed: each repository's data is filed under that
    // spelling, and anything under another would silently fall out.
    let repos: HashSet<&str> = d.repos.iter().map(|r| r.repo.as_str()).collect();
    let known = |repo: &str| repos.contains(repo);
    bounded("prs", d.prs.len(), MAX_PRS)?;
    let mut keys = HashSet::new();
    for p in &d.prs {
        pr(p, &known)?;
        if !keys.insert(p.key.clone()) {
            return invalid(format!("prs: {} listed twice", p.key));
        }
    }
    bounded("people", d.people.len(), MAX_PEOPLE)?;
    let mut logins = HashSet::new();
    for p in &d.people {
        person(p, &known)?;
        if !logins.insert(p.login.to_ascii_lowercase()) {
            return invalid(format!("people: {} listed twice", p.login));
        }
    }
    bounded("closed", d.closed.len(), MAX_PRS)?;
    let mut keys = HashSet::new();
    for c in &d.closed {
        closed_pr(c, &known)?;
        if !keys.insert(c.key.clone()) {
            return invalid(format!("closed: {} listed twice", c.key));
        }
    }
    Ok(())
}

fn validate_review_observation(
    at: &str,
    obs: &pr_hygiene::review_evidence::Observation,
) -> Result<(), Invalid> {
    use pr_hygiene::review_evidence::{oid, positive_id, Disposition};
    if !oid(&obs.head) {
        return invalid(format!("{at}: invalid evidence head"));
    }
    let mut roots = HashSet::new();
    let mut threads = HashSet::new();
    for (pasta, p) in [(true, &obs.pasta), (false, &obs.rabbit)] {
        if let Some(r) = &p.review {
            if !positive_id(&r.id)
                || r.submitted_at < EARLIEST
                || r.submitted_at > obs.observed_at
                || r.ordinal
                    .is_some_and(|n| n == 0 || !pasta || !p.history_complete)
                || (!pasta && (r.phase.is_some() || r.reviewed.is_some()))
                || (r.reviewed.is_some() && r.phase.is_none())
                || r.attached.iter().chain(&r.reviewed).any(|s| !oid(s))
            {
                return invalid(format!("{at}: invalid review metadata"));
            }
        }
        bounded(at, p.findings.len(), MAX_LIST)?;
        for f in &p.findings {
            if ![&f.root, &f.source, &f.root_review]
                .iter()
                .all(|s| positive_id(s))
                || f.thread.is_empty()
                || f.thread.len() > 255
                || !f
                    .thread
                    .bytes()
                    .all(|b| b.is_ascii_alphanumeric() || b"+/=_-".contains(&b))
                || !roots.insert(&f.root)
                || !threads.insert(&f.thread)
                || (f.in_round
                    && p.review
                        .as_ref()
                        .is_none_or(|r| !pasta && r.id != f.root_review))
                || (f.source_is_review
                    && (!pasta || p.review.as_ref().is_none_or(|r| r.id != f.source)))
                || f.reported_reply.as_ref().is_some_and(|id| !positive_id(id))
                || f.reported_by.is_some() != f.reported_reply.is_some()
                || (f.disposition == Disposition::Confirmed
                    && (!f.resolved || !f.replies_complete || f.revision.is_none()))
            {
                return invalid(format!("{at}: invalid finding identity or evidence"));
            }
            for actor in f.reported_by.iter().chain(&f.resolved_by) {
                login(at, actor)?;
            }
            if let Some(rev) = &f.revision {
                let parts: Vec<_> = rev.split(" to ").collect();
                if parts.len() > 2
                    || parts.iter().any(|s| {
                        !(7..=40).contains(&s.len()) || !s.bytes().all(|b| b.is_ascii_hexdigit())
                    })
                    || (pasta && !oid(rev))
                {
                    return invalid(format!("{at}: invalid finding revision"));
                }
            }
        }
    }
    Ok(())
}

fn pr(p: &PrOut, known: &impl Fn(&str) -> bool) -> Result<(), Invalid> {
    let at = || format!("prs[{}]", p.key);
    if !known(&p.repo) || p.key != format!("{}#{}", p.repo, p.number) {
        return invalid(format!("{}: key or repository not in repos", at()));
    }
    if p.number == 0 || i64::try_from(p.number).is_err() {
        return invalid(format!("{}: number out of range", at()));
    }
    text(&at(), "title", &p.title, MAX_TITLE)?;
    if let Some(author) = &p.author {
        login(&at(), author)?;
    }
    if let Some(base) = &p.base {
        text(&at(), "base", base, 255)?;
    }
    if let Some(Some(milestone)) = &p.milestone {
        text(&at(), "milestone", milestone, MAX_TITLE)?;
    }
    if let Some(obs) = &p.review_evidence {
        validate_review_observation(&at(), obs)?;
    }
    if let Some(state) = &p.engine_state {
        engine_state(&at(), state)?;
    }
    if let Some(next) = &p.next_action {
        text(&at(), "next_action", next, MAX_TEXT)?;
    }
    bounded(&at(), p.blockers.len(), MAX_LIST)?;
    for b in &p.blockers {
        text(&at(), "blockers", b, MAX_TEXT)?;
    }
    bounded(&at(), p.asks.len(), MAX_LIST)?;
    for ask in &p.asks {
        area(&at(), &ask.area)?;
        bounded(&at(), ask.approvers.len(), MAX_LIST)?;
        for a in &ask.approvers {
            login(&at(), a)?;
        }
    }
    bounded(&at(), p.objectors.len(), MAX_LIST)?;
    for o in &p.objectors {
        login(&at(), o)?;
    }
    bounded(&at(), p.areas.len(), MAX_LIST)?;
    for a in &p.areas {
        area(&at(), a)?;
    }
    reviews(&at(), &p.reviews)
}

fn closed_pr(c: &ClosedPr, known: &impl Fn(&str) -> bool) -> Result<(), Invalid> {
    let at = || format!("closed[{}]", c.key);
    if !known(&c.repo) || c.key != format!("{}#{}", c.repo, c.number) {
        return invalid(format!("{}: key or repository not in repos", at()));
    }
    if c.number == 0 || i64::try_from(c.number).is_err() {
        return invalid(format!("{}: number out of range", at()));
    }
    if let Some(author) = &c.author {
        login(&at(), author)?;
    }
    reviews(&at(), &c.reviews)
}

fn reviews(at: &str, reviews: &[DecisiveReview]) -> Result<(), Invalid> {
    bounded(at, reviews.len(), MAX_LIST)?;
    for r in reviews {
        login(at, &r.reviewer)?;
    }
    Ok(())
}

fn person(p: &PersonOut, known: &impl Fn(&str) -> bool) -> Result<(), Invalid> {
    login("people", &p.login)?;
    let at = || format!("people[{}]", p.login);
    let pr_key = |key: &str| -> Result<(), Invalid> {
        match key.rsplit_once('#') {
            Some((repo, n)) if known(repo) && n.parse::<u64>().is_ok() => Ok(()),
            _ => invalid(format!(
                "{}: {key:?} is not a PR of a listed repository",
                at()
            )),
        }
    };
    bounded(&at(), p.owes.len(), MAX_LIST)?;
    for owed in &p.owes {
        pr_key(&owed.pr)?;
        bounded(&at(), owed.areas.len(), MAX_LIST)?;
        for part in &owed.areas {
            area(&at(), &part.area)?;
            bounded(&at(), part.others.len(), MAX_LIST)?;
            for other in &part.others {
                login(&at(), other)?;
            }
        }
    }
    bounded(&at(), p.authored.len(), MAX_LIST)?;
    for key in &p.authored {
        pr_key(key)?;
    }
    for repo in p.wip.keys() {
        if !known(repo) {
            return invalid(format!("{}: wip names an unlisted repository", at()));
        }
    }
    for repo in p.review_slots.keys() {
        if !known(repo) {
            return invalid(format!(
                "{}: review slots name an unlisted repository",
                at()
            ));
        }
    }
    for (repo, areas) in &p.areas {
        if !known(repo) {
            return invalid(format!("{}: areas name an unlisted repository", at()));
        }
        bounded(&at(), areas.len(), MAX_LIST)?;
        for a in areas {
            area(&at(), a)?;
        }
    }
    Ok(())
}

/// One of the engine's states: `ready-for-human` and the like.
pub(crate) fn engine_state(at: &str, state: &str) -> Result<(), Invalid> {
    if state.is_empty()
        || state.len() > 64
        || !state.bytes().all(|b| b.is_ascii_lowercase() || b == b'-')
    {
        return invalid(format!("{at}: engine_state is not a state"));
    }
    Ok(())
}

pub(crate) fn bounded(at: &str, len: usize, max: usize) -> Result<(), Invalid> {
    if len > max {
        return invalid(format!("{at}: more than {max} entries"));
    }
    Ok(())
}

pub(crate) fn text(at: &str, field: &str, value: &str, max: usize) -> Result<(), Invalid> {
    if value.chars().count() > max {
        return invalid(format!("{at}: {field} longer than {max} characters"));
    }
    Ok(())
}

/// A GitHub login, or a GitHub App's `name[bot]`.
pub fn is_login(s: &str) -> bool {
    let name = s.strip_suffix("[bot]").unwrap_or(s);
    (1..=39).contains(&name.len()) && name.bytes().all(|b| b.is_ascii_alphanumeric() || b == b'-')
}

pub(crate) fn login(at: &str, s: &str) -> Result<(), Invalid> {
    if !is_login(s) {
        return invalid(format!("{at}: {s:?} is not a GitHub login"));
    }
    Ok(())
}

/// A policy's area id (`[a-z0-9][a-z0-9-]*`), or `fallback`.
pub(crate) fn area(at: &str, s: &str) -> Result<(), Invalid> {
    let ok = (1..=100).contains(&s.len())
        && s.bytes()
            .all(|b| b.is_ascii_lowercase() || b.is_ascii_digit() || b == b'-')
        && !s.starts_with('-');
    if !ok {
        return invalid(format!("{at}: {s:?} is not an area id"));
    }
    Ok(())
}

/// `owner/name` as GitHub spells repositories.
pub fn is_repo(s: &str) -> bool {
    let Some((owner, name)) = s.split_once('/') else {
        return false;
    };
    (1..=39).contains(&owner.len())
        && owner
            .bytes()
            .all(|b| b.is_ascii_alphanumeric() || b == b'-')
        && (1..=100).contains(&name.len())
        && name
            .bytes()
            .all(|b| b.is_ascii_alphanumeric() || matches!(b, b'-' | b'_' | b'.'))
        && name != "."
        && name != ".."
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn logins_repos_and_areas_have_github_shapes() {
        assert!(is_login("QuantumExplorer"));
        assert!(is_login("dependabot[bot]"));
        assert!(!is_login(""));
        assert!(!is_login("a b"));
        assert!(!is_login("<!channel>"));
        assert!(!is_login(&"x".repeat(40)));
        assert!(is_repo("dashpay/platform"));
        assert!(is_repo("dashpay/rust-dashcore"));
        assert!(!is_repo("dashpay"));
        assert!(!is_repo("dashpay/.."));
        assert!(!is_repo("dash pay/platform"));
        assert!(area("t", "swift-sdk").is_ok());
        assert!(area("t", "fallback").is_ok());
        assert!(area("t", "Swift").is_err());
        assert!(area("t", "-x").is_err());
    }

    #[test]
    fn a_long_error_page_is_cut_not_refused() {
        let mut d: Dashboard = serde_json::from_value(serde_json::json!({
            "schema_version": 1, "generated_at": "2026-10-01T12:00:00Z", "commit": null,
            "repos": [{"repo": "dashpay/platform", "engine_state_available": true,
                       "fetch_error": "x".repeat(10_000), "stage_times_error": null, "slot_limit": 5,
                       "closed_error": "y".repeat(10_000)}],
            "idle_days": 14, "stages": [], "prs": [], "people": []
        }))
        .unwrap();
        shorten_diagnostics(&mut d);
        for error in [&d.repos[0].fetch_error, &d.repos[0].closed_error] {
            assert_eq!(
                error.as_deref().unwrap().chars().count(),
                MAX_DIAGNOSTIC + 1
            );
        }
        assert!(validate(&d, d.generated_at).is_ok());
    }

    /// The service files a repository's data under the spelling the
    /// snapshot lists it by; a PR listed under another spelling would pass
    /// here and then vanish from the view.
    #[test]
    fn a_pr_under_another_spelling_of_its_repository_is_refused() {
        let mut d = crate::testdata::fixture();
        assert!(validate(&d, d.generated_at).is_ok());
        let pr = &mut d.prs[0];
        pr.repo = "Dashpay/Platform".into();
        pr.key = format!("Dashpay/Platform#{}", pr.number);
        assert!(validate(&d, d.generated_at).is_err());
    }

    #[test]
    fn a_milestone_title_is_bounded_like_a_pr_title() {
        let mut d = crate::testdata::fixture();
        d.prs[0].milestone = Some(Some("v5.0.0".into()));
        assert!(validate(&d, d.generated_at).is_ok());
        d.prs[0].milestone = Some(Some("x".repeat(MAX_TITLE + 1)));
        assert!(validate(&d, d.generated_at).is_err());
    }

    /// However long the configured job timeout, binding a snapshot to its
    /// token must not overflow.
    #[test]
    fn an_absurd_job_timeout_does_not_overflow() {
        let mut d = crate::testdata::fixture();
        d.commit = Some("0123456789abcdef0123456789abcdef01234567".into());
        let token = Verified {
            sha: "0123456789abcdef0123456789abcdef01234567".into(),
            issued_at: d.generated_at,
            token_id: "id".into(),
        };
        assert!(bind(&d, &token, Duration::from_secs(u64::MAX)).is_ok());
    }

    #[test]
    fn closed_since_must_lie_between_earliest_and_generated_at() {
        let mut d = crate::testdata::fixture();
        d.closed_since = Some(d.generated_at - TimeDelta::days(30));
        assert!(validate(&d, d.generated_at).is_ok());
        d.closed_since = Some(d.generated_at);
        assert!(validate(&d, d.generated_at).is_ok());
        d.closed_since = Some(d.generated_at + TimeDelta::seconds(1));
        assert!(validate(&d, d.generated_at).is_err());
        d.closed_since = Some(EARLIEST - TimeDelta::seconds(1));
        assert!(validate(&d, d.generated_at).is_err());
    }
}
