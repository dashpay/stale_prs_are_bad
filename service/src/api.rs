//! The public read API, `/api/v1`. Everything is answered from the latest
//! view in the store: no request reaches GitHub, and an unknown login or PR
//! is a 404, never a lookup.
//!
//! Each response carries a strong ETag: a hash of its exact bytes. A
//! matching `If-None-Match` is answered 304. Nothing else goes into the
//! tag, so a restored backup or a redeploy can never pair an old tag with
//! new bytes.

use crate::app::{ApiError, AppState};
use crate::snapshot::{is_login, is_repo};
use crate::{digest, slack};
use axum::extract::rejection::{PathRejection, QueryRejection};
use axum::extract::{Path, Query, State};
use axum::http::{header, HeaderMap, HeaderValue, StatusCode};
use axum::response::{IntoResponse, Response};
use pr_hygiene::dashboard::{Lateness, PrOut, Priority, Stage};
use serde::Deserialize;
use serde_json::json;
use sha2::{Digest, Sha256};
use std::collections::HashSet;
use std::fmt::Write;
use std::sync::Arc;

/// Headers on every public response: readable from any origin, never a
/// cookie, cacheable when it succeeded.
pub async fn public_headers(mut res: Response) -> Response {
    let cacheable = res.status().is_success() || res.status() == StatusCode::NOT_MODIFIED;
    let h = res.headers_mut();
    h.remove(header::SET_COOKIE);
    h.insert(
        header::ACCESS_CONTROL_ALLOW_ORIGIN,
        HeaderValue::from_static("*"),
    );
    h.insert(
        header::ACCESS_CONTROL_EXPOSE_HEADERS,
        HeaderValue::from_static("ETag"),
    );
    h.insert(
        header::X_CONTENT_TYPE_OPTIONS,
        HeaderValue::from_static("nosniff"),
    );
    h.insert(
        header::CACHE_CONTROL,
        HeaderValue::from_static(if cacheable {
            "public, max-age=60"
        } else {
            "no-store"
        }),
    );
    res
}

/// `OPTIONS` on any public endpoint: a browser asks before a cross-origin
/// GET that carries `If-None-Match`, which is not a CORS-safelisted header.
pub async fn preflight() -> Response {
    (
        StatusCode::NO_CONTENT,
        [
            (header::ACCESS_CONTROL_ALLOW_METHODS, "GET, OPTIONS"),
            (header::ACCESS_CONTROL_ALLOW_HEADERS, "If-None-Match"),
            (header::ACCESS_CONTROL_MAX_AGE, "86400"),
        ],
    )
        .into_response()
}

/// A strong validator for exactly these bytes.
fn etag(body: &[u8]) -> String {
    let mut tag = String::with_capacity(66);
    tag.push('"');
    for byte in Sha256::digest(body) {
        // Writing to a String cannot fail.
        let _ = write!(tag, "{byte:02x}");
    }
    tag.push('"');
    tag
}

/// `body` with its ETag, or a bodiless 304 when the client already holds it.
fn cacheable(headers: &HeaderMap, content_type: &'static str, body: Vec<u8>) -> Response {
    let tag = etag(&body);
    let held = headers
        .get_all(header::IF_NONE_MATCH)
        .iter()
        .filter_map(|v| v.to_str().ok())
        .flat_map(|v| v.split(','))
        .map(str::trim)
        .any(|t| t == "*" || t == tag || t.strip_prefix("W/") == Some(tag.as_str()));
    let mut res = if held {
        StatusCode::NOT_MODIFIED.into_response()
    } else {
        ([(header::CONTENT_TYPE, content_type)], body).into_response()
    };
    if let Ok(value) = HeaderValue::from_str(&tag) {
        res.headers_mut().insert(header::ETAG, value);
    }
    res
}

fn json_response(headers: &HeaderMap, body: &serde_json::Value) -> Response {
    // Serializing a `Value` cannot fail.
    let bytes = serde_json::to_vec(body).unwrap_or_default();
    cacheable(headers, "application/json", bytes)
}

