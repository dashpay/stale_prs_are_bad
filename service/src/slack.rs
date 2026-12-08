//! The digests as Slack messages: short, linked, and in Slack's own markup.
//! Same data and the same cleaning as `digest`; only the layout differs.
//!
//! Every link is `<url|label>` with a URL and label this module builds
//! itself — a GitHub PR URL from the repository and number, or the board's
//! own address — never anything taken from a title. Everything taken from
//! GitHub passes through `digest::clean`, so it cannot open a link, mention
//! anyone or start a line. The poster sends it with `parse: none`.

use crate::digest::{
    authored, board_owner, clean, late, late_counts, owed_oldest_first, url, waits_on_people,
    your_part,
};
use crate::view::View;
use chrono::{DateTime, Utc};
use pr_hygiene::dashboard::{Owner, PersonOut, PrOut, SinceBasis, Stage};

/// The most items a DM section lists; the rest are on the board.
const SECTION_ITEMS: usize = 3;
/// The most late PRs the channel summary lists; the rest are on the board.
const CHANNEL_ITEMS: usize = 3;
const TITLE_CHARS: usize = 70;
const NEXT_CHARS: usize = 90;

/// Whether `prefix` is a conventional commit type: `fix`, `feat(scope)`,
/// `feat(scope)!`.
fn is_commit_type(prefix: &str) -> bool {
    let prefix = prefix.strip_suffix('!').unwrap_or(prefix);
    let (kind, scope) = match prefix.split_once('(') {
        Some((kind, rest)) => match rest.strip_suffix(')') {
            Some(scope) if !scope.contains(['(', ')']) => (kind, scope),
            _ => return false,
        },
        None => (prefix, ""),
    };
    !kind.is_empty() && kind.chars().all(|c| c.is_ascii_lowercase()) && scope.len() <= 40
}

/// `text` cut to about `max` characters at a word, with `…`; cut before
/// cleaning, so an escape is never split.
fn shorten(text: &str, max: usize) -> String {
    if text.chars().count() <= max {
        return clean(text);
    }
    let head: String = text.chars().take(max).collect();
    let head = match head.rfind(' ') {
        Some(i) if head[i..].chars().count() <= 20 => &head[..i],
        _ => head.as_str(),
    };
    let head = head.trim_end_matches(|c: char| c.is_whitespace() || ",;:-".contains(c));
    format!("{}…", clean(head))
}

/// A PR's title for a list: without its commit type, about seventy
/// characters at most.
fn short_title(title: &str) -> String {
    let title = match title.split_once(": ") {
        Some((prefix, rest)) if is_commit_type(prefix) && !rest.trim().is_empty() => rest,
        _ => title,
    };
    shorten(title.trim(), TITLE_CHARS)
}

/// Whole hours under a day, whole days from a day on.
fn compact_age(since: DateTime<Utc>, now: DateTime<Utc>) -> String {
    let hours = (now - since).num_hours().max(0);
    if hours >= 24 {
        format!("{}d", hours / 24)
    } else {
        format!("{hours}h")
    }
}

/// How long the PR has been in its stage, where that is recorded.
fn stage_age(pr: &PrOut, now: DateTime<Utc>) -> Option<String> {
    match pr.since {
        Some(since) if pr.since_basis == Some(SinceBasis::Engine) => Some(compact_age(since, now)),
        _ => None,
    }
}

/// `<url|label>`, both built here; cleaned all the same, and a `|` that
/// could split the label from the URL is taken out of each.
fn link(url: &str, label: &str) -> String {
    format!(
        "<{}|{}>",
        clean(url).replace('|', "%7C"),
        clean(label).replace('|', "/")
    )
}

fn pr_link(pr: &PrOut) -> String {
    let name = pr
        .repo
        .rsplit_once('/')
        .map_or(pr.repo.as_str(), |(_, n)| n);
    link(&url(pr), &format!("{name}#{}", pr.number))
}

fn board(dashboard: &str) -> &str {
    dashboard.trim_end_matches('/')
}

fn stale_line(view: &View) -> Option<String> {
    let stale = view.stale_repos();
    (!stale.is_empty())
        .then(|| format!(":warning: data for {} is stale\n", clean(&stale.join(", "))))
}

