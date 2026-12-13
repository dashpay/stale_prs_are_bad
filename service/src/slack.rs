//! The digests as Slack messages: short, linked, and in Slack's own markup.
//! Same data and the same cleaning as `digest`; only the layout differs.
//!
//! Every link is `<url|label>` with a URL and label this module builds
//! itself — a GitHub PR URL from the repository and number, or the board's
//! own address — never anything taken from a title. Everything taken from
//! GitHub passes through `digest::clean`, so it cannot open a link, mention
//! anyone or start a line. The poster sends it with `parse: none`.

use crate::digest::{
    area_label, area_name, authored, awaiting_review, board_owner, clean, late, late_counts,
    owed_oldest_first, url, waits_on_people, your_part,
};
use crate::view::View;
use chrono::{DateTime, Utc};
use pr_hygiene::dashboard::{Owner, PersonOut, PrOut, SinceBasis, Stage};
use serde_json::{json, Value};

/// The number of PRs initially visible in a personal digest section.
const SECTION_ITEMS: usize = 3;
/// The most late PRs the channel summary lists; the rest are on the board.
const CHANNEL_ITEMS: usize = 3;
/// Slack limits each section text object to 3,000 characters.
const SECTION_CHARS: usize = 3000;
/// Match the scheduled sender's limit for accessible message text.
const FALLBACK_CHARS: usize = 3900;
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
    recorded_start(pr).map(|since| compact_age(since, now))
}

fn recorded_start(pr: &PrOut) -> Option<DateTime<Utc>> {
    pr.since
        .filter(|_| pr.since_basis == Some(SinceBasis::Engine))
}

const REVIEW_DETAILS: usize = 3;

fn review_names(names: &[String], separator: &str) -> String {
    let mut text = names
        .iter()
        .take(REVIEW_DETAILS)
        .map(|n| clean(n))
        .collect::<Vec<_>>()
        .join(separator);
    if names.len() > REVIEW_DETAILS {
        text.push_str(&format!(" (+{} more)", names.len() - REVIEW_DETAILS));
    }
    text
}

fn authored_review_row(pr: &PrOut, as_of: DateTime<Utc>) -> String {
    let wait = match recorded_start(pr) {
        Some(start) if start > as_of => {
            format!("in review by {}", start.format("%Y-%m-%d %H:%M UTC"))
        }
        Some(start) => format!("in review for at least {}", compact_age(start, as_of)),
        None => "wait unknown".into(),
    };
    let mut parts = vec![
        format!("• {} {}", pr_link(pr), short_title(&pr.title)),
        wait,
    ];
    for ask in pr.asks.iter().take(REVIEW_DETAILS) {
        let area = area_name(&ask.area);
        parts.push(if ask.approvers.is_empty() {
            format!("no eligible approver for {area}")
        } else {
            format!(
                "{} can approve {area}",
                review_names(&ask.approvers, " or ")
            )
        });
    }
    if pr.asks.len() > REVIEW_DETAILS {
        let more = pr.asks.len() - REVIEW_DETAILS;
        parts.push(format!(
            "+{more} more area{}",
            if more == 1 { "" } else { "s" }
        ));
    }
    if !pr.objectors.is_empty() {
        parts.push(format!(
            "re-review or resolve: {}",
            review_names(&pr.objectors, ", ")
        ));
    } else if pr.asks.is_empty() {
        parts.push("reviewer unknown".into());
    }
    parts.join(" · ")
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

#[derive(Clone)]
struct Entry<'a> {
    pr: &'a PrOut,
    line: String,
    action: Option<String>,
}

struct List<'a> {
    heading: String,
    items: Vec<Entry<'a>>,
    disclosure: (&'static str, &'static str),
}

struct PersonalDigest<'a> {
    grouped: bool,
    head: String,
    lists: Vec<List<'a>>,
    foot: String,
}