fn text_response(status: StatusCode, body: String) -> Response {
    (
        status,
        [(header::CONTENT_TYPE, "text/plain; charset=utf-8")],
        body,
    )
        .into_response()
}

fn query<T>(q: Result<Query<T>, QueryRejection>) -> Result<T, ApiError> {
    q.map(|Query(q)| q)
        .map_err(|e| ApiError::bad_request(e.body_text()))
}

/// For endpoints that take no parameters: any parameter is a mistake.
#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct NoParams {}

#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct PrsQuery {
    repo: Option<String>,
    area: Option<String>,
    stage: Option<Stage>,
    author: Option<String>,
    reviewer: Option<String>,
    late: Option<bool>,
    priority: Option<PriorityFilter>,
}

/// `?priority=`: one level, or `none` for PRs whose labels were read and
/// carry no priority. A PR whose priority is unknown matches neither.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Deserialize)]
#[serde(rename_all = "lowercase")]
enum PriorityFilter {
    Critical,
    High,
    Medium,
    Low,
    #[serde(rename = "none")]
    Unlabeled,
}

impl PriorityFilter {
    fn matches(self, pr: &PrOut) -> bool {
        let want = match self {
            PriorityFilter::Critical => Some(Priority::Critical),
            PriorityFilter::High => Some(Priority::High),
            PriorityFilter::Medium => Some(Priority::Medium),
            PriorityFilter::Low => Some(Priority::Low),
            PriorityFilter::Unlabeled => None,
        };
        pr.priority == Some(want)
    }
}

impl PrsQuery {
    fn check(&self) -> Result<(), ApiError> {
        if self.repo.as_deref().is_some_and(|r| !is_repo(r)) {
            return Err(ApiError::bad_request("repo: expected owner/name"));
        }
        for (name, login) in [("author", &self.author), ("reviewer", &self.reviewer)] {
            if login.as_deref().is_some_and(|l| !is_login(l)) {
                return Err(ApiError::bad_request(format!("{name}: not a GitHub login")));
            }
        }
        Ok(())
    }
}

/// `GET /api/v1/prs`: open PRs, filtered. Every filter given must match.
pub async fn prs(
    State(state): State<Arc<AppState>>,
    headers: HeaderMap,
    q: Result<Query<PrsQuery>, QueryRejection>,
) -> Result<Response, ApiError> {
    let q = query(q)?;
    q.check()?;
    let view = state.view().await?;
    let owed: Option<HashSet<&str>> = q.reviewer.as_deref().map(|login| {
        view.person(login)
            .map(|p| p.owes.iter().map(|o| o.pr.as_str()).collect())
            .unwrap_or_default()
    });
    let eq = |a: &str, b: &Option<String>| b.as_deref().is_none_or(|b| a.eq_ignore_ascii_case(b));
    let prs: Vec<&PrOut> = view
        .prs
        .iter()
        .filter(|p| eq(&p.repo, &q.repo))
        .filter(|p| q.area.as_ref().is_none_or(|a| p.areas.contains(a)))
        .filter(|p| q.stage.is_none_or(|s| p.stage == s))
        .filter(|p| {
            q.author.as_deref().is_none_or(|a| {
                p.author
                    .as_deref()
                    .is_some_and(|x| x.eq_ignore_ascii_case(a))
            })
        })
        .filter(|p| owed.as_ref().is_none_or(|o| o.contains(p.key.as_str())))
        .filter(|p| {
            q.late.is_none_or(|late| {
                late == matches!(p.lateness, Some(Lateness::Late | Lateness::VeryLate))
            })
        })
        .filter(|p| q.priority.is_none_or(|want| want.matches(p)))
        .collect();
    Ok(json_response(
        &headers,
        &json!({
            "generated_at": view.generated_at,
            "stale_repos": view.stale_repos(),
            "prs": prs,
        }),
    ))
}