/// A section: its heading, the first `SECTION_ITEMS` of `items`, then how
/// many more there are.
fn section(heading: &str, items: &[String]) -> String {
    let mut out = format!("{heading}\n");
    for item in items.iter().take(SECTION_ITEMS) {
        out.push_str(item);
        out.push('\n');
    }
    if items.len() > SECTION_ITEMS {
        out.push_str(&format!("+{} more\n", items.len() - SECTION_ITEMS));
    }
    out
}

/// One person's morning DM: the reviews they owe and their PRs that are
/// theirs to move, each list oldest first and cut to three; the rest are
/// on the board.
pub fn person(view: &View, person: &PersonOut, dashboard: &str) -> String {
    let now = view.generated_at;
    let mut head = format!(
        "*Good morning, {}!* Your PR Hygiene for today.\n",
        clean(&person.login)
    );
    if let Some(line) = stale_line(view) {
        head.push_str(&line);
    }
    let foot = format!(
        "\n{}\n",
        link(
            &format!("{}/#/people/{}", board(dashboard), person.login),
            "Open your page →"
        )
    );

    let owed: Vec<String> = owed_oldest_first(view, person)
        .into_iter()
        .map(|(o, pr)| {
            let mut line = format!("• {} {}", pr_link(pr), short_title(&pr.title));
            let part = your_part(o);
            if !part.is_empty() {
                line.push_str(&format!(" · your part: {part}"));
            }
            if let Some(age) = stage_age(pr, now) {
                line.push_str(&format!(" · waiting {age}"));
            }
            line
        })
        .collect();
    let mut mine: Vec<&PrOut> = authored(view, person)
        .into_iter()
        .filter(|pr| board_owner(view, pr) == Some(Owner::Author))
        .collect();
    mine.sort_by(|a, b| match (a.since, b.since) {
        (Some(x), Some(y)) => x.cmp(&y).then_with(|| a.key.cmp(&b.key)),
        (Some(_), None) => std::cmp::Ordering::Less,
        (None, Some(_)) => std::cmp::Ordering::Greater,
        (None, None) => a.key.cmp(&b.key),
    });
    let mine: Vec<String> = mine
        .into_iter()
        .map(|pr| {
            let mut line = format!("• {} {}", pr_link(pr), short_title(&pr.title));
            if let Some(next) = &pr.next_action {
                line.push_str(&format!(" · {}", shorten(next, NEXT_CHARS)));
            }
            if let Some(age) = stage_age(pr, now) {
                line.push_str(&format!(" · {age}"));
            }
            line
        })
        .collect();

    let mut sections = vec![];
    if !owed.is_empty() {
        sections.push((
            format!("*Reviews you owe ({})* oldest first", owed.len()),
            owed,
        ));
    }
    if !mine.is_empty() {
        sections.push((format!("*Your move on your PRs ({})*", mine.len()), mine));
    }
    let queued: Vec<_> = authored(view, person)
        .into_iter()
        .filter(|p| p.stage == Stage::Queued)
        .map(|p| format!("• {} {}", pr_link(p), short_title(&p.title)))
        .collect();
    if !queued.is_empty() {
        sections.push((
            format!("*Your PRs queued for review ({})*", queued.len()),
            queued,
        ));
    }
    let mut out = head;
    if sections.is_empty() {
        out.push_str("\nNothing waits on you today.\n");
    }
    for (heading, items) in sections {
        out.push('\n');
        out.push_str(&section(&heading, &items));
    }
    for (repo, slots) in &person.review_slots {
        let limit = view.repo(repo).map_or(5, |r| r.slot_limit);
        let qualifier = if slots.complete {
            ""
        } else {
            " (observed; partial evidence)"
        };
        out.push_str(&format!(
            "\n{}: {} of {limit} review slots occupied; {} queued{qualifier}\n",
            clean(repo),
            slots.occupied,
            slots.queued
        ));
    }
    out.push_str(&foot);
    out
}