fn build_personal<'a>(
    view: &'a View,
    person: &'a PersonOut,
    dashboard: &str,
    grouped: bool,
) -> PersonalDigest<'a> {
    let now = view.generated_at;
    let mut head = format!(
        "*Good morning, {}!* Your PR Hygiene for today.\n",
        clean(&person.login)
    );
    if let Some(line) = stale_line(view) {
        if line.chars().count() + head.chars().count() > SECTION_CHARS {
            head.push_str(&format!(
                ":warning: data for {} repositories is stale\n",
                view.stale_repos().len()
            ));
        } else {
            head.push_str(&line);
        }
    }
    let foot = format!(
        "\n{}\n",
        link(
            &format!("{}/#/people/{}", board(dashboard), person.login),
            "Open your page →"
        )
    );

    let owed = owed_oldest_first(view, person);
    let order = |has_stack: bool| {
        if grouped && has_stack {
            "groups by oldest wait"
        } else {
            "oldest first"
        }
    };
    let owe_order = order(owed.iter().any(|(_, p)| p.stack.is_some()));
    let owed: Vec<_> = owed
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
            let action = if o.rereview {
                "Re-review or resolve your objection".into()
            } else if let Some(a) = o.areas.first() {
                format!("Review {}", area_label(&a.area))
            } else {
                "Review requested".into()
            };
            Entry {
                pr,
                line,
                action: Some(action),
            }
        })
        .collect();
    let authored = authored(view, person);
    let mut mine: Vec<&PrOut> = authored
        .iter()
        .copied()
        .filter(|pr| board_owner(view, pr) == Some(Owner::Author))
        .collect();
    mine.sort_by(|a, b| match (a.since, b.since) {
        (Some(x), Some(y)) => x.cmp(&y).then_with(|| a.key.cmp(&b.key)),
        (Some(_), None) => std::cmp::Ordering::Less,
        (None, Some(_)) => std::cmp::Ordering::Greater,
        (None, None) => a.key.cmp(&b.key),
    });
    let mine: Vec<_> = mine
        .into_iter()
        .map(|pr| {
            let mut line = format!("• {} {}", pr_link(pr), short_title(&pr.title));
            if let Some(next) = &pr.next_action {
                line.push_str(&format!(" · {}", shorten(next, NEXT_CHARS)));
            }
            if let Some(age) = stage_age(pr, now) {
                line.push_str(&format!(" · {age}"));
            }
            let action = (pr.stage != Stage::Mergeable)
                .then(|| {
                    pr.next_action
                        .as_ref()
                        .or_else(|| pr.blockers.first())
                        .cloned()
                })
                .flatten();
            Entry { pr, line, action }
        })
        .collect();

    let mut sections = vec![];
    if !owed.is_empty() {
        sections.push(List {
            heading: format!("*Reviews you owe ({})* {owe_order}", owed.len()),
            items: owed,
            disclosure: ("review", "reviews"),
        });
    }
    if !mine.is_empty() {
        sections.push(List {
            heading: format!("*Your move on your PRs ({})*", mine.len()),
            items: mine,
            disclosure: ("PR needing your action", "PRs needing your action"),
        });
    }
    let mut awaiting: Vec<_> = authored
        .iter()
        .copied()
        .filter(|pr| awaiting_review(view, pr))
        .collect();
    awaiting.sort_by_key(|pr| {
        let start = recorded_start(pr);
        (start.is_none(), start, &pr.key)
    });
    if !awaiting.is_empty() {
        sections.push(List {
            heading: format!(
                "*Your PRs awaiting human review ({})* {}",
                awaiting.len(),
                order(awaiting.iter().any(|p| p.stack.is_some()))
            ),
            items: awaiting
                .into_iter()
                .map(|pr| {
                    let as_of = view
                        .repo(&pr.repo)
                        .and_then(|repo| repo.data_as_of)
                        .unwrap_or(now);
                    let action = if let Some(who) = pr.objectors.first() {
                        Some(format!("Waiting for {who} to re-review"))
                    } else {
                        pr.asks.first().map(|ask| match ask.approvers.first() {
                            Some(who) => format!("{who} can approve {}", area_label(&ask.area)),
                            None => format!("No eligible approver for {}", area_label(&ask.area)),
                        })
                    };
                    Entry {
                        pr,
                        line: authored_review_row(pr, as_of),
                        action,
                    }
                })
                .collect(),
            disclosure: ("PR awaiting others’ review", "PRs awaiting others’ review"),
        });
    }
    let queued: Vec<_> = authored
        .into_iter()
        .filter(|p| p.stage == Stage::Queued)
        .map(|pr| Entry {
            pr,
            line: format!("• {} {}", pr_link(pr), short_title(&pr.title)),
            action: Some("Waiting for a review slot".into()),
        })
        .collect();
    if !queued.is_empty() {
        sections.push(List {
            heading: format!("*Your PRs queued for review ({})*", queued.len()),
            items: queued,
            disclosure: ("queued PR", "queued PRs"),
        });
    }
    if sections.is_empty() {
        head.push_str("\nNothing waits on you today.\n");
    }
    let mut notes = String::new();
    for (repo, slots) in &person.review_slots {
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
    // Reserve the destination link and counts even if every repository has
    // slot data.
    if notes.chars().count() + foot.chars().count() > SECTION_CHARS
        || head.chars().count() + notes.chars().count() + foot.chars().count()
            > FALLBACK_CHARS - 300
    {
        notes = format!(
            "\nReview slot details for {} repositories are on your dashboard.\n",
            person.review_slots.len()
        );
    }
    notes.push_str(&foot);
    PersonalDigest {
        grouped,
        head,
        lists: sections,
        foot: notes,
    }
}

