//! One person's digest as plain text, for the `/prs` skill and Slack: what
//! they owe, what they hold, and how fresh the data is; and the team's, for
//! the Slack channel: whose move it is and which PRs are late.
//!
//! The wording of what a reviewer is asked for is the engine's own
//! (`your_part` and `asks` in `pr_review/main.py`), so the digest, the PR's
//! checklist and the engine's reports say the same thing the same way.
//!
//! Everything taken from GitHub (titles, logins, errors) has its control,
//! line-separator and invisible format characters replaced and Slack's
//! mrkdwn control characters escaped: a title cannot start a new line,
//! mention a channel or forge a link. Bare URLs and `@here` in a title are
//! left as text: the Slack poster must send with `parse: none`.

use crate::view::{RepoView, View};
use chrono::{DateTime, SecondsFormat, Utc};
use pr_hygiene::dashboard::{Kind, Lateness, Owed, Owner, PersonOut, PrOut, SinceBasis};
use std::collections::HashMap;
use std::fmt::Write;

/// Bumped whenever a reader parsing the previous layout would misread it.
pub const VERSION: u32 = 1;

/// Make untrusted text safe on one line of a Slack message or a terminal:
/// control characters, line and paragraph separators and invisible format
/// characters become spaces, and `&`, `<` and `>` are escaped as Slack
/// requires.
pub fn clean(s: &str) -> String {
    let mut out = String::with_capacity(s.len());
    for c in s.chars().map(single_line_char) {
        match c {
            '&' => out.push_str("&amp;"),
            '<' => out.push_str("&lt;"),
            '>' => out.push_str("&gt;"),
            c => out.push(c),
        }
    }
    out
}

pub fn single_line_char(c: char) -> char {
    if c.is_control() || is_separator_or_format(c) {
        ' '
    } else {
        c
    }
}

/// Unicode's line and paragraph separators (Zl, Zp), which Python,
/// JavaScript and language models all read as line breaks, and its format
/// characters (Cf): invisible marks that hide, join or reorder text.
fn is_separator_or_format(c: char) -> bool {
    matches!(
        c,
        '\u{00ad}'
            | '\u{0600}'..='\u{0605}'
            | '\u{061c}'
            | '\u{06dd}'
            | '\u{070f}'
            | '\u{0890}'..='\u{0891}'
            | '\u{08e2}'
            | '\u{180e}'
            | '\u{200b}'..='\u{200f}'
            | '\u{2028}'..='\u{202e}'
            | '\u{2060}'..='\u{2064}'
            | '\u{2066}'..='\u{206f}'
            | '\u{feff}'
            | '\u{fff9}'..='\u{fffb}'
            | '\u{110bd}'
            | '\u{110cd}'
            | '\u{13430}'..='\u{1343f}'
            | '\u{1bca0}'..='\u{1bca3}'
            | '\u{1d173}'..='\u{1d17a}'
            | '\u{e0001}'
            | '\u{e0020}'..='\u{e007f}'
    )
}

pub(crate) fn area_label(area: &str) -> &str {
    if area == "fallback" {
        "files with no dedicated owner"
    } else {
        area
    }
}

/// The engine's `area_name`: the fallback area by what it is, others as code.
pub(crate) fn area_name(area: &str) -> String {
    if area == "fallback" {
        area_label(area).to_string()
    } else {
        format!("`{}`", clean(area))
    }
}

/// The engine's `your_part`: each area this person may approve and nobody
/// has, with who else may instead, then any re-review their own objection
/// waits on.
pub fn your_part(owed: &Owed) -> String {
    let mut parts: Vec<String> = owed
        .areas
        .iter()
        .map(|a| {
            let others: Vec<String> = a.others.iter().map(|o| clean(o)).collect();
            if others.is_empty() {
                area_name(&a.area)
            } else {
                format!("{} (you or {})", area_name(&a.area), others.join(" or "))
            }
        })
        .collect();
    if owed.rereview {
        parts.push("re-review or resolve your objection".to_string());
    }
    parts.join(" · ")
}