/// Who a late PR waits on: its author on the author's move, else the
/// reviewers it asks, three at most.
fn owed_by(pr: &PrOut, owner: Option<Owner>) -> String {
    match owner {
        Some(Owner::Author) => pr.author.as_deref().map_or("the author".to_string(), clean),
        Some(Owner::Reviewers) => {
            let mut who: Vec<&str> = vec![];
            for login in pr
                .asks
                .iter()
                .flat_map(|a| a.approvers.iter())
                .chain(pr.objectors.iter())
            {
                if !who.iter().any(|w| w.eq_ignore_ascii_case(login)) {
                    who.push(login);
                }
            }
            if who.is_empty() {
                return "reviewers".to_string();
            }
            let named: Vec<String> = who.iter().take(3).map(|w| clean(w)).collect();
            let mut text = named.join(", ");
            if who.len() > 3 {
                text.push_str(&format!(" +{}", who.len() - 3));
            }
            text
        }
        Some(Owner::Bots) => "the bots".to_string(),
        Some(Owner::Maintainers) => "maintainers".to_string(),
        Some(Owner::Nobody) => "nobody in particular".to_string(),
        None => "parked".to_string(),
    }
}

fn group_label(owner: Owner) -> &'static str {
    match owner {
        Owner::Author => "Author",
        Owner::Reviewers => "Reviewers",
        Owner::Bots => "Bots",
        Owner::Maintainers => "Maintainers",
        Owner::Nobody => "Nobody in particular",
    }
}

/// The channel's summary: the board's "Whose move" counts for the PRs
/// waiting on people, how many are late, and the three late longest.
pub fn team(view: &View, dashboard: &str) -> String {
    let now = view.generated_at;
    let mut out = format!("*PR Hygiene · {}*\n", now.format("%a %-d %b"));
    if let Some(line) = stale_line(view) {
        out.push_str(&line);
    }
    let prs: Vec<(&PrOut, Option<Owner>)> = view
        .prs
        .iter()
        .map(|p| (p, board_owner(view, p)))
        .filter(|(p, o)| waits_on_people(p, *o))
        .collect();
    let moving: Vec<(&PrOut, Option<Owner>)> =
        prs.iter().filter(|(_, o)| o.is_some()).copied().collect();
    let (late_n, very) = late_counts(&moving);
    let late_text = match (late_n, very) {
        (0, _) => "none late".to_string(),
        (n, 0) => format!("*{n} late*"),
        (n, v) => format!("*{n} late* ({v} very late)"),
    };
    out.push_str(&format!(
        "Waiting on people: {} PRs · {late_text}\n",
        moving.len()
    ));
    let groups: Vec<String> = [
        Owner::Author,
        Owner::Reviewers,
        Owner::Bots,
        Owner::Maintainers,
        Owner::Nobody,
    ]
    .into_iter()
    .filter_map(|owner| {
        let mine: Vec<_> = moving
            .iter()
            .filter(|(_, o)| *o == Some(owner))
            .copied()
            .collect();
        if mine.is_empty() {
            return None;
        }
        let (l, _) = late_counts(&mine);
        let late = if l > 0 {
            format!(" ({l} late)")
        } else {
            String::new()
        };
        Some(format!("{} {}{late}", group_label(owner), mine.len()))
    })
    .collect();
    if !groups.is_empty() {
        out.push_str(&groups.join(" · "));
        out.push('\n');
    }

    let mut late_prs: Vec<&(&PrOut, Option<Owner>)> =
        prs.iter().filter(|(p, _)| late(p).is_some()).collect();
    late_prs.sort_by(|(a, _), (b, _)| a.since.cmp(&b.since).then_with(|| a.key.cmp(&b.key)));
    if !late_prs.is_empty() {
        out.push_str("\n*Oldest late*\n");
        for (pr, owner) in late_prs.iter().take(CHANNEL_ITEMS) {
            let age = stage_age(pr, now).map_or(String::new(), |a| format!(" {a}"));
            out.push_str(&format!(
                "• {} {} · {}{age} · {}\n",
                pr_link(pr),
                short_title(&pr.title),
                pr.stage.key(),
                owed_by(pr, *owner)
            ));
        }
        if late_prs.len() > CHANNEL_ITEMS {
            out.push_str(&format!("+{} more late\n", late_prs.len() - CHANNEL_ITEMS));
        }
    }
    out.push_str(&format!(
        "\n{}\n",
        link(&format!("{}/", board(dashboard)), "Open the dashboard →")
    ));
    out
}