impl PersonalDigest<'_> {
    fn text(&self, limit: usize) -> String {
        let mut out = self.head.clone();
        for list in &self.lists {
            out.push('\n');
            out.push_str(&list.heading);
            out.push('\n');
            let rows = list.items.iter().take(limit);
            let lines = if self.grouped {
                crate::stack_rows::render(rows.map(|r| (r.pr, r.line.clone())).collect())
            } else {
                rows.map(|r| r.line.clone()).collect()
            };
            for row in lines {
                out.push_str(&row);
                out.push('\n');
            }
            if list.items.len() > limit {
                out.push_str(&format!("+{} more\n", list.items.len() - limit));
            }
        }
        out.push_str(&self.foot);
        out
    }

    fn full_text(&self) -> Option<String> {
        // Try every row first only when the rows alone could fit. Preserve
        // the later headings, counts and footer when a long list needs trimming.
        let rows_size: usize = self
            .lists
            .iter()
            .flat_map(|s| &s.items)
            .map(|r| r.line.chars().count() + 1)
            .sum();
        if rows_size < FALLBACK_CHARS {
            let full = self.text(usize::MAX);
            if full.chars().count() <= FALLBACK_CHARS {
                return Some(full);
            }
        }
        None
    }

    fn accessible_text(&self) -> String {
        self.full_text().unwrap_or_else(|| self.compact_text())
    }

    fn compact_text(&self) -> String {
        for n in (1..=SECTION_ITEMS).rev() {
            let compact = self.text(n);
            if compact.chars().count() <= FALLBACK_CHARS {
                return compact;
            }
        }
        self.text(0)
    }

    fn blocks(&self, fallback: &str) -> Vec<Value> {
        if self.lists.iter().all(|s| s.items.len() <= SECTION_ITEMS) {
            return vec![];
        }
        // Keep room for every visible row, both ends of the DM, the
        // accessible text, and each disclosure title and dashboard count.
        let compact = self.text(SECTION_ITEMS);
        let reserved = fallback.chars().count() + compact.chars().count() + 150 * self.lists.len();
        let mut room = 40_000usize.saturating_sub(reserved);
        let mut blocks = Vec::new();
        let head = self.head.trim_end();
        let foot = self.foot.trim();
        if [head, foot]
            .iter()
            .any(|s| s.chars().count() > SECTION_CHARS)
        {
            return vec![];
        }
        blocks.push(text_block(head));
        for list in &self.lists {
            let visible = list.items.len().min(SECTION_ITEMS);
            let mut preview = std::iter::once(list.heading.as_str())
                .chain(list.items[..visible].iter().map(|r| r.line.as_str()))
                .collect();
            if flush_preview(&mut blocks, &mut preview).is_none() {
                return vec![];
            }
            let hidden = &list.items[visible..];
            let (children, included) =
                overflow_blocks(hidden.iter().map(|r| r.line.as_str()), &mut room);
            if included > 0 {
                blocks.push(container(list.more(included), children));
            }
            if included < hidden.len() {
                blocks.push(text_block(&format!(
                    "{} more on your dashboard",
                    hidden.len() - included
                )));
            }
        }
        blocks.push(text_block(foot));
        blocks
    }
}

impl List<'_> {
    fn more(&self, count: usize) -> String {
        let subject = if count == 1 {
            self.disclosure.0
        } else {
            self.disclosure.1
        };
        format!("{count} more {subject}")
    }

    /// The first three entries own preview positions even when their stack also contains younger PRs.
    fn stack_blocks(&self, blocks: &mut Vec<Value>, room: &mut usize) -> Option<()> {
        use crate::stack_rows::{groups, heading, layer};
        let mut overflow = Vec::new();
        let mut preview_lines = vec![self.heading.as_str()];
        let groups = groups(
            self.items
                .iter()
                .enumerate()
                .map(|(i, entry)| (entry.pr, (i, entry))),
        );
        for group in groups {
            let (pr, (index, first)) = group[0];
            let preview = index < SECTION_ITEMS;
            if pr.stack.is_none() {
                if preview {
                    preview_lines.push(&first.line);
                } else {
                    overflow.push(first.line.clone());
                }
                continue;
            }
            let mut title = heading(&group, preview)?;
            let lines = group.iter().map(|(p, (_, r))| layer(p, &r.line));
            if preview {
                flush_preview(blocks, &mut preview_lines)?;
                let refs = group
                    .iter()
                    .take_while(|(_, (i, _))| *i < SECTION_ITEMS)
                    .map(|(p, _)| format!("#{}", p.number))
                    .collect::<Vec<_>>()
                    .join(", ");
                // Slack shows only the plain-text title when a container is folded.
                let (_, (rank, lead)) = group
                    .iter()
                    .find(|(_, (_, r))| r.action.is_some())
                    .unwrap_or(&group[0]);
                let reference = if *rank < SECTION_ITEMS {
                    format!("#{}", lead.pr.number)
                } else {
                    format!("Layer {}", lead.pr.stack?.position)
                };
                title.push_str(&format!(" · {refs} · {reference}: "));
                let room_for_action = 150usize.checked_sub(title.chars().count())?;
                let action = lead
                    .action
                    .as_deref()
                    .unwrap_or_else(|| crate::stack_rows::stage_label(lead.pr));
                if room_for_action == 0
                    || (room_for_action < 12 && action.chars().count() > room_for_action)
                {
                    return None;
                }
                let mut action = action.chars().map(crate::digest::single_line_char);
                title.extend(action.by_ref().take(room_for_action - 1));
                if let Some(last) = action.next() {
                    title.push(if action.next().is_some() { '…' } else { last });
                }
                let lines: Vec<_> = lines.collect();
                let (children, included) = overflow_blocks(lines.iter().map(String::as_str), room);
                if included != lines.len() {
                    return None;
                }
                blocks.push(container(title, children));
            } else {
                // Slack containers cannot nest. Keep the heading with its first linked action.
                for (i, line) in lines.enumerate() {
                    overflow.push(if i == 0 {
                        format!("{title}\n{line}")
                    } else {
                        line
                    });
                }
            }
        }
        flush_preview(blocks, &mut preview_lines)?;
        if !overflow.is_empty() {
            let (children, included) = overflow_blocks(overflow.iter().map(String::as_str), room);
            if included != overflow.len() {
                return None;
            }
            blocks.push(container(self.more(included), children));
        }
        Some(())
    }
}