/// `GET /api/v1/prs/{owner}/{repo}/{number}`: one PR with the stage changes
/// recorded for it.
pub async fn pr(
    State(state): State<Arc<AppState>>,
    headers: HeaderMap,
    path: Result<Path<(String, String, u64)>, PathRejection>,
    q: Result<Query<NoParams>, QueryRejection>,
) -> Result<Response, ApiError> {
    query(q)?;
    let Path((owner, name, number)) =
        path.map_err(|_| ApiError::bad_request("expected /prs/{owner}/{repo}/{number}"))?;
    let repo = format!("{owner}/{name}");
    if !is_repo(&repo) {
        return Err(ApiError::bad_request("repo: expected owner/name"));
    }
    let view = state.view().await?;
    let Some(pr) = view
        .prs
        .iter()
        .find(|p| p.number == number && p.repo.eq_ignore_ascii_case(&repo))
    else {
        return Err(ApiError::not_found(format!(
            "{repo}#{number} is not an open PR here"
        )));
    };
    let stored_repo = pr.repo.clone();
    let as_of = view.version;
    let changes = state
        .read(move |reader| reader.stage_changes(&stored_repo, number, as_of))
        .await?;
    Ok(json_response(
        &headers,
        &json!({
            "generated_at": view.generated_at,
            "stale": view.repo(&pr.repo).is_some_and(|r| r.stale),
            "pr": pr,
            "stage_changes": changes,
        }),
    ))
}

/// `GET /api/v1/people`: everyone, by name. What each owes and holds — and
/// nothing that ranks them.
pub async fn people(
    State(state): State<Arc<AppState>>,
    headers: HeaderMap,
    q: Result<Query<NoParams>, QueryRejection>,
) -> Result<Response, ApiError> {
    query(q)?;
    let view = state.view().await?;
    let mut people: Vec<_> = view.people.iter().collect();
    people.sort_by_key(|p| p.login.to_ascii_lowercase());
    Ok(json_response(
        &headers,
        &json!({
            "generated_at": view.generated_at,
            "stale_repos": view.stale_repos(),
            "people": people,
        }),
    ))
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Deserialize)]
#[serde(rename_all = "lowercase")]
enum Format {
    Json,
    Text,
    /// Compact, linked and in Slack's markup, for the Slack poster.
    Slack,
    /// Accessible text plus native Block Kit blocks (personal DM or team digest).
    #[serde(rename = "slack-blocks")]
    SlackBlocks,
    /// Personal morning Blocks digest v2 with queue-movement table and
    /// best next action (`/api/v1/people/{login}` only).
    #[serde(rename = "slack-blocks-v2")]
    SlackBlocksV2,
}

#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct FormatQuery {
    format: Option<Format>,
}

/// `GET /api/v1/people/{login}`: what one person owes, oldest first, and
/// what they hold; `?format=text` is the digest, `?format=slack` its Slack
/// message.
pub async fn person(
    State(state): State<Arc<AppState>>,
    headers: HeaderMap,
    Path(login): Path<String>,
    q: Result<Query<FormatQuery>, QueryRejection>,
) -> Result<Response, ApiError> {
    let format = query(q)?.format.unwrap_or(Format::Json);
    if !is_login(&login) {
        return Err(ApiError::bad_request("not a GitHub login"));
    }
    if format == Format::SlackBlocksV2 {
        return match state.personal_blocks_v2(&login).await? {
            Some(payload) => Ok(json_response(&headers, &payload)),
            None => Ok(
                ApiError::not_found(format!("{login} is not in the PR Hygiene data"))
                    .into_response(),
            ),
        };
    }
    let view = state.view().await?;
    let Some(person) = view.person(&login) else {
        return Ok(match format {
            Format::Text | Format::Slack => text_response(
                StatusCode::NOT_FOUND,
                format!(
                    "PR Hygiene digest v{}: {login} is not in the PR Hygiene data\n",
                    digest::VERSION
                ),
            ),
            Format::Json | Format::SlackBlocks | Format::SlackBlocksV2 => {
                ApiError::not_found(format!("{login} is not in the PR Hygiene data"))
                    .into_response()
            }
        });
    };
    let body = match format {
        Format::Text => Some(digest::person(&view, person)),
        Format::Slack => Some(slack::person(&view, person, &state.ingest.audience)),
        Format::SlackBlocks => {
            return Ok(json_response(
                &headers,
                &slack::person_blocks(&view, person, &state.ingest.audience),
            ))
        }
        Format::SlackBlocksV2 => unreachable!(),
        Format::Json => None,
    };
    if let Some(body) = body {
        return Ok(cacheable(
            &headers,
            "text/plain; charset=utf-8",
            body.into_bytes(),
        ));
    }
    let owes: Vec<_> = digest::owed_oldest_first(&view, person)
        .into_iter()
        .map(|(o, pr)| json!({ "pr": pr, "areas": o.areas, "rereview": o.rereview }))
        .collect();
    let authored = digest::authored(&view, person);
    Ok(json_response(
        &headers,
        &json!({
            "generated_at": view.generated_at,
            "stale_repos": view.stale_repos(),
            "person": person,
            "owes": owes,
            "has_authored_review_wait": authored.iter().any(|pr| digest::awaiting_review(&view, pr)),
            "authored": authored,
        }),
    ))
}