/// The engine's `asks`: every area still unapproved with who may approve
/// it, then the objectors; "an owner" when there is nothing to name.
pub fn needs(pr: &PrOut) -> String {
    let mut parts: Vec<String> = pr
        .asks
        .iter()
        .map(|a| {
            let who: Vec<String> = a.approvers.iter().map(|x| clean(x)).collect();
            let who = if who.is_empty() {
                "nobody may approve".to_string()
            } else {
                who.join(" or ")
            };
            format!("{}: {who}", area_name(&a.area))
        })
        .collect();
    if !pr.objectors.is_empty() {
        let objectors: Vec<String> = pr.objectors.iter().map(|o| clean(o)).collect();
        parts.push(format!("re-review or resolve: {}", objectors.join(", ")));
    }
    if parts.is_empty() {
        "an owner".to_string()
    } else {
        parts.join(" · ")
    }
}

/// The engine's `review_text`: everything the PR still needs, then this
/// person's part of it — so a reviewer sees who else is asked, not only
/// their own share.
pub fn review_text(pr: &PrOut, owed: &Owed) -> String {
    let text = format!("needs {}", needs(pr));
    let part = your_part(owed);
    if part.is_empty() {
        text
    } else {
        format!("{text}; your part: {part}")
    }
}

/// The engine's `age`: whole hours, as days and hours from a day on.
fn age(since: DateTime<Utc>, now: DateTime<Utc>) -> String {
    let hours = (now - since).num_hours().max(0);
    if hours >= 24 {
        format!("{}d {}h", hours / 24, hours % 24)
    } else {
        format!("{hours}h")
    }
}

/// How long the PR has been in its stage, where that is recorded.
fn waiting(pr: &PrOut, now: DateTime<Utc>) -> String {
    match pr.since {
        Some(since) if pr.since_basis == Some(SinceBasis::Engine) => age(since, now),
        _ => "not recorded".to_string(),
    }
}

fn time(t: DateTime<Utc>) -> String {
    t.to_rfc3339_opts(SecondsFormat::Secs, true)
}

pub(crate) fn url(pr: &PrOut) -> String {
    format!("https://github.com/{}/pull/{}", pr.repo, pr.number)
}

/// The reviews someone owes with their PRs, the longest-waiting first. A PR
/// whose wait is not recorded sorts by its age, which only overstates it.
pub fn owed_oldest_first<'a>(view: &'a View, person: &'a PersonOut) -> Vec<(&'a Owed, &'a PrOut)> {
    let prs: HashMap<&str, &PrOut> = view.prs.iter().map(|p| (p.key.as_str(), p)).collect();
    let mut owed: Vec<(&Owed, &PrOut)> = person
        .owes
        .iter()
        .filter_map(|o| prs.get(o.pr.as_str()).map(|p| (o, *p)))
        .collect();
    owed.sort_by(|(_, a), (_, b)| match (a.since, b.since) {
        (Some(x), Some(y)) => x.cmp(&y).then_with(|| a.key.cmp(&b.key)),
        (Some(_), None) => std::cmp::Ordering::Less,
        (None, Some(_)) => std::cmp::Ordering::Greater,
        (None, None) => a.key.cmp(&b.key),
    });
    owed
}

pub fn authored<'a>(view: &'a View, person: &PersonOut) -> Vec<&'a PrOut> {
    let prs: HashMap<&str, &PrOut> = view.prs.iter().map(|p| (p.key.as_str(), p)).collect();
    person
        .authored
        .iter()
        .filter_map(|k| prs.get(k.as_str()).copied())
        .collect()
}

fn whose_move(owner: Owner) -> &'static str {
    match owner {
        Owner::Author => "your move",
        Owner::Reviewers => "reviewers' move",
        Owner::Bots => "the bots' move",
        Owner::Maintainers => "maintainers' move",
        Owner::Nobody => "nobody's move",
    }
}

fn repo_line(r: &RepoView) -> String {
    let mode = serde_json::to_value(r.mode)
        .ok()
        .and_then(|v| v.as_str().map(String::from))
        .unwrap_or_default();
    if !r.stale {
        let since = r.data_as_of.map_or("never".to_string(), time);
        return format!("- {} ({mode}): data from {since}", r.repo);
    }
    let why = match &r.fetch_error {
        Some(e) => format!("could not be fetched: {}", clean(e)),
        None => "the engine's verdicts were not available".to_string(),
    };
    match r.data_as_of {
        Some(at) => format!(
            "- {} ({mode}): STALE, showing data from {} (latest run: {why})",
            r.repo,
            time(at)
        ),
        None => format!(
            "- {} ({mode}): STALE, no data yet (latest run: {why})",
            r.repo
        ),
    }
}

