use super::{actor, nodes, observation, Bot, Observation};
use crate::dashboard::{Dashboard, PrFacts};
use crate::fetcher::Fetcher;
use anyhow::{bail, ensure, Context, Result};
use chrono::{DateTime, TimeDelta, Utc};
use serde_json::{json, Value};
use std::collections::{HashMap, HashSet};
use std::time::Duration;
use tokio::time::Instant;

const QUERY: &str = include_str!("query.graphql");
const REQUESTS: usize = 20;
const RESPONSE_BYTES: usize = 2 * 1024 * 1024;

struct Budget<'a> {
    client: &'a reqwest::Client,
    endpoint: &'a str,
    stopped: bool,
    deadline: Instant,
    requests: usize,
    cost: u64,
    remaining: Option<u64>,
    bytes: usize,
}

impl Budget<'_> {
    async fn read(&mut self, query: &str, vars: Value) -> Result<Value> {
        ensure!(
            !self.stopped && self.requests < REQUESTS && self.remaining.is_some_and(|r| r >= 510),
            "request or quota limit"
        );
        ensure!(Instant::now() < self.deadline, "deadline reached");
        self.requests += 1;
        let result = tokio::time::timeout_at(self.deadline, async {
            // Optional queries use a single bounded attempt. Core pagination can afford its own retry policy.
            let mut response = self
                .client
                .post(self.endpoint)
                .json(&json!({"query":query,"variables":vars}))
                .send()
                .await?;
            if matches!(response.status().as_u16(), 403 | 429) {
                self.remaining = Some(0);
            }
            ensure!(
                response.status().is_success(),
                "evidence HTTP {}",
                response.status()
            );
            let mut bytes = Vec::new();
            while let Some(chunk) = response.chunk().await? {
                ensure!(
                    bytes.len() + chunk.len() <= RESPONSE_BYTES,
                    "evidence response exceeds byte limit"
                );
                bytes.extend_from_slice(&chunk);
            }
            self.bytes += bytes.len();
            let v: Value = serde_json::from_slice(&bytes)?;
            self.remaining = v
                .pointer("/data/rateLimit/remaining")
                .and_then(Value::as_u64);
            self.cost += v
                .pointer("/data/rateLimit/cost")
                .and_then(Value::as_u64)
                .unwrap_or(0);
            ensure!(self.remaining.is_some(), "no quota observation");
            Ok(v)
        })
        .await
        .context("evidence deadline")?;
        if result.is_err() {
            self.stopped = true;
        }
        result
    }
}

fn affected(v: &Value, index: usize) -> bool {
    v["errors"].as_array().is_some_and(|errors| {
        errors.iter().any(|e| {
            let path = &e["path"];
            path[0] != "nodes" || path[1].as_u64().is_none_or(|i| i == index as u64)
        })
    })
}

#[derive(Clone, Copy)]
enum Page {
    Reviews(&'static str),
    Threads,
    Replies(usize),
}

impl Page {
    fn connection<'a>(&self, pr: &'a mut Value) -> &'a mut Value {
        match self {
            Self::Reviews(k) => &mut pr[*k],
            Self::Threads => &mut pr["reviewThreads"],
            Self::Replies(i) => &mut pr["reviewThreads"]["nodes"][*i]["comments"],
        }
    }
    fn query(self) -> String {
        // Include only fragments reachable from this operation, as required by GraphQL validation.
        let (identity, rest) = QUERY.split_once("fragment ReviewFields").unwrap();
        let (review, rest) = rest.split_once("fragment CommentFields").unwrap();
        let (comment, rest) = rest.split_once("fragment ThreadFields").unwrap();
        let thread = rest.split_once("query ReviewEvidence").unwrap().0;
        let (fragments, object, header, connection) = match self {
            Self::Reviews(key) => {
                let author = if key == "pasta" { "thepastaclaw" } else { "coderabbitai[bot]" };
                (format!("{identity}fragment ReviewFields{review}"), "PullRequest", "headRefOid updatedAt", format!("reviews(author:\"{author}\",last:20,before:$cursor) {{totalCount pageInfo {{hasPreviousPage startCursor}} nodes {{...ReviewFields}}}}"))
            }
            Self::Threads => (format!("{identity}fragment CommentFields{comment}fragment ThreadFields{thread}"), "PullRequest", "headRefOid updatedAt",
                "reviewThreads(first:20,after:$cursor){totalCount pageInfo {hasNextPage endCursor} nodes {...ThreadFields}}".into()),
            Self::Replies(_) => (format!("{identity}fragment CommentFields{comment}"), "PullRequestReviewThread", "pullRequest {headRefOid updatedAt}",
                "comments(first:5,after:$cursor){totalCount pageInfo {hasNextPage endCursor} nodes {...CommentFields}}".into()),
        };
        format!("{fragments} query More($id:ID!,$cursor:String!) {{ rateLimit {{ cost remaining }} node(id:$id) {{ ... on {object} {{id {header} page:{connection} }} }} }}")
    }
}

