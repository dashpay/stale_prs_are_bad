//! The digests as Slack messages: short, linked, and in Slack's own markup.
//! Same data and the same cleaning as `digest`; only the layout differs.
//!
//! Every link is `<url|label>` with a URL and label this module builds
//! itself — a GitHub PR URL from the repository and number, or the board's
//! own address — never anything taken from a title. Everything taken from
//! GitHub passes through `digest::clean`, so it cannot open a link, mention
//! anyone or start a line. The poster sends it with `parse: none`.

use crate::digest::{
    area_name, authored, awaiting_review, board_owner, clean, late, late_counts, owed_oldest_first,
    url, waits_on_people, your_part,
};
use crate::view::View;
use chrono::{DateTime, Utc};
use pr_hygiene::dashboard::{Owed, Owner, PersonOut, PrOut, Priority, SinceBasis, Stage};
use serde_json::{json, Value};
use std::collections::HashSet;
use std::ops::Range;

/// The number of PRs initially visible in a personal digest section.
pub(crate) const SECTION_ITEMS: usize = 3;
/// The most late PRs the channel summary lists; the rest are on the board.
const CHANNEL_ITEMS: usize = 3;
/// Slack limits each section text object to 3,000 characters.
pub(crate) const SECTION_CHARS: usize = 3000;
/// Match the scheduled sender's limit for accessible message text.
pub(crate) const FALLBACK_CHARS: usize = 3900;
const TITLE_CHARS: usize = 70;
pub(crate) const NEXT_CHARS: usize = 90;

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
pub(crate) fn shorten(text: &str, max: usize) -> String {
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
pub(crate) fn short_title(title: &str) -> String {
    title_within(title, TITLE_CHARS)
}

fn title_within(title: &str, max: usize) -> String {
    let title = match title.split_once(": ") {
        Some((prefix, rest)) if is_commit_type(prefix) && !rest.trim().is_empty() => rest,
        _ => title,
    };
    shorten(title.trim(), max)
}

/// Marks a critical PR's title in every Slack list.
const CRITICAL_MARKER: &str = "[critical] ";

/// A PR's listed title, marked when its priority is critical. The marker
/// takes its room from the title's own length limit, so a marked title is
/// never longer than the longest unmarked one. In a disclosure, where rows
/// are packed into sections, `marked_titles` gives the shorter forms that
/// keep the packing the unmarked rows would have.
pub(crate) fn listed_title(pr: &PrOut) -> String {
    if is_critical(pr) {
        let room = TITLE_CHARS - CRITICAL_MARKER.chars().count();
        format!("{CRITICAL_MARKER}{}", title_within(&pr.title, room))
    } else {
        short_title(&pr.title)
    }
}

pub(crate) fn is_critical(pr: &PrOut) -> bool {
    pr.priority == Some(Some(Priority::Critical))
}

/// The forms a listed title can take, each shorter than the one before:
/// the listed title, then for a critical PR its marked title cut ever
/// shorter, the bare marker, and last the unmarked title when that is
/// shorter still.
fn marked_titles(pr: &PrOut) -> Vec<String> {
    let mut titles = vec![listed_title(pr)];
    if !is_critical(pr) {
        return titles;
    }
    let shorter = (0..TITLE_CHARS - CRITICAL_MARKER.chars().count())
        .rev()
        .map(|room| format!("{CRITICAL_MARKER}{}", title_within(&pr.title, room)))
        .chain([
            CRITICAL_MARKER.trim_end().to_string(),
            short_title(&pr.title),
        ]);
    for title in shorter {
        if title.chars().count() < titles[titles.len() - 1].chars().count() {
            titles.push(title);
        }
    }
    titles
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
pub(crate) fn stage_age(pr: &PrOut, now: DateTime<Utc>) -> Option<String> {
    recorded_start(pr).map(|since| compact_age(since, now))
}

pub(crate) fn recorded_start(pr: &PrOut) -> Option<DateTime<Utc>> {
    pr.since
        .filter(|_| pr.since_basis == Some(SinceBasis::Engine))
}

const REVIEW_DETAILS: usize = 3;

pub(crate) fn review_names(names: &[String], separator: &str) -> String {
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

fn byline(pr: &PrOut) -> Option<String> {
    let login = pr.author.as_deref()?.trim();
    (!login.is_empty()).then(|| format!("by {}", shorten(login, 64)))
}

fn personal_row(pr: &PrOut, details: &[String]) -> String {
    let mut row = format!("• {} {}", pr_link(pr), listed_title(pr));
    if !details.is_empty() {
        row.push_str("\n  ");
        row.push_str(&details.join(" · "));
    }
    row
}

fn authored_review_row(pr: &PrOut, as_of: DateTime<Utc>) -> String {
    let wait = match recorded_start(pr) {
        Some(start) if start > as_of => {
            format!("in review by {}", start.format("%Y-%m-%d %H:%M UTC"))
        }
        Some(start) => format!("in review for at least {}", compact_age(start, as_of)),
        None => "wait unknown".into(),
    };
    let mut parts: Vec<_> = byline(pr).into_iter().collect();
    parts.push(wait);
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
    personal_row(pr, &parts)
}

/// `<url|label>`, both built here; cleaned all the same, and a `|` that
/// could split the label from the URL is taken out of each.
pub(crate) fn link(url: &str, label: &str) -> String {
    format!(
        "<{}|{}>",
        clean(url).replace('|', "%7C"),
        clean(label).replace('|', "/")
    )
}

pub(crate) fn pr_link(pr: &PrOut) -> String {
    let name = pr
        .repo
        .rsplit_once('/')
        .map_or(pr.repo.as_str(), |(_, n)| n);
    link(&url(pr), &format!("{name}#{}", pr.number))
}

pub(crate) fn board(dashboard: &str) -> &str {
    dashboard.trim_end_matches('/')
}

fn stale_line(view: &View) -> Option<String> {
    let stale = view.stale_repos();
    (!stale.is_empty())
        .then(|| format!(":warning: data for {} is stale\n", clean(&stale.join(", "))))
}

#[derive(Clone)]
pub(crate) struct Entry<'a> {
    pub(crate) pr: &'a PrOut,
    pub(crate) line: String,
}

#[derive(Clone, Copy)]
pub(crate) enum PersonalList {
    Reviews,
    Actions,
    Waiting,
    Queued,
}

pub(crate) struct List<'a> {
    pub(crate) heading: String,
    pub(crate) items: Vec<Entry<'a>>,
    pub(crate) kind: PersonalList,
}

pub(crate) struct PersonalLists<'a> {
    pub(crate) owed: Vec<(&'a Owed, &'a PrOut)>,
    pub(crate) mine: Vec<&'a PrOut>,
    pub(crate) awaiting: Vec<&'a PrOut>,
    pub(crate) lists: Vec<List<'a>>,
}

pub(crate) struct PersonalDigest<'a> {
    pub(crate) grouped: bool,
    pub(crate) head: String,
    pub(crate) lists: Vec<List<'a>>,
    pub(crate) foot: String,
}

fn bounded_your_part(owed: &Owed) -> String {
    let mut parts: Vec<String> = owed
        .areas
        .iter()
        .take(REVIEW_DETAILS)
        .map(|a| {
            let area = if a.area == "fallback" {
                "files with no dedicated owner".to_string()
            } else {
                format!("`{}`", shorten(&a.area, 64))
            };
            if a.others.is_empty() {
                area
            } else {
                format!("{area} (you or {})", review_names(&a.others, " or "))
            }
        })
        .collect();
    if owed.areas.len() > REVIEW_DETAILS {
        let more = owed.areas.len() - REVIEW_DETAILS;
        parts.push(format!(
            "+{more} more area{}",
            if more == 1 { "" } else { "s" }
        ));
    }
    if owed.rereview {
        parts.push("re-review or resolve your objection".to_string());
    }
    parts.join(" · ")
}

pub(crate) fn build_personal_lists<'a>(
    view: &'a View,
    person: &'a PersonOut,
    excluded_keys: &HashSet<&str>,
    bounded_details: bool,
) -> PersonalLists<'a> {
    let now = view.generated_at;
    let owed_raw: Vec<(&Owed, &PrOut)> = owed_oldest_first(view, person)
        .into_iter()
        .filter(|(_, pr)| !excluded_keys.contains(pr.key.as_str()))
        .collect();
    let owed_entries: Vec<_> = owed_raw
        .iter()
        .map(|&(o, pr)| {
            let mut details: Vec<_> = byline(pr).into_iter().collect();
            if let Some(age) = stage_age(pr, now) {
                details.push(format!("waiting {age}"));
            }
            let part = if bounded_details {
                bounded_your_part(o)
            } else {
                your_part(o)
            };
            if !part.is_empty() {
                details.push(format!("your part: {part}"));
            }
            let line = personal_row(pr, &details);
            Entry { pr, line }
        })
        .collect();

    let authored_all: Vec<&PrOut> = authored(view, person)
        .into_iter()
        .filter(|pr| !excluded_keys.contains(pr.key.as_str()))
        .collect();
    let mut mine_raw: Vec<&PrOut> = authored_all
        .iter()
        .copied()
        .filter(|pr| board_owner(view, pr) == Some(Owner::Author))
        .collect();
    mine_raw.sort_by_key(|pr| (pr.since.is_none(), pr.since, &pr.key));
    let mine_entries: Vec<_> = mine_raw
        .iter()
        .copied()
        .map(|pr| {
            let mut details: Vec<_> = stage_age(pr, now).into_iter().collect();
            if let Some(next) = &pr.next_action {
                let action = if next
                    .starts_with("Author must tick the Self-review box or post /self-reviewed ")
                    || next.starts_with("Author must post /self-reviewed ")
                {
                    if next.ends_with(" after bot completion") {
                        "Tick the Self-review checkbox on GitHub after the bots finish"
                    } else {
                        "Tick the Self-review checkbox on GitHub"
                    }
                } else {
                    next
                };
                details.push(shorten(action, NEXT_CHARS));
            }
            Entry {
                pr,
                line: personal_row(pr, &details),
            }
        })
        .collect();

    let mut sections = vec![
        List {
            heading: format!("*Reviews you owe ({})* oldest first", owed_entries.len()),
            items: owed_entries,
            kind: PersonalList::Reviews,
        },
        List {
            heading: format!("*Your move ({})*", mine_entries.len()),
            items: mine_entries,
            kind: PersonalList::Actions,
        },
    ];

    let mut awaiting_raw: Vec<&PrOut> = authored_all
        .iter()
        .copied()
        .filter(|pr| awaiting_review(view, pr))
        .collect();
    awaiting_raw.sort_by_key(|pr| {
        let start = recorded_start(pr);
        (start.is_none(), start, &pr.key)
    });
    sections.push(List {
        heading: if awaiting_raw.is_empty() {
            "*Waiting on others (0)*\nNone waiting for human review.".into()
        } else {
            format!("*Waiting on others ({})* oldest first", awaiting_raw.len())
        },
        items: awaiting_raw
            .iter()
            .copied()
            .map(|pr| {
                let as_of = view
                    .repo(&pr.repo)
                    .and_then(|repo| repo.data_as_of)
                    .unwrap_or(now);
                Entry {
                    pr,
                    line: authored_review_row(pr, as_of),
                }
            })
            .collect(),
        kind: PersonalList::Waiting,
    });

    let mut queued_raw: Vec<&PrOut> = authored_all
        .into_iter()
        .filter(|p| p.stage == Stage::Queued)
        .collect();
    queued_raw.sort_by_key(|pr| (pr.since.is_none(), pr.since, &pr.key));
    let queued_entries: Vec<_> = queued_raw
        .into_iter()
        .map(|pr| Entry {
            pr,
            line: personal_row(pr, &[]),
        })
        .collect();
    if !queued_entries.is_empty() {
        sections.push(List {
            heading: format!("*Your PRs queued for review ({})*", queued_entries.len()),
            items: queued_entries,
            kind: PersonalList::Queued,
        });
    }

    PersonalLists {
        owed: owed_raw,
        mine: mine_raw,
        awaiting: awaiting_raw,
        lists: sections,
    }
}