/// Keep the heading and adjacent standalone previews together on either side of a native control.
fn flush_preview(blocks: &mut Vec<Value>, lines: &mut Vec<&str>) -> Option<()> {
    if lines.is_empty() {
        return Some(());
    }
    let preview = lines.join("\n");
    if preview.chars().count() <= SECTION_CHARS {
        blocks.push(text_block(&preview));
        lines.clear();
    } else {
        for line in lines.drain(..) {
            if line.chars().count() > SECTION_CHARS {
                return None;
            }
            blocks.push(text_block(line));
        }
    }
    Some(())
}

fn container(title: String, children: Vec<Value>) -> Value {
    json!({"type":"container", "width":"standard", "title":{"type":"plain_text","text":title},
           "is_collapsible":true, "default_collapsed":true, "child_blocks":children})
}

fn stack_blocks(digest: &PersonalDigest, fallback: &str) -> Option<Vec<Value>> {
    let mut blocks = vec![text_block(digest.head.trim_end())];
    let mut room = 40_000usize.checked_sub(fallback.chars().count())?;
    for list in &digest.lists {
        list.stack_blocks(&mut blocks, &mut room)?;
    }
    blocks.push(text_block(digest.foot.trim()));
    if blocks.len() > 50 {
        return None;
    }
    // Child sections were budgeted as they were packed. Account for every top-level section and title too.
    for block in &blocks {
        let text = block["text"]["text"]
            .as_str()
            .or_else(|| block["title"]["text"].as_str())?;
        let size = text.chars().count();
        if size > SECTION_CHARS {
            return None;
        }
        room = room.checked_sub(size)?;
    }
    Some(blocks)
}

fn text_block(text: &str) -> Value {
    json!({"type": "section", "expand": true, "text": {"type": "mrkdwn", "text": text, "verbatim": true}})
}

/// Pack whole rows so a truncation cannot split a PR link or an escape.
fn overflow_blocks<'a>(
    rows: impl IntoIterator<Item = &'a str>,
    room: &mut usize,
) -> (Vec<Value>, usize) {
    let mut children = Vec::new();
    let mut chunk = String::new();
    let mut length = 0;
    let mut included = 0;
    for row in rows {
        let size = row.chars().count();
        if size > SECTION_CHARS || size + 1 > *room {
            break;
        }
        if length > 0 && length + 1 + size > SECTION_CHARS {
            children.push(text_block(&chunk));
            chunk.clear();
            length = 0;
            if children.len() == 10 {
                break;
            }
        }
        if length > 0 {
            chunk.push('\n');
            length += 1;
        }
        chunk.push_str(row);
        length += size;
        *room -= size + 1;
        included += 1;
    }
    if !chunk.is_empty() {
        children.push(text_block(&chunk));
    }
    (children, included)
}

/// Compact text and disclosures have independent limits. Within either one,
/// omit decoration before dropping a PR link that fits the existing message.
pub fn person(view: &View, person: &PersonOut, dashboard: &str) -> String {
    let grouped = build_personal(view, person, dashboard, true);
    let preview = grouped.text(SECTION_ITEMS);
    if preview.chars().count() <= FALLBACK_CHARS {
        return preview;
    }
    build_personal(view, person, dashboard, false).compact_text()
}