async fn extend(b: &mut Budget<'_>, pr: &mut Value, page: Page) -> Result<()> {
    let backward = matches!(page, Page::Reviews(_));
    let (more, cursor, key) = if backward {
        ("hasPreviousPage", "startCursor", "fullDatabaseId")
    } else {
        (
            "hasNextPage",
            "endCursor",
            if matches!(page, Page::Threads) {
                "id"
            } else {
                "fullDatabaseId"
            },
        )
    };
    let target = match page {
        Page::Replies(i) => &pr["reviewThreads"]["nodes"][i]["id"],
        _ => &pr["id"],
    }
    .clone();
    let mut seen = HashSet::new();
    while page.connection(pr)["pageInfo"][more] == true {
        let next = page.connection(pr)["pageInfo"][cursor]
            .as_str()
            .context("missing page cursor")?
            .to_owned();
        ensure!(seen.insert(next.clone()), "repeated page cursor");
        let v = b
            .read(&page.query(), json!({"id":target,"cursor":next}))
            .await?;
        ensure!(
            v["errors"].as_array().is_none_or(Vec::is_empty),
            "incomplete continuation"
        );
        let result = &v["data"]["node"];
        let parent = if matches!(page, Page::Replies(_)) {
            &result["pullRequest"]
        } else {
            result
        };
        if result["id"] != target
            || parent["headRefOid"] != pr["headRefOid"]
            || parent["updatedAt"] != pr["updatedAt"]
        {
            // The remaining fields describe different observations and cannot be joined.
            *pr = Value::Null;
            bail!("PR changed during read");
        }
        let extra = &result["page"];
        let held = page.connection(pr);
        ensure!(
            extra["totalCount"] == held["totalCount"] && extra["pageInfo"][more].is_boolean(),
            "connection changed"
        );
        let mut new = extra["nodes"].as_array().context("missing nodes")?.clone();
        let old = held["nodes"]
            .as_array_mut()
            .context("missing initial nodes")?;
        let mut ids: HashSet<&str> = old.iter().filter_map(|r| r[key].as_str()).collect();
        ensure!(
            !new.is_empty()
                && new
                    .iter()
                    .all(|r| r[key].as_str().is_some_and(|k| ids.insert(k))),
            "incomplete or overlapping page"
        );
        if backward {
            new.append(old);
            *old = new;
        } else {
            old.append(&mut new);
        }
        held["pageInfo"] = extra["pageInfo"].clone();
    }
    Ok(())
}

fn partial_observation(obs: &Observation) -> bool {
    [&obs.pasta, &obs.rabbit].iter().any(|p| {
        !p.history_complete
            || !p.latest_known
            || !p.threads_complete
            || p.findings.iter().any(|f| !f.replies_complete)
    })
}

async fn deepen(b: &mut Budget<'_>, node: &mut Value) {
    for p in [
        Page::Reviews("pasta"),
        Page::Reviews("rabbit"),
        Page::Threads,
    ] {
        if extend(b, node, p).await.is_err() {
            return;
        }
    }
    for i in 0..nodes(&node["reviewThreads"]).len() {
        let root = &node["reviewThreads"]["nodes"][i]["comments"]["nodes"][0];
        if !actor(&root["author"])
            .is_some_and(|a| a == Bot::Pasta.account() || a == Bot::Rabbit.account())
        {
            continue;
        }
        if extend(b, node, Page::Replies(i)).await.is_err() {
            break;
        }
    }
}