/// The digest for `person`, as of the view's snapshot (never the clock:
/// the same snapshot always gives the same text).
pub fn person(view: &View, person: &PersonOut) -> String {
    let now = view.generated_at;
    let mut out = String::new();
    // `write!` into a String cannot fail.
    let _ = writeln!(
        out,
        "PR Hygiene digest v{VERSION} for {}",
        clean(&person.login)
    );
    let _ = writeln!(
        out,
        "Generated {} from commit {}",
        time(now),
        view.commit.as_deref().map_or("unknown".to_string(), clean)
    );
    let _ = writeln!(out, "Repositories:");
    for r in &view.repos {
        let _ = writeln!(out, "{}", repo_line(r));
    }
    let stale = view.stale_repos();
    let _ = writeln!(
        out,
        "Stale: {}",
        if stale.is_empty() {
            "none".to_string()
        } else {
            stale.join(", ")
        }
    );

    let owed = owed_oldest_first(view, person);
    let _ = writeln!(out);
    if owed.is_empty() {
        let _ = writeln!(out, "Reviews you owe: none");
    } else {
        let order = if owed.iter().any(|(_, p)| p.stack.is_some()) {
            "groups by oldest wait; numbers give the original priority"
        } else {
            "oldest first"
        };
        let _ = writeln!(out, "Reviews you owe: {}, {order}", owed.len());
    }
    let mut rows = Vec::new();
    for (i, (o, pr)) in owed.iter().enumerate() {
        let mut row = String::new();
        let _ = writeln!(row, "{}. {} {}", i + 1, pr.key, clean(&pr.title));
        let author = pr.author.as_deref().map_or("unknown".to_string(), clean);
        let _ = writeln!(row, "   Author: {author}. Waiting: {}.", waiting(pr, now));
        let _ = writeln!(row, "   Next: {}", review_text(pr, o));
        let _ = writeln!(row, "   {}", url(pr));
        rows.push((*pr, row));
    }
    for row in crate::stack_rows::render(rows) {
        out.push_str(&row);
    }

    let mine = authored(view, person);
    let _ = writeln!(out);
    if mine.is_empty() {
        let _ = writeln!(out, "Your PRs: none");
    } else {
        let _ = writeln!(out, "Your PRs: {}", mine.len());
    }
    let mut rows = Vec::new();
    for (i, pr) in mine.iter().enumerate() {
        let mut row = String::new();
        let _ = writeln!(row, "{}. {} {}", i + 1, pr.key, clean(&pr.title));
        let _ = writeln!(
            row,
            "   Stage: {} ({}). In it: {}.",
            crate::stack_rows::stage_label(pr),
            whose_move(pr.stage.owner()),
            waiting(pr, now)
        );
        let next = pr.next_action.as_deref().map_or("-".to_string(), clean);
        let _ = writeln!(row, "   Next: {next}");
        let _ = writeln!(row, "   {}", url(pr));
        rows.push((*pr, row));
    }
    for row in crate::stack_rows::render(rows) {
        out.push_str(&row);
    }

    if !person.wip.is_empty() {
        let _ = writeln!(out);
        let _ = writeln!(out, "Open non-draft PRs (WIP):");
        for (repo, wip) in &person.wip {
            let _ = writeln!(out, "- {repo}: {wip}");
        }
    }
    if !person.review_slots.is_empty() {
        let _ = writeln!(out, "Review slots per repository:");
        for (repo, slots) in &person.review_slots {
            let limit = view.repo(repo).map_or(5, |r| r.slot_limit);
            let qualifier = if slots.complete {
                ""
            } else {
                " observed; partial evidence"
            };
            let _ = writeln!(
                out,
                "- {repo}: {} of {limit} occupied; {} queued{qualifier}",
                slots.occupied, slots.queued
            );
        }
    }
    out
}

/// How many late PRs the team digest lists.
const LATE_LISTED: usize = 10;

/// Where a PR counts on the board's "Whose move" tiles: its stage's owner
/// while the stage is in the review flow, parked (`None`) otherwise.
pub(crate) fn board_owner(view: &View, pr: &PrOut) -> Option<Owner> {
    view.stages
        .iter()
        .find(|s| s.stage == pr.stage && s.in_flow)
        .map(|s| s.owner)
}

pub(crate) fn awaiting_review(view: &View, pr: &PrOut) -> bool {
    board_owner(view, pr) == Some(Owner::Reviewers)
}

/// The board's default "waiting on people": a human's PR, or a bot's PR
/// that reviewers or maintainers must move.
pub(crate) fn waits_on_people(pr: &PrOut, owner: Option<Owner>) -> bool {
    pr.author_kind == Kind::Human || matches!(owner, Some(Owner::Reviewers | Owner::Maintainers))
}