pub fn person_blocks(view: &View, person: &PersonOut, dashboard: &str) -> Value {
    let plain = build_personal(view, person, dashboard, false);
    if !plain
        .lists
        .iter()
        .flat_map(|s| &s.items)
        .any(|r| r.pr.stack.is_some())
    {
        let text = plain.accessible_text();
        return json!({"blocks": plain.blocks(&text), "text": text});
    }
    let grouped = build_personal(view, person, dashboard, true);
    let text = grouped
        .full_text()
        .or_else(|| plain.full_text())
        .unwrap_or_else(|| {
            let preview = grouped.text(SECTION_ITEMS);
            if preview.chars().count() <= FALLBACK_CHARS {
                preview
            } else {
                plain.compact_text()
            }
        });
    if let Some(blocks) = stack_blocks(&grouped, &text) {
        return json!({"blocks": blocks, "text": text});
    }
    let text = plain.accessible_text();
    json!({"blocks": plain.blocks(&text), "text": text})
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
    let mut flat_rows = None;
    if !late_prs.is_empty() {
        out.push_str("\n*Oldest late*\n");
        let mut rows = Vec::new();
        for (pr, owner) in late_prs.iter().take(CHANNEL_ITEMS) {
            let age = stage_age(pr, now).map_or(String::new(), |a| format!(" {a}"));
            rows.push((
                *pr,
                format!(
                    "• {} {} · {}{age} · {}\n",
                    pr_link(pr),
                    short_title(&pr.title),
                    crate::stack_rows::stage_label(pr),
                    owed_by(pr, *owner)
                ),
            ));
        }
        let start = out.len();
        let flat: String = rows.iter().map(|(_, text)| text.as_str()).collect();
        out.push_str(&crate::stack_rows::render(rows).concat());
        flat_rows = Some((start..out.len(), flat));
        if late_prs.len() > CHANNEL_ITEMS {
            out.push_str(&format!("+{} more late\n", late_prs.len() - CHANNEL_ITEMS));
        }
    }
    out.push_str(&format!(
        "\n{}\n",
        link(&format!("{}/", board(dashboard)), "Open the dashboard →")
    ));
    if out.chars().count() > FALLBACK_CHARS {
        if let Some((range, flat)) = flat_rows {
            out.replace_range(range, &flat);
        }
    }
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
    fn seven_reviews_keep_their_order_on_both_sides_of_the_disclosure() {
        let mut view = fixture_view();
        view.prs = (1..=7)
            .map(|n| pr_in(&view, n, "review", n as i64, "late"))
            .chain((8..=11).map(|n| pr_in(&view, n, "self-review", n as i64, "ok")))
            .chain((12..=15).map(|n| pr_in(&view, n, "queued", 0, "ok")))
            .chain((16..=20).map(|n| pr_in(&view, n, "review", n as i64, "ok")))
            .collect();
        view.prs[6].title = "<!channel> https://example.org".into();
        let mut me: PersonOut = serde_json::from_value(json!({
            "login": "dave", "kind": "human", "roles": [], "wip": {}, "areas": {},
            "owes": (1..=7).map(|n| json!({"pr":format!("dashpay/platform#{n}"),"areas":[],"rereview":false})).collect::<Vec<_>>(),
            "authored": (8..=20).map(|n| format!("dashpay/platform#{n}")).collect::<Vec<_>>(),
            "review_slots":{"dashpay/platform":{"occupied":3,"queued":1,"complete":true}}
        })).unwrap();
        let message = person_blocks(&view, &me, BOARD);
        let blocks = message["blocks"].as_array().unwrap();
        assert_eq!(blocks.len(), 10);
        assert!(blocks[0]["text"]["text"]
            .as_str()
            .unwrap()
            .contains(":warning:"));
        let links = |b: &Value| {
            b["text"]["text"]
                .as_str()
                .unwrap()
                .lines()
                .filter_map(|line| {
                    line.split("|platform#")
                        .nth(1)?
                        .split('>')
                        .next()?
                        .parse::<u64>()
                        .ok()
                })
                .collect::<Vec<_>>()
        };
        assert_eq!(links(&blocks[1]), [7, 6, 5]);
        assert_eq!(links(&blocks[3]), [11, 10, 9]);
        assert_eq!(links(&blocks[5]), [20, 19, 18]);
        assert_eq!(links(&blocks[7]), [12, 13, 14]);
        for (i, title, ids) in [
            (2, "4 more reviews", vec![4, 3, 2, 1]),
            (4, "1 more PR needing your action", vec![8]),
            (6, "2 more PRs awaiting others’ review", vec![17, 16]),
            (8, "1 more queued PR", vec![15]),
        ] {
            let container = &blocks[i];
            assert_eq!(container["type"], "container");
            assert_eq!(container["title"]["text"], title);
            assert_eq!(container["default_collapsed"], true);
            assert_eq!(container["is_collapsible"], true);
            let children = container["child_blocks"].as_array().unwrap();
            assert_eq!(children.iter().flat_map(links).collect::<Vec<_>>(), ids);
            for child in children {
                assert_eq!(child["expand"], true);
                assert_eq!(child["text"]["verbatim"], true);
                only_our_links(child["text"]["text"].as_str().unwrap());
            }
        }
        let text = message["text"].as_str().unwrap();
        assert!(text.contains("&lt;!channel&gt;"));
        let compact = person(&view, &me, BOARD);
        assert!(compact.chars().count() <= FALLBACK_CHARS);
        for heading in [
            "Reviews you owe (7)",
            "Your move on your PRs (4)",
            "Your PRs awaiting human review (5)",
            "Your PRs queued for review (4)",
        ] {
            assert!(compact.contains(heading) && text.contains(heading));
        }
        assert!(compact.ends_with("|Open your page →>\n"));
        assert!(text.chars().count() <= FALLBACK_CHARS);
        let foot = blocks.last().unwrap()["text"]["text"].as_str().unwrap();
        assert!(foot.contains("3 of 5 review slots occupied"));
        assert!(foot.ends_with("|Open your page →>"));

        me.owes.truncate(4);
        let message = person_blocks(&view, &me, BOARD);
        assert_eq!(message["blocks"][2]["title"]["text"], "1 more review");
    }

    #[test]
    fn an_action_below_the_preview_names_its_layer_without_promoting_a_fourth_pr() {
        let view = fixture_view();
        let mut prs: Vec<_> = (1..=4)
            .map(|n| pr_in(&view, n, "self-review", 1, "ok"))
            .collect();
        for (idx, position) in [(0, 1), (3, 2)] {
            prs[idx].stack = Some(pr_hygiene::stacks::Stack {
                number: 6913,
                size: 7,
                closed: 0,
                position,
            });
        }
        prs[0].stage = Stage::Mergeable;
        let mut list = List {
            heading: "Your move (4)".into(),
            items: prs
                .iter()
                .map(|pr| Entry {
                    pr,
                    line: pr_link(pr),
                    action: (pr.number == 4).then(|| "Confirm self-review\n".repeat(30)),
                })
                .collect(),
            disclosure: ("PR", "PRs"),
        };
        let mut blocks = Vec::new();
        list.stack_blocks(&mut blocks, &mut 40_000).unwrap();
        let title = blocks[1]["title"]["text"].as_str().unwrap();
        assert_eq!(title.chars().count(), 150);
        assert!(
            title.contains("2/7 layers") && title.contains("#1 · Layer 2: Confirm self-review")
        );
        assert!(!title.contains("#4") && !title.contains('\n'));
        assert!(blocks[1]["child_blocks"]
            .to_string()
            .contains("|platform#4>"));
        assert!(title.ends_with('…'));
        let prefix_len = title.split_once(": ").unwrap().0.chars().count() + 2;
        let exact = "ø".repeat(150 - prefix_len);
        list.items[3].action = Some(exact.clone());
        list.items.push(list.items[3].clone());
        let mut blocks = Vec::new();
        list.stack_blocks(&mut blocks, &mut 40_000).unwrap();
        let title = blocks[1]["title"]["text"].as_str().unwrap();
        assert!(title.ends_with(&exact) && title.contains("2/7 layers"));
        assert_eq!(
            blocks[1]["child_blocks"]
                .to_string()
                .matches("|platform#4>")
                .count(),
            2
        );
    }

    #[test]
    fn a_stack_too_large_for_one_control_keeps_the_original_linked_message() {
        // With these 11 unknown verdicts and three preview references the title prefix
        // uses the repository name plus 94 characters. Leave seven or twelve for the action.
        let long_repo = format!("dashpay/{}", "b".repeat(41));
        let fits = format!("dashpay/{}", "b".repeat(36));
        for (repo, area_size, fits_control) in [
            ("dashpay/platform", 1600, false),
            (&long_repo, 8, false),
            (&fits, 8, true),
        ] {
            let mut view = fixture_view();
            let mut me = view.people[0].clone();
            me.authored.clear();
            me.owes.clear();
            view.prs.clear();
            for number in 1..=11 {
                let mut pr = pr_in(&view, number, "review", number as i64, "ok");
                pr.repo = repo.into();
                pr.key = format!("{repo}#{number}");
                pr.stack = Some(pr_hygiene::stacks::Stack {
                    number: 6913,
                    position: number as u32,
                    size: 11,
                    closed: 0,
                });
                me.owes.push(Owed {
                    pr: pr.key.clone(),
                    rereview: false,
                    areas: vec![pr_hygiene::dashboard::AreaPart {
                        area: "x".repeat(area_size),
                        others: vec![],
                    }],
                });
                view.prs.push(pr);
            }
            let message = person_blocks(&view, &me, BOARD);
            if fits_control {
                assert!(message["blocks"].to_string().contains("stack #6913"));
                continue;
            }
            let plain = build_personal(&view, &me, BOARD, false);
            let fallback = plain.accessible_text();
            let blocks = plain.blocks(&fallback);
            assert!(blocks
                .iter()
                .any(|b| b["title"]["text"] == "8 more reviews"));
            assert_eq!(message, json!({"text": fallback, "blocks": blocks}));
        }
    }

    #[test]
    fn a_full_text_fallback_can_keep_its_links_while_blocks_show_their_stack() {
        let mut v = fixture_view();
        let mut me = v.people[0].clone();
        me.authored.clear();
        me.owes.clear();
        v.prs.clear();
        // Stop at the first size where labels alone overflow the accessible text.
        for n in 1..=50 {
            let mut p = pr_in(&v, n, "review", n as i64, "ok");
            p.stack = Some(pr_hygiene::stacks::Stack {
                number: 6913,
                position: n as u32,
                size: 50,
                closed: 0,
            });
            me.owes.push(Owed {
                pr: p.key.clone(),
                areas: vec![],
                rereview: false,
            });
            v.prs.push(p);
            let plain = build_personal(&v, &me, BOARD, false).text(usize::MAX);
            let grouped = build_personal(&v, &me, BOARD, true).text(usize::MAX);
            if plain.chars().count() <= FALLBACK_CHARS && grouped.chars().count() > FALLBACK_CHARS {
                let result = person_blocks(&v, &me, BOARD);
                assert_eq!(result["text"], plain);
                assert!(result["blocks"].to_string().contains("stack #6913"));
                assert!(person(&v, &me, BOARD).contains("stack #6913"));
                return;
            }
        }
        panic!("fixture must cross only the grouped text limit");
    }

    #[test]
    fn overflow_packs_whole_rows_and_leaves_room_for_other_sections() {
        let view = fixture_view();
        let row = |line| Entry {
            pr: &view.prs[0],
            line,
            action: None,
        };
        let mut digest = PersonalDigest {
            grouped: false,
            head: "Good morning\n".into(),
            lists: vec![
                List {
                    heading: "Reviews (10)".into(),
                    items: vec![row("é".repeat(900)); 10],
                    disclosure: ("review", "reviews"),
                },
                List {
                    heading: "Your move (1)".into(),
                    items: vec![row("other PR".into())],
                    disclosure: ("queued PR", "queued PRs"),
                },
            ],
            foot: "\n3 slots occupied\n<https://example.org|Open your page →>\n".into(),
        };
        let fallback = digest.accessible_text();
        assert!(fallback.contains("Your move (1)\nother PR") && fallback.ends_with(&digest.foot));
        let blocks = digest.blocks(&fallback);
        assert_eq!(blocks[2]["title"]["text"], "7 more reviews");
        assert_eq!(blocks[2]["child_blocks"].as_array().unwrap().len(), 3);
        digest.lists[0].items.resize(43, row("é".repeat(900)));
        let blocks = digest.blocks(&digest.accessible_text());
        assert_eq!(blocks[2]["title"]["text"], "30 more reviews");
        assert_eq!(blocks[2]["child_blocks"].as_array().unwrap().len(), 10);
        assert_eq!(blocks[3]["text"]["text"], "10 more on your dashboard");
        assert!(blocks[4]["text"]["text"]
            .as_str()
            .unwrap()
            .contains("other PR"));
        digest.lists[0].items[3].line = "x".repeat(3001);
        let blocks = digest.blocks(&digest.accessible_text());
        assert_eq!(blocks[2]["text"]["text"], "40 more on your dashboard");
        digest.lists[0].items.truncate(3);
        assert!(digest.blocks(&digest.accessible_text()).is_empty());
    }

    #[test]
    fn a_busy_workspace_keeps_its_section_counts_and_dashboard_link_in_accessible_text() {
        let mut view = fixture_view();
        let mut me = view.person("alice").unwrap().clone();
        for i in 0..62 {
            let mut repo = view.repos[0].clone();
            repo.repo = format!("dashpay/{}-{i}", "long-name-".repeat(8));
            repo.stale = true;
            me.review_slots
                .insert(repo.repo.clone(), Default::default());
            view.repos.push(repo);
        }
        let msg = person_blocks(&view, &me, BOARD);
        let text = msg["text"].as_str().unwrap();
        assert!(
            text.chars().count() <= FALLBACK_CHARS,
            "{} characters",
            text.chars().count()
        );
        assert!(text.contains("Reviews you owe (1)"));
        assert!(text.contains("63 repositories") && text.contains("62 repositories"));
        assert!(text.ends_with("|Open your page →>\n"));
    }

    #[test]
    fn known_review_starts_sort_first_and_candidate_details_keep_the_objector() {
        let mut view = fixture_view();
        let mut me = view.person("dave").unwrap().clone();
        let mut prs: Vec<_> = (1..=5)
            .map(|n| pr_in(&view, n, "review", 12, "ok"))
            .collect();
        prs[0].since_basis = Some(SinceBasis::Opened);
        prs[0].since = Some(view.generated_at - chrono::TimeDelta::days(365));
        prs[1].since = None;
        prs[2].since = Some(view.generated_at - chrono::TimeDelta::days(2));
        let ask = prs[2].asks[0].clone();
        prs[2].asks = vec![ask; 4];
        prs[2].objectors = vec!["bob".into(), "liz".into(), "sam".into(), "jo".into()];
        prs[3].asks[0].approvers.clear();
        prs[4].asks.clear();
        me.authored = prs.iter().rev().map(|p| p.key.clone()).collect();
        view.prs = prs;
        let repo = view
            .repos
            .iter_mut()
            .find(|r| r.repo == "dashpay/platform")
            .unwrap();
        repo.stale = true;
        repo.data_as_of = Some(view.generated_at - chrono::TimeDelta::days(1));
        let compact = person(&view, &me, BOARD);
        let rows = bullets_under(&compact, "*Your PRs awaiting human review (5)*");
        assert_eq!(rows.len(), 3);
        assert!(rows[0].contains("|platform#3>") && rows[0].contains("in review for at least 1d"));
        assert!(rows[0].contains("reviewer-number-3 (+7 more) can approve"));
        assert!(rows[0].contains("+1 more area · re-review or resolve: bob, liz, sam (+1 more)"));
        assert!(rows[1].contains("|platform#4>") && rows[1].contains("no eligible approver"));
        assert!(rows[2].contains("|platform#5>") && rows[2].contains("reviewer unknown"));
        let payload = person_blocks(&view, &me, BOARD);
        let children = &payload["blocks"][2]["child_blocks"][0]["text"]["text"];
        let hidden = children.as_str().unwrap();
        assert!(hidden.find("|platform#1>").unwrap() < hidden.find("|platform#2>").unwrap());
        assert_eq!(hidden.matches("wait unknown").count(), 2);
        assert!(!payload.to_string().contains("365d"));
    }

    #[test]
    fn an_author_sees_the_current_review_episode_after_queue_and_author_turns() {
        use crate::overlay::{overlay, StoredVerdict};
        let snapshot = fixture_view();
        let now = snapshot.generated_at;
        let mut pushed = StoredVerdict {
            repo: "dashpay/platform".into(),
            number: 9100,
            read_at: now + chrono::TimeDelta::hours(1),
            stage_seen_at: None,
            verdict: Default::default(),
        };
        let dm = |v: &View| person(v, v.person("newcomer").unwrap(), BOARD);
        pushed.verdict.state = "too-many-open-prs".into();
        pushed.verdict.ready_since = Some((now - chrono::TimeDelta::days(9)).to_rfc3339());
        pushed.verdict.slot_occupied = Some(false);
        let view = overlay(&snapshot, &[pushed.clone()], &[], pushed.read_at);
        assert!(dm(&view).contains("Your PRs queued for review (1)"));
        pushed.verdict.state = "ready-for-human".into();
        pushed.verdict.admitted_at = Some(pushed.read_at.to_rfc3339());
        pushed.verdict.slot_occupied = Some(true);
        let view = overlay(&snapshot, &[pushed.clone()], &[], pushed.read_at);
        let text = dm(&view);
        assert!(text.contains("Your PRs awaiting human review (1)"));
        assert!(text.contains(&format!(
            "in review by {}",
            pushed.read_at.format("%Y-%m-%d %H:%M UTC")
        )));
        assert!(!text.contains("9d") && !text.contains("Your PRs queued"));
        pushed.verdict.state = "waiting-author".into();
        pushed.verdict.objectors = vec!["bob".into()];
        pushed.verdict.admitted_at = None;
        pushed.verdict.ready_since = None;
        pushed.read_at += chrono::TimeDelta::hours(1);
        let view = overlay(&snapshot, &[pushed.clone()], &[], pushed.read_at);
        let text = dm(&view);
        assert!(text.contains("Your move on your PRs") && !text.contains("awaiting human review"));
        pushed.verdict.state = "ready-for-human".into();
        pushed.read_at += chrono::TimeDelta::hours(1);
        pushed.stage_seen_at = Some(pushed.read_at);
        let view = overlay(&snapshot, &[pushed.clone()], &[], pushed.read_at);
        let text = dm(&view);
        assert!(text.contains(&format!(
            "in review by {} · re-review or resolve: bob",
            pushed.read_at.format("%Y-%m-%d %H:%M UTC")
        )));
        assert_eq!(text.matches("|platform#9100>").count(), 1);
        pushed.verdict.state = "ready-to-merge".into();
        let view = overlay(&snapshot, &[pushed.clone()], &[], pushed.read_at);
        assert!(!dm(&view).contains("awaiting human review"));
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