/// Best-effort enrichment after all core data has been read. The publisher can
/// reserve a wall-clock deadline, including time spent before starting the binary.
pub async fn enrich(
    board: &mut Dashboard,
    facts: &HashMap<String, HashMap<u64, PrFacts>>,
    fetcher: &Fetcher,
    until: Option<i64>,
) {
    let now = Utc::now().timestamp();
    let available = until.map_or(60, |end| end.saturating_sub(now).clamp(0, 60)) as u64;
    let deadline = Instant::now() + Duration::from_secs(available);
    let Ok(client) = fetcher.evidence_client() else {
        return;
    };
    let mut remaining = Some(fetcher.remaining_quota());
    let mut repos: Vec<_> = facts.keys().collect();
    repos.sort();
    let slot = now.max(0) as usize / 3600;
    let repo_count = repos.len();
    if repo_count > 0 {
        repos.rotate_left(slot % repo_count);
    }
    for repo in repos {
        if Instant::now() >= deadline || remaining.is_some_and(|r| r < 510) {
            break;
        }
        let mut targets: Vec<_> = board
            .prs
            .iter()
            .enumerate()
            .filter(|(_, p)| &p.repo == repo)
            .filter_map(|(i, p)| {
                let fact = facts.get(repo)?.get(&p.number)?;
                Some((i, fact.node_id.as_deref()?, fact.head.as_deref()?))
            })
            .collect();
        let count = targets.len();
        if count == 0 {
            continue;
        }
        targets.rotate_left(slot % count);
        let mut b = Budget {
            client: &client,
            endpoint: &fetcher.endpoint,
            stopped: false,
            deadline,
            requests: 0,
            cost: 0,
            bytes: 0,
            remaining,
        };
        let mut observed = 0;
        let mut partial = 0;
        for batch in targets.chunks(4) {
            let ids: Vec<_> = batch.iter().map(|t| t.1).collect();
            let v = match b.read(QUERY, json!({"ids":ids})).await {
                Ok(v) => v,
                Err(e) => {
                    tracing::info!(%repo, "optional review evidence stopped: {e}");
                    break;
                }
            };
            for (i, (row, id, head)) in batch.iter().enumerate() {
                let mut node = v["data"]["nodes"][i].clone();
                if affected(&v, i)
                    || node["id"].as_str() != Some(*id)
                    || node["headRefOid"].as_str() != Some(*head)
                {
                    continue;
                }
                deepen(&mut b, &mut node).await;
                let pr = &mut board.prs[*row];
                if let Some(obs) = observation(&node, repo, pr.number, head) {
                    observed += 1;
                    partial += usize::from(partial_observation(&obs));
                    pr.review_evidence = Some(obs);
                }
            }
        }
        tracing::info!(%repo, eligible=count, observed, partial, requests=b.requests, points=b.cost, bytes=b.bytes, "review evidence");
        remaining = b.remaining;
    }
}

/// The analyzer's routine `--closed-days`. A snapshot listing a longer window
/// is a backfill, imported into the service from its file and never posted.
pub const CLOSED_DAYS: u32 = 30;

/// Closures this recent are given up only when nothing else fits: the morning
/// digests count those since the previous morning, and in the week before it.
const RECENT_CLOSED: TimeDelta = TimeDelta::days(14);

/// Bound the very bytes shared by the static site and the ingest request.
///
/// Over `limit`, in this order and only as far as needed: the oldest closed
/// PRs older than [`RECENT_CLOSED`], review evidence, stacks, then the recent
/// closed PRs, oldest first. Open PRs are never dropped, so open PR data that
/// exceeds `limit` on its own is returned over it. A backfill keeps its closed
/// PRs whatever its size.
pub fn fit_snapshot(board: &mut Dashboard, limit: usize) -> Result<String> {
    let full = serde_json::to_vec(&board)?.len();
    let rows = board.closed.len();
    let backfill = board
        .closed_since
        .is_some_and(|at| board.generated_at - at > TimeDelta::days(CLOSED_DAYS.into()));
    if !backfill {
        drop_oldest_closed(board, limit, board.generated_at - RECENT_CLOSED)?;
    }
    let mut data = shed_open_details(board, limit)?;
    if !backfill && data.len() > limit {
        drop_oldest_closed(board, limit, DateTime::<Utc>::MAX_UTC)?;
        data = serde_json::to_string(board)?;
    }
    if data.len() < full {
        tracing::warn!(
            limit,
            before = full,
            after = data.len(),
            closed_dropped = rows - board.closed.len(),
            closed_since = ?board.closed_since,
            "dashboard data trimmed to fit the size limit"
        );
    }
    if data.len() > limit {
        tracing::warn!(
            limit,
            bytes = data.len(),
            "dashboard data is over the size limit; a post of it would be refused"
        );
    }
    Ok(data)
}