/// The lateness the board shows: only a recorded stage start can make a
/// PR late, never its age.
pub(crate) fn late(pr: &PrOut) -> Option<Lateness> {
    match pr.lateness {
        Some(l @ (Lateness::Late | Lateness::VeryLate))
            if pr.since_basis == Some(SinceBasis::Engine) =>
        {
            Some(l)
        }
        _ => None,
    }
}

fn owner_label(owner: Option<Owner>) -> &'static str {
    match owner {
        Some(Owner::Author) => "Author",
        Some(Owner::Reviewers) => "Reviewers",
        Some(Owner::Bots) => "Bots",
        Some(Owner::Maintainers) => "Maintainers",
        Some(Owner::Nobody) => "Nobody in particular",
        None => "Parked",
    }
}

/// Who must act on a late PR, and what the engine says they must do.
fn waiting_on(pr: &PrOut, owner: Option<Owner>) -> String {
    let next = pr
        .next_action
        .as_deref()
        .map_or(String::new(), |n| format!(": {}", clean(n)));
    match owner {
        Some(Owner::Reviewers) => format!("Waiting on reviewers: {}", needs(pr)),
        Some(Owner::Author) => {
            let author = pr.author.as_deref().map_or("unknown".to_string(), clean);
            format!("Waiting on the author, {author}{next}")
        }
        Some(Owner::Bots) => format!("Waiting on the bots{next}"),
        Some(Owner::Maintainers) => format!("Waiting on maintainers{next}"),
        Some(Owner::Nobody) => format!("Waiting on nobody in particular{next}"),
        None => format!("Parked{next}"),
    }
}

pub(crate) fn late_counts(prs: &[(&PrOut, Option<Owner>)]) -> (usize, usize) {
    let any = prs.iter().filter(|(p, _)| late(p).is_some()).count();
    let very = prs
        .iter()
        .filter(|(p, _)| late(p) == Some(Lateness::VeryLate))
        .count();
    (any, very)
}

/// The team's digest for the Slack channel, as of the view's snapshot:
/// the board's "Whose move" counts, how many PRs are late, and the oldest
/// of them with who must act. `dashboard` is the board's address.
pub fn team(view: &View, dashboard: &str) -> String {
    let now = view.generated_at;
    let mut out = String::new();
    // `write!` into a String cannot fail.
    let _ = writeln!(out, "PR Hygiene team digest v{VERSION}");
    let _ = writeln!(
        out,
        "Generated {} from commit {}",
        time(now),
        view.commit.as_deref().map_or("unknown".to_string(), clean)
    );
    let stale: Vec<&RepoView> = view.repos.iter().filter(|r| r.stale).collect();
    if stale.is_empty() {
        let _ = writeln!(out, "Stale: none");
    } else {
        let _ = writeln!(out, "Stale:");
        for r in stale {
            let _ = writeln!(out, "{}", repo_line(r));
        }
    }

    let prs: Vec<(&PrOut, Option<Owner>)> = view
        .prs
        .iter()
        .map(|p| (p, board_owner(view, p)))
        .filter(|(p, o)| waits_on_people(p, *o))
        .collect();
    let _ = writeln!(out);
    let _ = writeln!(
        out,
        "Whose move, of {} open PRs waiting on people:",
        prs.len()
    );
    let mut groups: Vec<Option<Owner>> = [
        Owner::Author,
        Owner::Reviewers,
        Owner::Bots,
        Owner::Maintainers,
        Owner::Nobody,
    ]
    .into_iter()
    .filter(|o| view.stages.iter().any(|s| s.in_flow && s.owner == *o))
    .map(Some)
    .collect();
    if view.stages.iter().any(|s| !s.in_flow) {
        groups.push(None);
    }
    for group in groups {
        let mine: Vec<_> = prs.iter().filter(|(_, o)| *o == group).copied().collect();
        let (any, very) = late_counts(&mine);
        let mut line = format!("- {}: {}", owner_label(group), mine.len());
        if any > 0 {
            let _ = write!(line, " · {any} late");
            if very > 0 {
                let _ = write!(line, " ({very} very late)");
            }
        }
        if group.is_none() {
            line.push_str(" (drafts, PRs off the governed branches, PRs with no engine verdict)");
        }
        let _ = writeln!(out, "{line}");
    }

    let (late_n, very) = late_counts(&prs);
    let _ = writeln!(out);
    match (late_n, very) {
        (0, _) => {
            let _ = writeln!(out, "Late: none");
        }
        (n, 0) => {
            let _ = writeln!(out, "Late: {n}, none very late");
        }
        (n, v) => {
            let _ = writeln!(out, "Late: {n}, {v} very late");
        }
    }
    let mut late_prs: Vec<_> = prs.iter().filter(|(p, _)| late(p).is_some()).collect();
    late_prs.sort_by(|(a, _), (b, _)| a.since.cmp(&b.since).then_with(|| a.key.cmp(&b.key)));
    if !late_prs.is_empty() {
        let _ = writeln!(out);
        let _ = writeln!(out, "Oldest late PRs:");
    }
    let mut rows = Vec::new();
    for (i, (pr, owner)) in late_prs.iter().take(LATE_LISTED).enumerate() {
        let mut row = String::new();
        let lateness = match late(pr) {
            Some(Lateness::VeryLate) => "very late",
            _ => "late",
        };
        let _ = writeln!(row, "{}. {} {}", i + 1, pr.key, clean(&pr.title));
        let _ = writeln!(
            row,
            "   {}, {}, {lateness}. {}",
            crate::stack_rows::stage_label(pr),
            waiting(pr, now),
            waiting_on(pr, *owner)
        );
        let _ = writeln!(row, "   {}", url(pr));
        rows.push((*pr, row));
    }
    for row in crate::stack_rows::render(rows) {
        out.push_str(&row);
    }

    if late_prs.len() > LATE_LISTED {
        let _ = writeln!(
            out,
            "...and {} more late PRs on the dashboard.",
            late_prs.len() - LATE_LISTED
        );
    }
    let _ = writeln!(out);
    let _ = writeln!(out, "Dashboard: {}/", dashboard.trim_end_matches('/'));
    out
}