fn build_personal<'a>(
    view: &'a View,
    person: &'a PersonOut,
    dashboard: &str,
    grouped: bool,
) -> PersonalDigest<'a> {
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

    let sections = build_personal_lists(view, person, &HashSet::new(), false).lists;
    if sections.iter().all(|list| list.items.is_empty()) {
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

impl<'a> PersonalDigest<'a> {
    pub(crate) fn text(&self, limit: usize) -> String {
        let mut out = self.head.clone();
        for list in &self.lists {
            out.push('\n');
            out.push_str(&list.heading);
            out.push('\n');
            let lines = list.lines(&list.items[..limit.min(list.items.len())], self.grouped);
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

    pub(crate) fn full_text(&self) -> Option<String> {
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

    #[cfg(test)]
    fn accessible_text(&self) -> String {
        self.full_text().unwrap_or_else(|| self.compact_text())
    }

    #[cfg(test)]
    fn compact_text(&self) -> String {
        self.text(self.compact_limit())
    }

    /// The most rows per list, three at most, that keep the text within the
    /// sender's limit.
    pub(crate) fn compact_limit(&self) -> usize {
        (1..=SECTION_ITEMS)
            .rev()
            .find(|&n| self.text(n).chars().count() <= FALLBACK_CHARS)
            .unwrap_or(0)
    }

    /// This digest with every critical title unmarked.
    pub(crate) fn unmarked(&self) -> PersonalDigest<'a> {
        PersonalDigest {
            grouped: self.grouped,
            head: self.head.clone(),
            foot: self.foot.clone(),
            lists: self
                .lists
                .iter()
                .map(|l| List {
                    heading: l.heading.clone(),
                    kind: l.kind,
                    items: l
                        .items
                        .iter()
                        .map(|e| Entry {
                            pr: e.pr,
                            line: unmarked_line(e.pr, &e.line),
                        })
                        .collect(),
                })
                .collect(),
        }
    }

    #[cfg(test)]
    fn blocks(&self, fallback: &str) -> Vec<Value> {
        self.message(fallback, fallback).0
    }

    /// The blocks and the fallback text to send with them: `fallback`, or
    /// `plain_fallback`, the same layout unmarked, when its markers would
    /// cost a disclosure room.
    fn message(&self, fallback: &str, plain_fallback: &str) -> (Vec<Value>, String) {
        let head = self.head.trim_end();
        let foot = self.foot.trim();
        if [head, foot]
            .iter()
            .any(|s| s.chars().count() > SECTION_CHARS)
        {
            return (vec![], fallback.to_string());
        }
        let (notes, link) = foot.rsplit_once('\n').unwrap_or(("", foot));
        let mut footer = vec![json!({"type": "divider"})];
        if !notes.trim().is_empty() {
            footer.push(context_block(&[notes.trim()]));
        }
        footer.push(text_block(link));
        self.layout_with_chrome(
            vec![text_block(head)],
            footer,
            true,
            fallback,
            plain_fallback,
        )
    }

    /// Assemble visible previews, budget-fitted overflow disclosures, and
    /// surrounding `top_blocks` / `footer` with or without inter-list dividers.
    pub(crate) fn layout_with_chrome(
        &self,
        mut blocks: Vec<Value>,
        footer: Vec<Value>,
        dividers: bool,
        fallback: &str,
        plain_fallback: &str,
    ) -> (Vec<Value>, String) {
        // Reserve the visible parts of every list before distributing room to
        // overflow: as shown, and as they would be shown unmarked.
        let mut previews = Vec::new();
        let mut plain_previews = Vec::new();
        for list in &self.lists {
            let visible = &list.items[..list.items.len().min(SECTION_ITEMS)];
            let Some(preview) = list.preview(visible, self.grouped) else {
                return (vec![], fallback.to_string());
            };
            let plain: Vec<_> = visible
                .iter()
                .map(|e| Entry {
                    pr: e.pr,
                    line: unmarked_line(e.pr, &e.line),
                })
                .collect();
            plain_previews.push(
                list.preview(&plain, self.grouped)
                    .unwrap_or(preview.clone()),
            );
            previews.push(preview);
        }
        let hidden_count: usize = self
            .lists
            .iter()
            .map(|l| l.items.len().saturating_sub(SECTION_ITEMS))
            .sum();
        let overflowing = self
            .lists
            .iter()
            .filter(|l| l.items.len() > SECTION_ITEMS)
            .count();
        let shown = |previews: &[Vec<Value>]| {
            blocks
                .iter()
                .chain(&footer)
                .chain(previews.iter().flatten())
                .map(block_chars)
                .sum::<usize>()
                + 150 * overflowing // disclosure title and remaining dashboard count
        };
        let (marked_shown, plain_shown) = (shown(&previews), shown(&plain_previews));
        let divider_blocks = if dividers {
            self.lists.len().saturating_sub(1)
        } else {
            0
        };
        let fixed_blocks = blocks
            .iter()
            .chain(&footer)
            .chain(previews.iter().flatten())
            .map(block_count)
            .sum::<usize>()
            + divider_blocks
            + overflowing; // reserve one dashboard count or disclosure for each overflowing list

        // Disclosures are laid out in the room the message would leave
        // unmarked; markers anywhere only spend what that leaves spare.
        let (Some(chars), Some(slots)) = (
            40_000usize.checked_sub(plain_fallback.chars().count() + plain_shown),
            50usize.checked_sub(fixed_blocks),
        ) else {
            return (vec![], fallback.to_string());
        };
        let mut best = None;
        let mut best_count = 0;
        // Try the full layout first. When space is tight, compare packed layouts
        // across all queues so earlier decoration does not crowd out later links.
        for (native, grouped) in [(true, self.grouped), (false, self.grouped), (false, false)] {
            // Lay every disclosure out as its unmarked rows would be laid
            // out, then let critical markers spend only the room all of
            // them, unmarked, leave spare: an earlier disclosure's markers
            // never cost a later one a link.
            let (_, _, unmarked) = self.overflows(chars, slots, grouped, native, 0);
            let left = 40_000 - unmarked;
            // Visible rows and the fallback text keep their markers first,
            // then the visible rows alone, while that leaves the disclosures
            // their unmarked room.
            let (shown, text) = [
                (marked_shown, fallback),
                (marked_shown, plain_fallback),
                (plain_shown, plain_fallback),
            ]
            .into_iter()
            .find(|(shown, text)| shown + text.chars().count() <= left)
            .unwrap_or((plain_shown, plain_fallback));
            let spare = left - shown - text.chars().count();
            let (overflow, count, _) = self.overflows(chars, slots, grouped, native, spare);
            if best.is_none() || count > best_count {
                let previews = if shown == marked_shown {
                    &previews
                } else {
                    &plain_previews
                };
                best = Some((overflow, previews.clone(), text.to_string()));
                best_count = count;
            }
            if count == hidden_count {
                break;
            }
        }
        let Some((overflow, previews, text)) = best else {
            return (vec![], fallback.to_string());
        };
        for (idx, (preview, overflow)) in previews.into_iter().zip(overflow).enumerate() {
            if dividers && idx > 0 {
                blocks.push(json!({"type": "divider"}));
            }
            blocks.extend(preview);
            blocks.extend(overflow);
        }
        blocks.extend(footer);
        (blocks, text)
    }

    /// Every list's disclosure and dashboard count within `chars` and
    /// `slots`, laid out by unmarked row sizes, with `spare` characters for
    /// critical markers beyond that. Returns the blocks per list, the links
    /// they hold, and the characters the unmarked layout takes.
    fn overflows(
        &self,
        chars: usize,
        slots: usize,
        grouped: bool,
        native: bool,
        mut spare: usize,
    ) -> (Vec<Vec<Value>>, usize, usize) {
        let (mut room, mut extra) = (chars, slots);
        let mut overflow = Vec::new();
        let mut count = 0;
        for list in &self.lists {
            let hidden = list.items.get(SECTION_ITEMS..).unwrap_or_default();
            let mut tail = Vec::new();
            if !hidden.is_empty() {
                let (mut children, mut included, mut cost) =
                    list.overflow(hidden, grouped, native, room, extra.min(10), spare);
                if included < hidden.len() && !children.is_empty() && children.len() == extra {
                    // A partial disclosure also needs a separate dashboard count.
                    (children, included, cost) =
                        list.overflow(hidden, grouped, native, room, extra - 1, spare);
                }
                room -= cost;
                spare = spare + cost - children.iter().map(block_chars).sum::<usize>();
                if included > 0 {
                    extra -= children.len();
                    tail.push(container(list.more(included), children));
                }
                if included < hidden.len() {
                    extra -= usize::from(included > 0);
                    tail.push(context_block(&[&format!(
                        "{} more on your dashboard",
                        hidden.len() - included
                    )]));
                }
                count += included;
            }
            overflow.push(tail);
        }
        (overflow, count, chars - room)
    }
}

impl List<'_> {
    fn more(&self, count: usize) -> String {
        let (one, many) = match self.kind {
            PersonalList::Reviews => ("review", "reviews"),
            PersonalList::Actions => ("PR needing your action", "PRs needing your action"),
            PersonalList::Waiting => ("PR awaiting others’ review", "PRs awaiting others’ review"),
            PersonalList::Queued => ("queued PR", "queued PRs"),
        };
        let subject = if count == 1 { one } else { many };
        format!("{count} more {subject}")
    }

    fn ordered<'a, 'p>(&self, entries: &'a [Entry<'p>], grouped: bool) -> Vec<&'a Entry<'p>> {
        if !grouped || matches!(self.kind, PersonalList::Waiting) {
            entries.iter().collect()
        } else {
            crate::stack_rows::groups(entries.iter().map(|e| (e.pr, e)))
                .into_iter()
                .flatten()
                .map(|(_, e)| e)
                .collect()
        }
    }

    fn preview(&self, entries: &[Entry<'_>], grouped: bool) -> Option<Vec<Value>> {
        let (heading, note) = self.heading.split_once('\n').unwrap_or((&self.heading, ""));
        let mut blocks = vec![text_block(heading)];
        if !note.is_empty() {
            blocks.push(context_block(&[note]));
        }
        let ordered = self.ordered(entries, grouped);
        for group in ordered.chunk_by(|a, b| {
            grouped
                && a.pr.stack.is_some()
                && a.pr.repo == b.pr.repo
                && a.pr.stack.map(|s| s.number) == b.pr.stack.map(|s| s.number)
        }) {
            let mut rows = Vec::new();
            for entry in group {
                let prefix = entry
                    .pr
                    .stack
                    .filter(|_| grouped)
                    .map(|s| format!("Layer {} · ", s.position))
                    .unwrap_or_default();
                rows.extend(entry.blocks(&prefix)?);
            }
            if let Some(title) = group[0].stack_title().filter(|_| grouped) {
                blocks.push(json!({"type":"container", "width":"standard",
                    "title":{"type":"plain_text","text":title}, "is_collapsible":false,
                    "child_blocks":rows}));
            } else {
                blocks.extend(rows);
            }
        }
        Some(blocks)
    }

    fn overflow(
        &self,
        entries: &[Entry<'_>],
        grouped: bool,
        native: bool,
        room: usize,
        children_limit: usize,
        spare: usize,
    ) -> (Vec<Value>, usize, usize) {
        if children_limit == 0 {
            return (vec![], 0, 0);
        }
        let ordered = self.ordered(entries, grouped);
        // A disclosure cannot contain another container. Give each hidden layer
        // its own stack identity even if packing puts it in a different child.
        let prefix = |entry: &Entry<'_>| {
            entry
                .pr
                .stack
                .filter(|_| grouped)
                .map(|s| {
                    format!(
                        "{} · Layer {} · ",
                        clean(&entry.stack_title().unwrap()),
                        s.position
                    )
                })
                .unwrap_or_default()
        };
        if native && entries.len() <= children_limit {
            let rows: Option<Vec<_>> = ordered
                .iter()
                .map(|e| {
                    let plain = Entry {
                        pr: e.pr,
                        line: unmarked_line(e.pr, &e.line),
                    };
                    Some((e.blocks(&prefix(e))?, plain.blocks(&prefix(e))?))
                })
                .collect();
            if let Some(rows) = rows {
                let size = |b: &[Value]| b.iter().map(block_chars).sum::<usize>();
                let cost: usize = rows.iter().map(|(_, plain)| size(plain)).sum();
                let count: usize = rows.iter().map(|(_, plain)| plain.len()).sum();
                if count <= children_limit && cost <= room {
                    // Each row is laid out unmarked; its marker stays while
                    // the spare room holds it.
                    let mut spare = spare;
                    let mut children = Vec::new();
                    for (marked, plain) in rows {
                        let (m, p) = (size(&marked), size(&plain));
                        if m <= p + spare {
                            spare = spare + p - m;
                            children.extend(marked);
                        } else {
                            children.extend(plain);
                        }
                    }
                    return (children, entries.len(), cost);
                }
            }
        }
        let decorate = |e: &Entry<'_>| {
            let label = prefix(e);
            if label.is_empty() {
                e.line.clone()
            } else {
                format!("{label}{}", e.line.strip_prefix("• ").unwrap_or(&e.line))
            }
        };
        let decorated: Vec<_> = ordered.into_iter().map(|e| (e.pr, decorate(e))).collect();
        let packed = pack_marked(&decorated, room, children_limit, spare);
        if grouped && packed.1 < entries.len() {
            // Repack in the original order so a younger layer cannot displace
            // an older PR. The digest-wide compact pass compares link counts.
            let chronological: Vec<_> = entries.iter().map(|e| (e.pr, decorate(e))).collect();
            return pack_marked(&chronological, room, children_limit, spare);
        }
        packed
    }

    /// Select the oldest PRs before grouping; a stack can span the preview and overflow.
    fn lines(&self, entries: &[Entry<'_>], grouped: bool) -> Vec<String> {
        if !grouped {
            return entries.iter().map(|r| r.line.clone()).collect();
        }
        // The author uses wait order to decide whom to follow up with. Repeat
        // a stack heading after an intervening PR so its younger layers stay in place.
        let ordered = self.ordered(entries, grouped);
        let mut previous = None;
        let mut lines = Vec::with_capacity(entries.len());
        for entry in ordered {
            let pr = entry.pr;
            let key = pr.stack.map(|s| (pr.repo.as_str(), s.number));
            let mut line = String::new();
            if let Some(stack) = pr.stack {
                if previous != key {
                    let repo = pr.repo.rsplit('/').next().unwrap_or(&pr.repo);
                    let noun = if stack.size == 1 { "layer" } else { "layers" };
                    line = format!(
                        "*{} stack #{}* · {} {noun}\n",
                        clean(repo),
                        stack.number,
                        stack.size
                    );
                }
                line.push_str(&format!(
                    "Layer {} · {}",
                    stack.position,
                    entry.line.strip_prefix("• ").unwrap_or(&entry.line)
                ));
            } else {
                line = entry.line.clone();
            }
            previous = key;
            lines.push(line);
        }
        lines
    }
}

impl Entry<'_> {
    fn stack_title(&self) -> Option<String> {
        let stack = self.pr.stack?;
        let repo = self.pr.repo.rsplit('/').next().unwrap_or_default();
        let noun = if stack.size == 1 { "layer" } else { "layers" };
        let suffix = format!("stack #{} · {} {noun}", stack.number, stack.size);
        let room = 150 - suffix.chars().count() - 1;
        let repo: String = repo
            .chars()
            .take(room)
            .map(crate::digest::single_line_char)
            .collect();
        Some(format!("{repo} {suffix}"))
    }

    fn blocks(&self, prefix: &str) -> Option<Vec<Value>> {
        // personal_row inserts the only newline after cleaning the PR title.
        let line = self.line.strip_prefix("• ").unwrap_or(&self.line);
        let (title, details) = line.split_once("\n  ").unwrap_or((line, ""));
        let title = format!("{prefix}{title}");
        if title.chars().count() > SECTION_CHARS {
            return None;
        }
        let mut row = vec![text_block(&title)];
        if details.chars().count() > SECTION_CHARS {
            // Slack limits each text element separately. Keep the byline in
            // the same context block when the original details fill one element.
            let (first, rest) = details.split_once(" · ")?;
            if first.chars().count() > SECTION_CHARS || rest.chars().count() > SECTION_CHARS {
                return None;
            }
            row.push(context_block(&[first, rest]));
        } else if !details.is_empty() {
            row.push(context_block(&[details]));
        }
        Some(row)
    }
}

pub(crate) fn block_count(block: &Value) -> usize {
    1 + block["child_blocks"].as_array().map_or(0, Vec::len)
}

pub(crate) fn context_block(texts: &[&str]) -> Value {
    let elements: Vec<_> = texts
        .iter()
        .map(|text| json!({"type":"mrkdwn","text":text,"verbatim":true}))
        .collect();
    json!({"type":"context","elements":elements})
}

/// Count only displayed text, including container titles and context elements.
pub(crate) fn block_chars(block: &Value) -> usize {
    let strings = [
        block["title"]["text"].as_str(),
        block["text"]["text"].as_str(),
    ];
    let table_chars: usize = block["rows"]
        .as_array()
        .into_iter()
        .flatten()
        .filter_map(|row| row.as_array())
        .flatten()
        .filter_map(|cell| cell["text"].as_str())
        .map(|s| s.chars().count())
        .sum();
    strings
        .into_iter()
        .flatten()
        .chain(
            block["elements"]
                .as_array()
                .into_iter()
                .flatten()
                .filter_map(|e| e["text"].as_str()),
        )
        .map(|s| s.chars().count())
        .sum::<usize>()
        + table_chars
        + block["child_blocks"]
            .as_array()
            .into_iter()
            .flatten()
            .map(block_chars)
            .sum::<usize>()
}

pub(crate) fn container(title: String, children: Vec<Value>) -> Value {
    json!({"type":"container", "width":"standard", "title":{"type":"plain_text","text":title},
           "is_collapsible":true, "default_collapsed":true, "child_blocks":children})
}

pub(crate) fn text_block(text: &str) -> Value {
    json!({"type": "section", "expand": true, "text": {"type": "mrkdwn", "text": text, "verbatim": true}})
}

/// Pack disclosure rows into the sections their unmarked forms fill, so a
/// critical marker never moves a row into another section or out of the
/// disclosure. Markers stay whole while they fit; a section they push past
/// Slack's limit, or sections more than `spare` past their unmarked size,
/// give back characters from their longest marked titles first, down to
/// the unmarked title if need be. Returns the sections, the rows they hold
/// and their unmarked size.
fn pack_marked(
    rows: &[(&PrOut, String)],
    room: usize,
    children_limit: usize,
    spare: usize,
) -> (Vec<Value>, usize, usize) {
    // Per row: its forms, longest first, as (line, size, title size); and
    // the size of its unmarked form, which the last form never exceeds.
    let mut forms: Vec<Vec<(String, usize, usize)>> = Vec::new();
    let mut unmarked = Vec::new();
    for (pr, line) in rows {
        let link = pr_link(pr);
        let titles = marked_titles(pr);
        let anchor = format!("{link} {}", titles[0]);
        let with = |title: &str| line.replacen(&anchor, &format!("{link} {title}"), 1);
        debug_assert_eq!(with(&short_title(&pr.title)), unmarked_line(pr, line));
        unmarked.push(with(&short_title(&pr.title)).chars().count());
        forms.push(
            titles
                .iter()
                .map(|t| {
                    let line = with(t);
                    let size = line.chars().count();
                    (line, size, t.chars().count())
                })
                .collect(),
        );
    }
    let chunks = pack(&unmarked, room, children_limit);
    let included = chunks.last().map_or(0, |c| c.end);
    let cost = chunks
        .iter()
        .map(|c| c.clone().map(|i| unmarked[i]).sum::<usize>() + 2 * (c.len() - 1))
        .sum::<usize>();
    let mut level = vec![0; included];
    loop {
        let lens: Vec<usize> = chunks
            .iter()
            .map(|c| c.clone().map(|i| forms[i][level[i]].1).sum::<usize>() + 2 * (c.len() - 1))
            .collect();
        let scope = match chunks.iter().zip(&lens).find(|(_, &l)| l > SECTION_CHARS) {
            Some((c, _)) => c.clone(),
            None if lens.iter().sum::<usize>() > cost + spare => 0..included,
            None => break,
        };
        let Some(i) = scope
            .filter(|&i| level[i] + 1 < forms[i].len())
            .max_by_key(|&i| forms[i][level[i]].2)
        else {
            break;
        };
        level[i] += 1;
    }
    let children = chunks
        .into_iter()
        .map(|c| {
            let rows: Vec<&str> = c.map(|i| forms[i][level[i]].0.as_str()).collect();
            text_block(&rows.join("\n\n"))
        })
        .collect();
    (children, included, cost)
}

/// A listed row with its title unmarked: what it takes without `[critical]`.
fn unmarked_line(pr: &PrOut, line: &str) -> String {
    let link = pr_link(pr);
    line.replacen(
        &format!("{link} {}", listed_title(pr)),
        &format!("{link} {}", short_title(&pr.title)),
        1,
    )
}

/// Which rows, by size, go into each section: whole rows, so a cut can
/// never split a PR link or an escape, in order, each section within
/// Slack's limit and all of them within `room`, sections joined by a blank
/// line.
fn pack(sizes: &[usize], mut room: usize, children_limit: usize) -> Vec<Range<usize>> {
    let mut chunks = Vec::new();
    let (mut start, mut end, mut length) = (0, 0, 0);
    for &size in sizes {
        if size > SECTION_CHARS || size > room {
            break;
        }
        if length > 0 && (length + 2 + size > SECTION_CHARS || size + 2 > room) {
            chunks.push(start..end);
            start = end;
            length = 0;
            if chunks.len() == children_limit {
                return chunks;
            }
        }
        if length > 0 {
            length += 2;
            room -= 2;
        }
        length += size;
        room -= size;
        end += 1;
    }
    if end > start {
        chunks.push(start..end);
    }
    chunks
}

/// Compact text and disclosures have independent limits. Within either one,
/// omit decoration before dropping a PR link that fits the existing message.
/// The layout — the grouped three rows a list, else as many flat rows as
/// fit — is chosen with every title unmarked, so a critical marker never
/// costs a row; the text is sent marked when that layout still fits.
pub fn person(view: &View, person: &PersonOut, dashboard: &str) -> String {
    let grouped = build_personal(view, person, dashboard, true);
    let unmarked = grouped.unmarked();
    let (marked, unmarked) = if unmarked.text(SECTION_ITEMS).chars().count() <= FALLBACK_CHARS {
        (grouped.text(SECTION_ITEMS), unmarked.text(SECTION_ITEMS))
    } else {
        let plain = build_personal(view, person, dashboard, false);
        let unmarked = plain.unmarked();
        let rows = unmarked.compact_limit();
        (plain.text(rows), unmarked.text(rows))
    };
    if marked.chars().count() <= FALLBACK_CHARS {
        marked
    } else {
        unmarked
    }
}

pub fn person_blocks(view: &View, person: &PersonOut, dashboard: &str) -> Value {
    let plain = build_personal(view, person, dashboard, false);
    if !plain
        .lists
        .iter()
        .flat_map(|s| &s.items)
        .any(|r| r.pr.stack.is_some())
    {
        let (text, plain_text) = fallback_texts(&plain, None);
        let (blocks, text) = plain.message(&text, &plain_text);
        return json!({"blocks": blocks, "text": text});
    }
    let grouped = build_personal(view, person, dashboard, true);
    let (text, plain_text) = fallback_texts(&plain, Some(&grouped));
    let (blocks, text) = grouped.message(&text, &plain_text);
    if !blocks.is_empty() {
        return json!({"blocks": blocks, "text": text});
    }
    let (text, plain_text) = fallback_texts(&plain, None);
    let (blocks, text) = plain.message(&text, &plain_text);
    json!({"blocks": blocks, "text": text})
}

/// The accessible text sent with the blocks, marked and unmarked. Its
/// layout — grouped or flat, every row or how many per list — is chosen on
/// the unmarked digests, so a marker never costs the text a row; the marked
/// text is that same layout, and only where it still fits the sender's
/// limit, else the unmarked one.
pub(crate) fn fallback_texts(
    plain: &PersonalDigest,
    grouped: Option<&PersonalDigest>,
) -> (String, String) {
    let unmarked_plain = plain.unmarked();
    let unmarked_grouped = grouped.map(PersonalDigest::unmarked);
    let (use_grouped, limit) = fallback_layout(&unmarked_plain, unmarked_grouped.as_ref());
    let (marked, unmarked) = match (grouped, &unmarked_grouped) {
        (Some(g), Some(u)) if use_grouped => (g.text(limit), u.text(limit)),
        _ => (plain.text(limit), unmarked_plain.text(limit)),
    };
    if marked.chars().count() <= FALLBACK_CHARS {
        (marked, unmarked)
    } else {
        (unmarked.clone(), unmarked)
    }
}

/// Which digest the accessible text uses (grouped or not) and how many rows
/// per list: every row where they fit, else the grouped three, else as
/// many as fit of the flat lists.
fn fallback_layout(plain: &PersonalDigest, grouped: Option<&PersonalDigest>) -> (bool, usize) {
    if let Some(g) = grouped {
        if g.full_text().is_some() {
            return (true, usize::MAX);
        }
        if plain.full_text().is_some() {
            return (false, usize::MAX);
        }
        if g.text(SECTION_ITEMS).chars().count() <= FALLBACK_CHARS {
            return (true, SECTION_ITEMS);
        }
    } else if plain.full_text().is_some() {
        return (false, usize::MAX);
    }
    (false, plain.compact_limit())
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
                    listed_title(pr),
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
        let section = text
            .split_once(heading)
            .unwrap()
            .1
            .split("\n\n")
            .next()
            .unwrap();
        section
            .split("\n• ")
            .skip(1)
            .map(|row| row.split("\n+").next().unwrap())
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

    /// A listed critical title keeps its words and the marker within the
    /// title limit; only `critical` is marked. Its shorter forms, for a
    /// packed disclosure, shrink step by step and end no longer than the
    /// unmarked title.
    #[test]
    fn a_critical_title_stays_readable_and_has_shorter_forms_for_packing() {
        let view = fixture_view();
        let mut pr = pr_in(&view, 1, "review", 1, "ok");
        let titles = [
            LONG.to_string(),
            "x".repeat(200),
            "word ".repeat(40),
            "a < b && c > d: escapes grow when cleaned, & & & & & & &".into(),
            "Docs: clarify mempool ordering".into(),
            "fix: short".into(),
            "fix: a".into(),
        ];
        for title in &titles {
            pr.title = title.clone();
            pr.priority = Some(Some(Priority::Critical));
            let marked = listed_title(&pr);
            assert!(marked.starts_with(CRITICAL_MARKER), "{marked}");
            if !title.contains(['<', '>', '&']) {
                assert!(marked.chars().count() <= TITLE_CHARS + 1, "{marked}");
            }
            let forms = marked_titles(&pr);
            assert_eq!(forms[0], marked);
            let sizes: Vec<_> = forms.iter().map(|t| t.chars().count()).collect();
            assert!(sizes.windows(2).all(|w| w[1] < w[0]), "{forms:?}");
            assert!(sizes[sizes.len() - 1] <= short_title(title).chars().count());
            for other in [None, Some(None), Some(Some(Priority::High))] {
                pr.priority = other;
                assert_eq!(listed_title(&pr), short_title(title));
                assert_eq!(marked_titles(&pr), vec![short_title(title)]);
            }
        }
        pr.priority = Some(Some(Priority::Critical));
        for (title, marked) in [
            ("fix: short", "[critical] short"),
            (
                "Docs: clarify mempool ordering",
                "[critical] Docs: clarify mempool ordering",
            ),
        ] {
            pr.title = title.into();
            assert_eq!(listed_title(&pr), marked);
        }
        pr.title = "fix: short".into();
        assert_eq!(
            marked_titles(&pr),
            [
                "[critical] short",
                "[critical] sho…",
                "[critical] sh…",
                "[critical] s…",
                "[critical] …",
                "[critical]",
                "short"
            ]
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
                 [critical] Docs: clarify mempool ordering\n  by carol · waiting 2d · your part: files with no dedicated owner \
                 (you or QuantumExplorer) · re-review or resolve your objection\n"
            ),
            "{text}"
        );
        // #1234 is in self-review, the author's move; its start is not
        // recorded, so no age. The parked ones are not listed.
        assert!(
            text.contains(
                "\n*Your move (1)*\n\
                 • <https://github.com/dashpay/platform/pull/1234|platform#1234> Add foo support"
            ),
            "{text}"
        );
        assert!(!text.contains("by alice"), "{text}");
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
        let mine = bullets_under(&text, "*Your move (15)*");
        assert_eq!(owed.len(), 3, "{text}");
        assert_eq!(mine.len(), 3, "{text}");
        // The headings keep the full counts; the rest is on the board.
        assert_eq!(text.matches("\n+12 more\n").count(), 2, "{text}");
        // Oldest first: #15 has waited longest of the reviews, #30 of the
        // person's own PRs.
        assert!(owed[0].contains("|platform#15>"), "{text}");
        assert!(owed[2].contains("|platform#13>"), "{text}");
        assert!(mine[0].contains("|platform#30>"), "{text}");
        assert!(owed[0].contains("\n  by dave · waiting 4d"), "{text}");
        only_our_links(&text);
    }

    fn blocks_text(blocks: &[Value]) -> String {
        blocks
            .iter()
            .flat_map(|b| {
                let mut lines: Vec<_> = [b["title"]["text"].as_str(), b["text"]["text"].as_str()]
                    .into_iter()
                    .flatten()
                    .map(str::to_owned)
                    .collect();
                lines.extend(
                    b["elements"]
                        .as_array()
                        .into_iter()
                        .flatten()
                        .filter_map(|e| e["text"].as_str())
                        .map(str::to_owned),
                );
                if let Some(children) = b["child_blocks"].as_array() {
                    lines.push(blocks_text(children));
                }
                lines
            })
            .collect::<Vec<_>>()
            .join("\n")
    }

    fn disclosure(blocks: &[Value]) -> &Value {
        blocks.iter().find(|b| b["is_collapsible"] == true).unwrap()
    }

    fn links(text: &str) -> Vec<u64> {
        text.split("|platform#")
            .skip(1)
            .map(|s| s.split_once('>').unwrap().0.parse().unwrap())
            .collect()
    }

    #[test]
    fn packed_rows_can_use_the_entire_remaining_character_budget() {
        for (first, second) in [(2500, 1500), (400, 500)] {
            let chunks = pack(&[first, second], first + second, 10);
            assert_eq!(chunks.last().unwrap().end, 2);
            assert_eq!(chunks.len(), 2);
        }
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
        assert!(blocks.len() <= 50);
        assert!(blocks[0]["text"]["text"]
            .as_str()
            .unwrap()
            .contains(":warning:"));
        let queues: Vec<_> = blocks.split(|b| b["type"] == "divider").collect();
        for (queue, (visible, title, hidden)) in queues.iter().zip([
            (vec![7, 6, 5], "4 more reviews", vec![4, 3, 2, 1]),
            (vec![11, 10, 9], "1 more PR needing your action", vec![8]),
            (
                vec![20, 19, 18],
                "2 more PRs awaiting others’ review",
                vec![17, 16],
            ),
            (vec![12, 13, 14], "1 more queued PR", vec![15]),
        ]) {
            let (more, preview) = queue.split_last().unwrap();
            assert_eq!(links(&blocks_text(preview)), visible);
            assert_eq!(more["title"]["text"], title);
            assert_eq!(more["default_collapsed"], true);
            assert_eq!(more["is_collapsible"], true);
            let children = more["child_blocks"].as_array().unwrap();
            assert_eq!(links(&blocks_text(children)), hidden);
            only_our_links(&blocks_text(children));
        }
        let text = message["text"].as_str().unwrap();
        assert!(text.contains("&lt;!channel&gt;"));
        let compact = person(&view, &me, BOARD);
        assert!(compact.chars().count() <= FALLBACK_CHARS);
        for heading in [
            "Reviews you owe (7)",
            "Your move (4)",
            "Waiting on others (5)",
            "Your PRs queued for review (4)",
        ] {
            assert!(compact.contains(heading) && text.contains(heading));
        }
        assert!(compact.ends_with("|Open your page →>\n"));
        assert!(text.chars().count() <= FALLBACK_CHARS);
        let foot = blocks.last().unwrap()["text"]["text"].as_str().unwrap();
        assert!(blocks_text(queues.last().unwrap()).contains("3 of 5 review slots occupied"));
        assert!(foot.ends_with("|Open your page →>"));

        me.owes.truncate(4);
        let message = person_blocks(&view, &me, BOARD);
        assert_eq!(
            disclosure(message["blocks"].as_array().unwrap())["title"]["text"],
            "1 more review"
        );
    }

    /// The text right after each PR link: the start of its listed title.
    fn titled(text: &str) -> Vec<(u64, bool)> {
        text.split("|platform#")
            .skip(1)
            .map(|s| {
                let (n, rest) = s.split_once("> ").unwrap();
                (n.parse().unwrap(), rest.starts_with(CRITICAL_MARKER))
            })
            .collect()
    }

    /// Every block, every container's children and every text within the
    /// limits Slack and the scheduled sender set.
    fn within_slack_limits(message: &Value) {
        let blocks = message["blocks"].as_array().unwrap();
        let mut count = 0;
        let mut chars = message["text"].as_str().unwrap().chars().count();
        assert!(chars <= FALLBACK_CHARS);
        for block in blocks {
            count += block_count(block);
            chars += block_chars(block);
            if let Some(children) = block["child_blocks"].as_array() {
                assert!(children.len() <= 10);
            }
        }
        assert!(
            count <= 50 && chars <= 40_000,
            "{count} blocks, {chars} chars"
        );
        for text in blocks_text(blocks).split('\n') {
            assert!(text.chars().count() <= SECTION_CHARS);
        }
    }

    /// A critical PR's title carries `[critical]` in the DM's blocks, its
    /// accessible text and the plain Slack DM, visible or behind the
    /// disclosure. The marker reorders nothing and adds no block.
    #[test]
    fn a_critical_pr_is_marked_in_every_personal_layout_without_moving_or_growing() {
        let mut view = fixture_view();
        view.prs = (1..=7)
            .map(|n| pr_in(&view, n, "review", n as i64, "late"))
            .chain((8..=11).map(|n| pr_in(&view, n, "self-review", n as i64, "ok")))
            .chain((12..=15).map(|n| pr_in(&view, n, "queued", 0, "ok")))
            .chain((16..=20).map(|n| pr_in(&view, n, "review", n as i64, "ok")))
            .collect();
        let me: PersonOut = serde_json::from_value(json!({
            "login": "dave", "kind": "human", "roles": [], "wip": {}, "areas": {},
            "owes": (1..=7).map(|n| json!({"pr":format!("dashpay/platform#{n}"),"areas":[],"rereview":false})).collect::<Vec<_>>(),
            "authored": (8..=20).map(|n| format!("dashpay/platform#{n}")).collect::<Vec<_>>(),
        })).unwrap();
        let before = person_blocks(&view, &me, BOARD);
        let plain_before = person(&view, &me, BOARD);
        let critical = [2, 6, 8, 9, 13, 15, 17, 20];
        for pr in &mut view.prs {
            pr.priority = Some(if critical.contains(&pr.number) {
                Some(Priority::Critical)
            } else if pr.number % 2 == 0 {
                Some(Priority::High)
            } else {
                None
            });
        }
        let after = person_blocks(&view, &me, BOARD);
        let plain_after = person(&view, &me, BOARD);
        within_slack_limits(&after);

        let (blocks_before, blocks_after) = (
            before["blocks"].as_array().unwrap(),
            after["blocks"].as_array().unwrap(),
        );
        assert_eq!(blocks_before.len(), blocks_after.len());
        for (b, a) in blocks_before.iter().zip(blocks_after) {
            assert_eq!(b["type"], a["type"]);
            assert_eq!(b["title"], a["title"], "disclosure titles and counts hold");
            assert_eq!(
                b["child_blocks"].as_array().map(Vec::len),
                a["child_blocks"].as_array().map(Vec::len)
            );
        }
        for (old, new) in [
            (blocks_text(blocks_before), blocks_text(blocks_after)),
            (
                before["text"].as_str().unwrap().into(),
                after["text"].as_str().unwrap().into(),
            ),
            (plain_before.clone(), plain_after.clone()),
        ] {
            let marked = titled(&new);
            assert_eq!(links(&old), links(&new), "same PRs in the same order");
            assert!(titled(&old).iter().all(|(_, m)| !m));
            for (n, m) in &marked {
                assert_eq!(*m, critical.contains(n), "#{n} in:\n{new}");
            }
        }
        // Hidden behind a disclosure, a critical review is still marked.
        let hidden = disclosure(blocks_after);
        assert_eq!(hidden["title"]["text"], "4 more reviews");
        assert!(
            titled(&blocks_text(hidden["child_blocks"].as_array().unwrap())).contains(&(2, true))
        );
        assert!(!plain_after.contains("[high]"));
    }

    /// Marking every PR critical packs the overflow exactly as before: with
    /// 28 queued PRs, short titles and four-digit numbers, the 25 hidden
    /// rows fill the same child sections with the same links, and no
    /// section, message or fallback grows.
    #[test]
    fn critical_markers_keep_the_overflow_packed_as_before() {
        let mut view = fixture_view();
        view.prs = (1001..=1028)
            .map(|n| {
                let mut pr = pr_in(&view, n, "queued", 0, "ok");
                pr.title = format!("Rework mempool ordering of the queued tx set {n}x");
                assert_eq!(pr.title.chars().count(), 50);
                pr.stack = None;
                pr
            })
            .collect();
        let me: PersonOut = serde_json::from_value(json!({
            "login": "dave", "kind": "human", "roles": [], "wip": {}, "areas": {}, "owes": [],
            "authored": (1001..=1028).map(|n| format!("dashpay/platform#{n}")).collect::<Vec<_>>(),
        }))
        .unwrap();
        let before = person_blocks(&view, &me, BOARD);
        let plain_before = person(&view, &me, BOARD);
        for pr in &mut view.prs {
            pr.priority = Some(Some(Priority::Critical));
        }
        let after = person_blocks(&view, &me, BOARD);
        let plain_after = person(&view, &me, BOARD);
        within_slack_limits(&after);
        let children = |m: &Value| -> Vec<String> {
            disclosure(m["blocks"].as_array().unwrap())["child_blocks"]
                .as_array()
                .unwrap()
                .iter()
                .map(|c| c["text"]["text"].as_str().unwrap().to_owned())
                .collect()
        };
        let (old, new) = (children(&before), children(&after));
        assert_eq!(old.len(), new.len(), "same child sections");
        assert_eq!(
            disclosure(after["blocks"].as_array().unwrap())["title"]["text"],
            "25 more queued PRs"
        );
        assert!(old[0].chars().count() + 25 * CRITICAL_MARKER.len() > SECTION_CHARS);
        for (old, new) in old.iter().zip(&new) {
            assert_eq!(links(old), links(new));
            assert!(titled(new).iter().all(|(_, marked)| *marked), "{new}");
            assert!(new.chars().count() <= SECTION_CHARS, "{new}");
        }
        // Outside the disclosure nothing is packed: every title is whole.
        for (old, new) in [
            (
                before["text"].as_str().unwrap(),
                after["text"].as_str().unwrap(),
            ),
            (plain_before.as_str(), plain_after.as_str()),
        ] {
            assert_eq!(links(old), links(new));
            assert!(new.contains("[critical] Rework mempool ordering of the queued tx set 1001x"));
        }
    }

    /// A mixed section: 24 hidden rows of 56-character titles fill a
    /// section to just under Slack's limit, and the 25th, `fix: short`, is
    /// critical. The section still holds all 25 links: the marker gives way
    /// in the disclosure, while the same title keeps `[critical] short`
    /// wherever there is room.
    #[test]
    fn a_marker_that_would_overflow_a_full_section_gives_way_only_there() {
        let mut view = fixture_view();
        view.prs = (1001..=1028)
            .map(|n| {
                let mut pr = pr_in(&view, n, "queued", 0, "ok");
                pr.title = "x".repeat(56);
                pr.stack = None;
                pr
            })
            .collect();
        view.prs[27].title = "fix: short".into();
        let me: PersonOut = serde_json::from_value(json!({
            "login": "dave", "kind": "human", "roles": [], "wip": {}, "areas": {}, "owes": [],
            "authored": (1001..=1028).map(|n| format!("dashpay/platform#{n}")).collect::<Vec<_>>(),
        }))
        .unwrap();
        let section = |m: &Value| -> Vec<String> {
            disclosure(m["blocks"].as_array().unwrap())["child_blocks"]
                .as_array()
                .unwrap()
                .iter()
                .map(|c| c["text"]["text"].as_str().unwrap().to_owned())
                .collect()
        };
        let before = section(&person_blocks(&view, &me, BOARD));
        assert_eq!(before.len(), 1);
        let size = before[0].chars().count();
        assert!(
            size <= SECTION_CHARS && size + CRITICAL_MARKER.len() > SECTION_CHARS,
            "{size}"
        );
        view.prs[27].priority = Some(Some(Priority::Critical));
        let message = person_blocks(&view, &me, BOARD);
        within_slack_limits(&message);
        let after = section(&message);
        assert_eq!(after.len(), 1, "still one packed section");
        assert!(after[0].chars().count() <= SECTION_CHARS);
        assert_eq!(links(&after[0]), (1004..=1028).collect::<Vec<_>>());
        // With a whole section of room, the same PR keeps its title.
        view.prs.truncate(4);
        for i in [0, 3] {
            view.prs[i].title = "fix: short".into();
            view.prs[i].priority = Some(Some(Priority::Critical));
        }
        let roomy = person_blocks(&view, &me, BOARD);
        let hidden = blocks_text(roomy["blocks"].as_array().unwrap());
        assert!(
            hidden.contains("|platform#1004> [critical] short"),
            "{hidden}"
        );
        let text = person(&view, &me, BOARD);
        assert!(
            text.contains("|platform#1001> [critical] short\n"),
            "{text}"
        );
        assert!(roomy["text"]
            .as_str()
            .unwrap()
            .contains("|platform#1001> [critical] short\n"));
    }

    /// Two disclosures share the message's character budget with the
    /// visible rows and the fallback text. Markers spend only what the
    /// whole message, unmarked, leaves spare, so marking the hidden reviews,
    /// or every review, visible ones included, costs the later queue no
    /// link and adds no dashboard count.
    #[test]
    fn markers_in_an_earlier_disclosure_leave_a_later_one_its_links() {
        let mut view = fixture_view();
        let pr = |view: &View, n: u64, stage: &str| {
            let mut pr = pr_in(view, n, stage, 1, "ok");
            pr.title = "x".repeat(50);
            pr.stack = None;
            pr
        };
        let reviews: Vec<u64> = (1000..1103).collect();
        let queued: Vec<u64> = (2000..2216).collect();
        view.prs = reviews
            .iter()
            .map(|&n| pr(&view, n, "review"))
            .chain(queued.iter().map(|&n| pr(&view, n, "queued")))
            .collect();
        let me: PersonOut = serde_json::from_value(json!({
            "login": "dave", "kind": "human", "roles": [], "wip": {}, "areas": {},
            "owes": reviews.iter().map(|n| json!({"pr": format!("dashpay/platform#{n}"), "areas": [], "rereview": false})).collect::<Vec<_>>(),
            "authored": queued.iter().map(|n| format!("dashpay/platform#{n}")).collect::<Vec<_>>(),
        }))
        .unwrap();
        let before = person_blocks(&view, &me, BOARD);
        let blocks = before["blocks"].as_array().unwrap();
        let visible: Vec<u64> = links(&blocks_text(
            &blocks[..blocks
                .iter()
                .position(|b| b["is_collapsible"] == true)
                .unwrap()],
        ));
        let hidden: Vec<u64> = reviews
            .iter()
            .copied()
            .filter(|n| !visible.contains(n))
            .collect();
        assert_eq!(hidden.len(), 100);
        let shape = |m: &Value| -> Vec<(Value, Option<usize>)> {
            m["blocks"]
                .as_array()
                .unwrap()
                .iter()
                .map(|b| {
                    (
                        b["type"].clone(),
                        b["child_blocks"].as_array().map(Vec::len),
                    )
                })
                .collect()
        };
        let all = |m: &Value| links(&blocks_text(m["blocks"].as_array().unwrap()));
        let counts = |m: &Value| -> Vec<String> {
            blocks_text(m["blocks"].as_array().unwrap())
                .lines()
                .filter(|l| l.ends_with("more on your dashboard"))
                .map(str::to_owned)
                .collect()
        };
        for marked in [&hidden, &reviews] {
            for pr in &mut view.prs {
                pr.priority = marked
                    .contains(&pr.number)
                    .then_some(Some(Priority::Critical));
            }
            let after = person_blocks(&view, &me, BOARD);
            within_slack_limits(&after);
            let what = marked.len();
            assert_eq!(
                shape(&after),
                shape(&before),
                "{what}: same blocks and sections"
            );
            assert_eq!(all(&after), all(&before), "{what}: no link dropped");
            assert_eq!(counts(&after), counts(&before), "{what}");
            assert!(blocks_text(after["blocks"].as_array().unwrap()).contains("> [critical] x"));
            if marked.len() == reviews.len() {
                // The visible rows keep their markers before the fallback.
                let blocks = after["blocks"].as_array().unwrap();
                let preview = blocks_text(
                    &blocks[..blocks
                        .iter()
                        .position(|b| b["is_collapsible"] == true)
                        .unwrap()],
                );
                for n in &visible {
                    assert!(
                        preview.contains(&format!("|platform#{n}> [critical] x")),
                        "#{n}: {preview}"
                    );
                }
            }
        }
    }

    /// The plain Slack DM chooses its layout on unmarked rows too: marking
    /// every PR critical never costs it a link, and it keeps the markers
    /// whenever that layout still fits the sender's limit.
    #[test]
    fn markers_never_cost_the_plain_dm_a_row() {
        let base = fixture_view();
        let me = |k: usize| -> PersonOut {
            serde_json::from_value(json!({
                "login": "dave", "kind": "human", "roles": [], "wip": {}, "areas": {},
                "owes": (1..=5).map(|n| json!({"pr": format!("dashpay/platform#{n}"),
                    "areas": [{"area": "core", "others": ["o".repeat(k)]}], "rereview": false}))
                    .collect::<Vec<_>>(),
                "authored": (6..=20).map(|n| format!("dashpay/platform#{n}")).collect::<Vec<_>>(),
            }))
            .unwrap()
        };
        let view = |critical: bool| {
            let mut view = base.clone();
            view.prs = (1..=20)
                .map(|n| {
                    let stage = ["review", "self-review", "review", "queued"][(n as usize - 1) / 5];
                    let mut pr = pr_in(&base, n, stage, 1, "ok");
                    pr.title = "fix: short".into();
                    pr.priority = critical.then_some(Some(Priority::Critical));
                    pr
                })
                .collect();
            view
        };
        let (plain, marked) = (view(false), view(true));
        let preview = |v: &View, k: usize| {
            build_personal(v, &me(k), BOARD, true)
                .text(SECTION_ITEMS)
                .chars()
                .count()
        };
        // The longest "your part" at which three unmarked rows a list fit.
        let k = (0..4000)
            .take_while(|&k| preview(&plain, k) <= FALLBACK_CHARS)
            .last()
            .unwrap();
        assert!(preview(&marked, k) > FALLBACK_CHARS, "markers push it over");
        let (before, after) = (
            person(&plain, &me(k), BOARD),
            person(&marked, &me(k), BOARD),
        );
        assert_eq!(links(&before).len(), 12);
        assert_eq!(links(&after), links(&before), "no link lost to markers");
        assert!(after.chars().count() <= FALLBACK_CHARS);
        // With room to spare the same layout is sent marked.
        let after = person(&marked, &me(k - 100), BOARD);
        assert_eq!(links(&after), links(&person(&plain, &me(k - 100), BOARD)));
        assert_eq!(titled(&after).iter().filter(|(_, m)| *m).count(), 12);
    }

    /// The accessible text's layout is chosen on unmarked rows: where
    /// markers would push three rows a list past the sender's limit, the
    /// text keeps three unmarked rather than drop to two marked; where the
    /// marked text fits, it is sent marked.
    #[test]
    fn markers_never_cost_the_accessible_text_a_row() {
        let mut view = fixture_view();
        view.prs = (1..=20)
            .map(|n| {
                let mut pr = pr_in(&view, n, "review", 1, "ok");
                pr.title = "fix: short".into();
                pr.priority = Some(Some(Priority::Critical));
                pr
            })
            .collect();
        let view = view;
        let digest = |detail: usize| PersonalDigest {
            grouped: false,
            head: "Good morning\n".into(),
            lists: (0..4)
                .map(|l| List {
                    heading: format!("List {l} (5)"),
                    items: view.prs[l * 5..l * 5 + 5]
                        .iter()
                        .map(|pr| Entry {
                            pr,
                            line: personal_row(pr, &["d".repeat(detail)]),
                        })
                        .collect(),
                    kind: PersonalList::Reviews,
                })
                .collect(),
            foot: "\n<https://example.org|Open your page →>\n".into(),
        };
        let base = digest(1).unmarked().text(SECTION_ITEMS).chars().count();
        // Twelve rows shown: grow each so three unmarked rows a list just fit.
        let detail = 1 + (FALLBACK_CHARS - base) / 12;
        let tight = digest(detail);
        assert!(tight.unmarked().text(SECTION_ITEMS).chars().count() <= FALLBACK_CHARS);
        assert!(tight.text(SECTION_ITEMS).chars().count() > FALLBACK_CHARS);
        assert_eq!(
            links(&tight.accessible_text()).len(),
            8,
            "marked alone drops a row a list"
        );
        let (text, plain) = fallback_texts(&tight, None);
        assert_eq!(links(&plain).len(), 12);
        assert_eq!(text, plain, "unmarked, keeping every row");
        assert!(!text.contains("[critical]"));

        let roomy = digest(detail - 12);
        let (text, plain) = fallback_texts(&roomy, None);
        assert_eq!(links(&text).len(), 12);
        assert_eq!(titled(&text).iter().filter(|(_, m)| *m).count(), 12);
        assert!(text.chars().count() <= FALLBACK_CHARS);
        assert_eq!(links(&plain), links(&text));
    }

    /// A critical stack layer keeps its layer label and its stack, in the
    /// preview and behind the disclosure, with the marker in its title.
    #[test]
    fn a_critical_stack_layer_keeps_its_place_in_the_stack() {
        let mut view = fixture_view();
        view.prs = (1..=5)
            .map(|n| pr_in(&view, n, "review", 100 - n as i64, "ok"))
            .collect();
        for (idx, position) in [(0, 1), (1, 3), (4, 4)] {
            view.prs[idx].stack = Some(pr_hygiene::stacks::Stack {
                number: 6753,
                position,
                size: 4,
                closed: 0,
            });
            view.prs[idx].priority = Some(Some(Priority::Critical));
        }
        let mut me = view.people[0].clone();
        me.authored.clear();
        me.owes = view
            .prs
            .iter()
            .map(|pr| Owed {
                pr: pr.key.clone(),
                areas: vec![],
                rereview: false,
            })
            .collect();
        let message = person_blocks(&view, &me, BOARD);
        within_slack_limits(&message);
        let blocks = message["blocks"].as_array().unwrap();
        let stack = blocks
            .iter()
            .find(|b| b["is_collapsible"] == false)
            .unwrap();
        let layers = blocks_text(stack["child_blocks"].as_array().unwrap());
        assert_eq!(titled(&layers), [(1, true), (2, true)]);
        assert!(layers.starts_with("Layer 1 · <"), "{layers}");
        let hidden = blocks_text(disclosure(blocks)["child_blocks"].as_array().unwrap());
        assert!(
            hidden.contains("stack #6753 · 4 layers · Layer 4 · <"),
            "{hidden}"
        );
        assert_eq!(titled(&hidden), [(4, false), (5, true)]);
        let text = person(&view, &me, BOARD);
        assert!(text.contains("Layer 1 · <"), "{text}");
        assert_eq!(titled(&text)[0], (1, true));
    }

    #[test]
    fn a_long_review_keeps_its_author_areas_and_disclosure() {
        use pr_hygiene::dashboard::AreaPart;

        let mut view = fixture_view();
        let mut me = view.person("alice").unwrap().clone();
        me.authored.clear();
        view.prs = (1..=4)
            .map(|n| pr_in(&view, n, "review", 20, "ok"))
            .collect();
        let author = "a".repeat(39);
        view.prs[0].author = Some(author.clone());
        me.owes = view
            .prs
            .iter()
            .map(|pr| Owed {
                pr: pr.key.clone(),
                areas: vec![],
                rereview: false,
            })
            .collect();
        me.owes[0].areas = (1..=28)
            .map(|n| AreaPart {
                area: format!("area-{n:02}-{}", "x".repeat(92)),
                others: vec![],
            })
            .collect();
        let parts = your_part(&me.owes[0]);
        let message = person_blocks(&view, &me, BOARD);
        within_slack_limits(&message);
        let blocks = message["blocks"].as_array().unwrap();
        let text = blocks_text(blocks);
        assert!(text.contains(&format!("by {author}")) && text.contains(&parts));
        assert_eq!(links(&text), [1, 2, 3, 4]);
        assert_eq!(disclosure(blocks)["title"]["text"], "1 more review");
    }

    #[test]
    fn a_stack_crossing_the_cutoff_shows_its_oldest_layers_before_the_disclosure() {
        let mut view = fixture_view();
        view.prs = (1..=5)
            .map(|n| pr_in(&view, n, "review", 100 - n as i64, "ok"))
            .collect();
        for (idx, position) in [(0, 1), (1, 3), (4, 4)] {
            view.prs[idx].stack = Some(pr_hygiene::stacks::Stack {
                number: 6753,
                position,
                size: 4,
                closed: 0,
            });
        }
        view.prs[0].author = Some("First-Author".into());
        view.prs[1].author = Some("second[bot]".into());
        view.prs[2].author = None;
        view.prs[3].author = Some(" ".into());
        view.prs[4].author = Some("<!here>".into());
        let mut me = view.people[0].clone();
        me.authored.clear();
        me.owes = view
            .prs
            .iter()
            .map(|pr| Owed {
                pr: pr.key.clone(),
                areas: vec![],
                rereview: false,
            })
            .collect();
        let message = person_blocks(&view, &me, BOARD);
        let blocks = message["blocks"].as_array().unwrap();
        let visible = blocks_text(
            &blocks
                .iter()
                .filter(|b| b["is_collapsible"] != true)
                .cloned()
                .collect::<Vec<_>>(),
        );
        let stack = blocks
            .iter()
            .find(|b| b["is_collapsible"] == false)
            .unwrap();
        assert_eq!(
            links(&blocks_text(stack["child_blocks"].as_array().unwrap())),
            [1, 2]
        );
        assert!(stack["child_blocks"][1]["elements"][0]["text"]
            .as_str()
            .unwrap()
            .contains("by First-Author"));
        assert!(stack["child_blocks"][3]["elements"][0]["text"]
            .as_str()
            .unwrap()
            .contains("by second[bot]"));
        let overflow = blocks_text(disclosure(blocks)["child_blocks"].as_array().unwrap());
        assert!(overflow.contains("by &lt;!here&gt;"));
        assert_eq!(blocks_text(blocks).matches("by ").count(), 3);
        assert_eq!(stack["child_blocks"][1]["type"], "context");
        assert!(
            visible.contains("stack #6753") && visible.contains("Layer 3"),
            "{visible}"
        );
        for n in 1..=3 {
            assert!(visible.contains(&format!("|platform#{n}>")));
        }
        let hidden: Vec<_> = blocks
            .iter()
            .filter(|b| b["is_collapsible"] == true)
            .collect();
        assert_eq!(hidden.len(), 1);
        assert_eq!(hidden[0]["title"]["text"], "2 more reviews");
        for n in 4..=5 {
            assert!(!visible.contains(&format!("|platform#{n}>")));
            assert!(hidden[0]["child_blocks"]
                .to_string()
                .contains(&format!("|platform#{n}>")));
        }
        assert!(visible.contains("Waiting on others (0)"));
    }

    #[test]
    fn waiting_on_others_keeps_interleaved_known_waits_before_unknown_stack_layers() {
        let mut view = fixture_view();
        let mut me = view.person("dave").unwrap().clone();
        view.prs = (1..=5)
            .map(|n| pr_in(&view, n, "review", 100 - n as i64, "ok"))
            .collect();
        for (index, position) in [(0, 1), (2, 2), (4, 3)] {
            view.prs[index].stack = Some(pr_hygiene::stacks::Stack {
                number: 6753,
                position,
                size: 3,
                closed: 0,
            });
        }
        view.prs[2].since_basis = Some(SinceBasis::Opened);
        view.prs[3].since_basis = Some(SinceBasis::Opened);
        view.prs[4].since_basis = Some(SinceBasis::Opened);
        me.authored = view.prs.iter().map(|p| p.key.clone()).collect();
        me.owes.clear();
        let msg = person_blocks(&view, &me, BOARD);
        let blocks = msg["blocks"].as_array().unwrap();
        let preview = blocks_text(
            &blocks
                .iter()
                .take_while(|b| b["is_collapsible"] != true)
                .cloned()
                .collect::<Vec<_>>(),
        );
        let hidden = blocks_text(disclosure(blocks)["child_blocks"].as_array().unwrap());
        assert_eq!(links(&preview), [1, 2, 3]);
        assert_eq!(links(&hidden), [4, 5]);
        assert_eq!(links(msg["text"].as_str().unwrap()), [1, 2, 3, 4, 5]);
        assert_eq!(preview.matches("stack #6753").count(), 2);
        assert_eq!(hidden.matches("stack #6753").count(), 1);
    }

    #[test]
    fn personal_self_review_guidance_fits_without_the_command_or_head_sha() {
        let mut view = fixture_view();
        let sha = "8a74b9c47811d1d5c671cfc8511d5e1cfc883478";
        for (action, after_bots) in [
            (
                format!("Author must tick the Self-review box or post /self-reviewed {sha}"),
                false,
            ),
            (format!("Author must post /self-reviewed {sha}"), false),
            (
                format!("Author must post /self-reviewed {sha} after bot completion"),
                true,
            ),
        ] {
            view.prs
                .iter_mut()
                .find(|p| p.number == 1234)
                .unwrap()
                .next_action = Some(action);
            let msg = person_blocks(&view, view.person("alice").unwrap(), BOARD).to_string();
            assert!(msg.contains("Tick the Self-review checkbox"), "{msg}");
            assert_eq!(msg.contains("after the bots finish"), after_bots);
            assert!(!msg.contains("/self-reviewed") && !msg.contains(&sha[..8]));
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
        };
        let mut digest = PersonalDigest {
            grouped: false,
            head: "Good morning\n".into(),
            lists: vec![
                List {
                    heading: "Reviews (10)".into(),
                    items: vec![row("é".repeat(900)); 10],
                    kind: PersonalList::Reviews,
                },
                List {
                    heading: "Your move (1)".into(),
                    items: vec![row("other PR".into())],
                    kind: PersonalList::Queued,
                },
            ],
            foot: "\n3 slots occupied\n<https://example.org|Open your page →>\n".into(),
        };
        let fallback = digest.accessible_text();
        assert!(fallback.contains("Your move (1)\nother PR") && fallback.ends_with(&digest.foot));
        let blocks = digest.blocks(&fallback);
        assert_eq!(disclosure(&blocks)["title"]["text"], "7 more reviews");
        assert_eq!(
            disclosure(&blocks)["child_blocks"]
                .as_array()
                .unwrap()
                .len(),
            7
        );
        digest.lists[0].items.resize(43, row("é".repeat(900)));
        let blocks = digest.blocks(&digest.accessible_text());
        assert_eq!(disclosure(&blocks)["title"]["text"], "30 more reviews");
        assert_eq!(
            disclosure(&blocks)["child_blocks"]
                .as_array()
                .unwrap()
                .len(),
            10
        );
        assert!(blocks_text(&blocks).contains("10 more on your dashboard"));
        assert!(blocks_text(&blocks).contains("other PR"));
        digest.lists[0].items[3].line = "x".repeat(3001);
        let blocks = digest.blocks(&digest.accessible_text());
        assert!(blocks_text(&blocks).contains("40 more on your dashboard"));
        digest.lists[0].items.truncate(3);
        assert!(digest
            .blocks(&digest.accessible_text())
            .iter()
            .all(|b| b["is_collapsible"] != true));
    }

    #[test]
    fn a_partial_disclosure_keeps_stack_labels_when_the_same_links_fit() {
        let mut view = fixture_view();
        view.prs = (1..=14)
            .map(|n| {
                let mut pr = pr_in(&view, n, "review", n as i64, "ok");
                pr.stack = Some(pr_hygiene::stacks::Stack {
                    number: 6753,
                    position: n as u32,
                    size: 14,
                    closed: 0,
                });
                pr
            })
            .collect();
        let list = List {
            kind: PersonalList::Reviews,
            heading: "Reviews (14)".into(),
            items: view
                .prs
                .iter()
                .map(|pr| Entry {
                    pr,
                    line: personal_row(pr, &["x".repeat(1550)]),
                })
                .collect(),
        };
        let digest = PersonalDigest {
            grouped: true,
            head: "Morning".into(),
            lists: vec![list],
            foot: "Board".into(),
        };
        let blocks = digest.blocks(&digest.accessible_text());
        let overflow = disclosure(&blocks);
        assert_eq!(overflow["title"]["text"], "10 more reviews");
        let text = blocks_text(overflow["child_blocks"].as_array().unwrap());
        assert_eq!(links(&text), (4..=13).collect::<Vec<_>>());
        assert_eq!(text.matches("stack #6753").count(), 10);
    }

    #[test]
    fn multiple_stacked_queues_share_the_block_and_character_limits() {
        let mut view = fixture_view();
        view.prs = (1..=39)
            .map(|n| {
                let mut pr = pr_in(&view, n, "review", n as i64, "ok");
                pr.stack = Some(pr_hygiene::stacks::Stack {
                    number: 4000 + (n % 3) as u32,
                    position: n as u32,
                    size: 39,
                    closed: 0,
                });
                pr
            })
            .collect();
        for detail_size in [40, 650, 1800] {
            let lists = [
                PersonalList::Reviews,
                PersonalList::Actions,
                PersonalList::Waiting,
            ]
            .into_iter()
            .enumerate()
            .map(|(i, kind)| List {
                kind,
                heading: format!("Queue {i}"),
                items: view.prs[i * 13..(i + 1) * 13]
                    .iter()
                    .map(|pr| Entry {
                        pr,
                        line: personal_row(pr, &["x".repeat(detail_size)]),
                    })
                    .collect(),
            })
            .collect();
            let digest = PersonalDigest {
                grouped: true,
                head: "Morning".into(),
                lists,
                foot: "Board".into(),
            };
            let fallback = digest.accessible_text();
            let blocks = digest.blocks(&fallback);
            assert!(blocks.iter().map(block_count).sum::<usize>() <= 50);
            assert!(
                fallback.chars().count() + blocks.iter().map(block_chars).sum::<usize>() <= 40_000
            );
            assert!(blocks.iter().any(|b| b["is_collapsible"] == false));
            let sections: Vec<_> = blocks.split(|b| b["type"] == "divider").collect();
            for (i, queue) in sections[..3].iter().enumerate() {
                let mut shown = links(&blocks_text(queue));
                shown.sort_unstable();
                let start = (i * 13 + 1) as u64;
                assert_eq!(
                    shown,
                    (start..start + shown.len() as u64).collect::<Vec<_>>()
                );
                if detail_size <= 650 {
                    assert_eq!(shown.len(), 13);
                }
                if shown.len() < 13 {
                    assert!(blocks_text(queue)
                        .contains(&format!("{} more on your dashboard", 13 - shown.len())));
                }
            }
        }
    }

    #[test]
    fn an_oversized_stack_heading_gives_way_to_the_hidden_pr_link() {
        let mut view = fixture_view();
        let mut me = view.people[0].clone();
        me.owes.clear();
        me.authored.clear();
        view.prs.clear();
        for n in 1..=4 {
            let mut pr = pr_in(&view, n, "review", 10 - n as i64, "ok");
            pr.stack = Some(pr_hygiene::stacks::Stack {
                number: 6753,
                position: n as u32,
                size: 4,
                closed: 0,
            });
            let mut owed = Owed {
                pr: pr.key.clone(),
                areas: vec![],
                rereview: false,
            };
            if n == 4 {
                owed.areas.push(pr_hygiene::dashboard::AreaPart {
                    area: "x".repeat(2800),
                    others: vec![],
                });
            }
            me.owes.push(owed);
            view.prs.push(pr);
        }
        let plain = build_personal(&view, &me, BOARD, false);
        let size = plain.lists[0].items[3].line.chars().count();
        me.owes[3].areas[0]
            .area
            .push_str(&"x".repeat(SECTION_CHARS - size));
        let result = person_blocks(&view, &me, BOARD);
        let overflow = result["blocks"]
            .as_array()
            .unwrap()
            .iter()
            .find(|b| b["is_collapsible"] == true)
            .unwrap();
        assert_eq!(overflow["title"]["text"], "1 more review");
        let text = overflow["child_blocks"][0]["text"]["text"]
            .as_str()
            .unwrap();
        assert!(text.chars().count() <= SECTION_CHARS);
        assert!(overflow["child_blocks"][1]["elements"][0]["text"]
            .as_str()
            .unwrap()
            .contains(&"x".repeat(2800)));
        assert!(text.contains("|platform#4>"));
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
        let rows = bullets_under(&compact, "*Waiting on others (5)*");
        assert_eq!(rows.len(), 3);
        assert!(rows[0].contains("|platform#3>") && rows[0].contains("in review for at least 1d"));
        assert!(rows[0].contains("reviewer-number-3 (+7 more) can approve"));
        assert!(rows[0].contains("+1 more area · re-review or resolve: bob, liz, sam (+1 more)"));
        assert!(rows[1].contains("|platform#4>") && rows[1].contains("no eligible approver"));
        assert!(rows[2].contains("|platform#5>") && rows[2].contains("reviewer unknown"));
        let payload = person_blocks(&view, &me, BOARD);
        let overflow = payload["blocks"]
            .as_array()
            .unwrap()
            .iter()
            .find(|b| b["is_collapsible"] == true)
            .unwrap();
        let hidden = blocks_text(overflow["child_blocks"].as_array().unwrap());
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
        assert!(text.contains("Waiting on others (1)"));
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
        assert!(text.contains("Your move") && text.contains("Waiting on others (0)"));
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
        assert!(dm(&view).contains("Waiting on others (0)"));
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
        let mine = bullets_under(&text, "*Your move (1)*");
        assert_eq!(mine.len(), 1, "{text}");
        assert!(
            mine[0].contains("|platform#3>") && mine[0].contains("\n  1d"),
            "{text}"
        );
        assert!(text.contains("Reviews you owe (0)"), "{text}");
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
            [critical] Docs: clarify mempool ordering · review 2d · QuantumExplorer, alice\n\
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

    /// The channel's oldest-late list marks a critical PR's title and lists
    /// the same PRs in the same order.
    #[test]
    fn the_channel_marks_a_critical_pr_without_reordering_the_oldest_late() {
        let mut view = fixture_view();
        view.prs = (1..=6)
            .map(|n| pr_in(&view, n, "review", 100 + n as i64, "late"))
            .collect();
        let before = team(&view, BOARD);
        view.prs[3].priority = Some(Some(Priority::Critical));
        view.prs[5].priority = Some(Some(Priority::Critical));
        view.prs[4].priority = Some(Some(Priority::High));
        let after = team(&view, BOARD);
        assert_eq!(links(&after), links(&before));
        assert_eq!(links(&after), [6, 5, 4]);
        assert_eq!(titled(&after), [(6, true), (5, false), (4, true)]);
        assert!(after.contains("+3 more late\n"));
        only_our_links(&after);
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