/// Drop the oldest of the PRs closed before `before`, as few as make the
/// snapshot fit, and move `closed_since` past them: the shorter list must not
/// claim a window it no longer covers. PRs closed in the same second go
/// together, so the list stays exactly those closed since `closed_since`.
fn drop_oldest_closed(board: &mut Dashboard, limit: usize, before: DateTime<Utc>) -> Result<()> {
    let size = serde_json::to_vec(&board)?.len();
    if size <= limit {
        return Ok(());
    }
    // The field's bytes in the snapshot; an absent one takes none.
    let field = |since: Option<DateTime<Utc>>| -> Result<usize> {
        Ok(match since {
            Some(at) => r#","closed_since":"#.len() + serde_json::to_vec(&at)?.len(),
            None => 0,
        })
    };
    let had = field(board.closed_since)?;
    let mut oldest: Vec<_> = board
        .closed
        .iter()
        .filter(|c| c.closed_at < before)
        .collect();
    oldest.sort_by_key(|c| c.closed_at);
    let mut freed = 0;
    let mut cut = None;
    for c in oldest {
        freed += serde_json::to_vec(c)?.len() + 1;
        // GitHub's times are whole seconds, so nothing closed lies between.
        let since = (c.closed_at + TimeDelta::seconds(1)).min(board.generated_at);
        cut = Some((c.closed_at, since));
        if size + field(Some(since))? <= limit + had + freed {
            break;
        }
    }
    if let Some((last, since)) = cut {
        board.closed.retain(|c| c.closed_at > last);
        board.closed_since = Some(since);
    }
    Ok(())
}