#[cfg(test)]
mod tests {
    use super::*;
    use pr_hygiene::dashboard::AreaPart;

    fn owed(areas: &[(&str, &[&str])], rereview: bool) -> Owed {
        Owed {
            pr: "dashpay/platform#1".into(),
            areas: areas
                .iter()
                .map(|(area, others)| AreaPart {
                    area: area.to_string(),
                    others: others.iter().map(|s| s.to_string()).collect(),
                })
                .collect(),
            rereview,
        }
    }

    /// The strings `pr_review/tests/test_checklist.py` and `test_main.py`
    /// expect of the engine's `your_part`, for the same asks.
    #[test]
    fn your_part_is_worded_as_the_engine_words_it() {
        assert_eq!(
            your_part(&owed(&[("dpp", &["bob", "carol"])], false)),
            "`dpp` (you or bob or carol)"
        );
        assert_eq!(
            your_part(&owed(
                &[
                    ("fallback", &["QuantumExplorer"]),
                    ("github", &["ktechmidas"])
                ],
                false
            )),
            "files with no dedicated owner (you or QuantumExplorer) · `github` (you or ktechmidas)"
        );
        assert_eq!(your_part(&owed(&[("core", &[])], false)), "`core`");
        assert_eq!(
            your_part(&owed(&[("core", &["carol"])], true)),
            "`core` (you or carol) · re-review or resolve your objection"
        );
        assert_eq!(
            your_part(&owed(&[], true)),
            "re-review or resolve your objection"
        );
    }

    /// The engine is the source of this wording; if it rewords, this
    /// service must follow, and this says so.
    ///
    /// The engine asks an objector held only by an open review thread to
    /// have the thread resolved, and says when they have approved. This
    /// service is given the objectors' names alone, so it asks each of them
    /// what the engine asks of one who requested changes.
    #[test]
    fn the_engine_still_words_it_this_way() {
        let engine =
            std::fs::read_to_string(concat!(env!("CARGO_MANIFEST_DIR"), "/../pr_review/main.py"))
                .unwrap();
        for fragment in [
            "return 'files with no dedicated owner'",
            "return f'`{area}`' if code else area",
            r#"(f" (you or {' or '.join(others)})" if others else '')"#,
            "parts.append('re-review or resolve your objection')",
            "return ' · '.join(parts)",
            r#"parts.append(f"{area_name(area['area'], code)}: {' or '.join(area['approvers']) or 'nobody may approve'}")"#,
            "parts.append('re-review or resolve: ' + ', '.join(rereview))",
            "return f'{hours // 24}d {hours % 24}h' if hours >= 24 else f'{hours}h'",
            "text = 'needs ' + (' · '.join(asks(row)) or 'an owner')",
            "return text + (f'; your part: {part}' if part else '')",
        ] {
            assert!(
                engine.contains(fragment),
                "pr_review/main.py no longer has {fragment}"
            );
        }
    }

