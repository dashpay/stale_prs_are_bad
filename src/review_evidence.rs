//! Snapshot observations from submitted reviews and linked GitHub threads.
mod collect;
use chrono::{DateTime, Utc};
pub use collect::{enrich, fit_snapshot, CLOSED_DAYS};
use serde::{Deserialize, Serialize};
use serde_json::Value;
use std::collections::{HashMap, HashSet};

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Observation {
    pub observed_at: DateTime<Utc>,
    pub head: String,
    pub pasta: Producer,
    pub rabbit: Producer,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Producer {
    pub history_complete: bool,
    pub latest_known: bool,
    pub threads_complete: bool,
    pub review: Option<Round>,
    pub findings: Vec<Finding>,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Round {
    pub id: String,
    pub submitted_at: DateTime<Utc>,
    pub verdict: Verdict,
    pub attached: Option<String>,
    pub phase: Option<Phase>,
    pub reviewed: Option<String>,
    pub ordinal: Option<u32>,
    pub body_feedback: bool,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "SCREAMING_SNAKE_CASE")]
pub enum Verdict {
    Approved,
    ChangesRequested,
    Commented,
    Dismissed,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Phase {
    Final,
    Preliminary,
    Other,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Finding {
    pub thread: String,
    pub root: String,
    pub root_review: String,
    pub in_round: bool,
    pub resolved: bool,
    pub resolved_by: Option<String>,
    pub outdated: bool,
    pub replies_complete: bool,
    pub disposition: Disposition,
    pub source: String,
    pub revision: Option<String>,
    pub reported_by: Option<String>,
    pub reported_reply: Option<String>,
    pub source_is_review: bool,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Disposition {
    Open,
    FixReported,
    AwaitingConfirmation,
    Confirmed,
    MarkedResolved,
    Carried,
    Disputed,
    Deferred,
    Withdrawn,
    NoLongerApplies,
    Unknown,
}

#[derive(Clone, Copy, PartialEq)]
enum Bot {
    Pasta,
    Rabbit,
}
impl Bot {
    fn account(self) -> (&'static str, u64) {
        match self {
            Self::Pasta => ("User", 261708734),
            Self::Rabbit => ("Bot", 136622811),
        }
    }
}

fn actor(v: &Value) -> Option<(&str, u64)> {
    Some((v["__typename"].as_str()?, v["databaseId"].as_u64()?))
}

fn authored_body(v: &Value) -> Option<&str> {
    let writer = actor(&v["author"])?;
    let edited = v.get("lastEditedAt")?;
    let editor = v.get("editor")?;
    if (edited.is_null() && editor.is_null())
        || (edited.is_string() && actor(editor) == Some(writer))
    {
        v["body"].as_str()
    } else {
        None
    }
}

pub fn oid(s: &str) -> bool {
    s.len() == 40 && s.bytes().all(|b| b.is_ascii_hexdigit())
}
pub fn positive_id(s: &str) -> bool {
    !s.starts_with('0')
        && s.bytes().all(|b| b.is_ascii_digit())
        && s.parse::<i64>().is_ok_and(|n| n > 0)
}
fn id(v: &Value) -> Option<&str> {
    v["fullDatabaseId"].as_str().filter(|s| positive_id(s))
}
fn nodes(v: &Value) -> &[Value] {
    v["nodes"].as_array().map(Vec::as_slice).unwrap_or(&[])
}

fn complete(v: &Value, backwards: bool, key: &str) -> bool {
    let rows = nodes(v);
    let flag = if backwards {
        "hasPreviousPage"
    } else {
        "hasNextPage"
    };
    v["nodes"].is_array()
        && v["totalCount"].as_u64() == Some(rows.len() as u64)
        && v["pageInfo"][flag].as_bool() == Some(false)
        && rows
            .iter()
            .filter_map(|r| r[key].as_str())
            .collect::<HashSet<_>>()
            .len()
            == rows.len()
}

fn marker<'a>(line: &'a str, prefix: &str) -> Option<HashMap<&'a str, &'a str>> {
    let fields = line
        .strip_prefix("<!-- ")?
        .strip_suffix(" -->")?
        .strip_prefix(prefix)?
        .strip_prefix(' ')?;
    let mut out = HashMap::new();
    for field in fields.split_ascii_whitespace() {
        let (k, v) = field.split_once('=')?;
        if out.insert(k, v).is_some() {
            return None;
        }
    }
    Some(out)
}

fn parse_phase(body: &str) -> (Option<Phase>, Option<String>) {
    let mut lines = body
        .trim_start()
        .lines()
        .skip(1)
        .take_while(|s| s.starts_with("<!--"));
    let mut phases = lines
        .by_ref()
        .filter_map(|l| marker(l, "thepastaclaw-review-phase v1"));
    let Some(m) = phases.next() else {
        return (None, None);
    };
    if phases.next().is_some() {
        return (None, None);
    }
    let phase = match m.get("phase").copied() {
        Some("final") => Phase::Final,
        Some("preliminary") => Phase::Preliminary,
        _ => Phase::Other,
    };
    (
        Some(phase),
        m.get("sha")
            .filter(|sha| oid(sha))
            .map(|sha| sha.to_ascii_lowercase()),
    )
}

// Only top-level producer prose is eligible for evidence. Folded prompt text,
// blockquotes and fenced examples can repeat findings or status markers verbatim.
fn prose(body: &str) -> Vec<&str> {
    let mut out = Vec::new();
    let mut depth = 0usize;
    let mut fence = None;
    for line in body.lines() {
        if line.starts_with("    ") || line.starts_with('\t') {
            continue;
        }
        let s = line.trim();
        if let Some(delimiter) = fence {
            if s == delimiter {
                fence = None;
            }
            continue;
        }
        if s.starts_with("```") || s.starts_with("~~~") {
            let n = s.bytes().take_while(|b| *b == s.as_bytes()[0]).count();
            fence = Some(&s[..n]);
            continue;
        }
        if s.starts_with('>') {
            continue;
        }
        let lower = s.to_ascii_lowercase();
        let opens = lower.matches("<details").count();
        let closes = lower.matches("</details>").count();
        if depth == 0 && opens == 0 && closes == 0 {
            out.push(s);
        }
        depth = (depth + opens).saturating_sub(closes);
    }
    out
}

fn body_feedback(bot: Bot, body: &str) -> bool {
    if bot == Bot::Pasta {
        return prose(body).iter().any(|s| {
            s.strip_prefix("### ")
                .and_then(|s| s.split_once(" finding(s) not shown inline"))
                .is_some_and(|(n, _)| n.parse::<usize>().is_ok_and(|n| n > 0))
        });
    }
    let body = body.trim_start();
    let Some(layout) = body
        .strip_prefix("<!-- coderabbit-ai-generated:v1 -->")
        .and_then(|s| {
            s.trim_start()
                .strip_prefix("<!-- actionable-findings-layout:v1 -->")
        })
        .and_then(|s| s.trim_start().strip_prefix("## Actionable comments"))
    else {
        return false;
    };
    let Some(section) = layout
        .trim_start()
        .strip_prefix("<details>")
        .and_then(|s| s.trim_start().strip_prefix("<summary>"))
    else {
        return false;
    };
    let Some((summary, content)) = section.split_once("</summary>") else {
        return false;
    };
    let Some((badge, count)) = summary.split_once("</picture></sub>") else {
        return false;
    };
    if !badge.starts_with("<sub><picture>")
        || badge.contains("<!--")
        || !badge.contains("alt=\"Outside diff\"")
        || !count.trim().parse::<usize>().is_ok_and(|n| n > 0)
    {
        return false;
    }
    // Recognize the generated list structure at the beginning of this section.
    // A matching string in a comment, sample or later details block is not an item.
    let mut content = content.trim_start();
    for tag in ["<br>", "<dl>", "<dd>", "<ol>", "<li>", "<div>", "<strong>"] {
        let Some(rest) = content.strip_prefix(tag) else {
            return false;
        };
        content = rest.trim_start();
    }
    content
        .split_once("</strong>")
        .is_some_and(|(title, _)| !title.is_empty() && !title.contains('<'))
}

fn carried(body: &str, repo: &str, number: u64) -> HashMap<String, Disposition> {
    let prefix = format!("https://github.com/{repo}/pull/{number}#discussion_r");
    let mut out = HashMap::new();
    let visible = prose(body).join("\n");
    // Only rendered Markdown links can establish membership. Code spans may
    // contain the same spelling as a real link, including across line breaks.
    let mut links = pulldown_cmark::Parser::new(&visible)
        .into_offset_iter()
        .filter_map(|(event, range)| {
            let pulldown_cmark::Event::Start(pulldown_cmark::Tag::Link { dest_url, .. }) = event
            else {
                return None;
            };
            let root = dest_url.strip_prefix(&prefix)?;
            positive_id(root).then(|| (range.start, root.to_owned()))
        })
        .peekable();
    let mut section = None;
    let mut end = 0;
    for s in visible.lines() {
        end += s.len() + 1;
        if s.starts_with('#') {
            section = if s.starts_with("### Still open from earlier rounds") {
                Some(Disposition::Carried)
            } else if s.starts_with("### Disputed") {
                Some(Disposition::Disputed)
            } else if s.starts_with("### Deferred") {
                Some(Disposition::Deferred)
            } else {
                None
            };
        }
        let state = if s.starts_with("⏸") && s.contains("**Awaiting tracking link**") {
            Some(Disposition::Deferred)
        } else if s.contains("**Disputed**") && !s.starts_with('-') {
            Some(Disposition::Disputed)
        } else if s.starts_with("- ") {
            section
        } else {
            None
        };
        while let Some((_, root)) = links.next_if(|(offset, _)| *offset < end) {
            if let Some(state) = state {
                out.insert(root, state);
            }
        }
    }
    out
}

fn observation(node: &Value, repo: &str, number: u64, expected: &str) -> Option<Observation> {
    let head = node["headRefOid"].as_str()?.to_ascii_lowercase();
    if !oid(&head)
        || !head.eq_ignore_ascii_case(expected)
        || node["number"].as_u64() != Some(number)
        || node.pointer("/repository/nameWithOwner")?.as_str()? != repo
    {
        return None;
    }
    Some(Observation {
        observed_at: Utc::now(),
        head,
        pasta: producer(node, Bot::Pasta, repo, number),
        rabbit: producer(node, Bot::Rabbit, repo, number),
    })
}

fn producer(node: &Value, bot: Bot, repo: &str, number: u64) -> Producer {
    let threads = &node["reviewThreads"];
    let reviews = &node[if bot == Bot::Pasta { "pasta" } else { "rabbit" }];
    let mut history_complete = complete(reviews, true, "fullDatabaseId");
    let mut threads_complete = complete(threads, false, "id");
    let mut rounds = vec![];
    let mut uncertain = Vec::new();
    for r in nodes(reviews) {
        if r["state"] == "PENDING" {
            continue;
        }
        let submitted = r["submittedAt"]
            .as_str()
            .and_then(|s| s.parse::<DateTime<Utc>>().ok());
        let parsed = (|| {
            let at = submitted?;
            if actor(&r["author"]) != Some(bot.account()) {
                return None;
            }
            let body = authored_body(r)?.trim_start();
            let review_id = id(r)?;
            let full = match bot {
                Bot::Pasta => body.lines().next() == Some("<!-- thepastaclaw-review v1 -->"),
                Bot::Rabbit if !body.is_empty() => true,
                Bot::Rabbit => rabbit_opened_finding(threads, review_id, threads_complete)?,
            };
            if full {
                let verdict = serde_json::from_value(r["state"].clone()).ok()?;
                let attached = r["commit"]["oid"]
                    .as_str()
                    .filter(|s| oid(s))
                    .map(str::to_ascii_lowercase);
                let (phase, reviewed) = if bot == Bot::Pasta {
                    parse_phase(body)
                } else {
                    (None, None)
                };
                let body_at = match r["lastEditedAt"].as_str() {
                    Some(edited) => at.max(edited.parse().ok()?),
                    None => at,
                };
                rounds.push((
                    Round {
                        id: review_id.into(),
                        submitted_at: at,
                        verdict,
                        attached,
                        phase,
                        reviewed,
                        ordinal: None,
                        body_feedback: body_feedback(bot, body),
                    },
                    body,
                    body_at,
                ));
            }
            Some(())
        })();
        if parsed.is_none() {
            history_complete = false;
            uncertain.push(submitted);
        }
    }
    let ordinal = u32::try_from(rounds.len())
        .ok()
        .filter(|_| history_complete && bot == Bot::Pasta);
    let latest = rounds
        .into_iter()
        .max_by_key(|(r, _, _)| (r.submitted_at, r.id.parse::<i64>().unwrap_or_default()));
    let body_at = latest.as_ref().map(|(_, _, at)| *at);
    let (review, carries) = match latest {
        Some((mut r, body, _)) => {
            r.ordinal = ordinal;
            let carries = if bot == Bot::Pasta {
                carried(body, repo, number)
            } else {
                HashMap::new()
            };
            (Some(r), carries)
        }
        None => (None, HashMap::new()),
    };
    let reviewed_rows = nodes(reviews);
    let newest_end_valid = complete(reviews, true, "fullDatabaseId")
        || (reviews["pageInfo"]["hasPreviousPage"] == true
            && reviews["totalCount"]
                .as_u64()
                .is_some_and(|n| n > reviewed_rows.len() as u64)
            && reviewed_rows
                .iter()
                .filter_map(id)
                .collect::<HashSet<_>>()
                .len()
                == reviewed_rows.len());
    let latest_known = newest_end_valid
        && review.as_ref().map_or(history_complete, |r| {
            uncertain
                .iter()
                .all(|t| t.is_some_and(|t| t < r.submitted_at))
        });
    let mut findings = vec![];
    let mut matched = HashSet::new();
    for thread in nodes(threads) {
        let root = &thread["comments"]["nodes"][0];
        if actor(&root["author"]).is_none() {
            threads_complete = false;
            continue;
        }
        if actor(&root["author"]) != Some(bot.account()) {
            continue;
        }
        let Some(record) = finding(
            bot,
            thread,
            &node["author"],
            review.as_ref().zip(body_at),
            &carries,
        ) else {
            threads_complete = false;
            continue;
        };
        matched.insert(record.root.clone());
        if record.in_round || record.disposition != Disposition::Open || record.resolved {
            findings.push(record);
        }
    }
    if !carries.keys().all(|key| matched.contains(key)) {
        threads_complete = false;
    }
    Producer {
        history_complete,
        latest_known,
        threads_complete,
        review,
        findings,
    }
}

fn pasta_status(body: &str) -> Option<Disposition> {
    let mut lines = body.trim_start().lines();
    while let Some(line) = lines.next() {
        if !line.starts_with("<!--") {
            break;
        }
        if line == "<!-- thepastaclaw-thread-status v1 -->" {
            let line = lines.next()?.strip_prefix("> ")?;
            let label = line.split("**").nth(1)?;
            return Some(match label {
                "Resolved" => Disposition::MarkedResolved,
                "Disputed" => Disposition::Disputed,
                "Deferred" | "Awaiting tracking link" => Disposition::Deferred,
                "Withdrawn" => Disposition::Withdrawn,
                "No longer applies" => Disposition::NoLongerApplies,
                _ => Disposition::Unknown,
            });
        }
    }
    None
}

fn short_oid(s: &str) -> bool {
    (7..=40).contains(&s.len()) && s.bytes().all(|b| b.is_ascii_hexdigit())
}

fn rabbit_addressed(body: &str) -> Option<String> {
    let lines = prose(body);
    let last = lines
        .iter()
        .rev()
        .find(|l| !l.is_empty() && !l.starts_with("<!--"))?;
    let range = last
        .strip_prefix("✅ Addressed in commits ")
        .or_else(|| last.strip_prefix("✅ Addressed in commit "))?;
    let parts: Vec<_> = range.split(" to ").collect();
    (parts.len() <= 2 && parts.iter().all(|s| short_oid(s))).then(|| range.to_owned())
}

fn rabbit_opened_finding(threads: &Value, review: &str, complete: bool) -> Option<bool> {
    let mut classified = complete;
    for thread in nodes(threads) {
        let root = &thread["comments"]["nodes"][0];
        match id(&root["pullRequestReview"]) {
            Some(parent) if parent != review => continue,
            Some(_)
                if actor(&root["author"]) == Some(Bot::Rabbit.account())
                    && authored_body(root).is_some_and(rabbit_root) =>
            {
                return Some(true)
            }
            _ => classified = false,
        }
    }
    classified.then_some(false)
}

fn rabbit_root(body: &str) -> bool {
    let body = body.trim_start();
    let known_label = [
        "_⚠️ Potential issue_",
        "_🎯 Functional Correctness_",
        "_🛠️ Refactor suggestion_",
        "_🧹 Nitpick_",
    ]
    .iter()
    .any(|s| body.starts_with(s));
    let Some(rest) = body.strip_prefix("<!-- coderabbit-ai-generated:v1 -->") else {
        return known_label;
    };
    let first = rest.trim_start().lines().next().unwrap_or("");
    (first.starts_with("**<picture>")
        && ["Critical", "Major", "Minor", "Trivial"]
            .iter()
            .any(|word| first.contains(&format!("</picture> {word}**"))))
        || prose(rest)
            .iter()
            .any(|s| s.starts_with("<!-- cr-indicator-types:"))
}

fn event_time(v: &Value) -> Option<DateTime<Utc>> {
    v["lastEditedAt"]
        .as_str()
        .or_else(|| v["createdAt"].as_str())?
        .parse()
        .ok()
}

fn finding(
    bot: Bot,
    thread: &Value,
    author: &Value,
    round: Option<(&Round, DateTime<Utc>)>,
    carries: &HashMap<String, Disposition>,
) -> Option<Finding> {
    let comments = &thread["comments"];
    let (root, replies) = nodes(comments).split_first()?;
    let root_id = id(root)?;
    let root_review = id(&root["pullRequestReview"])?;
    let body = authored_body(root)?.trim_start();
    let finding_id = body
        .lines()
        .next()
        .and_then(|l| marker(l, "thepastaclaw-review v1"))
        .and_then(|m| m.get("finding").copied())
        .filter(|id| !id.is_empty() && id.bytes().all(|b| b.is_ascii_hexdigit()));
    let recognized = match bot {
        Bot::Pasta => {
            finding_id.is_some()
                || ["**🔴 Blocking: ", "**🟡 Suggestion: ", "**💬 Nitpick: "]
                    .iter()
                    .any(|s| body.starts_with(s))
        }
        Bot::Rabbit => rabbit_root(body),
    };
    if !recognized {
        return None;
    }
    let carried = carries.get(root_id).copied();
    let resolved = thread["isResolved"].as_bool()?;
    let mut f = Finding {
        thread: thread["id"].as_str()?.into(),
        root: root_id.into(),
        root_review: root_review.into(),
        in_round: carried.is_some() || round.is_some_and(|(r, _)| r.id == root_review),
        resolved,
        resolved_by: thread["resolvedBy"]["login"].as_str().map(str::to_owned),
        outdated: thread["isOutdated"].as_bool()?,
        replies_complete: complete(comments, false, "fullDatabaseId"),
        disposition: if resolved {
            Disposition::AwaitingConfirmation
        } else {
            Disposition::Open
        },
        source: root_id.into(),
        revision: None,
        reported_by: None,
        reported_reply: None,
        source_is_review: false,
    };
    let root_status = pasta_status(body).filter(|_| bot == Bot::Pasta);
    if let Some(status) = root_status {
        f.disposition = status;
    }
    let mut rabbit_footer = if bot == Bot::Rabbit {
        rabbit_addressed(body)
    } else {
        None
    };
    let mut fix_revisions = HashMap::new();
    let root_at = event_time(root)?;
    let root_created = root["createdAt"].as_str()?.parse::<DateTime<Utc>>().ok()?;
    let mut previous_creation = root_created;
    let mut reply_signal = None;
    for reply in replies {
        let Some(reply_id) = id(reply) else {
            f.replies_complete = false;
            continue;
        };
        let created = reply["createdAt"]
            .as_str()
            .and_then(|t| t.parse::<DateTime<Utc>>().ok());
        let Some(created) = created.filter(|t| t >= &previous_creation) else {
            f.replies_complete = false;
            continue;
        };
        previous_creation = created;
        let Some(at) = event_time(reply) else {
            f.replies_complete = false;
            continue;
        };
        let writer = actor(&reply["author"]);
        let Some(answer) = authored_body(reply) else {
            f.replies_complete = false;
            continue;
        };
        let overlapping = reply_signal
            .filter(|(_, end)| bot == Bot::Rabbit && created <= *end)
            .map(|(_, end)| (end, f.disposition, f.source.clone(), f.revision.clone()));
        if bot == Bot::Rabbit && writer == Some(bot.account()) {
            // GitHub dates the whole root edit, not the addressed footer. A
            // separate reviewer answer is the attributable source from here on.
            rabbit_footer = None;
            f.source = reply_id.into();
            f.revision = rabbit_addressed(answer);
            f.disposition = if f.revision.is_some() {
                Disposition::Confirmed
            } else {
                Disposition::Unknown
            };
        } else if writer == Some(bot.account()) {
            let mut lines = answer.trim_start().lines();
            let affirmative = lines
                .next()
                .and_then(|l| marker(l, "thepastaclaw-thread-answer v1"))
                .and_then(|m| {
                    let sha = *m.get("sha")?;
                    let (reported, reported_at): &(&str, DateTime<Utc>) =
                        fix_revisions.get(m.get("reply")?)?;
                    let visible = lines
                        .next()?
                        .strip_prefix("**Resolved** (re-reviewed at `")?
                        .split_once("`):")?
                        .0;
                    (finding_id.is_some()
                        && m.get("finding").copied() == finding_id
                        && oid(sha)
                        && short_oid(visible)
                        && sha.starts_with(visible)
                        && sha.starts_with(reported)
                        && *reported_at <= created
                        && f.reported_reply.as_deref() == m.get("reply").copied())
                    .then_some(sha)
                });
            if let Some(sha) = affirmative {
                f.source = reply_id.into();
                f.disposition = Disposition::Confirmed;
                f.revision = Some(sha.to_ascii_lowercase());
            } else if matches!(
                f.disposition,
                Disposition::Confirmed
                    | Disposition::FixReported
                    | Disposition::AwaitingConfirmation
                    | Disposition::Unknown
            ) {
                // A later ambiguous reply still supersedes an intervening root edit.
                f.source = reply_id.into();
                f.disposition = Disposition::Unknown;
                f.revision = None;
            }
        } else if writer == actor(author) && writer.is_some() {
            let line = answer.trim_start().lines().next().unwrap_or("");
            if let Some(revision) = line
                .strip_prefix("Fixed in ")
                .or_else(|| line.strip_prefix("Handled in "))
                .and_then(|s| s.split_whitespace().next())
                .map(|s| s.trim_matches(['`', '.', ':', ',']))
                .filter(|s| short_oid(s))
            {
                fix_revisions.insert(reply_id, (revision, at));
                f.reported_reply = Some(reply_id.to_owned());
                f.source = reply_id.into();
                f.disposition = Disposition::FixReported;
                f.revision = None;
                f.reported_by = reply["author"]["login"].as_str().map(str::to_owned);
            }
        }
        if f.source == reply_id {
            let mut through = at;
            if let Some((end, previous, source, revision)) = overlapping {
                through = at.max(end);
                let same_revision = match (&revision, &f.revision) {
                    (Some(a), Some(b)) => a.eq_ignore_ascii_case(b),
                    (a, b) => a == b,
                };
                if previous != f.disposition || !same_revision {
                    // Keep the objection link, or the reviewer's link beside
                    // the separately retained author report, when order is unknown.
                    if previous == Disposition::Unknown || f.disposition == Disposition::FixReported
                    {
                        f.source = source;
                    }
                    f.disposition = Disposition::Unknown;
                    f.revision = None;
                }
            } else if reply_signal.is_some_and(|(_, previous)| previous > at) {
                f.replies_complete = false;
            }
            reply_signal = Some((created, through));
        }
    }
    let reply_signal_at = reply_signal.map(|(_, at)| at);
    if let Some(revision) = rabbit_footer.filter(|_| reply_signal_at.is_none_or(|at| root_at >= at))
    {
        let report = f
            .reported_reply
            .as_deref()
            .and_then(|id| fix_revisions.get(id));
        let same_fix = report.is_none_or(|(reported, _)| {
            let reported = reported.to_ascii_lowercase();
            revision
                .to_ascii_lowercase()
                .split(" to ")
                .any(|endpoint| reported.starts_with(endpoint) || endpoint.starts_with(&reported))
        });
        f.source = root_id.into();
        if reply_signal_at != Some(root_at) && same_fix {
            f.disposition = Disposition::Confirmed;
            f.revision = Some(revision);
        } else {
            f.disposition = Disposition::Unknown;
            f.revision = None;
        }
    }
    if let Some(status) = root_status.filter(|_| reply_signal_at.is_some_and(|at| root_at >= at)) {
        let same_confirmation = status == Disposition::MarkedResolved
            && f.disposition == Disposition::Confirmed
            && body
                .lines()
                .find(|l| l.starts_with("> ✅ **Resolved** at `"))
                .and_then(|l| l.split('`').nth(1))
                .is_some_and(|s| {
                    short_oid(s) && f.revision.as_ref().is_some_and(|rev| rev.starts_with(s))
                });
        if !same_confirmation {
            f.disposition = status;
            f.source = root_id.into();
            f.revision = None;
        }
    }
    if let (Some(status), Some((r, body_at))) = (carried, round) {
        // Date the source of the disposition. A neutral comment or an edit
        // to the root cannot renew an older reviewer's answer.
        let signal = if f.source == root_id {
            root_status.map(|_| (root_created, root_at))
        } else {
            reply_signal
        };
        if signal.is_none_or(|(created, _)| created <= body_at) {
            // GitHub exposes the last edit time without identifying what
            // changed. Conflicting signals with overlapping times are ambiguous.
            f.disposition = if signal.is_some_and(|(_, edited)| edited >= r.submitted_at)
                && status != f.disposition
            {
                Disposition::Unknown
            } else {
                status
            };
            f.revision = None;
            f.source = r.id.clone();
            f.source_is_review = true;
        }
    }
    if !f.replies_complete || (!resolved && f.disposition == Disposition::Confirmed) {
        f.disposition = Disposition::Unknown;
        f.revision = None;
    }
    Some(f)
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    fn platform() -> Value {
        serde_json::from_str(include_str!("../tests/fixtures/review_6775.json")).unwrap()
    }
    fn pasta(n: &Value) -> Producer {
        producer(n, Bot::Pasta, "dashpay/platform", 6775)
    }

    #[test]
    fn resolved_by_the_author_and_confirmed_on_an_earlier_sha() {
        let n = platform();
        let expected: Observation = serde_json::from_str(include_str!(
            "../tests/fixtures/review_observation_6775.json"
        ))
        .unwrap();
        let mut result = observation(&n, "dashpay/platform", 6775, &expected.head).unwrap();
        result.observed_at = expected.observed_at;
        assert_eq!(result, expected);
        let p = pasta(&n);
        let r = p.review.unwrap();
        assert_eq!(r.ordinal, Some(2));
        assert_eq!(r.id, "6253123337");
        assert_eq!(r.attached.as_deref(), n["headRefOid"].as_str());
        assert_ne!(r.reviewed, r.attached);
        let f = &p.findings[0];
        assert_eq!(f.resolved_by.as_deref(), Some("QuantumExplorer"));
        assert_eq!(f.disposition, Disposition::Confirmed);
        assert_eq!(f.source, "4850744328");
        assert_eq!(f.revision, r.reviewed);
        assert!(!f.in_round, "a historical answer is not a new finding");
    }

    #[test]
    fn confirmation_requires_an_attributable_answer_and_complete_replies() {
        let mut n = platform();
        let c = &mut n["reviewThreads"]["nodes"][0]["comments"];
        c["nodes"].as_array_mut().unwrap().pop();
        c["nodes"][0]["lastEditedAt"] = Value::Null;
        c["nodes"][0]["editor"] = Value::Null;
        c["nodes"][0]["body"] =
            json!("<!-- thepastaclaw-review v1 finding=8a1294c0056c dedupe=0fc0345632d9a716 -->");
        c["totalCount"] = json!(2);
        assert_eq!(pasta(&n).findings[0].disposition, Disposition::FixReported);
        n["reviewThreads"]["nodes"][0]["comments"]["totalCount"] = json!(3);
        assert_eq!(pasta(&n).findings[0].disposition, Disposition::Unknown);

        let mut n = platform();
        let reply = &mut n["reviewThreads"]["nodes"][0]["comments"]["nodes"][2];
        reply["lastEditedAt"] = json!("2026-12-09T03:00:00Z");
        reply["editor"] = Value::Null;
        assert_ne!(pasta(&n).findings[0].disposition, Disposition::Confirmed);
    }

    #[test]
    fn only_full_attributable_posts_contribute_to_round_ordinals() {
        let mut n = platform();
        let history = &mut n["pasta"];
        let base = history["nodes"][1].clone();
        for (i, body) in [
            "",
            "<!-- thepastaclaw-ci-update v1 -->",
            "> <!-- thepastaclaw-review v1 -->",
        ]
        .iter()
        .enumerate()
        {
            let mut r = base.clone();
            r["body"] = json!(body);
            r["fullDatabaseId"] = json!((9000000000u64 + i as u64).to_string());
            history["nodes"].as_array_mut().unwrap().push(r);
        }
        history["totalCount"] = json!(5);
        assert_eq!(pasta(&n).review.unwrap().ordinal, Some(2));
        n["pasta"]["pageInfo"]["hasPreviousPage"] = json!(true);
        n["pasta"]["totalCount"] = json!(6);
        let p = pasta(&n);
        assert!(p.latest_known);
        assert_eq!(p.review.unwrap().ordinal, None);
        n["pasta"]["nodes"][1]["author"]["databaseId"] = json!(1);
        assert!(!pasta(&n).latest_known);
    }

    #[test]
    fn actionable_outside_diff_feedback_survives_empty_inline_counts() {
        let n: Value =
            serde_json::from_str(include_str!("../tests/fixtures/review_156.json")).unwrap();
        let p = producer(&n, Bot::Rabbit, "dashpay/stale_prs_are_bad", 156);
        let r = p.review.unwrap();
        assert_eq!(r.id, "6246640562");
        assert!(r.body_feedback);
        assert!(!p.threads_complete);
        assert!(p
            .findings
            .iter()
            .all(|f| !f.in_round && f.disposition != Disposition::Confirmed));
        assert!(p.findings.iter().any(|f| f.root == "4842020654"));
        assert!(p
            .findings
            .iter()
            .any(|f| f.root == "4844701942" && f.disposition != Disposition::Confirmed));
        assert!(rabbit_addressed("✅ Confirmed as addressed by @shumkov").is_none());
        assert!(rabbit_addressed("> ✅ Addressed in commit 0123456").is_none());
    }

    fn disputed_platform(submitted: &str) -> Value {
        let mut n = platform();
        let round = &mut n["pasta"]["nodes"][1];
        let prior = round["body"].as_str().unwrap();
        round["body"] = json!(format!("{prior}\n### Disputed — left to maintainers (1)\n- B ([thread](https://github.com/dashpay/platform/pull/6775#discussion_r4850612990))"));
        round["submittedAt"] = json!(submitted);
        n
    }

    fn first_finding(n: &Value) -> Finding {
        pasta(n).findings.remove(0)
    }

    #[test]
    fn a_neutral_comment_cannot_revive_a_confirmation_after_a_round_disputes_the_finding() {
        let mut n = disputed_platform("2026-12-09T03:00:00Z");
        let disputed = first_finding(&n);
        assert_eq!(disputed.disposition, Disposition::Disputed);
        assert_eq!(disputed.source, "6253123337");
        assert!(disputed.source_is_review);

        let comments = &mut n["reviewThreads"]["nodes"][0]["comments"];
        let mut reply = comments["nodes"][1].clone();
        reply["fullDatabaseId"] = json!("5000000000");
        reply["body"] = json!("Thanks!");
        reply["createdAt"] = json!("2026-12-09T03:01:00Z");
        comments["nodes"].as_array_mut().unwrap().push(reply);
        comments["totalCount"] = json!(4);
        assert_eq!(first_finding(&n), disputed);

        let reply = &mut n["reviewThreads"]["nodes"][0]["comments"]["nodes"][3];
        reply["createdAt"] = json!("2026-12-09T02:59:00Z");
        reply["lastEditedAt"] = json!("2026-12-09T03:02:00Z");
        reply["editor"] = reply["author"].clone();
        assert_eq!(first_finding(&n), disputed);

        let reply = &mut n["reviewThreads"]["nodes"][0]["comments"]["nodes"][3];
        reply["createdAt"] = json!("2026-12-09T03:01:00Z");
        reply["body"] = json!("Fixed in 12abcdef");
        let reported = first_finding(&n);
        assert_eq!(reported.disposition, Disposition::FixReported);
        assert_eq!(reported.source, "5000000000");
        assert!(!reported.source_is_review && reported.revision.is_none());
    }

    #[test]
    fn editing_an_old_root_or_answer_cannot_renew_a_confirmation() {
        let n = disputed_platform("2026-12-09T03:00:00Z");
        let disputed = first_finding(&n);
        let mut root_edit = n.clone();
        let root = &mut root_edit["reviewThreads"]["nodes"][0]["comments"]["nodes"][0];
        root["body"] = json!(root["body"].as_str().unwrap().replace(
            "<!-- thepastaclaw-thread-status v1 -->",
            "<!-- finding context -->"
        ));
        root["lastEditedAt"] = json!("2026-12-09T03:04:00Z");
        assert_eq!(first_finding(&root_edit), disputed);

        // A benign edit can retain the old status or answer verbatim. Its
        // modification time cannot date a new explicit confirmation.
        for (index, expected) in [(0, Disposition::Disputed), (2, Disposition::Unknown)] {
            let mut edited = n.clone();
            let post = &mut edited["reviewThreads"]["nodes"][0]["comments"]["nodes"][index];
            post["body"] = json!(format!("{}\n\nThanks!", post["body"].as_str().unwrap()));
            post["editor"] = post["author"].clone();
            post["lastEditedAt"] = json!("2026-12-09T03:04:00Z");
            let observed = first_finding(&edited);
            assert_eq!(observed.disposition, expected);
            assert!(observed.source_is_review);
            assert_eq!(observed.source, disputed.source);
            assert!(observed.revision.is_none());
        }
    }

    #[test]
    fn later_confirmations_and_later_carries_link_their_own_sources() {
        let mut n = disputed_platform("2026-12-09T02:28:17Z");
        let earlier = first_finding(&n);
        assert!(earlier.in_round);
        assert_eq!(earlier.disposition, Disposition::Confirmed);
        assert_eq!(earlier.source, "4850744328");
        assert_eq!(earlier.reported_reply.as_deref(), Some("4850687992"));
        n["pasta"]["nodes"][1]["submittedAt"] = json!("2026-12-09T03:00:00Z");
        let later = first_finding(&n);
        assert_eq!(later.disposition, Disposition::Disputed);
        assert!(later.source_is_review);
        assert_eq!(later.source, "6253123337");
    }

    #[test]
    fn overlapping_round_and_reply_times_cannot_establish_which_disposition_is_current() {
        for (submitted, edited) in [
            ("2026-12-09T02:28:18Z", None),
            ("2026-12-09T02:28:17Z", Some("2026-12-09T02:28:21Z")),
        ] {
            let mut n = disputed_platform(submitted);
            if let Some(edited) = edited {
                let round = &mut n["pasta"]["nodes"][1];
                round["editor"] = round["author"].clone();
                round["lastEditedAt"] = json!(edited);
            }
            let f = first_finding(&n);
            assert_eq!(f.disposition, Disposition::Unknown);
            assert!(f.revision.is_none() && f.source_is_review);
            assert_eq!(f.source, "6253123337");
        }
    }

    #[test]
    fn a_question_or_mismatched_visible_revision_cannot_confirm_a_fix() {
        for question in [true, false] {
            let mut n = platform();
            let rows = &mut n["reviewThreads"]["nodes"][0]["comments"]["nodes"];
            if question {
                rows[1]["body"] = json!("Can you clarify?");
            } else {
                let text = rows[2]["body"]
                    .as_str()
                    .unwrap()
                    .replace("at `58ebf763`", "at `aaaaaaaa`");
                rows[2]["body"] = json!(text);
            }
            assert_ne!(pasta(&n).findings[0].disposition, Disposition::Confirmed);
        }
    }

    #[test]
    fn outside_diff_feedback_requires_an_item_in_its_own_section() {
        let n: Value =
            serde_json::from_str(include_str!("../tests/fixtures/review_156.json")).unwrap();
        let r = nodes(&n["rabbit"])
            .iter()
            .find(|r| id(r) == Some("6246640562"))
            .unwrap();
        let body = r["body"].as_str().unwrap().replace(
            "</summary>",
            "</summary></details><details><summary>Other</summary>",
        );
        assert!(!body_feedback(Bot::Rabbit, &body));
        assert!(producer(&n, Bot::Rabbit, "dashpay/stale_prs_are_bad", 156)
            .findings
            .iter()
            .any(|f| f.root == "4842020654"));
    }

    #[test]
    fn a_newer_dispute_on_the_root_supersedes_an_older_confirmation() {
        let mut n = platform();
        let root = &mut n["reviewThreads"]["nodes"][0]["comments"]["nodes"][0];
        root["body"] = json!(root["body"]
            .as_str()
            .unwrap()
            .replace("**Resolved**", "**Disputed**"));
        let f = pasta(&n).findings.remove(0);
        assert_eq!(f.disposition, Disposition::Disputed);
        assert_eq!(f.source, f.root);
    }

    #[test]
    fn an_unclassified_root_of_a_newer_empty_review_leaves_the_latest_round_uncertain() {
        let mut n: Value =
            serde_json::from_str(include_str!("../tests/fixtures/review_156.json")).unwrap();
        let threads = &mut n["reviewThreads"];
        threads["totalCount"] = json!(nodes(threads).len());
        threads["pageInfo"]["hasNextPage"] = json!(false);
        let root = &mut threads["nodes"][0]["comments"]["nodes"][0];
        root["pullRequestReview"]["fullDatabaseId"] = json!("6246702184");
        root["lastEditedAt"] = json!("2026-12-08T18:17:24Z");
        root["editor"] = Value::Null;
        assert!(!producer(&n, Bot::Rabbit, "dashpay/stale_prs_are_bad", 156).latest_known);
    }

    #[test]
    fn an_html_comment_in_the_outside_diff_section_cannot_establish_feedback() {
        let n: Value =
            serde_json::from_str(include_str!("../tests/fixtures/review_156.json")).unwrap();
        let r = nodes(&n["rabbit"])
            .iter()
            .find(|r| id(r) == Some("6246640562"))
            .unwrap();
        let body = r["body"]
            .as_str()
            .unwrap()
            .replace("<li>", "<!-- <li>")
            .replace("</li>", "</li> -->");
        assert!(!body_feedback(Bot::Rabbit, &body));
    }

    #[test]
    fn only_rendered_links_can_carry_an_earlier_finding() {
        let link = |id| {
            format!("[thread](https://github.com/dashpay/platform/pull/6775#discussion_r{id})")
        };
        let body = format!("### Disputed (1)\n- Example `{}` and real {}\n- Double ``use `{}` here``\n- Multiline `sample\n  {} end`\n- `src/lib.rs` {}", link(1), link(2), link(3), link(4), link(5));
        assert_eq!(
            carried(&body, "dashpay/platform", 6775),
            HashMap::from([
                ("2".into(), Disposition::Disputed),
                ("5".into(), Disposition::Disputed)
            ])
        );
    }

    fn rabbit_rejection_thread() -> (Value, Value) {
        let n: Value =
            serde_json::from_str(include_str!("../tests/fixtures/review_156.json")).unwrap();
        let mut thread = nodes(&n["reviewThreads"])
            .iter()
            .find(|t| id(&t["comments"]["nodes"][0]) == Some("4844701942"))
            .unwrap()
            .clone();
        let root = &mut thread["comments"]["nodes"][0];
        root["editor"] = root["author"].clone();
        root["lastEditedAt"] = json!("2026-12-09T03:00:00Z");
        root["body"] = json!(format!(
            "{}\n\nTypo corrected.\n\n✅ Addressed in commit 1351765C",
            root["body"].as_str().unwrap()
        ));
        (thread, n["author"].clone())
    }

    #[test]
    fn edited_rabbit_root_cannot_replace_a_distinct_rejection_or_its_permalink() {
        let (mut thread, author) = rabbit_rejection_thread();
        let observed = [false, true].map(|resolved| {
            thread["isResolved"] = json!(resolved);
            let f = finding(Bot::Rabbit, &thread, &author, None, &HashMap::new()).unwrap();
            assert!(f.replies_complete && !f.source_is_review);
            assert_eq!(f.resolved, resolved);
            (f.disposition, f.source, f.revision)
        });
        assert_eq!(
            observed,
            [false, true].map(|_| (Disposition::Unknown, "4845515624".into(), None))
        );
    }

    #[test]
    fn only_a_separately_ordered_rabbit_answer_can_confirm_after_rejection() {
        let (mut thread, author) = rabbit_rejection_thread();
        thread["isResolved"] = json!(true);
        let classify =
            |thread: &Value| finding(Bot::Rabbit, thread, &author, None, &HashMap::new()).unwrap();
        let last = &mut thread["comments"]["nodes"][3];
        last["body"] = json!("Fixed in abcdef12.");
        let report = classify(&thread);
        assert_eq!(report.disposition, Disposition::FixReported);
        assert_eq!(report.source, "4850588667");
        assert!(report.revision.is_none());

        let mut answer = thread["comments"]["nodes"][2].clone();
        answer["fullDatabaseId"] = json!("9000000001");
        answer["createdAt"] = json!("2026-12-09T02:08:00Z");
        answer["body"] = json!("✅ Addressed in commit ABCDEF12");
        thread["comments"]["nodes"]
            .as_array_mut()
            .unwrap()
            .push(answer);
        thread["comments"]["totalCount"] = json!(5);
        let confirmed = classify(&thread);
        assert_eq!(confirmed.disposition, Disposition::Confirmed);
        assert_eq!(confirmed.source, "9000000001");
        assert_eq!(confirmed.revision.as_deref(), Some("ABCDEF12"));
        assert_eq!(confirmed.reported_reply.as_deref(), Some("4850588667"));

        let rows = thread["comments"]["nodes"].as_array_mut().unwrap();
        rows.remove(3);
        rows[3]["createdAt"] = rows[2]["createdAt"].clone();
        thread["comments"]["totalCount"] = json!(4);
        let tied = classify(&thread);
        assert_eq!(tied.disposition, Disposition::Unknown);
        assert_eq!(tied.source, "4845515624");
        assert!(tied.revision.is_none() && tied.replies_complete);
    }

    #[test]
    fn rabbit_root_confirmation_and_author_report_follow_the_evidence_timestamps() {
        let n: Value =
            serde_json::from_str(include_str!("../tests/fixtures/review_156.json")).unwrap();
        let mut thread = nodes(&n["reviewThreads"])
            .iter()
            .find(|t| id(&t["comments"]["nodes"][0]) == Some("4842020654"))
            .unwrap()
            .clone();
        let root = &mut thread["comments"]["nodes"][0];
        root["body"] = json!(root["body"].as_str().unwrap().replace(
            "✅ Confirmed as addressed by @shumkov",
            "✅ Addressed in commit 1351765C"
        ));
        let classify = |thread: &Value| {
            finding(Bot::Rabbit, thread, &n["author"], None, &HashMap::new()).unwrap()
        };
        let f = classify(&thread);
        assert_eq!(f.disposition, Disposition::Confirmed);
        assert_eq!(f.source, "4842020654");
        assert_eq!(
            f.reported_reply.as_deref(),
            id(&thread["comments"]["nodes"][1])
        );
        assert_eq!(f.revision.as_deref(), Some("1351765C"));

        let mut different_fix = thread.clone();
        different_fix["comments"]["nodes"][1]["body"] = json!("Fixed in abcdef12.");
        let conflicting = classify(&different_fix);
        assert_eq!(conflicting.disposition, Disposition::Unknown);
        assert!(conflicting.revision.is_none());
        assert_eq!(conflicting.source, conflicting.root);
        assert_eq!(
            conflicting.reported_reply.as_deref(),
            id(&different_fix["comments"]["nodes"][1])
        );

        let mut contested = thread.clone();
        for (id, at) in [
            ("9000000001", "2026-12-08T14:43:00Z"),
            ("9000000002", "2026-12-08T14:45:00Z"),
        ] {
            let reply = json!({
                "fullDatabaseId":id, "author":thread["comments"]["nodes"][0]["author"],
                "editor":null, "lastEditedAt":null, "createdAt":at,
                "body":"I still cannot mark this addressed."
            });
            contested["comments"]["nodes"]
                .as_array_mut()
                .unwrap()
                .push(reply);
        }
        contested["comments"]["totalCount"] = json!(4);
        let f = classify(&contested);
        assert_eq!(f.disposition, Disposition::Unknown);
        assert_eq!(f.source, "9000000002");
        assert!(f.revision.is_none() && f.replies_complete);

        thread["comments"]["nodes"][0]["lastEditedAt"] = json!("2026-12-08T14:41:00Z");
        assert_eq!(classify(&thread).disposition, Disposition::FixReported);
        thread["comments"]["nodes"][0]["lastEditedAt"] =
            thread["comments"]["nodes"][1]["createdAt"].clone();
        assert_eq!(classify(&thread).disposition, Disposition::Unknown);
    }

    #[test]
    fn carried_finding_links_are_scoped_to_this_pr_and_review_prose() {
        let body = "### Still open from earlier rounds (1)\n- Blocker ([thread](https://github.com/dashpay/platform/pull/6775#discussion_r123))\n<details>\n- ([thread](https://github.com/dashpay/platform/pull/6775#discussion_r456))\n</details>\n- Foreign ([thread](https://github.com/dashpay/other/pull/6775#discussion_r777))";
        assert_eq!(
            carried(body, "dashpay/platform", 6775),
            HashMap::from([("123".into(), Disposition::Carried)])
        );
    }
}