#[cfg(test)]
mod tests {
    use super::*;
    use pr_hygiene::dashboard::{Owed, PrOut};

    const BOARD: &str = "https://pr-hygiene.example.org";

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

    const LONG: &str = "feat(platform-wallet)!: a very long title that goes on and on about \
        everything this pull request changes, far past what fits on one line of Slack";

    /// A PR of the fixture's repository, in `stage` since `hours_ago` hours
    /// before the snapshot, asking ten reviewers for one area.
    fn pr_in(view: &View, number: u64, stage: &str, hours_ago: i64, lateness: &str) -> PrOut {
        let since = view.generated_at - chrono::TimeDelta::hours(hours_ago);
        let approvers: Vec<String> = (1..=10).map(|i| format!("reviewer-number-{i}")).collect();
        serde_json::from_value(serde_json::json!({
            "key": format!("dashpay/platform#{number}"), "repo": "dashpay/platform",
            "number": number, "title": format!("{LONG} {number}"), "author": "dave",
            "author_kind": "human", "draft": false, "base": "v3",
            "created_at": null, "updated_at": null, "idle": false, "stage": stage,
            "engine_state": null,
            "next_action": "thepastaclaw requested changes on this head; dismiss the review \
                or push a fix, and then also do a great many other things besides",
            "blockers": [], "since": since, "since_basis": "engine", "lateness": lateness,
            "asks": [{"area": "rs-platform-wallet-ffi-with-a-long-name", "approvers": approvers}],
            "objectors": [], "areas": [], "unresolved_comments": 0,
            "ci_failing": false, "merge_conflict": false, "changes_requested": false,
            "tracked": true
        }))
        .unwrap()
    }

    /// Every `<` in a message opens a link this module built: to GitHub or
    /// to the board. Nothing from a title can open one.
    fn only_our_links(text: &str) {
        for (i, _) in text.match_indices('<') {
            let rest = &text[i + 1..];
            assert!(
                rest.starts_with("https://github.com/dashpay/") || rest.starts_with(BOARD),
                "a link not built here at {i}: {rest:.40} in:\n{text}"
            );
        }
    }