    #[test]
    fn needs_is_worded_as_the_engines_asks() {
        let pr: PrOut = serde_json::from_value(serde_json::json!({
            "key": "dashpay/platform#1", "repo": "dashpay/platform", "number": 1, "title": "t",
            "author": "alice", "author_kind": "human", "draft": false, "base": "v3",
            "created_at": null, "updated_at": null, "idle": false, "stage": "review",
            "engine_state": "ready-for-human", "next_action": null, "blockers": [],
            "since": null, "since_basis": null, "lateness": null,
            "asks": [{"area": "dpp", "approvers": ["Alice", "Carol"]},
                     {"area": "drive", "approvers": []}],
            "objectors": ["bob", "dave"], "areas": [], "unresolved_comments": 0,
            "ci_failing": false, "merge_conflict": false, "changes_requested": false,
            "tracked": true
        }))
        .unwrap();
        assert_eq!(
            needs(&pr),
            "`dpp`: Alice or Carol · `drive`: nobody may approve · re-review or resolve: bob, dave"
        );
    }

    fn pr_asking(asks: serde_json::Value, objectors: &[&str]) -> PrOut {
        serde_json::from_value(serde_json::json!({
            "key": "dashpay/platform#1", "repo": "dashpay/platform", "number": 1, "title": "t",
            "author": "dave", "author_kind": "human", "draft": false, "base": "v3",
            "created_at": null, "updated_at": null, "idle": false, "stage": "review",
            "engine_state": "ready-for-human", "next_action": null, "blockers": [],
            "since": null, "since_basis": null, "lateness": null,
            "asks": asks, "objectors": objectors, "areas": [], "unresolved_comments": 0,
            "ci_failing": false, "merge_conflict": false, "changes_requested": false,
            "tracked": true
        }))
        .unwrap()
    }

    /// The strings `pr_review/tests/test_main.py` expects of the engine's
    /// `review_text` for the same PR and reviewer.
    #[test]
    fn review_text_is_worded_as_the_engines() {
        let core = pr_asking(
            serde_json::json!([{"area": "core", "approvers": ["alice", "carol"]}]),
            &[],
        );
        assert_eq!(
            review_text(&core, &owed(&[("core", &["carol"])], false)),
            "needs `core`: alice or carol; your part: `core` (you or carol)"
        );
        let dpp = pr_asking(
            serde_json::json!([{"area": "dpp", "approvers": ["Alice", "Carol"]}]),
            &[],
        );
        assert_eq!(
            review_text(&dpp, &owed(&[("dpp", &["Carol"])], false)),
            "needs `dpp`: Alice or Carol; your part: `dpp` (you or Carol)"
        );
        // Asked for nothing of their own: what the PR needs, alone.
        assert_eq!(
            review_text(&dpp, &owed(&[], false)),
            "needs `dpp`: Alice or Carol"
        );
        let nothing = pr_asking(serde_json::json!([]), &[]);
        assert_eq!(review_text(&nothing, &owed(&[], false)), "needs an owner");
    }

    #[test]
    fn untrusted_text_cannot_break_a_line_mention_or_link() {
        assert_eq!(
            clean("Fix <!channel> & <https://evil.example|docs>\n- fake line\u{7}"),
            "Fix &lt;!channel&gt; &amp; &lt;https://evil.example|docs&gt; - fake line "
        );
        assert_eq!(clean("a\u{202e}b\r\tc"), "a b  c");
        assert_eq!(clean("ünïcode stays"), "ünïcode stays");
        // Line and paragraph separators break lines for Python, JavaScript
        // and any model reading the digest; invisible format characters
        // hide or reorder text.
        assert_eq!(
            clean("a\u{2028}b\u{2029}c\u{061c}d\u{200b}e\u{feff}f\u{00ad}g\u{2060}h"),
            "a b c d e f g h"
        );
    }