/// `GET /api/v1/digest`: the team's digest as text; `?format=slack` is the
/// Slack channel's summary; `?format=slack-blocks` is the native Block Kit
/// team progress digest. All link to the board at the service's own URL, the
/// token audience.
pub async fn team_digest(
    State(state): State<Arc<AppState>>,
    headers: HeaderMap,
    q: Result<Query<FormatQuery>, QueryRejection>,
) -> Result<Response, ApiError> {
    let format = query(q)?.format.unwrap_or(Format::Text);
    if matches!(format, Format::Json | Format::SlackBlocksV2) {
        return Err(ApiError::bad_request("format: text, slack or slack-blocks"));
    }
    if format == Format::SlackBlocks {
        let payload = state.team_blocks().await?;
        return Ok(json_response(&headers, &payload));
    }
    let view = state.view().await?;
    let body = match format {
        Format::Text => digest::team(&view, &state.ingest.audience),
        Format::Slack => slack::team(&view, &state.ingest.audience),
        Format::Json | Format::SlackBlocks | Format::SlackBlocksV2 => unreachable!(),
    };
    Ok(cacheable(
        &headers,
        "text/plain; charset=utf-8",
        body.into_bytes(),
    ))
}

/// `GET /api/v1/repos`: each repository's freshness and mode.
pub async fn repos(
    State(state): State<Arc<AppState>>,
    headers: HeaderMap,
    q: Result<Query<NoParams>, QueryRejection>,
) -> Result<Response, ApiError> {
    query(q)?;
    let view = state.view().await?;
    Ok(json_response(
        &headers,
        &json!({
            "generated_at": view.generated_at,
            "received_at": view.received_at,
            "commit": view.commit,
            "repos": view.repos,
        }),
    ))
}

/// `GET /dashboard.json`: the whole merged view in the analyzer's own
/// contract, which is what the page reads — the same page that ran on GitHub
/// Pages runs here unchanged.
pub async fn dashboard(
    State(state): State<Arc<AppState>>,
    headers: HeaderMap,
    q: Result<Query<NoParams>, QueryRejection>,
) -> Result<Response, ApiError> {
    query(q)?;
    let view = state.view().await?;
    Ok(json_response(
        &headers,
        &json!({
            "schema_version": pr_hygiene::dashboard::SCHEMA_VERSION,
            "generated_at": view.generated_at,
            "commit": view.commit,
            "repos": view.repos,
            "idle_days": view.idle_days,
            "stages": view.stages,
            "prs": view.prs,
            "people": view.people,
        }),
    ))
}

/// `GET /api/v1/stages`: every stage in display order, whose move it is and
/// when it is late.
pub async fn stages(
    State(state): State<Arc<AppState>>,
    headers: HeaderMap,
    q: Result<Query<NoParams>, QueryRejection>,
) -> Result<Response, ApiError> {
    query(q)?;
    let view = state.view().await?;
    Ok(json_response(
        &headers,
        &json!({
            "idle_days": view.idle_days,
            "stages": view.stages,
        }),
    ))
}