/// Shed the open PRs' optional details until the snapshot fits: review
/// evidence from the last PR backwards, then every stack.
fn shed_open_details(board: &mut Dashboard, limit: usize) -> Result<String> {
    let mut size = serde_json::to_vec(&board)?.len();
    for pr in board.prs.iter_mut().rev() {
        if size <= limit {
            break;
        }
        if let Some(obs) = &mut pr.review_evidence {
            for p in [&mut obs.rabbit, &mut obs.pasta] {
                while size > limit {
                    let Some(finding) = p.findings.pop() else {
                        break;
                    };
                    let previously_complete = std::mem::replace(&mut p.threads_complete, false);
                    size -=
                        serde_json::to_vec(&finding)?.len() + usize::from(!p.findings.is_empty());
                    size += usize::from(previously_complete);
                }
            }
            if size > limit {
                size -= serde_json::to_vec(obs)?.len() + ",\"review_evidence\":".len();
                pr.review_evidence = None;
            }
        }
    }
    if size > limit && board.prs.iter().any(|p| p.stack.is_some()) {
        for p in &mut board.prs {
            p.stack = None;
        }
        return Ok(serde_json::to_string(board)?);
    }
    let data = serde_json::to_string(board)?;
    if data.len() != size {
        bail!("inconsistent dashboard size calculation");
    }
    Ok(data)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::fetcher::tests::serve_http;
    use crate::review_evidence::complete;

    fn board() -> Dashboard {
        let (_, data) = include_str!("../../tests/snapshots/end_to_end__dashboard.snap")
            .split_once("\n---\n")
            .unwrap();
        serde_json::from_str(data).unwrap()
    }

    #[tokio::test]
    async fn quota_reserve_and_rate_limit_across_repositories_preserve_the_core_snapshot() {
        for (quota, attempts) in [(500, 0), (1000, 1)] {
            let (url, requests) = serve_http(|_| (429, "rate limited".into()));
            let fetcher = Fetcher::new("t").unwrap().with_endpoint(url);
            fetcher.charge(&json!({"data":{"rateLimit":{"remaining":quota,"cost":1}}}));
            let mut d = board();
            let before = serde_json::to_string(&d).unwrap();
            let mut facts: HashMap<String, HashMap<u64, PrFacts>> = HashMap::new();
            for pr in &d.prs {
                facts.entry(pr.repo.clone()).or_default().insert(
                    pr.number,
                    PrFacts {
                        node_id: Some(pr.key.clone()),
                        head: Some("a".repeat(40)),
                        ..Default::default()
                    },
                );
            }
            assert!(facts.len() > 1);
            enrich(&mut d, &facts, &fetcher, None).await;
            assert_eq!(requests.lock().unwrap().len(), attempts);
            assert_eq!(fit_snapshot(&mut d, 1 << 20).unwrap(), before);
        }
    }

    #[tokio::test]
    async fn a_core_rate_limit_overrides_an_earlier_healthy_quota() {
        for status in [200, 429] {
            let (url, requests) = serve_http(move |_| {
                (
                    status,
                    json!({"errors":[{"type":"RATE_LIMITED"}]}).to_string(),
                )
            });
            let fetcher = Fetcher::new("t")
                .unwrap()
                .with_endpoint(url)
                .without_backoff();
            fetcher.charge(&json!({"data":{"rateLimit":{"remaining":900,"cost":1}}}));
            assert!(fetcher
                .fetch_all_open_prs("dashpay", "platform")
                .await
                .is_err());
            let used = requests.lock().unwrap().len();
            let mut d = board();
            let pr = &d.prs[0];
            let facts = HashMap::from([(
                pr.repo.clone(),
                HashMap::from([(
                    pr.number,
                    PrFacts {
                        node_id: Some("test".into()),
                        head: Some("a".repeat(40)),
                        ..Default::default()
                    },
                )]),
            )]);
            enrich(&mut d, &facts, &fetcher, None).await;
            assert_eq!(requests.lock().unwrap().len(), used);
        }
    }

    #[tokio::test]
    async fn a_race_discards_the_composite_and_an_overlapping_page_remains_partial() {
        for race in [true, false] {
            let mut pr: Value =
                serde_json::from_str(include_str!("../../tests/fixtures/review_6775.json"))
                    .unwrap();
            pr["pasta"]["pageInfo"]["hasPreviousPage"] = json!(true);
            pr["pasta"]["pageInfo"]["startCursor"] = json!("older");
            let mut answer = pr.clone();
            answer["page"] = pr["pasta"].clone();
            if race {
                answer["headRefOid"] = json!("b".repeat(40));
            }
            let (endpoint, requests) = serve_http(move |_| {
                (
                    200,
                    json!({"data":{"node":answer,"rateLimit":{"remaining":900,"cost":1}}})
                        .to_string(),
                )
            });
            let client = reqwest::Client::new();
            let mut b = Budget {
                client: &client,
                endpoint: &endpoint,
                stopped: false,
                deadline: Instant::now() + Duration::from_secs(3),
                requests: 0,
                remaining: Some(901),
                cost: 0,
                bytes: 0,
            };
            deepen(&mut b, &mut pr).await;
            assert_eq!(requests.lock().unwrap().len(), 1);
            if race {
                assert!(pr.is_null());
            } else {
                assert!(!complete(&pr["pasta"], true, "fullDatabaseId"));
                assert_eq!(nodes(&pr["pasta"]).len(), 2);
            }
        }
    }

    #[tokio::test]
    async fn irrelevant_reply_pages_leave_the_budget_for_attributable_reviewers() {
        let mut pr: Value =
            serde_json::from_str(include_str!("../../tests/fixtures/review_6775.json")).unwrap();
        let supported = pr["reviewThreads"]["nodes"][0].clone();
        let mut human = supported.clone();
        human["id"] = json!("human");
        human["comments"]["nodes"][0]["author"] = pr["author"].clone();
        let mut unknown = human.clone();
        unknown["id"] = json!("unknown");
        unknown["comments"]["nodes"][0]["author"] = Value::Null;
        pr["reviewThreads"]["nodes"] = json!([human, unknown, supported]);
        pr["reviewThreads"]["totalCount"] = json!(3);
        for thread in pr["reviewThreads"]["nodes"].as_array_mut().unwrap() {
            thread["comments"]["nodes"]
                .as_array_mut()
                .unwrap()
                .truncate(1);
            thread["comments"]["pageInfo"] = json!({"hasNextPage":true,"endCursor":"next"});
        }
        let original: Value =
            serde_json::from_str(include_str!("../../tests/fixtures/review_6775.json")).unwrap();
        let mut replies = original["reviewThreads"]["nodes"][0]["comments"].clone();
        replies["nodes"].as_array_mut().unwrap().remove(0);
        let supported_id = pr["reviewThreads"]["nodes"][2]["id"].clone();
        let response = json!({"data":{"rateLimit":{"cost":1,"remaining":900},"node":{
            "id":supported_id,"pullRequest":{"headRefOid":pr["headRefOid"],"updatedAt":pr["updatedAt"]},"page":replies}}});
        let (endpoint, requests) = serve_http(move |_| (200, response.to_string()));
        let client = reqwest::Client::new();
        let mut b = Budget {
            client: &client,
            endpoint: &endpoint,
            stopped: false,
            deadline: Instant::now() + Duration::from_secs(3),
            requests: REQUESTS - 1,
            remaining: Some(901),
            cost: 0,
            bytes: 0,
        };
        deepen(&mut b, &mut pr).await;
        let requested = requests.lock().unwrap();
        assert_eq!(requested.len(), 1);
        assert_eq!(requested[0]["variables"]["id"], supported_id);
        let obs = observation(
            &pr,
            "dashpay/platform",
            6775,
            pr["headRefOid"].as_str().unwrap(),
        )
        .unwrap();
        assert!(!obs.pasta.threads_complete && !obs.rabbit.threads_complete);
        assert!(obs.pasta.findings[0].replies_complete);
        pr["reviewThreads"]["nodes"]
            .as_array_mut()
            .unwrap()
            .remove(1);
        pr["reviewThreads"]["totalCount"] = json!(2);
        let obs = observation(
            &pr,
            "dashpay/platform",
            6775,
            pr["headRefOid"].as_str().unwrap(),
        )
        .unwrap();
        assert!(obs.pasta.threads_complete && obs.rabbit.threads_complete);
        assert!(
            !partial_observation(&obs),
            "irrelevant replies must not inflate the rollout partial counter"
        );
    }

    #[test]
    fn compaction_keeps_core_bytes_and_qualifies_truncated_evidence() {
        let mut d = board();
        // No old closed PRs to give up ahead of the evidence.
        d.closed.clear();
        let before = serde_json::to_string(&d).unwrap();
        let n: Value =
            serde_json::from_str(include_str!("../../tests/fixtures/review_6775.json")).unwrap();
        d.prs[0].review_evidence = observation(
            &n,
            "dashpay/platform",
            6775,
            n["headRefOid"].as_str().unwrap(),
        );
        let full = serde_json::to_vec(&d).unwrap().len();
        let compact = fit_snapshot(&mut d, full - 5).unwrap();
        assert!(compact.len() < full);
        let p = &d.prs[0].review_evidence.as_ref().unwrap().pasta;
        assert!(!p.threads_complete && p.findings.is_empty());
        assert_eq!(fit_snapshot(&mut d, before.len()).unwrap(), before);
    }
    /// Priority is core data: fitting a snapshot to the ingest limit sheds
    /// review evidence but keeps every row's priority, each of its three
    /// cases reads back as written, and a row's priority costs at most the
    /// bytes of `,"priority":"critical"`.
    #[test]
    fn a_fitted_snapshot_keeps_every_priority_and_reads_back() {
        use crate::dashboard::Priority;
        let limit = 1024 * 1024;
        let mut d = board();
        let bare = serde_json::to_vec(&d).unwrap().len();
        for (i, p) in d.prs.iter_mut().enumerate() {
            p.priority = match i % 3 {
                0 => Some(Some(Priority::ALL[i % 4])),
                1 => Some(None),
                _ => None,
            };
        }
        let expected: Vec<_> = d.prs.iter().map(|p| p.priority).collect();
        let marked = serde_json::to_vec(&d).unwrap().len();
        let per_row = r#","priority":"critical""#.len();
        assert!(marked <= bare + per_row * d.prs.len());
        assert!(
            marked < limit / 10,
            "{marked} bytes is well within the ingest limit"
        );
        let node: Value =
            serde_json::from_str(include_str!("../../tests/fixtures/review_6775.json")).unwrap();
        d.prs[0].review_evidence = observation(
            &node,
            "dashpay/platform",
            6775,
            node["headRefOid"].as_str().unwrap(),
        );
        let full = serde_json::to_vec(&d).unwrap().len();
        let fitted = fit_snapshot(&mut d, full - 5).unwrap();
        assert!(fitted.len() < full && fitted.len() <= limit);
        let read: Dashboard = serde_json::from_str(&fitted).unwrap();
        let read: Vec<_> = read.prs.iter().map(|p| p.priority).collect();
        assert_eq!(read, expected);
        let json: Value = serde_json::from_str(&fitted).unwrap();
        assert_eq!(json["prs"][0]["priority"], "critical");
        assert!(json["prs"][1]["priority"].is_null());
        assert!(json["prs"][2].get("priority").is_none());
    }

    #[test]
    fn a_nearly_full_snapshot_keeps_stack_positions_and_never_loses_core_prs() {
        use crate::stacks::Stack;
        let mut d = board();
        d.closed_since = Some(d.generated_at - TimeDelta::days(365));
        let limit = 1024 * 1024;
        let original = serde_json::to_vec(&d).unwrap().len();
        let mut closed = d.closed[0].clone();
        closed.number = 100_000;
        closed.key = format!("{}#{}", closed.repo, closed.number);
        let row_bytes = serde_json::to_vec(&closed).unwrap().len() + 1;
        let available = limit - original - 128;
        for _ in 0..available / row_bytes {
            d.closed.push(closed.clone());
            closed.number += 1;
            closed.key = format!("{}#{}", closed.repo, closed.number);
        }
        d.prs[0].title.push_str(&"x".repeat(available % row_bytes));
        let core = serde_json::to_string(&d).unwrap();
        d.prs[0].stack = Some(Stack {
            number: 6913,
            position: 1,
            size: 7,
            closed: 0,
        });
        let node: Value =
            serde_json::from_str(include_str!("../../tests/fixtures/review_6775.json")).unwrap();
        d.prs[0].review_evidence = observation(
            &node,
            "dashpay/platform",
            6775,
            node["headRefOid"].as_str().unwrap(),
        );
        assert!(serde_json::to_vec(&d).unwrap().len() > limit);
        assert!(fit_snapshot(&mut d, limit).unwrap().len() <= limit);
        assert_eq!(d.prs[0].stack.unwrap().number, 6913);
        assert_eq!(fit_snapshot(&mut d, core.len()).unwrap(), core);
        assert_eq!(
            fit_snapshot(&mut d, 1).unwrap(),
            core,
            "legacy core-only backfills"
        );
    }

    const MIB: usize = 1024 * 1024;

    fn length(d: &Dashboard) -> usize {
        serde_json::to_vec(d).unwrap().len()
    }

    fn with_evidence(d: &mut Dashboard) {
        let node: Value =
            serde_json::from_str(include_str!("../../tests/fixtures/review_6775.json")).unwrap();
        d.prs[0].review_evidence = observation(
            &node,
            "dashpay/platform",
            6775,
            node["headRefOid"].as_str().unwrap(),
        );
    }

    /// A routine run's board with `open` open PRs and `rows` closed PRs, each
    /// with reviews, closed evenly over the `days` before it. Their order in
    /// the list, by number, is unrelated to the order they closed in.
    fn busy_board(open: usize, rows: usize, days: i64) -> Dashboard {
        let mut d = board();
        d.closed_since = Some(d.generated_at - TimeDelta::days(30));
        let pr = d.prs[0].clone();
        for i in d.prs.len()..open {
            let mut next = pr.clone();
            next.number = 200_000 + i as u64;
            next.key = format!("{}#{}", next.repo, next.number);
            d.prs.push(next);
        }
        let template = d.closed[1].clone();
        assert!(!template.reviews.is_empty());
        let step = days * 86_400 / rows as i64;
        d.closed = (0..rows)
            .map(|i| {
                let mut c = template.clone();
                c.number = 100_000 + i as u64;
                c.key = format!("{}#{}", c.repo, c.number);
                // 7919 is prime to every `rows` used here: a permutation.
                let age = (i * 7919 % rows) as i64;
                c.closed_at = d.generated_at - TimeDelta::seconds(age * step + 1);
                c.merged_at = Some(c.closed_at);
                c
            })
            .collect();
        d
    }

    /// The closed PRs kept are exactly the newest ones, and `closed_since`
    /// claims no window that a dropped one falls in.
    fn assert_newest_kept(full: &Dashboard, fitted: &Dashboard) {
        let kept: HashSet<&str> = fitted.closed.iter().map(|c| c.key.as_str()).collect();
        let since = fitted.closed_since.unwrap();
        for c in &full.closed {
            assert_eq!(kept.contains(c.key.as_str()), c.closed_at >= since, "{c:?}");
        }
        assert!(since <= fitted.generated_at);
        let order: Vec<_> = full
            .closed
            .iter()
            .filter(|c| kept.contains(c.key.as_str()))
            .collect();
        assert_eq!(order, fitted.closed.iter().collect::<Vec<_>>());
    }

    #[test]
    fn an_oversized_closed_history_is_trimmed_oldest_first() {
        let mut d = busy_board(168, 1800, 30);
        let full = d.clone();
        assert!(serde_json::to_vec(&d.closed).unwrap().len() > 800 * 1024);
        assert!(length(&d) > MIB);

        let data = fit_snapshot(&mut d, MIB).unwrap();

        assert!(data.len() <= MIB, "{} bytes", data.len());
        assert!(data.len() > MIB - 4096, "no more is dropped than needed");
        let read: Dashboard = serde_json::from_str(&data).unwrap();
        assert_eq!(read.prs, full.prs);
        assert_eq!(read.people, full.people);
        assert!(!read.closed.is_empty() && read.closed.len() < full.closed.len());
        assert_newest_kept(&full, &read);
    }

    #[test]
    fn old_closed_history_goes_before_open_pr_details() {
        let mut d = busy_board(168, 1800, 30);
        with_evidence(&mut d);
        d.prs[0].stack = Some(crate::stacks::Stack {
            number: 6913,
            position: 1,
            size: 7,
            closed: 0,
        });
        let full = d.clone();

        assert!(fit_snapshot(&mut d, MIB).unwrap().len() <= MIB);

        assert_eq!(d.prs, full.prs, "stacks and evidence are kept whole");
        assert_newest_kept(&full, &d);
        assert!(d.closed_since.unwrap() < d.generated_at - TimeDelta::days(14));
    }

    #[test]
    fn recent_closures_outlast_review_evidence() {
        let mut d = busy_board(10, 100, 13);
        with_evidence(&mut d);
        let full = d.clone();

        let limit = length(&d) - 5;
        assert!(fit_snapshot(&mut d, limit).unwrap().len() <= limit);
        assert_eq!(d.closed, full.closed);
        assert_eq!(d.closed_since, full.closed_since);
        assert_ne!(d.prs[0].review_evidence, full.prs[0].review_evidence);

        // Too little room even without the optional details: the oldest
        // recent closures go last.
        let mut bare = full.clone();
        bare.prs[0].review_evidence = None;
        let limit = length(&bare) - 5_000;
        assert!(fit_snapshot(&mut d, limit).unwrap().len() <= limit);
        assert!(d.prs[0].review_evidence.is_none());
        assert_eq!(d.prs, bare.prs);
        assert_newest_kept(&bare, &d);
    }

    #[test]
    fn a_snapshot_exactly_at_the_limit_is_untouched_and_one_byte_over_sheds_the_oldest() {
        let mut d = busy_board(10, 100, 30);
        let full = d.clone();
        let before = serde_json::to_string(&d).unwrap();
        assert_eq!(fit_snapshot(&mut d, before.len()).unwrap(), before);
        assert_eq!(d, full);

        assert!(fit_snapshot(&mut d, before.len() - 1).unwrap().len() < before.len());
        assert_eq!(d.closed.len(), 99);
        assert_newest_kept(&full, &d);
    }

    /// Moving `closed_since` changes its length: a fraction of a second is
    /// shed with it, and a list that had none gains the whole field. Either
    /// counts towards the fit, to the byte.
    #[test]
    fn the_change_in_closed_since_counts_towards_the_fit() {
        let mut full = board();
        let mut old = full.closed[1].clone();
        old.closed_at = full.generated_at - TimeDelta::days(9);
        let mut new = old.clone();
        new.number += 1;
        new.key = format!("{}#{}", new.repo, new.number);
        new.closed_at = full.generated_at - TimeDelta::hours(1);
        full.closed = vec![old.clone(), new.clone()];
        let fractional = full.generated_at - TimeDelta::days(30) + TimeDelta::milliseconds(123);

        for since in [Some(fractional), None] {
            full.closed_since = since;
            let mut one_row = full.clone();
            one_row.closed = vec![new.clone()];
            one_row.closed_since = Some(old.closed_at + TimeDelta::seconds(1));
            let limit = length(&one_row);

            let mut d = full.clone();
            assert_eq!(fit_snapshot(&mut d, limit).unwrap().len(), limit);
            assert_eq!(d, one_row, "from {since:?}");

            let mut d = full.clone();
            assert!(fit_snapshot(&mut d, limit - 1).unwrap().len() < limit);
            assert!(d.closed.is_empty(), "from {since:?}");
        }
    }

    #[test]
    fn a_limit_below_the_open_prs_empties_the_history_and_keeps_every_open_pr() {
        let mut d = busy_board(10, 100, 30);
        let full = d.clone();

        let data = fit_snapshot(&mut d, 1).unwrap();

        let read: Dashboard = serde_json::from_str(&data).unwrap();
        assert!(read.closed.is_empty());
        assert_eq!(read.prs, full.prs);
        // The newest dropped closure is a second before the run.
        assert_eq!(read.closed_since, Some(full.generated_at));

        // Nothing left to drop: an empty history is left as it is.
        assert_eq!(fit_snapshot(&mut d, 1).unwrap(), data);
    }

    /// A one-time year's backfill is imported into the service from its file,
    /// never posted, so its closed PRs are all it is for.
    #[test]
    fn a_backfill_keeps_its_whole_history() {
        let mut d = busy_board(10, 100, 365);
        d.closed_since = Some(d.generated_at - TimeDelta::days(365));
        let full = d.clone();

        fit_snapshot(&mut d, 1).unwrap();

        assert_eq!(d.closed, full.closed);
        assert_eq!(d.closed_since, full.closed_since);
    }
}