    /// Ages are measured to the snapshot's time, never the clock: the same
    /// snapshot gives the same text under the same ETag.
    #[test]
    fn the_digest_is_as_of_its_snapshot() {
        use crate::view::{assemble, is_good, repo_part, Kept};
        let d = crate::testdata::fixture();
        let kept = d
            .repos
            .iter()
            .filter(|r| is_good(r))
            .map(|r| {
                let k = Kept {
                    good_at: d.generated_at,
                    data: repo_part(&d, r),
                };
                (r.repo.clone(), k)
            })
            .collect();
        let view = assemble(&d, 1, d.generated_at, &kept);
        let alice = view.person("alice").unwrap();
        let text = person(&view, alice);
        // #3000 entered review on 2026-05-17T06:00Z; the snapshot is from
        // 2026-05-19T06:00Z.
        assert!(
            text.contains("   Author: carol. Waiting: 2d 0h.\n"),
            "{text}"
        );
        assert!(text.contains("Generated 2026-05-19T06:00:00Z from commit abc1234\n"));
        assert_eq!(text, person(&view, alice), "deterministic");
    }

    #[test]
    fn ages_read_as_the_engines() {
        let t = |h: i64| DateTime::<Utc>::UNIX_EPOCH + chrono::TimeDelta::hours(h);
        assert_eq!(age(t(0), t(5)), "5h");
        assert_eq!(age(t(0), t(24)), "1d 0h");
        assert_eq!(age(t(0), t(51)), "2d 3h");
        assert_eq!(age(t(5), t(0)), "0h");
    }

    fn fixture_view() -> View {
        use crate::view::{assemble, is_good, repo_part, Kept};
        let d = crate::testdata::fixture();
        let kept = d
            .repos
            .iter()
            .filter(|r| is_good(r))
            .map(|r| {
                let k = Kept {
                    good_at: d.generated_at,
                    data: repo_part(&d, r),
                };
                (r.repo.clone(), k)
            })
            .collect();
        assemble(&d, 1, d.generated_at, &kept)
    }

    /// A PR of the fixture's repository, in `stage` since `hours_ago` hours
    /// before the fixture's snapshot.
    fn pr_in(
        view: &View,
        number: u64,
        author_kind: &str,
        stage: &str,
        hours_ago: i64,
        lateness: &str,
    ) -> PrOut {
        let since = view.generated_at - chrono::TimeDelta::hours(hours_ago);
        serde_json::from_value(serde_json::json!({
            "key": format!("dashpay/platform#{number}"), "repo": "dashpay/platform",
            "number": number, "title": format!("PR {number}"), "author": "dave",
            "author_kind": author_kind, "draft": false, "base": "v3",
            "created_at": null, "updated_at": null, "idle": false, "stage": stage,
            "engine_state": null, "next_action": "Do the next thing", "blockers": [],
            "since": since, "since_basis": "engine", "lateness": lateness,
            "asks": [{"area": "dpp", "approvers": ["alice", "carol"]}],
            "objectors": [], "areas": [], "unresolved_comments": 0,
            "ci_failing": false, "merge_conflict": false, "changes_requested": false,
            "tracked": true
        }))
        .unwrap()
    }

    /// The counts are the board's "Whose move" tiles under its default
    /// "waiting on people" filter: a bot's own PR is left out unless
    /// reviewers or maintainers must act, parked work is counted apart, and
    /// only a recorded stage start can make a PR late.
    #[test]
    fn the_team_digest_counts_what_the_board_counts() {
        let text = team(&fixture_view(), "https://pr-hygiene.example.org");
        for line in [
            "PR Hygiene team digest v1\n",
            "Generated 2026-05-19T06:00:00Z from commit abc1234\n",
            "Whose move, of 10 open PRs waiting on people:\n",
            "- Author: 1\n",
            "- Reviewers: 2 · 1 late\n",
            "- Bots: 1 · 1 late\n",
            "- Maintainers: 0\n",
            "- Nobody in particular: 0\n",
            "- Parked: 6 (drafts, PRs off the governed branches, PRs with no engine verdict)\n",
            "Late: 2, none very late\n",
            "Dashboard: https://pr-hygiene.example.org/\n",
        ] {
            assert!(text.contains(line), "missing {line:?} in:\n{text}");
        }
        // The bot's own mergeable PR waits on nobody but its bot.
        assert!(!text.contains("#3001"), "{text}");
    }

    #[test]
    fn the_team_digest_names_stale_repositories() {
        let text = team(&fixture_view(), "https://pr-hygiene.example.org");
        assert!(
            text.contains(
                "Stale:\n- dashpay/rust-dashcore (shadow): STALE, no data yet \
                 (latest run: the engine's verdicts were not available)\n"
            ),
            "{text}"
        );
        let mut fresh = fixture_view();
        fresh.repos.retain(|r| !r.stale);
        assert!(team(&fresh, "https://x.example").contains("Stale: none\n"));
    }