    fn bullets_under<'a>(text: &'a str, heading: &str) -> Vec<&'a str> {
        text.lines()
            .skip_while(|l| !l.starts_with(heading))
            .skip(1)
            .take_while(|l| l.starts_with("• "))
            .collect()
    }

    #[test]
    fn a_title_is_cut_to_about_seventy_characters_without_its_commit_type() {
        assert_eq!(short_title("fix(p2p): bound the queue"), "bound the queue");
        assert_eq!(
            short_title("feat(platform)!: token listings"),
            "token listings"
        );
        assert_eq!(short_title("ci: tolerate outages"), "tolerate outages");
        // Not a commit type: kept.
        assert_eq!(
            short_title("Docs: clarify ordering"),
            "Docs: clarify ordering"
        );
        assert_eq!(short_title("Draft: rework cache"), "Draft: rework cache");
        let cut = short_title(LONG);
        assert!(cut.ends_with('…'), "{cut}");
        assert!(cut.chars().count() <= 71, "{cut}");
        assert!(cut.starts_with("a very long title that goes on"), "{cut}");
        // Cut before cleaning: an entity is never split.
        let cut = short_title(&"<".repeat(100));
        assert!(
            cut.starts_with("&lt;&lt;") && cut.ends_with("&lt;…"),
            "{cut}"
        );
    }

    #[test]
    fn ages_are_whole_days_from_a_day_on() {
        use chrono::{DateTime, TimeDelta, Utc};
        let t = |h: i64| DateTime::<Utc>::UNIX_EPOCH + TimeDelta::hours(h);
        assert_eq!(compact_age(t(0), t(5)), "5h");
        assert_eq!(compact_age(t(0), t(23)), "23h");
        assert_eq!(compact_age(t(0), t(24)), "1d");
        assert_eq!(compact_age(t(0), t(71)), "2d");
        assert_eq!(compact_age(t(5), t(0)), "0h");
    }

    #[test]
    fn the_dm_greets_and_lists_what_waits_on_the_person() {
        let view = fixture_view();
        let alice = view.person("alice").unwrap();
        let text = person(&view, alice, BOARD);
        assert!(
            text.starts_with("*Good morning, alice!* Your PR Hygiene for today.\n"),
            "{text}"
        );
        assert!(
            text.contains(":warning: data for dashpay/rust-dashcore is stale\n"),
            "{text}"
        );
        assert!(
            text.contains(
                "\n*Reviews you owe (1)* oldest first\n\
                 • <https://github.com/dashpay/platform/pull/3000|platform#3000> \
                 Docs: clarify mempool ordering · your part: files with no dedicated owner \
                 (you or QuantumExplorer) · re-review or resolve your objection · waiting 2d\n"
            ),
            "{text}"
        );
        // #1234 is in self-review, the author's move; its start is not
        // recorded, so no age. The parked ones are not listed.
        assert!(
            text.contains(
                "\n*Your move on your PRs (1)*\n\
                 • <https://github.com/dashpay/platform/pull/1234|platform#1234> Add foo support"
            ),
            "{text}"
        );
        assert!(!text.contains("#1240") && !text.contains("#5000"), "{text}");
        assert!(
            text.ends_with("\n<https://pr-hygiene.example.org/#/people/alice|Open your page →>\n"),
            "{text}"
        );
        // No terminal-report furniture.
        for gone in ["v1", "commit", "Repositories", "Generated"] {
            assert!(!text.contains(gone), "{gone} in:\n{text}");
        }
        only_our_links(&text);
    }

    #[test]
    fn a_full_dm_lists_three_a_section_and_counts_the_rest() {
        let mut view = fixture_view();
        view.prs = (1..=15)
            .map(|n| pr_in(&view, n, "review", 100 + n as i64, "late"))
            .chain((16..=30).map(|n| pr_in(&view, n, "self-review", 100 + n as i64, "late")))
            .collect();
        let me: PersonOut = serde_json::from_value(serde_json::json!({
            "login": "dave", "kind": "human", "roles": [],
            "owes": (1..=15).map(|n| Owed {
                pr: format!("dashpay/platform#{n}"),
                areas: vec![pr_hygiene::dashboard::AreaPart {
                    area: "rs-platform-wallet-ffi-with-a-long-name".into(),
                    others: (1..=9).map(|i| format!("reviewer-number-{i}")).collect(),
                }],
                rereview: true,
            }).collect::<Vec<_>>(),
            "authored": (16..=30).map(|n| format!("dashpay/platform#{n}")).collect::<Vec<_>>(),
            "wip": {}, "areas": {}
        }))
        .unwrap();
        let text = person(&view, &me, BOARD);
        assert!(text.chars().count() < 3000, "{} chars:\n{text}", text.len());
        let owed = bullets_under(&text, "*Reviews you owe (15)*");
        let mine = bullets_under(&text, "*Your move on your PRs (15)*");
        assert_eq!(owed.len(), 3, "{text}");
        assert_eq!(mine.len(), 3, "{text}");
        // The headings keep the full counts; the rest is on the board.
        assert_eq!(text.matches("\n+12 more\n").count(), 2, "{text}");
        // Oldest first: #15 has waited longest of the reviews, #30 of the
        // person's own PRs.
        assert!(owed[0].contains("|platform#15>"), "{text}");
        assert!(owed[2].contains("|platform#13>"), "{text}");
        assert!(mine[0].contains("|platform#30>"), "{text}");
        assert!(owed[0].contains(" · waiting 4d"), "{text}");
        only_our_links(&text);
    }

    #[test]
    fn only_the_authors_move_counts_as_yours() {
        let mut view = fixture_view();
        view.prs = vec![
            pr_in(&view, 1, "review", 30, "late"),
            pr_in(&view, 2, "draft", 30, "ok"),
            pr_in(&view, 3, "mergeable", 30, "late"),
            pr_in(&view, 4, "bots", 30, "ok"),
        ];
        let me: PersonOut = serde_json::from_value(serde_json::json!({
            "login": "dave", "kind": "human", "roles": [], "owes": [],
            "authored": ["dashpay/platform#1", "dashpay/platform#2", "dashpay/platform#3",
                         "dashpay/platform#4"],
            "wip": {}, "areas": {}
        }))
        .unwrap();
        let text = person(&view, &me, BOARD);
        let mine = bullets_under(&text, "*Your move on your PRs (1)*");
        assert_eq!(mine.len(), 1, "{text}");
        assert!(
            mine[0].contains("|platform#3>") && mine[0].ends_with(" · 1d"),
            "{text}"
        );
        assert!(!text.contains("Reviews you owe"), "{text}");
        view.prs.clear();
        let text = person(&view, &me, BOARD);
        assert!(text.contains("\nNothing waits on you today.\n"), "{text}");
    }

    #[test]
    fn a_title_cannot_mention_or_forge_a_link_in_the_dm() {
        let mut view = fixture_view();
        let mut pr = pr_in(&view, 1, "self-review", 30, "late");
        pr.title = "<!channel> see <https://evil.example|the fix> > here\nnew line".into();
        pr.next_action = Some("<@U123> & <!here>".into());
        view.prs = vec![pr];
        let me: PersonOut = serde_json::from_value(serde_json::json!({
            "login": "dave", "kind": "human", "roles": [], "owes": [],
            "authored": ["dashpay/platform#1"], "wip": {}, "areas": {}
        }))
        .unwrap();
        let text = person(&view, &me, BOARD);
        only_our_links(&text);
        assert!(text.contains("&lt;!channel&gt; see &lt;https://evil.example|the fix&gt;"));
        assert!(text.contains("&lt;@U123&gt; &amp; &lt;!here&gt;"), "{text}");
        assert!(!text.contains("\nnew line"), "{text}");
    }

    #[test]
    fn the_channel_hears_the_boards_counts_and_the_oldest_late() {
        let text = team(&fixture_view(), BOARD);
        let expected = "*PR Hygiene · Tue 19 May*\n\
            :warning: data for dashpay/rust-dashcore is stale\n\
            Waiting on people: 4 PRs · *2 late*\n\
            Author 1 · Reviewers 2 (1 late) · Bots 1 (1 late)\n\
            \n\
            *Oldest late*\n\
            • <https://github.com/dashpay/platform/pull/3000|platform#3000> \
            Docs: clarify mempool ordering · review 2d · QuantumExplorer, alice\n\
            • <https://github.com/dashpay/platform/pull/7000|platform#7000> \
            handle empty payload gracefully · bots 1d · the bots\n\
            \n\
            <https://pr-hygiene.example.org/|Open the dashboard →>\n";
        assert_eq!(text, expected);
    }

    #[test]
    fn a_busy_channel_summary_lists_the_three_late_longest() {
        let mut view = fixture_view();
        view.repos.retain(|r| !r.stale);
        view.prs = (1..=12)
            .map(|n| pr_in(&view, n, "review", 100 + n as i64, "very-late"))
            .chain(std::iter::once(pr_in(
                &view,
                13,
                "self-review",
                500,
                "late",
            )))
            .collect();
        let text = team(&view, BOARD);
        assert!(text.chars().count() < 3000, "{text}");
        assert!(
            text.contains("Waiting on people: 13 PRs · *13 late* (12 very late)\n"),
            "{text}"
        );
        assert!(
            text.contains("Author 1 (1 late) · Reviewers 12 (12 late)\n"),
            "{text}"
        );
        assert!(!text.contains(":warning:"), "{text}");
        let late = bullets_under(&text, "*Oldest late*");
        assert_eq!(late.len(), 3, "{text}");
        assert!(
            late[0].contains("|platform#13>") && late[0].ends_with(" · self-review 20d · dave")
        );
        assert!(
            late[1].ends_with(
                " · review 4d · reviewer-number-1, reviewer-number-2, reviewer-number-3 +7"
            ),
            "{text}"
        );
        assert!(text.contains("+10 more late\n"), "{text}");
        only_our_links(&text);
    }

    #[test]
    fn a_quiet_channel_summary_has_no_list() {
        let mut view = fixture_view();
        view.prs.clear();
        let text = team(&view, BOARD);
        assert!(
            text.contains("Waiting on people: 0 PRs · none late\n"),
            "{text}"
        );
        assert!(!text.contains("Oldest late"), "{text}");
    }
}