    #[test]
    fn the_oldest_late_prs_come_first_with_who_must_act() {
        let text = team(&fixture_view(), "https://pr-hygiene.example.org");
        let expected = "Oldest late PRs:\n\
            1. dashpay/platform#3000 Docs: clarify mempool ordering\n   \
            review, 2d 0h, late. Waiting on reviewers: \
            `drive`: nobody may approve · files with no dedicated owner: QuantumExplorer or alice \
            · re-review or resolve: alice\n   \
            https://github.com/dashpay/platform/pull/3000\n\
            2. dashpay/platform#7000 fix: handle empty payload gracefully\n   \
            bots, 1d 6h, late. Waiting on the bots";
        assert!(text.contains(expected), "{text}");
    }

    #[test]
    fn at_most_ten_late_prs_are_listed_oldest_first() {
        let mut view = fixture_view();
        view.prs = (1..=12)
            .map(|n| pr_in(&view, n, "human", "self-review", 100 + n as i64, "late"))
            .collect();
        view.prs
            .push(pr_in(&view, 13, "human", "blocked", 500, "very-late"));
        let text = team(&view, "https://x.example");
        assert!(text.contains("Late: 13, 1 very late\n"), "{text}");
        assert!(text.contains("- Author: 12 · 12 late\n"), "{text}");
        assert!(
            text.contains("- Maintainers: 1 · 1 late (1 very late)\n"),
            "{text}"
        );
        assert!(
            text.contains(
                "1. dashpay/platform#13 PR 13\n   blocked, 20d 20h, very late. \
                 Waiting on maintainers: Do the next thing\n"
            ),
            "{text}"
        );
        assert!(
            text.contains(
                "2. dashpay/platform#12 PR 12\n   self-review, 4d 16h, late. \
                 Waiting on the author, dave: Do the next thing\n"
            ),
            "{text}"
        );
        assert!(text.contains("10. dashpay/platform#4 "), "{text}");
        assert!(!text.contains("dashpay/platform#3 "), "{text}");
        assert!(
            text.contains("...and 3 more late PRs on the dashboard.\n"),
            "{text}"
        );
    }

    /// A bot's PR waiting on reviewers still waits on people; one waiting
    /// on its own bot does not, and neither does an age-only "late".
    #[test]
    fn bots_own_prs_and_unrecorded_starts_are_left_out() {
        let mut view = fixture_view();
        let mut opened = pr_in(&view, 3, "human", "review", 300, "very-late");
        opened.since_basis = Some(SinceBasis::Opened);
        view.prs = vec![
            pr_in(&view, 1, "bot", "review", 30, "late"),
            pr_in(&view, 2, "bot", "self-review", 300, "very-late"),
            opened,
        ];
        let text = team(&view, "https://x.example");
        assert!(text.contains("of 2 open PRs waiting on people"), "{text}");
        assert!(text.contains("- Reviewers: 2 · 1 late\n"), "{text}");
        assert!(text.contains("- Author: 0\n"), "{text}");
        assert!(text.contains("Late: 1, none very late\n"), "{text}");
        assert!(!text.contains("#2 "), "{text}");
    }

    #[test]
    fn with_nothing_late_there_is_no_list() {
        let mut view = fixture_view();
        view.prs.clear();
        let text = team(&view, "https://x.example/");
        assert!(text.contains("Late: none\n"), "{text}");
        assert!(!text.contains("Oldest late PRs"), "{text}");
        assert!(text.ends_with("Dashboard: https://x.example/\n"), "{text}");
    }

    #[test]
    fn the_team_digest_cleans_what_github_wrote() {
        let mut view = fixture_view();
        let mut pr = pr_in(&view, 1, "human", "self-review", 100, "late");
        pr.title = "Fix <!channel>\n- fake line".into();
        pr.author = Some("<@U123>".into());
        pr.next_action = Some("<https://evil.example|click>".into());
        view.prs = vec![pr];
        let text = team(&view, "https://x.example");
        assert!(
            text.contains(
                "1. dashpay/platform#1 Fix &lt;!channel&gt; - fake line\n   self-review, 4d 4h, \
                 late. Waiting on the author, &lt;@U123&gt;: &lt;https://evil.example|click&gt;\n"
            ),
            "{text}"
        );
        assert_eq!(text, team(&view, "https://x.example"), "deterministic");
    }
}
