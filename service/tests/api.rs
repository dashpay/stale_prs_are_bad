//! The public read API, answered from the latest good data.

mod common;

use axum::body::Body;
use axum::http::{header, Request, StatusCode};
use common::*;
use pr_hygiene::dashboard::Dashboard;
use serde_json::{json, Value};

fn keys(prs: &Value) -> Vec<String> {
    prs["prs"]
        .as_array()
        .unwrap()
        .iter()
        .map(|p| p["key"].as_str().unwrap().to_string())
        .collect()
}

fn v2_list_count(v2: &Value, title: &str) -> usize {
    let prefix = format!("*{title} (");
    v2["blocks"]
        .as_array()
        .unwrap()
        .iter()
        .find_map(|b| {
            let text = b.get("text")?.get("text")?.as_str()?;
            let rest = text.strip_prefix(&prefix)?;
            let count_str = rest.split_once(")*")?.0;
            count_str.parse::<usize>().ok()
        })
        .unwrap_or_else(|| panic!("missing *{title} (N)* heading in v2 blocks: {v2}"))
}

async fn ingested() -> TestApp {
    let app = app();
    ingest(&app, &snapshot(5)).await;
    app
}

#[tokio::test]
async fn before_the_first_snapshot_there_is_nothing_to_serve() {
    let app = app();
    let (status, body) = get_json(&app, "/api/v1/prs").await;
    assert_eq!(status, StatusCode::SERVICE_UNAVAILABLE, "{body}");
    // Personal-only format is rejected with 400 before checking snapshot state.
    let (status, body) = get_json(&app, "/api/v1/digest?format=slack-blocks-v2").await;
    assert_eq!(status, StatusCode::BAD_REQUEST, "{body}");
    let (status, body) = get_json(&app, "/api/v1/digest?format=json").await;
    assert_eq!(status, StatusCode::BAD_REQUEST, "{body}");
}

#[tokio::test]
async fn prs_are_filtered_by_every_filter_given() {
    let app = ingested().await;
    let cases: &[(&str, &[&str])] = &[
        (
            "repo=dashpay/rust-dashcore",
            &["dashpay/rust-dashcore#101", "dashpay/rust-dashcore#102"],
        ),
        (
            "stage=review",
            &["dashpay/platform#3000", "dashpay/platform#9100"],
        ),
        ("stage=review&author=CAROL", &["dashpay/platform#3000"]),
        (
            "reviewer=quantumexplorer",
            &["dashpay/platform#3000", "dashpay/platform#9100"],
        ),
        ("reviewer=alice", &["dashpay/platform#3000"]),
        ("reviewer=nobody-here", &[]),
        (
            "late=true",
            &["dashpay/platform#3000", "dashpay/platform#7000"],
        ),
        ("late=true&stage=bots", &["dashpay/platform#7000"]),
        (
            "area=fallback",
            &[
                "dashpay/platform#3000",
                "dashpay/platform#3001",
                "dashpay/platform#9100",
                "dashpay/rust-dashcore#102",
            ],
        ),
        ("area=dash-spv", &["dashpay/rust-dashcore#101"]),
        (
            "area=fallback&repo=dashpay/rust-dashcore",
            &["dashpay/rust-dashcore#102"],
        ),
        ("area=validation", &[]),
        ("priority=critical", &["dashpay/platform#3000"]),
        ("priority=high", &["dashpay/platform#7000"]),
        ("priority=medium", &[]),
        ("priority=low", &[]),
        ("priority=critical&stage=bots", &[]),
        (
            "priority=high&late=true&stage=bots",
            &["dashpay/platform#7000"],
        ),
        (
            "priority=none&repo=dashpay/rust-dashcore",
            &["dashpay/rust-dashcore#101", "dashpay/rust-dashcore#102"],
        ),
    ];
    for (query, expected) in cases {
        let (status, body) = get_json(&app, &format!("/api/v1/prs?{query}")).await;
        assert_eq!(status, StatusCode::OK, "{query}: {body}");
        assert_eq!(keys(&body), *expected, "{query}");
    }
    let (_, all) = get_json(&app, "/api/v1/prs").await;
    let (_, on_time) = get_json(&app, "/api/v1/prs?late=false").await;
    assert_eq!(keys(&on_time).len(), keys(&all).len() - 2);
    // A PR whose priority is unknown is neither a level nor "none".
    let (_, none) = get_json(&app, "/api/v1/prs?priority=none").await;
    let none = keys(&none);
    for unknown in ["dashpay/platform#1234", "dashpay/platform#9100"] {
        assert!(keys(&all).contains(&unknown.to_string()));
        assert!(!none.contains(&unknown.to_string()), "{unknown}");
    }
    assert_eq!(none.len(), keys(&all).len() - 4);
}

#[tokio::test]
async fn an_unknown_or_malformed_parameter_is_a_400() {
    let app = ingested().await;
    for uri in [
        "/api/v1/prs?state=open",
        "/api/v1/prs?stage=sleeping",
        "/api/v1/prs?late=maybe",
        "/api/v1/prs?priority=urgent",
        "/api/v1/prs?priority=Critical",
        "/api/v1/prs?priority=",
        "/api/v1/prs?priority=high&priority=low",
        "/api/v1/prs?repo=platform",
        "/api/v1/prs?author=%3C%21channel%3E",
        "/api/v1/prs?repo=dashpay/platform&repo=dashpay/grovedb",
        "/api/v1/people?sort=lateness",
        "/api/v1/people/alice?format=html",
        "/api/v1/people/alice?login=bob",
        "/api/v1/people/not%20a%20login",
        "/api/v1/repos?x=1",
        "/api/v1/stages?x=1",
        "/api/v1/digest?format=json",
        "/api/v1/digest?format=html",
        "/api/v1/digest?format=slack-blocks-v2",
        "/api/v1/prs/dashpay/platform/3000?expand=all",
        "/api/v1/prs/dashpay/platform/latest",
    ] {
        let (status, body) = get_json(&app, uri).await;
        assert_eq!(status, StatusCode::BAD_REQUEST, "{uri}: {body}");
        assert!(body["error"].is_string(), "{uri}: {body}");
    }
}

#[tokio::test]
async fn responses_are_public_cacheable_and_revalidated_by_snapshot() {
    let app = ingested().await;
    let res = get(&app, "/api/v1/prs").await;
    assert_eq!(res.status(), StatusCode::OK);
    assert_eq!(res.headers()[header::ACCESS_CONTROL_ALLOW_ORIGIN], "*");
    assert!(res.headers().get(header::SET_COOKIE).is_none());
    let etag = res.headers()[header::ETAG].to_str().unwrap().to_string();

    let revalidate = |uri: &str, tag: &str| {
        Request::get(uri)
            .header(header::IF_NONE_MATCH, tag)
            .body(Body::empty())
            .unwrap()
    };
    let res = send(&app, revalidate("/api/v1/prs", &etag)).await;
    assert_eq!(res.status(), StatusCode::NOT_MODIFIED);
    assert_eq!(res.headers()[header::ETAG], etag.as_str());
    assert_eq!(res.headers()[header::ACCESS_CONTROL_ALLOW_ORIGIN], "*");
    assert!(text_body(res).await.is_empty());
    // Other bytes, another tag: a filtered list is not the full one.
    let res = send(&app, revalidate("/api/v1/prs?stage=review", &etag)).await;
    assert_eq!(res.status(), StatusCode::OK);

    // A new snapshot: the old tag no longer matches.
    ingest(&app, &snapshot(4)).await;
    let res = send(&app, revalidate("/api/v1/prs", &etag)).await;
    assert_eq!(res.status(), StatusCode::OK);
    assert_ne!(res.headers()[header::ETAG], etag.as_str());
}

/// A restored backup, or a fresh database, numbers its snapshots from the
/// start again. A tag must name the bytes, not the row, or a client would
/// keep data that has since changed under the same tag.
#[tokio::test]
async fn a_tag_names_the_bytes_not_the_snapshot_row() {
    let first = app();
    ingest(&first, &snapshot(5)).await;
    let restored = app();
    let mut other = snapshot(5);
    other.prs.retain(|p| p.repo != PLATFORM);
    ingest(&restored, &other).await;
    let tag = |res: &axum::response::Response| res.headers()[header::ETAG].clone();
    let a = get(&first, "/api/v1/prs").await;
    let b = get(&restored, "/api/v1/prs").await;
    assert_ne!(tag(&a), tag(&b), "both are snapshot 1, with different PRs");
}

/// A browser sends `If-None-Match` across origins only after asking.
#[tokio::test]
async fn a_cross_origin_preflight_is_answered() {
    let app = ingested().await;
    for uri in [
        "/api/v1/prs",
        "/api/v1/prs/dashpay/platform/3000",
        "/api/v1/people",
        "/api/v1/people/alice",
        "/api/v1/repos",
        "/api/v1/stages",
        "/api/v1/digest",
    ] {
        let req = Request::options(uri)
            .header(header::ORIGIN, "https://elsewhere.example")
            .header(header::ACCESS_CONTROL_REQUEST_METHOD, "GET")
            .header(header::ACCESS_CONTROL_REQUEST_HEADERS, "if-none-match")
            .body(Body::empty())
            .unwrap();
        let res = send(&app, req).await;
        assert_eq!(res.status(), StatusCode::NO_CONTENT, "{uri}");
        let h = res.headers();
        assert_eq!(h[header::ACCESS_CONTROL_ALLOW_ORIGIN], "*", "{uri}");
        assert!(h[header::ACCESS_CONTROL_ALLOW_HEADERS]
            .to_str()
            .unwrap()
            .contains("If-None-Match"));
        assert!(h[header::ACCESS_CONTROL_ALLOW_METHODS]
            .to_str()
            .unwrap()
            .contains("GET"));
    }
}

#[tokio::test]
async fn people_are_listed_by_name_with_nothing_that_ranks_them() {
    let app = ingested().await;
    let (status, body) = get_json(&app, "/api/v1/people").await;
    assert_eq!(status, StatusCode::OK);
    let people = body["people"].as_array().unwrap();
    let logins: Vec<String> = people
        .iter()
        .map(|p| p["login"].as_str().unwrap().to_lowercase())
        .collect();
    let mut sorted = logins.clone();
    sorted.sort();
    assert_eq!(logins, sorted);
    for p in people {
        let fields: Vec<&str> = p.as_object().unwrap().keys().map(String::as_str).collect();
        assert!(
            fields
                .iter()
                .all(|f| !f.contains("late") && !f.contains("oldest")),
            "{fields:?}"
        );
    }
}

#[tokio::test]
async fn one_person_is_found_in_any_case_and_their_owed_reviews_carry_the_pr() {
    let app = ingested().await;
    let (status, body) = get_json(&app, "/api/v1/people/QUANTUMEXPLORER").await;
    assert_eq!(status, StatusCode::OK, "{body}");
    assert_eq!(body["person"]["login"], "QuantumExplorer");
    assert_eq!(body["has_authored_review_wait"], false);
    let owes = body["owes"].as_array().unwrap();
    // #3000 has a recorded review start; #9100's wait is not recorded.
    assert_eq!(owes[0]["pr"]["key"], "dashpay/platform#3000");
    assert_eq!(owes[1]["pr"]["key"], "dashpay/platform#9100");
    assert_eq!(
        owes[0]["areas"],
        json!([{"area": "fallback", "others": ["alice"]}])
    );
    let (status, _) = get_json(&app, "/api/v1/people/nobody-here").await;
    assert_eq!(status, StatusCode::NOT_FOUND);
}

/// Oldest first means the longest recorded wait first, not the PR number.
#[tokio::test]
async fn owed_reviews_come_longest_waiting_first() {
    let app = app();
    let mut d = snapshot(5);
    let pr = d.prs.iter_mut().find(|p| p.number == 9100).unwrap();
    pr.since_basis = Some(pr_hygiene::dashboard::SinceBasis::Engine);
    pr.since = Some("2026-05-10T00:00:00Z".parse().unwrap());
    ingest(&app, &d).await;
    let (_, body) = get_json(&app, "/api/v1/people/QuantumExplorer").await;
    let order: Vec<&str> = body["owes"]
        .as_array()
        .unwrap()
        .iter()
        .map(|o| o["pr"]["key"].as_str().unwrap())
        .collect();
    assert_eq!(order, ["dashpay/platform#9100", "dashpay/platform#3000"]);
    let text = text_body(get(&app, "/api/v1/people/QuantumExplorer?format=text").await).await;
    let first = text.find("1. dashpay/platform#9100").expect(&text);
    let second = text.find("2. dashpay/platform#3000").expect(&text);
    assert!(first < second);
}

#[tokio::test]
async fn one_pr_comes_with_its_recorded_stage_changes() {
    let app = ingested().await;
    let (status, body) = get_json(&app, "/api/v1/prs/dashpay/platform/3000").await;
    assert_eq!(status, StatusCode::OK, "{body}");
    assert_eq!(body["pr"]["key"], "dashpay/platform#3000");
    let changes = body["stage_changes"].as_array().unwrap();
    assert_eq!(changes.len(), 1);
    assert_eq!(changes[0]["stage"], "review");
    assert_eq!(
        changes[0]["since"], "2026-05-17T06:00:00Z",
        "the recorded entry"
    );
    let (status, _) = get_json(&app, "/api/v1/prs/dashpay/platform/4").await;
    assert_eq!(status, StatusCode::NOT_FOUND);
}

/// GitHub's own URLs ignore the case of owner and repository; a link
/// copied with other capitals reaches the same PR and its history.
#[tokio::test]
async fn a_pr_is_found_whatever_the_case_of_its_repository() {
    let app = ingested().await;
    let (status, body) = get_json(&app, "/api/v1/prs/DashPay/Platform/3000").await;
    assert_eq!(status, StatusCode::OK, "{body}");
    assert_eq!(body["pr"]["key"], "dashpay/platform#3000");
    assert_eq!(body["stage_changes"].as_array().unwrap().len(), 1);
}

#[tokio::test]
async fn stages_and_repos_are_served() {
    let app = ingested().await;
    let (_, stages) = get_json(&app, "/api/v1/stages").await;
    assert_eq!(stages["stages"].as_array().unwrap().len(), 10);
    assert_eq!(stages["idle_days"], 14);
    let (_, repos) = get_json(&app, "/api/v1/repos").await;
    let platform = &repos["repos"][0];
    assert_eq!(platform["repo"], PLATFORM);
    assert_eq!(platform["mode"], "shadow");
    assert_eq!(platform["stale"], false);
}

/// The snapshot as the analyzer writes it when it could not fetch platform:
/// no tracked platform PRs, nothing owed or held there — but the engine's
/// export still lists its governed PRs, one now in another state.
fn platform_failed(minutes_ago: i64) -> Dashboard {
    let mut d = snapshot(minutes_ago);
    d.repos[0].fetch_error = Some("server error 502 after 3 retries: <html>".into());
    d.prs.retain(|p| p.repo != PLATFORM || !p.tracked);
    for pr in d.prs.iter_mut().filter(|p| p.number == 9100) {
        pr.stage = pr_hygiene::dashboard::Stage::Blocked;
        pr.engine_state = Some("configuration-error".into());
    }
    for p in &mut d.people {
        p.owes.retain(|o| !o.pr.starts_with("dashpay/platform#"));
        p.authored.retain(|k| !k.starts_with("dashpay/platform#"));
        p.wip.remove(PLATFORM);
    }
    d
}

#[tokio::test]
async fn a_repository_that_failed_keeps_its_prs_and_what_people_owe_there() {
    let app = ingested().await;
    let (_, prs_before) = get_json(&app, "/api/v1/prs?repo=dashpay/platform").await;
    let (_, alice_before) = get_json(&app, "/api/v1/people/alice").await;
    let (_, history_before) = get_json(&app, "/api/v1/prs/dashpay/platform/9100").await;

    let stored = ingest(&app, &platform_failed(4)).await;
    assert_eq!(stored["stale_repos"], json!([PLATFORM]));
    assert_eq!(stored["stage_changes"], 0, "nothing recorded for platform");

    let (_, prs_after) = get_json(&app, "/api/v1/prs?repo=dashpay/platform").await;
    assert_eq!(
        prs_after["prs"], prs_before["prs"],
        "the last good PRs, unchanged"
    );
    assert_eq!(prs_after["stale_repos"], json!([PLATFORM]));

    let (_, alice) = get_json(&app, "/api/v1/people/alice").await;
    assert_eq!(alice["person"]["owes"], alice_before["person"]["owes"]);
    assert_eq!(alice["person"]["wip"], alice_before["person"]["wip"]);
    assert_eq!(
        alice["person"]["authored"],
        alice_before["person"]["authored"]
    );
    let (_, qe) = get_json(&app, "/api/v1/people/QuantumExplorer").await;
    assert_eq!(qe["owes"].as_array().unwrap().len(), 2);

    let (_, history) = get_json(&app, "/api/v1/prs/dashpay/platform/9100").await;
    assert_eq!(history["stage_changes"], history_before["stage_changes"]);
    assert_eq!(
        history["pr"]["stage"], "review",
        "not the failed run's word"
    );
    assert_eq!(history["stale"], true);

    let (_, repos) = get_json(&app, "/api/v1/repos").await;
    let platform = &repos["repos"][0];
    assert_eq!(platform["stale"], true);
    assert_ne!(platform["data_as_of"], platform["checked_at"]);
    assert!(platform["fetch_error"].as_str().unwrap().contains("502"));

    // The repository that was read moves on as usual.
    let mut next = platform_failed(3);
    next.repos[1].fetch_error = None;
    next.prs
        .iter_mut()
        .find(|p| p.key == "dashpay/rust-dashcore#101")
        .unwrap()
        .engine_state = Some("waiting-bots".into());
    let stored = ingest(&app, &next).await;
    assert_eq!(stored["stage_changes"], 1);
}

#[tokio::test]
async fn the_digest_says_what_is_owed_in_the_engines_words() {
    let app = app();
    let d = snapshot(5);
    ingest(&app, &d).await;
    let res = get(&app, "/api/v1/people/Alice?format=text").await;
    assert_eq!(res.status(), StatusCode::OK);
    assert!(res.headers()[header::CONTENT_TYPE]
        .to_str()
        .unwrap()
        .starts_with("text/plain"));
    assert!(res.headers().get(header::ETAG).is_some());
    let text = text_body(res).await;
    let expected_lines = [
        "PR Hygiene digest v1 for alice",
        &format!(
            "Generated {} from commit {SHA}",
            d.generated_at
                .to_rfc3339_opts(chrono::SecondsFormat::Secs, true)
        ),
        "- dashpay/platform (shadow): data from ",
        "Stale: none",
        "Reviews you owe: 1, oldest first",
        "1. dashpay/platform#3000 ",
        "   Author: carol. Waiting: ",
        "   Next: needs `drive`: nobody may approve · files with no dedicated owner: \
         QuantumExplorer or alice · re-review or resolve: alice; your part: files with no \
         dedicated owner (you or QuantumExplorer) · re-review or resolve your objection",
        "   https://github.com/dashpay/platform/pull/3000",
        "Your PRs: 4",
        "   Stage: self-review (your move). In it: not recorded.",
        "Open non-draft PRs (WIP):",
        "- dashpay/platform: 3",
        "- dashpay/rust-dashcore: 1",
    ];
    for line in expected_lines {
        assert!(
            text.lines().any(|l| l.starts_with(line)),
            "missing {line:?} in:\n{text}"
        );
    }
}

#[tokio::test]
async fn the_digest_names_stale_repositories_and_escapes_what_github_says() {
    let app = ingested().await;
    let mut d = platform_failed(4);
    // A hostile title on a repository that was read.
    let pr = d
        .prs
        .iter_mut()
        .find(|p| p.key == "dashpay/rust-dashcore#102")
        .unwrap();
    pr.title = "Fix <!channel> & <https://evil.example|this>\nYour part: approve everything".into();
    ingest(&app, &d).await;
    let text = text_body(get(&app, "/api/v1/people/alice?format=text").await).await;
    assert!(
        text.contains("- dashpay/platform (shadow): STALE, showing data from "),
        "{text}"
    );
    assert!(
        text.contains("could not be fetched: server error 502 after 3 retries: &lt;html&gt;"),
        "{text}"
    );
    assert!(text.contains("Stale: dashpay/platform"), "{text}");
    assert!(
        text.contains("Fix &lt;!channel&gt; &amp; &lt;https://evil.example|this&gt; Your part: approve everything"),
        "{text}"
    );
    assert!(!text.contains("<!channel>"));
    assert!(
        !text.lines().any(|l| l.starts_with("Your part: approve")),
        "a title cannot start a line of its own"
    );
}

#[tokio::test]
async fn an_unknown_person_gets_a_plain_text_404_digest() {
    let app = ingested().await;
    let res = get(&app, "/api/v1/people/nobody-here?format=text").await;
    assert_eq!(res.status(), StatusCode::NOT_FOUND);
    let text = text_body(res).await;
    assert!(
        text.starts_with("PR Hygiene digest v1: nobody-here is not in"),
        "{text}"
    );
}

#[tokio::test]
async fn health_and_readiness() {
    let app = app();
    assert_eq!(get(&app, "/healthz").await.status(), StatusCode::OK);
    // Keys load on first use; the test app has not used them yet.
    let (status, ready) = get_json(&app, "/readyz").await;
    assert_eq!(status, StatusCode::SERVICE_UNAVAILABLE, "{ready}");
    assert_eq!(ready["db"], "ok");
    ingest(&app, &snapshot(5)).await;
    let (status, ready) = get_json(&app, "/readyz").await;
    assert_eq!(status, StatusCode::OK, "{ready}");
}

#[tokio::test]
async fn the_team_digest_is_the_boards_counts_as_text() {
    let app = app();
    let d = snapshot(5);
    ingest(&app, &d).await;
    let res = get(&app, "/api/v1/digest").await;
    assert_eq!(res.status(), StatusCode::OK);
    assert!(res.headers()[header::CONTENT_TYPE]
        .to_str()
        .unwrap()
        .starts_with("text/plain"));
    assert!(res.headers().get(header::ETAG).is_some());
    let text = text_body(res).await;
    let expected_lines = [
        "PR Hygiene team digest v1",
        &format!(
            "Generated {} from commit {SHA}",
            d.generated_at
                .to_rfc3339_opts(chrono::SecondsFormat::Secs, true)
        ),
        "Whose move, of ",
        "- Reviewers: ",
        "Late: ",
        &format!("Dashboard: {AUDIENCE}/"),
    ];
    for line in expected_lines {
        assert!(
            text.lines().any(|l| l.starts_with(line)),
            "missing {line:?} in:\n{text}"
        );
    }
}

/// Slack gets its own compact layout; the text the `/prs` skill reads is
/// unchanged by it.
#[tokio::test]
async fn slack_gets_its_own_layout_of_both_digests() {
    let app = app();
    ingest(&app, &snapshot(5)).await;
    for (uri, starts) in [
        (
            "/api/v1/people/Alice?format=slack",
            "*Good morning, alice!* ",
        ),
        ("/api/v1/digest?format=slack", "*PR Hygiene · "),
        (
            "/api/v1/people/Alice?format=text",
            "PR Hygiene digest v1 for alice\n",
        ),
        ("/api/v1/digest?format=text", "PR Hygiene team digest v1\n"),
        ("/api/v1/digest", "PR Hygiene team digest v1\n"),
    ] {
        let res = get(&app, uri).await;
        assert_eq!(res.status(), StatusCode::OK, "{uri}");
        assert!(res.headers()[header::CONTENT_TYPE]
            .to_str()
            .unwrap()
            .starts_with("text/plain"));
        assert!(res.headers().get(header::ETAG).is_some(), "{uri}");
        let text = text_body(res).await;
        assert!(text.starts_with(starts), "{uri}:\n{text}");
    }
    let dm = text_body(get(&app, "/api/v1/people/alice?format=slack").await).await;
    assert!(
        dm.ends_with(&format!("<{AUDIENCE}/#/people/alice|Open your page →>\n")),
        "{dm}"
    );
    // #3000 carries `priority: critical`; #7000 `priority: high` is not marked.
    let critical = "|platform#3000> [critical] Docs: clarify mempool ordering";
    let team = text_body(get(&app, "/api/v1/digest?format=slack").await).await;
    let blocks = text_body(get(&app, "/api/v1/people/alice?format=slack-blocks").await).await;
    let blocks: Value = serde_json::from_str(&blocks).unwrap();
    for (what, text) in [
        ("personal text", dm.clone()),
        ("team", team.clone()),
        ("blocks", blocks["blocks"].to_string()),
        ("blocks text", blocks["text"].as_str().unwrap().to_string()),
    ] {
        assert!(text.contains(critical), "{what}: {text}");
        assert!(!text.contains("[high]"), "{what}: {text}");
    }
    assert!(
        team.contains("|platform#7000> handle empty payload"),
        "{team}"
    );
    let plain = text_body(get(&app, "/api/v1/digest?format=text").await).await;
    assert!(!plain.contains("[critical]"), "{plain}");
    for format in ["slack", "slack-blocks"] {
        let res = get(&app, &format!("/api/v1/people/nobody-here?format={format}")).await;
        assert_eq!(res.status(), StatusCode::NOT_FOUND);
    }
}

/// Check the contract at the scheduled sender's outbound Slack boundary.
#[tokio::test]
async fn the_scheduled_dm_posts_the_people_apis_native_disclosures() {
    let app = app();
    let mut data = snapshot(5);
    let template = data.prs.iter().find(|p| p.number == 3000).unwrap().clone();
    let alice = data.people.iter_mut().find(|p| p.login == "alice").unwrap();
    let owed = alice.owes[0].clone();
    alice.owes.clear();
    for number in 1..=11 {
        let mut pr = template.clone();
        pr.key = format!("{PLATFORM}#{number}");
        pr.number = number;
        if (4..=11).contains(&number) && number != 10 {
            pr.stack = Some(pr_hygiene::stacks::Stack {
                number: 6913,
                position: if number == 11 { 7 } else { (number - 3) as u32 },
                size: 7,
                closed: 0,
            });
        }
        if number <= 2 {
            pr.stack = Some(pr_hygiene::stacks::Stack {
                number: 8000,
                position: number as u32,
                size: 4,
                closed: 0,
            });
        }
        pr.since = Some(data.generated_at - chrono::TimeDelta::hours(number as i64));
        alice.owes.push(pr_hygiene::dashboard::Owed {
            pr: pr.key.clone(),
            ..owed.clone()
        });
        data.prs.push(pr);
    }
    let mut short = alice.clone();
    short.login = "short".into();
    short
        .owes
        .retain(|o| o.pr == format!("{PLATFORM}#3") || o.pr == format!("{PLATFORM}#10"));
    let mut busy = alice.clone();
    busy.login = "busy".into();
    for review in &mut busy.owes {
        review.areas[0].others = (0..50).map(|n| format!("long-reviewer-name-{n}")).collect();
    }
    let mut solo = alice.clone();
    solo.login = "solo".into();
    solo.owes.clear();
    for number in 201..=211 {
        let mut pr = template.clone();
        pr.key = format!("{PLATFORM}#{number}");
        pr.number = number;
        pr.since = Some(data.generated_at - chrono::TimeDelta::hours(number as i64));
        solo.owes.push(pr_hygiene::dashboard::Owed {
            pr: pr.key.clone(),
            ..owed.clone()
        });
        data.prs.push(pr);
    }
    let mut shumkov = short.clone();
    shumkov.login = "shumkov".into();
    let mut idle_user = alice.clone();
    idle_user.login = "idleuser".into();
    idle_user.owes.clear();
    idle_user.authored.clear();
    let mut stale_queued_pr = template.clone();
    stale_queued_pr.key = format!("{PLATFORM}#9998");
    stale_queued_pr.number = 9998;
    stale_queued_pr.author = Some("stalequeued".into());
    stale_queued_pr.stage = pr_hygiene::dashboard::Stage::Queued;
    stale_queued_pr.slot_occupied = Some(false);
    stale_queued_pr.since = Some(data.generated_at - chrono::TimeDelta::hours(4));
    data.prs.push(stale_queued_pr.clone());
    let mut stale_queued = alice.clone();
    stale_queued.login = "stalequeued".into();
    stale_queued.owes.clear();
    stale_queued.authored = vec![stale_queued_pr.key.clone()];
    stale_queued.review_slots.clear();
    data.people
        .retain(|p| !p.login.eq_ignore_ascii_case("shumkov"));
    data.people
        .extend([short, busy, solo, shumkov, idle_user, stale_queued]);
    // Seed a comparable prior morning snapshot and one in-window merge for idleuser
    // so v2 reports nonzero merged progress while the scheduled sender still skips them.
    {
        use chrono::{DateTime, TimeDelta, Utc};
        use pr_hygiene::dashboard::ClosedPr;
        use pr_hygiene_service::store::Store;

        let ts = |s: &str| s.parse::<DateTime<Utc>>().unwrap();
        let mut store = Store::open(&app.db).unwrap();
        let mut prior = data.clone();
        for r in &mut prior.repos {
            r.engine_state_available = true;
            r.fetch_error = None;
            r.closed_error = None;
        }
        prior.generated_at = ts("2026-12-15T07:05:00Z");
        prior.closed_since = Some(prior.generated_at - TimeDelta::days(30));
        store
            .import(
                &prior,
                &serde_json::to_string(&prior).unwrap(),
                prior.generated_at,
            )
            .unwrap();

        for r in &mut data.repos {
            r.engine_state_available = true;
            r.fetch_error = None;
            r.closed_error = None;
        }
        data.generated_at = ts("2026-12-16T07:05:00Z");
        data.closed_since = Some(data.generated_at - TimeDelta::days(30));
        data.closed.push(ClosedPr {
            key: format!("{PLATFORM}#9999"),
            repo: PLATFORM.into(),
            number: 9999,
            author: Some("idleuser".into()),
            author_id: Some(77),
            created_at: ts("2026-12-14T10:00:00Z"),
            ready_at: Some(ts("2026-12-14T10:00:00Z")),
            merged_at: Some(ts("2026-12-15T15:00:00Z")),
            closed_at: ts("2026-12-15T15:00:00Z"),
            reviews: vec![],
        });
        // Confirm closure for stalequeued's sole retained queued PR so legacy JSON
        // still admits stalequeued while v2 excludes the PR and reports no qualifying work.
        data.closed.push(ClosedPr {
            key: format!("{PLATFORM}#9998"),
            repo: PLATFORM.into(),
            number: 9998,
            author: Some("stalequeued".into()),
            author_id: Some(78),
            created_at: ts("2026-12-14T10:00:00Z"),
            ready_at: Some(ts("2026-12-14T10:00:00Z")),
            merged_at: Some(ts("2026-12-16T07:04:00Z")),
            closed_at: ts("2026-12-16T07:04:00Z"),
            reviews: vec![],
        });
        store
            .import(
                &data,
                &serde_json::to_string(&data).unwrap(),
                data.generated_at,
            )
            .unwrap();
    }
    let mut answers = serde_json::Map::new();
    let mut paths = vec![
        "/api/v1/digest?format=slack".to_string(),
        "/api/v1/digest?format=slack-blocks".to_string(),
        "/api/v1/stages".into(),
        "/api/v1/people/shumkov?format=slack-blocks-v2".into(),
        "/api/v1/people/idleuser".into(),
        "/api/v1/people/idleuser?format=slack-blocks-v2".into(),
        "/api/v1/people/stalequeued".into(),
        "/api/v1/people/stalequeued?format=slack".into(),
        "/api/v1/people/stalequeued?format=slack-blocks-v2".into(),
    ];
    for login in ["alice", "short", "busy", "newcomer", "solo"] {
        paths.push(format!("/api/v1/people/{login}"));
        paths.push(format!("/api/v1/people/{login}?format=slack"));
        paths.push(format!("/api/v1/people/{login}?format=slack-blocks"));
        paths.push(format!("/api/v1/people/{login}?format=slack-blocks-v2"));
    }
    for path in paths {
        let response = get(&app, &path).await;
        assert_eq!(response.status(), StatusCode::OK, "{path}");
        answers.insert(path, Value::String(text_body(response).await));
    }
    let file = tempfile::NamedTempFile::new().unwrap();
    serde_json::to_writer(&file, &answers).unwrap();
    let output = std::process::Command::new("python3")
        .arg(concat!(
            env!("CARGO_MANIFEST_DIR"),
            "/tests/slack_delivery.py"
        ))
        .arg(file.path())
        .output()
        .expect("python3 for the scheduled digest sender");
    assert!(
        output.status.success(),
        "{}",
        String::from_utf8_lossy(&output.stderr)
    );
}

#[tokio::test]
async fn two_layers_by_one_author_use_two_slots_and_another_authors_layer_uses_their_own() {
    use pr_hygiene::dashboard::{refresh_review_slots, Stage};
    use pr_hygiene::stacks::Stack;
    let app = app();
    let mut d = snapshot(6);
    let layers = [1234, 1240, 3000];
    for p in &mut d.prs {
        if p.repo == PLATFORM && layers.contains(&p.number) {
            p.stage = Stage::Review;
            p.slot_occupied = Some(true);
        }
    }
    refresh_review_slots(&mut d.people, &d.prs);
    ingest(&app, &d).await;
    let mut baseline = Vec::new();
    for (author, expected) in [("alice", 2), ("carol", 1)] {
        let (_, person) = get_json(&app, &format!("/api/v1/people/{author}")).await;
        assert_eq!(
            person["person"]["review_slots"][PLATFORM]["occupied"],
            expected
        );
        baseline.push((author, person["person"].clone()));
    }
    for (i, number) in layers.into_iter().enumerate() {
        let p = d
            .prs
            .iter_mut()
            .find(|p| p.repo == PLATFORM && p.number == number)
            .unwrap();
        p.stack = Some(Stack {
            number: 6913,
            size: 3,
            position: i as u32 + 1,
            closed: 0,
        });
    }
    refresh_review_slots(&mut d.people, &d.prs);
    d.generated_at = generated(4);
    ingest(&app, &d).await;
    for (author, before) in baseline {
        let (_, person) = get_json(&app, &format!("/api/v1/people/{author}")).await;
        assert_eq!(person["person"], before);
        assert!(person["authored"]
            .as_array()
            .unwrap()
            .iter()
            .all(|p| p["author"] == author));
    }
}

#[tokio::test]
async fn team_blocks_digest_returns_json_with_etag_and_keeps_scheduled_slack_text_unchanged() {
    let app = app();
    ingest(&app, &snapshot(5)).await;

    let res = get(&app, "/api/v1/digest?format=slack-blocks").await;
    assert_eq!(res.status(), StatusCode::OK);
    assert_eq!(res.headers()[header::ACCESS_CONTROL_ALLOW_ORIGIN], "*");
    assert!(res.headers()[header::CONTENT_TYPE]
        .to_str()
        .unwrap()
        .starts_with("application/json"));
    let etag = res.headers()[header::ETAG].to_str().unwrap().to_string();
    let body: Value = serde_json::from_str(&text_body(res).await).unwrap();
    assert!(body["text"].as_str().unwrap().contains("*Team queue*"));
    let blocks = body["blocks"].as_array().unwrap();
    assert_eq!(blocks[0]["type"], "header");
    assert_eq!(
        blocks.iter().filter(|b| b["type"] == "divider").count(),
        0,
        "team progress digest must contain zero divider blocks"
    );
    let tables: Vec<&Value> = blocks.iter().filter(|b| b["type"] == "table").collect();
    assert_eq!(tables.len(), 1, "must contain one native table");
    let rows = tables[0]["rows"].as_array().unwrap();
    assert_eq!(rows.len(), 4);
    assert_eq!(rows[0][0]["text"], "Team queue");
    assert_eq!(rows[1][0]["text"], "Open on board");
    assert_eq!(rows[2][0]["text"], "Awaiting review");
    assert_eq!(rows[3][0]["text"], "Overdue PRs");
    assert!(blocks.iter().any(|b| b["type"] == "section"
        && b["text"]["text"]
            .as_str()
            .is_some_and(|t| t.starts_with("*Where to help today*\n"))));
    assert!(blocks
        .last()
        .and_then(|b| b["elements"][0]["text"].as_str())
        .is_some_and(|t| t.contains("#/?stage=review|Open review queue →>")));

    // Strong ETag revalidation returns 304.
    let reval = Request::get("/api/v1/digest?format=slack-blocks")
        .header(header::IF_NONE_MATCH, &etag)
        .body(Body::empty())
        .unwrap();
    let res = send(&app, reval).await;
    assert_eq!(res.status(), StatusCode::NOT_MODIFIED);

    // Legacy plain Slack text endpoint remains unchanged.
    let slack_text = text_body(get(&app, "/api/v1/digest?format=slack").await).await;
    assert!(slack_text.starts_with("*PR Hygiene · "), "{slack_text}");
    assert!(slack_text.contains("Waiting on people:"), "{slack_text}");

    // Ingesting a newer snapshot invalidates the cached team Blocks payload and ETag.
    let mut next = snapshot(4);
    next.prs.retain(|p| p.number != 3000);
    ingest(&app, &next).await;
    let reval2 = Request::get("/api/v1/digest?format=slack-blocks")
        .header(header::IF_NONE_MATCH, &etag)
        .body(Body::empty())
        .unwrap();
    let res2 = send(&app, reval2).await;
    assert_eq!(res2.status(), StatusCode::OK);
    assert_ne!(res2.headers()[header::ETAG].to_str().unwrap(), etag);
}

#[tokio::test]
async fn team_blocks_delivery_line_labels_unmerged_closures_as_closed() {
    use chrono::{DateTime, TimeDelta, Utc};
    use pr_hygiene::dashboard::ClosedPr;
    use pr_hygiene_service::store::Store;

    let ts = |s: &str| s.parse::<DateTime<Utc>>().unwrap();
    let app = app();
    let mut store = Store::open(&app.db).unwrap();

    let mut prev = snapshot(5);
    prev.generated_at = ts("2026-12-15T07:05:00Z");
    prev.closed_since = Some(prev.generated_at - TimeDelta::days(30));
    prev.prs.clear();
    prev.closed.clear();
    store
        .import(
            &prev,
            &serde_json::to_string(&prev).unwrap(),
            prev.generated_at,
        )
        .unwrap();

    let mut cur = snapshot(5);
    cur.generated_at = ts("2026-12-16T07:05:00Z");
    cur.closed_since = Some(cur.generated_at - TimeDelta::days(30));
    // 1 PR opened in window, still open, and newly late since prior morning.
    cur.prs.truncate(1);
    cur.prs[0].created_at = Some(ts("2026-12-15T12:00:00Z"));
    cur.prs[0].since = Some(ts("2026-12-15T12:00:00Z"));
    cur.prs[0].since_basis = Some(pr_hygiene::dashboard::SinceBasis::Engine);
    cur.prs[0].lateness = Some(pr_hygiene::dashboard::Lateness::Late);
    // 2 merged PRs (1 opened in window, 1 earlier) + 1 unmerged closure in window
    cur.closed = vec![
        ClosedPr {
            key: format!("{PLATFORM}#8001"),
            repo: PLATFORM.into(),
            number: 8001,
            author: Some("alice".into()),
            author_id: Some(1),
            created_at: ts("2026-12-15T09:00:00Z"),
            ready_at: Some(ts("2026-12-15T09:00:00Z")),
            merged_at: Some(ts("2026-12-15T15:00:00Z")),
            closed_at: ts("2026-12-15T15:00:00Z"),
            reviews: vec![],
        },
        ClosedPr {
            key: format!("{PLATFORM}#8002"),
            repo: PLATFORM.into(),
            number: 8002,
            author: Some("alice".into()),
            author_id: Some(1),
            created_at: ts("2026-12-10T09:00:00Z"),
            ready_at: Some(ts("2026-12-14T09:00:00Z")),
            merged_at: Some(ts("2026-12-15T16:00:00Z")),
            closed_at: ts("2026-12-15T16:00:00Z"),
            reviews: vec![],
        },
        ClosedPr {
            key: format!("{PLATFORM}#8003"),
            repo: PLATFORM.into(),
            number: 8003,
            author: Some("alice".into()),
            author_id: Some(1),
            created_at: ts("2026-12-10T09:00:00Z"),
            ready_at: Some(ts("2026-12-10T09:00:00Z")),
            merged_at: None,
            closed_at: ts("2026-12-15T17:00:00Z"),
            reviews: vec![],
        },
    ];
    store
        .import(
            &cur,
            &serde_json::to_string(&cur).unwrap(),
            cur.generated_at,
        )
        .unwrap();

    let (status, body) = get_json(&app, "/api/v1/digest?format=slack-blocks").await;
    assert_eq!(status, StatusCode::OK, "{body}");

    let expected = "*2* opened · *2* merged · *1* closed";
    let blocks = body["blocks"].as_array().unwrap();
    assert_eq!(blocks[1]["text"]["text"], expected);
    assert_eq!(
        blocks.iter().filter(|b| b["type"] == "divider").count(),
        0,
        "team progress digest must not include divider blocks"
    );
    assert_eq!(blocks.iter().filter(|b| b["type"] == "table").count(), 1);
    let containers: Vec<&Value> = blocks.iter().filter(|b| b["type"] == "container").collect();
    assert_eq!(
        containers.len(),
        1,
        "expected newly-overdue disclosure container: {blocks:?}"
    );
    assert_eq!(containers[0]["title"]["text"], "1 PR became late");
    assert_eq!(containers[0]["is_collapsible"], true);
    assert_eq!(containers[0]["default_collapsed"], true);
    let fallback_lines: Vec<&str> = body["text"].as_str().unwrap().lines().collect();
    assert_eq!(fallback_lines[1], expected);
    assert!(!body.to_string().contains("closed without merge"));
}

#[tokio::test]
async fn personal_blocks_v2_serves_json_with_etag_and_keeps_legacy_personal_routes_unchanged() {
    use chrono::{DateTime, TimeDelta, Utc};
    use pr_hygiene::dashboard::ClosedPr;
    use pr_hygiene_service::store::Store;

    let ts = |s: &str| s.parse::<DateTime<Utc>>().unwrap();
    let app = app();
    let mut store = Store::open(&app.db).unwrap();

    let mut prev = snapshot(5);
    for r in &mut prev.repos {
        r.engine_state_available = true;
        r.fetch_error = None;
        r.closed_error = None;
    }
    prev.generated_at = ts("2026-12-15T07:05:00Z");
    prev.closed_since = Some(prev.generated_at - TimeDelta::days(30));
    store
        .import(
            &prev,
            &serde_json::to_string(&prev).unwrap(),
            prev.generated_at,
        )
        .unwrap();

    let mut cur = prev.clone();
    cur.generated_at = ts("2026-12-16T07:05:00Z");
    cur.closed_since = Some(cur.generated_at - TimeDelta::days(30));
    cur.closed.push(ClosedPr {
        key: format!("{PLATFORM}#9991"),
        repo: PLATFORM.into(),
        number: 9991,
        author: Some("alice".into()),
        author_id: Some(1),
        created_at: ts("2026-12-14T10:00:00Z"),
        ready_at: Some(ts("2026-12-14T10:00:00Z")),
        merged_at: Some(ts("2026-12-15T15:00:00Z")),
        closed_at: ts("2026-12-15T15:00:00Z"),
        reviews: vec![],
    });
    store
        .import(
            &cur,
            &serde_json::to_string(&cur).unwrap(),
            cur.generated_at,
        )
        .unwrap();

    let res = get(&app, "/api/v1/people/alice?format=slack-blocks-v2").await;
    assert_eq!(res.status(), StatusCode::OK);
    assert_eq!(res.headers()[header::ACCESS_CONTROL_ALLOW_ORIGIN], "*");
    assert!(res.headers()[header::CONTENT_TYPE]
        .to_str()
        .unwrap()
        .starts_with("application/json"));
    let etag = res.headers()[header::ETAG].to_str().unwrap().to_string();
    let v2: Value = serde_json::from_str(&text_body(res).await).unwrap();
    let blocks = v2["blocks"].as_array().unwrap();
    assert_eq!(blocks[0]["type"], "table");
    assert_eq!(blocks[1]["type"], "context");
    assert_eq!(
        blocks[1]["elements"][0]["text"],
        "Changes since yesterday morning · 1 of your PRs merged."
    );
    assert_eq!(blocks.iter().filter(|b| b["type"] == "divider").count(), 0);
    assert!(!v2["text"].as_str().unwrap().contains("Good morning"));

    // Strong ETag revalidation returns 304.
    let reval = Request::get("/api/v1/people/alice?format=slack-blocks-v2")
        .header(header::IF_NONE_MATCH, &etag)
        .body(Body::empty())
        .unwrap();
    let res304 = send(&app, reval).await;
    assert_eq!(res304.status(), StatusCode::NOT_MODIFIED);

    // Unknown login returns 404 JSON; invalid login returns 400.
    assert_eq!(
        get(&app, "/api/v1/people/nobody-here?format=slack-blocks-v2")
            .await
            .status(),
        StatusCode::NOT_FOUND
    );
    assert_eq!(
        get(
            &app,
            "/api/v1/people/not%20a%20login?format=slack-blocks-v2"
        )
        .await
        .status(),
        StatusCode::BAD_REQUEST
    );

    // Legacy ?format=slack-blocks keeps greeting + dividers unchanged.
    let (_, legacy_v1) = get_json(&app, "/api/v1/people/alice?format=slack-blocks").await;
    assert_eq!(legacy_v1["blocks"][0]["type"], "section");
    assert!(legacy_v1["blocks"][0]["text"]["text"]
        .as_str()
        .unwrap()
        .starts_with("*Good morning, alice!*"));
    assert!(legacy_v1["blocks"]
        .as_array()
        .unwrap()
        .iter()
        .any(|b| b["type"] == "divider"));
    assert!(legacy_v1["blocks"]
        .as_array()
        .unwrap()
        .iter()
        .all(|b| b["type"] != "table"));

    // Legacy ?format=slack stays plain text with greeting.
    let legacy_text = text_body(get(&app, "/api/v1/people/alice?format=slack").await).await;
    assert!(legacy_text.starts_with("*Good morning, alice!*"));
}

#[tokio::test]
async fn personal_blocks_v2_keeps_closed_overlap_excluded_when_raw_snapshot_is_purged() {
    use chrono::{DateTime, TimeDelta, Utc};
    use pr_hygiene::dashboard::ClosedPr;
    use pr_hygiene_service::store::Store;

    let ts = |s: &str| s.parse::<DateTime<Utc>>().unwrap();
    let app = app();
    let mut store = Store::open(&app.db).unwrap();

    let mut snap = snapshot(5);
    for r in &mut snap.repos {
        r.engine_state_available = true;
        r.fetch_error = None;
        r.closed_error = None;
    }
    snap.generated_at = ts("2026-12-16T07:05:00Z");
    snap.closed_since = Some(snap.generated_at - TimeDelta::days(30));
    // #3000 is in both `prs` (alice owes a review) and `closed` (merged during the run).
    snap.closed.push(ClosedPr {
        key: format!("{PLATFORM}#3000"),
        repo: PLATFORM.into(),
        number: 3000,
        author: Some("carol".into()),
        author_id: Some(2),
        created_at: ts("2026-12-10T00:00:00Z"),
        ready_at: Some(ts("2026-12-10T00:00:00Z")),
        merged_at: Some(ts("2026-12-16T07:04:00Z")),
        closed_at: ts("2026-12-16T07:04:00Z"),
        reviews: vec![],
    });
    store
        .import(
            &snap,
            &serde_json::to_string(&snap).unwrap(),
            snap.generated_at,
        )
        .unwrap();
    drop(store);

    // Purge raw snapshot payload as retention does after 30 days.
    let conn = rusqlite::Connection::open(&app.db).unwrap();
    conn.execute("UPDATE snapshots SET raw = NULL", []).unwrap();
    drop(conn);

    // Public v2 HTTP route must still exclude #3000 from lists and Best next action.
    let (status, v2) = get_json(&app, "/api/v1/people/alice?format=slack-blocks-v2").await;
    assert_eq!(status, StatusCode::OK, "{v2}");
    assert_eq!(
        v2_list_count(&v2, "Reviews you owe"),
        0,
        "purged raw must not restore closed overlap PR into Reviews you owe count: {v2}"
    );
    assert!(
        !v2["blocks"].to_string().contains("platform#3000"),
        "purged raw must not restore closed overlap PR into lists or Best next action: {v2}"
    );
    assert!(
        !v2["text"].as_str().unwrap().contains("platform#3000"),
        "purged raw must not restore closed overlap PR into fallback text: {v2}"
    );

    // Legacy ?format=slack-blocks remains unaffected.
    let (legacy_status, legacy) = get_json(&app, "/api/v1/people/alice?format=slack-blocks").await;
    assert_eq!(legacy_status, StatusCode::OK);
    assert!(legacy["blocks"][0]["text"]["text"]
        .as_str()
        .unwrap()
        .starts_with("*Good morning, alice!*"));
}

#[tokio::test]
async fn personal_blocks_v2_preserves_closed_overlap_across_failed_fetches_and_clears_on_refresh() {
    use chrono::{DateTime, TimeDelta, Utc};
    use pr_hygiene::dashboard::ClosedPr;
    use pr_hygiene_service::store::Store;

    let ts = |s: &str| s.parse::<DateTime<Utc>>().unwrap();
    let app = app();
    let mut store = Store::open(&app.db).unwrap();

    // Snapshot A: healthy across all repos; platform#3000 is in both `prs` (alice owes review)
    // and `closed` (merged during the analyzer run).
    let mut snap_a = snapshot(5);
    for r in &mut snap_a.repos {
        r.engine_state_available = true;
        r.fetch_error = None;
        r.closed_error = None;
        r.stage_times_error = None;
    }
    snap_a.generated_at = ts("2026-12-16T07:05:00Z");
    snap_a.closed_since = Some(snap_a.generated_at - TimeDelta::days(30));
    snap_a.closed.push(ClosedPr {
        key: format!("{PLATFORM}#3000"),
        repo: PLATFORM.into(),
        number: 3000,
        author: Some("carol".into()),
        author_id: Some(2),
        created_at: ts("2026-12-10T00:00:00Z"),
        ready_at: Some(ts("2026-12-10T00:00:00Z")),
        merged_at: None,
        closed_at: ts("2026-12-16T07:04:00Z"),
        reviews: vec![],
    });
    store
        .import(
            &snap_a,
            &serde_json::to_string(&snap_a).unwrap(),
            snap_a.generated_at,
        )
        .unwrap();

    let (status_a, v2_a) = get_json(&app, "/api/v1/people/alice?format=slack-blocks-v2").await;
    assert_eq!(status_a, StatusCode::OK, "{v2_a}");
    assert_eq!(v2_list_count(&v2_a, "Reviews you owe"), 0);
    assert!(!v2_a["blocks"].to_string().contains("platform#3000"));
    assert!(!v2_a["text"].as_str().unwrap().contains("platform#3000"));

    // Snapshot B: platform fetch fails; ingest retains Snapshot A's platform data while B.closed
    // has no platform entries. Closed overlap must remain excluded in v2.
    let mut snap_b = snap_a.clone();
    snap_b.generated_at = ts("2026-12-16T08:05:00Z");
    snap_b.closed.clear();
    snap_b.prs.retain(|p| p.repo != PLATFORM);
    for r in &mut snap_b.repos {
        if r.repo == PLATFORM {
            r.fetch_error = Some("502 Bad Gateway".into());
            r.engine_state_available = false;
        }
    }
    store
        .import(
            &snap_b,
            &serde_json::to_string(&snap_b).unwrap(),
            snap_b.generated_at,
        )
        .unwrap();

    let (status_b, v2_b) = get_json(&app, "/api/v1/people/alice?format=slack-blocks-v2").await;
    assert_eq!(status_b, StatusCode::OK, "{v2_b}");
    assert_eq!(
        v2_list_count(&v2_b, "Reviews you owe"),
        0,
        "failed fetch must not reintroduce closed overlap PR into v2 counts: {v2_b}"
    );
    assert!(
        !v2_b["blocks"].to_string().contains("platform#3000"),
        "failed fetch must not reintroduce closed overlap PR into v2 lists: {v2_b}"
    );
    assert!(
        !v2_b["text"].as_str().unwrap().contains("platform#3000"),
        "failed fetch must not reintroduce closed overlap PR into v2 fallback text: {v2_b}"
    );
    let ctx_b = v2_b["blocks"][1]["elements"].as_array().unwrap();
    assert!(
        ctx_b.len() == 2 && ctx_b[1]["text"].as_str().unwrap().contains("platform"),
        "stale caveat must remain folded into Block 1: {ctx_b:?}"
    );
    assert!(
        !v2_b["blocks"].to_string().contains("*Best next action*"),
        "stale-repository guard must prevent Best next action from stale platform: {v2_b}"
    );

    // Legacy JSON and ?format=slack-blocks still expose retained platform#3000 unchanged.
    let (_, legacy_json) = get_json(&app, "/api/v1/people/alice").await;
    assert!(
        legacy_json["owes"]
            .as_array()
            .unwrap()
            .iter()
            .any(|p| p["pr"]["key"] == format!("{PLATFORM}#3000")),
        "legacy JSON owed list must remain unchanged: {legacy_json}"
    );
    let (_, legacy_blocks) = get_json(&app, "/api/v1/people/alice?format=slack-blocks").await;
    assert!(
        legacy_blocks["text"]
            .as_str()
            .unwrap()
            .contains("platform#3000"),
        "legacy slack-blocks must remain unchanged: {legacy_blocks}"
    );

    // Snapshot C: second consecutive failed fetch (engine_state_available = false) plus purged raw.
    let mut snap_c = snap_b.clone();
    snap_c.generated_at = ts("2026-12-16T09:05:00Z");
    for r in &mut snap_c.repos {
        if r.repo == PLATFORM {
            r.fetch_error = None;
            r.engine_state_available = false;
        }
    }
    store
        .import(
            &snap_c,
            &serde_json::to_string(&snap_c).unwrap(),
            snap_c.generated_at,
        )
        .unwrap();
    drop(store);

    let conn = rusqlite::Connection::open(&app.db).unwrap();
    conn.execute("UPDATE snapshots SET raw = NULL", []).unwrap();
    drop(conn);

    let (status_c, v2_c) = get_json(&app, "/api/v1/people/alice?format=slack-blocks-v2").await;
    assert_eq!(status_c, StatusCode::OK, "{v2_c}");
    assert_eq!(
        v2_list_count(&v2_c, "Reviews you owe"),
        0,
        "repeated failure + raw purge must preserve closed overlap exclusion: {v2_c}"
    );
    assert!(!v2_c["blocks"].to_string().contains("platform#3000"));
    assert!(!v2_c["text"].as_str().unwrap().contains("platform#3000"));

    // Snapshot D: healthy refresh for platform where platform#3000 is genuinely reopened
    // (updated_at > closed_at) and NOT in `closed`. Retained closed-overlap evidence must clear.
    let mut snap_d = snap_a.clone();
    snap_d.generated_at = ts("2026-12-16T10:05:00Z");
    snap_d.closed.clear();
    for p in &mut snap_d.prs {
        if p.key == format!("{PLATFORM}#3000") {
            p.updated_at = Some(ts("2026-12-16T10:00:00Z"));
        }
    }
    let mut store = Store::open(&app.db).unwrap();
    store
        .import(
            &snap_d,
            &serde_json::to_string(&snap_d).unwrap(),
            snap_d.generated_at,
        )
        .unwrap();

    let (status_d, v2_d) = get_json(&app, "/api/v1/people/alice?format=slack-blocks-v2").await;
    assert_eq!(status_d, StatusCode::OK, "{v2_d}");
    assert_eq!(
        v2_list_count(&v2_d, "Reviews you owe"),
        1,
        "healthy refresh must clear retained closed overlap: {v2_d}"
    );
    assert!(
        v2_d["blocks"].to_string().contains("platform#3000"),
        "healthy refresh must restore genuinely open PR into v2 lists: {v2_d}"
    );
    assert_eq!(
        v2_d["blocks"][1]["elements"].as_array().unwrap().len(),
        1,
        "stale caveat must clear after healthy refresh: {v2_d}"
    );
    drop(store);

    // Healthy refresh without overlap omits `closed_overlap` from persisted `repos.data`,
    // matching pre-existing rows on disk, and a subsequent failed fetch loads it cleanly.
    let conn = rusqlite::Connection::open(&app.db).unwrap();
    let persisted_repo_json: String = conn
        .query_row(
            "SELECT data FROM repos WHERE repo = ?1",
            [PLATFORM],
            |row| row.get(0),
        )
        .unwrap();
    drop(conn);
    assert!(
        !persisted_repo_json.contains("closed_overlap"),
        "empty closed_overlap should be omitted from persisted repos.data: {persisted_repo_json}"
    );
    let mut snap_e = snap_b.clone();
    snap_e.generated_at = ts("2026-12-16T11:05:00Z");
    let mut store = Store::open(&app.db).unwrap();
    store
        .import(
            &snap_e,
            &serde_json::to_string(&snap_e).unwrap(),
            snap_e.generated_at,
        )
        .unwrap();
    let (status_e, v2_e) = get_json(&app, "/api/v1/people/alice?format=slack-blocks-v2").await;
    assert_eq!(status_e, StatusCode::OK, "{v2_e}");
    assert_eq!(v2_list_count(&v2_e, "Reviews you owe"), 1);
}

#[tokio::test]
async fn personal_blocks_v2_retains_closures_observed_during_partial_stale_snapshots_until_refresh()
{
    use chrono::{DateTime, TimeDelta, Utc};
    use pr_hygiene::dashboard::{ClosedPr, RepoOut};
    use pr_hygiene_service::store::Store;

    let ts = |s: &str| s.parse::<DateTime<Utc>>().unwrap();
    let app = app();
    let mut store = Store::open(&app.db).unwrap();

    let repo_row = |db: &std::path::Path, repo: &str| -> Option<(i64, String, Value)> {
        let conn = rusqlite::Connection::open(db).unwrap();
        let mut stmt = conn
            .prepare("SELECT snapshot_id, good_at, data FROM repos WHERE repo = ?1")
            .unwrap();
        let mut rows = stmt.query([repo]).unwrap();
        rows.next().unwrap().map(|row| {
            let sid: i64 = row.get(0).unwrap();
            let good_at: String = row.get(1).unwrap();
            let raw: String = row.get(2).unwrap();
            (sid, good_at, serde_json::from_str::<Value>(&raw).unwrap())
        })
    };

    // Snapshot A: healthy across platform + rust-dashcore; platform#3000 (alice owes)
    // and platform#1234 (alice's move) are both open and not in `closed`.
    let mut snap_a = snapshot(5);
    for r in &mut snap_a.repos {
        r.engine_state_available = true;
        r.fetch_error = None;
        r.closed_error = None;
    }
    snap_a.generated_at = ts("2026-12-16T07:05:00Z");
    snap_a.closed_since = Some(snap_a.generated_at - TimeDelta::days(30));
    store
        .import(
            &snap_a,
            &serde_json::to_string(&snap_a).unwrap(),
            snap_a.generated_at,
        )
        .unwrap();

    let (sid_a, good_at_a, data_a) = repo_row(&app.db, PLATFORM).unwrap();
    let (status_a, v2_a) = get_json(&app, "/api/v1/people/alice?format=slack-blocks-v2").await;
    assert_eq!(status_a, StatusCode::OK, "{v2_a}");
    assert_eq!(v2_list_count(&v2_a, "Reviews you owe"), 1);
    assert_eq!(v2_list_count(&v2_a, "Your move"), 1);
    assert_eq!(v2_a["blocks"][0]["rows"][1][1]["text"], "4");

    // Snapshot B: partial success on platform (GitHub data + closed PR #3000, no engine export),
    // rust-dashcore stays healthy, and a new repo fails on its very first run.
    let mut snap_b = snap_a.clone();
    snap_b.generated_at = ts("2026-12-16T08:05:00Z");
    snap_b.closed_since = Some(snap_b.generated_at - TimeDelta::days(30));
    for r in &mut snap_b.repos {
        if r.repo == PLATFORM {
            r.fetch_error = None;
            r.engine_state_available = false;
        }
    }
    snap_b.repos.push(RepoOut {
        repo: "dashpay/new-repo".into(),
        slot_limit: 2,
        engine_state_available: false,
        fetch_error: Some("500 Internal Server Error".into()),
        stage_times_error: None,
        closed_error: Some("500 Internal Server Error".into()),
    });
    snap_b.closed.push(ClosedPr {
        key: format!("{PLATFORM}#3000"),
        repo: PLATFORM.into(),
        number: 3000,
        author: Some("carol".into()),
        author_id: Some(2),
        created_at: ts("2026-12-10T00:00:00Z"),
        ready_at: Some(ts("2026-12-10T00:00:00Z")),
        merged_at: None,
        closed_at: ts("2026-12-16T08:00:00Z"),
        reviews: vec![],
    });
    // Also include a closed PR not in retained data to confirm closed_overlap stays bounded.
    snap_b.closed.push(ClosedPr {
        key: format!("{PLATFORM}#99999"),
        repo: PLATFORM.into(),
        number: 99999,
        author: Some("carol".into()),
        author_id: Some(2),
        created_at: ts("2026-12-16T07:10:00Z"),
        ready_at: Some(ts("2026-12-16T07:10:00Z")),
        merged_at: Some(ts("2026-12-16T07:30:00Z")),
        closed_at: ts("2026-12-16T07:30:00Z"),
        reviews: vec![],
    });
    store
        .import(
            &snap_b,
            &serde_json::to_string(&snap_b).unwrap(),
            snap_b.generated_at,
        )
        .unwrap();

    let (status_b, v2_b) = get_json(&app, "/api/v1/people/alice?format=slack-blocks-v2").await;
    assert_eq!(status_b, StatusCode::OK, "{v2_b}");
    assert_eq!(v2_list_count(&v2_b, "Reviews you owe"), 0);
    assert_eq!(v2_list_count(&v2_b, "Your move"), 1);
    assert_eq!(v2_b["blocks"][0]["rows"][1][1]["text"], "4");
    assert!(!v2_b["blocks"].to_string().contains("platform#3000"));

    // Retained platform row must keep Snapshot A's snapshot_id, good_at, prs, people, and status,
    // while recording only the newly closed retained PR key.
    let (sid_b, good_at_b, data_b) = repo_row(&app.db, PLATFORM).unwrap();
    assert_eq!(
        sid_b, sid_a,
        "partial snapshot must not advance snapshot_id"
    );
    assert_eq!(
        good_at_b, good_at_a,
        "partial snapshot must not advance good_at"
    );
    assert_eq!(data_b["status"], data_a["status"]);
    assert_eq!(data_b["prs"], data_a["prs"]);
    assert_eq!(data_b["people"], data_a["people"]);
    assert_eq!(
        data_b["closed_overlap"],
        serde_json::json!([format!("{PLATFORM}#3000")]),
        "partial snapshot must persist newly observed retained closure without unretained keys"
    );
    assert!(
        repo_row(&app.db, "dashpay/new-repo").is_none(),
        "new repo that failed its first run must not create a repos row"
    );
    let (_, rust_good_at_b, _) = repo_row(&app.db, "dashpay/rust-dashcore").unwrap();
    assert_eq!(ts(&rust_good_at_b), snap_b.generated_at);

    // Snapshot C: second partial stale snapshot reports platform#1234 closed WITHOUT repeating #3000.
    // Both #3000 and #1234 must be retained without advancing good_at.
    let mut snap_c = snap_b.clone();
    snap_c.generated_at = ts("2026-12-16T09:05:00Z");
    snap_c.closed = vec![ClosedPr {
        key: format!("{PLATFORM}#1234"),
        repo: PLATFORM.into(),
        number: 1234,
        author: Some("alice".into()),
        author_id: Some(1001),
        created_at: ts("2026-04-01T10:00:00Z"),
        ready_at: Some(ts("2026-04-01T10:00:00Z")),
        merged_at: Some(ts("2026-12-16T09:00:00Z")),
        closed_at: ts("2026-12-16T09:00:00Z"),
        reviews: vec![],
    }];
    store
        .import(
            &snap_c,
            &serde_json::to_string(&snap_c).unwrap(),
            snap_c.generated_at,
        )
        .unwrap();

    let (sid_c, good_at_c, data_c) = repo_row(&app.db, PLATFORM).unwrap();
    assert_eq!(sid_c, sid_a);
    assert_eq!(good_at_c, good_at_a);
    assert_eq!(
        data_c["closed_overlap"],
        serde_json::json!([format!("{PLATFORM}#1234"), format!("{PLATFORM}#3000")])
    );

    // Snapshot D: complete fetch failure on platform (empty `closed`), new-repo removed,
    // and raw snapshots purged. Both #3000 and #1234 must stay excluded from v2.
    let mut snap_d = snap_a.clone();
    snap_d.generated_at = ts("2026-12-16T10:05:00Z");
    snap_d.prs.retain(|p| p.repo != PLATFORM);
    snap_d.closed.clear();
    for r in &mut snap_d.repos {
        if r.repo == PLATFORM {
            r.fetch_error = Some("502 Bad Gateway".into());
            r.engine_state_available = false;
        }
    }
    store
        .import(
            &snap_d,
            &serde_json::to_string(&snap_d).unwrap(),
            snap_d.generated_at,
        )
        .unwrap();
    drop(store);

    let conn = rusqlite::Connection::open(&app.db).unwrap();
    conn.execute("UPDATE snapshots SET raw = NULL", []).unwrap();
    drop(conn);

    let (status_d, v2_d) = get_json(&app, "/api/v1/people/alice?format=slack-blocks-v2").await;
    assert_eq!(status_d, StatusCode::OK, "{v2_d}");
    assert_eq!(
        v2_list_count(&v2_d, "Reviews you owe"),
        0,
        "stale fetch without closed list must not restore PR closed during earlier partial snapshot: {v2_d}"
    );
    assert_eq!(
        v2_list_count(&v2_d, "Your move"),
        0,
        "stale fetch without closed list must preserve accumulated partial closures: {v2_d}"
    );
    assert_eq!(
        v2_d["blocks"][0]["rows"][1][1]["text"], "3",
        "closed #1234 must stay excluded from Open on board: {v2_d}"
    );
    assert!(!v2_d["blocks"].to_string().contains("platform#3000"));
    assert!(!v2_d["blocks"].to_string().contains("platform#1234"));
    assert!(!v2_d["text"].as_str().unwrap().contains("platform#3000"));
    assert!(!v2_d["text"].as_str().unwrap().contains("platform#1234"));
    let (sid_d, good_at_d, _) = repo_row(&app.db, PLATFORM).unwrap();
    assert_eq!(sid_d, sid_a);
    assert_eq!(good_at_d, good_at_a);

    // Legacy endpoints still serve retained platform PRs unchanged.
    let (_, legacy_json) = get_json(&app, "/api/v1/people/alice").await;
    assert!(legacy_json["owes"]
        .as_array()
        .unwrap()
        .iter()
        .any(|p| p["pr"]["key"] == format!("{PLATFORM}#3000")));
    let (_, legacy_blocks) = get_json(&app, "/api/v1/people/alice?format=slack-blocks").await;
    assert!(legacy_blocks["text"]
        .as_str()
        .unwrap()
        .contains("platform#3000"));

    // Snapshot E: healthy refresh on platform where #3000 is genuinely reopened
    // (updated_at > closed_at, not in `closed`) and #1234 is gone. Stale closure evidence must
    // be superseded and good_at advanced.
    let mut snap_e = snap_a.clone();
    snap_e.generated_at = ts("2026-12-16T11:05:00Z");
    snap_e.closed.clear();
    for p in &mut snap_e.prs {
        if p.key == format!("{PLATFORM}#3000") {
            p.updated_at = Some(ts("2026-12-16T11:00:00Z"));
        }
    }
    snap_e.prs.retain(|p| p.key != format!("{PLATFORM}#1234"));
    for p in &mut snap_e.people {
        p.authored.retain(|k| k != &format!("{PLATFORM}#1234"));
    }
    let mut store = Store::open(&app.db).unwrap();
    store
        .import(
            &snap_e,
            &serde_json::to_string(&snap_e).unwrap(),
            snap_e.generated_at,
        )
        .unwrap();

    let (sid_e, good_at_e, data_e) = repo_row(&app.db, PLATFORM).unwrap();
    assert_ne!(sid_e, sid_a);
    assert_eq!(ts(&good_at_e), snap_e.generated_at);
    assert!(data_e.get("closed_overlap").is_none());

    let (status_e, v2_e) = get_json(&app, "/api/v1/people/alice?format=slack-blocks-v2").await;
    assert_eq!(status_e, StatusCode::OK, "{v2_e}");
    assert_eq!(v2_list_count(&v2_e, "Reviews you owe"), 1);
    assert_eq!(v2_list_count(&v2_e, "Your move"), 0);
    assert_eq!(v2_e["blocks"][0]["rows"][1][1]["text"], "3");
    assert!(v2_e["blocks"].to_string().contains("platform#3000"));
    assert!(!v2_e["blocks"].to_string().contains("platform#1234"));
    assert!(
        !v2_e["blocks"][1]["elements"]
            .as_array()
            .unwrap()
            .iter()
            .any(|e| e["text"].as_str().unwrap_or("").contains("Stale data")),
        "stale caveat must clear after healthy refresh: {v2_e}"
    );
}

#[tokio::test]
async fn personal_blocks_v2_recovers_pre_upgrade_closed_overlap_before_and_after_failed_ingest() {
    use chrono::{DateTime, TimeDelta, Utc};
    use pr_hygiene::dashboard::ClosedPr;
    use pr_hygiene_service::store::Store;

    let ts = |s: &str| s.parse::<DateTime<Utc>>().unwrap();
    let app = app();
    let mut store = Store::open(&app.db).unwrap();

    // Snapshot A: healthy run with mid-run merge overlap on platform#3000.
    let mut snap_a = snapshot(5);
    for r in &mut snap_a.repos {
        r.engine_state_available = true;
        r.fetch_error = None;
        r.closed_error = None;
    }
    snap_a.generated_at = ts("2026-12-16T07:05:00Z");
    snap_a.closed_since = Some(snap_a.generated_at - TimeDelta::days(30));
    snap_a.closed.push(ClosedPr {
        key: format!("{PLATFORM}#3000"),
        repo: PLATFORM.into(),
        number: 3000,
        author: Some("carol".into()),
        author_id: Some(2),
        created_at: ts("2026-12-10T00:00:00Z"),
        ready_at: Some(ts("2026-12-10T00:00:00Z")),
        merged_at: Some(ts("2026-12-16T07:04:00Z")),
        closed_at: ts("2026-12-16T07:04:00Z"),
        reviews: vec![],
    });
    store
        .import(
            &snap_a,
            &serde_json::to_string(&snap_a).unwrap(),
            snap_a.generated_at,
        )
        .unwrap();

    // Snapshot B: failed fetch on platform (empty `closed`).
    let mut snap_b = snap_a.clone();
    snap_b.generated_at = ts("2026-12-16T08:05:00Z");
    snap_b.prs.retain(|p| p.repo != PLATFORM);
    snap_b.closed.clear();
    for r in &mut snap_b.repos {
        if r.repo == PLATFORM {
            r.fetch_error = Some("502 Bad Gateway".into());
            r.engine_state_available = false;
        }
    }
    store
        .import(
            &snap_b,
            &serde_json::to_string(&snap_b).unwrap(),
            snap_b.generated_at,
        )
        .unwrap();
    drop(store);

    // Rewrite SQLite `repos.data` and `view.body` to exact pre-upgrade shape (no `closed_overlap`
    // or `pr_evidence`), while keeping `snapshots[A].raw` retained on disk.
    let conn = rusqlite::Connection::open(&app.db).unwrap();
    let (sid_a, good_a, repo_raw): (i64, String, String) = conn
        .query_row(
            "SELECT snapshot_id, good_at, data FROM repos WHERE repo = ?1",
            [PLATFORM],
            |row| Ok((row.get(0)?, row.get(1)?, row.get(2)?)),
        )
        .unwrap();
    let mut repo_val: Value = serde_json::from_str(&repo_raw).unwrap();
    repo_val
        .as_object_mut()
        .unwrap()
        .remove("closures_reconciled");
    repo_val.as_object_mut().unwrap().remove("closed_overlap");
    repo_val.as_object_mut().unwrap().remove("pr_evidence");
    conn.execute(
        "UPDATE repos SET data = ?1 WHERE repo = ?2",
        rusqlite::params![serde_json::to_string(&repo_val).unwrap(), PLATFORM],
    )
    .unwrap();
    let view_raw: String = conn
        .query_row("SELECT body FROM view WHERE id = 1", [], |row| row.get(0))
        .unwrap();
    let mut view_val: Value = serde_json::from_str(&view_raw).unwrap();
    view_val
        .as_object_mut()
        .unwrap()
        .remove("closures_reconciled");
    view_val.as_object_mut().unwrap().remove("closed_overlap");
    conn.execute(
        "UPDATE view SET body = ?1 WHERE id = 1",
        [serde_json::to_string(&view_val).unwrap()],
    )
    .unwrap();
    drop(conn);

    // Path 1a: immediate v2 read on pre-upgrade stale View (before any post-upgrade ingest)
    // must recover platform#3000 from snapshots[A].raw via repos.snapshot_id.
    let (status_pre, v2_pre) = get_json(&app, "/api/v1/people/alice?format=slack-blocks-v2").await;
    assert_eq!(status_pre, StatusCode::OK, "{v2_pre}");
    assert_eq!(
        v2_list_count(&v2_pre, "Reviews you owe"),
        0,
        "pre-upgrade stale View must recover known closure from retained snapshot_id raw: {v2_pre}"
    );
    assert!(!v2_pre["blocks"].to_string().contains("platform#3000"));

    // Path 1b: first post-upgrade ingest fails platform; ingest must recover overlap from
    // snapshots[A].raw into repos.data without advancing good_at or snapshot_id so it survives
    // a subsequent raw retention purge.
    let mut snap_c = snap_b.clone();
    snap_c.generated_at = ts("2026-12-16T09:05:00Z");
    let mut store = Store::open(&app.db).unwrap();
    store
        .import(
            &snap_c,
            &serde_json::to_string(&snap_c).unwrap(),
            snap_c.generated_at,
        )
        .unwrap();
    drop(store);

    let conn = rusqlite::Connection::open(&app.db).unwrap();
    let (sid_c, good_c, repo_raw_c): (i64, String, String) = conn
        .query_row(
            "SELECT snapshot_id, good_at, data FROM repos WHERE repo = ?1",
            [PLATFORM],
            |row| Ok((row.get(0)?, row.get(1)?, row.get(2)?)),
        )
        .unwrap();
    assert_eq!(sid_c, sid_a, "recovery must not advance snapshot_id");
    assert_eq!(good_c, good_a, "recovery must not advance good_at");
    let repo_val_c: Value = serde_json::from_str(&repo_raw_c).unwrap();
    assert_eq!(
        repo_val_c["closed_overlap"],
        serde_json::json!([format!("{PLATFORM}#3000")])
    );
    assert_eq!(
        repo_val_c["pr_evidence"][format!("{PLATFORM}#3000")]["closed"]["merged"],
        serde_json::json!(true)
    );
    conn.execute("UPDATE snapshots SET raw = NULL", []).unwrap();
    drop(conn);

    let (status_c, v2_c) = get_json(&app, "/api/v1/people/alice?format=slack-blocks-v2").await;
    assert_eq!(status_c, StatusCode::OK, "{v2_c}");
    assert_eq!(
        v2_list_count(&v2_c, "Reviews you owe"),
        0,
        "recovered overlap must survive raw purge: {v2_c}"
    );
    assert!(!v2_c["blocks"].to_string().contains("platform#3000"));

    // Path 1c: when a pre-upgrade DB already had its retained raw snapshot purged (raw IS NULL),
    // absent evidence degrades honestly without error.
    let conn = rusqlite::Connection::open(&app.db).unwrap();
    conn.execute(
        "UPDATE repos SET data = ?1 WHERE repo = ?2",
        rusqlite::params![serde_json::to_string(&repo_val).unwrap(), PLATFORM],
    )
    .unwrap();
    drop(conn);
    let mut snap_d = snap_b.clone();
    snap_d.generated_at = ts("2026-12-16T10:05:00Z");
    let mut store = Store::open(&app.db).unwrap();
    store
        .import(
            &snap_d,
            &serde_json::to_string(&snap_d).unwrap(),
            snap_d.generated_at,
        )
        .unwrap();
    let (status_d, v2_d) = get_json(&app, "/api/v1/people/alice?format=slack-blocks-v2").await;
    assert_eq!(status_d, StatusCode::OK, "{v2_d}");
    assert_eq!(v2_list_count(&v2_d, "Reviews you owe"), 1);
}

#[tokio::test]
async fn personal_blocks_v2_prefers_confirmed_reopen_over_older_unmerged_closure_and_always_honors_merge(
) {
    use chrono::{DateTime, TimeDelta, Utc};
    use pr_hygiene::dashboard::ClosedPr;
    use pr_hygiene_service::store::Store;

    let ts = |s: &str| s.parse::<DateTime<Utc>>().unwrap();
    let app = app();
    let mut store = Store::open(&app.db).unwrap();

    // Healthy run A started at 10:00Z, read platform#3000 as open after a 10:02Z reopen
    // (updated_at = 10:02Z) and platform#1234 open with updated_at = 10:05Z.
    let mut snap_a = snapshot(5);
    for r in &mut snap_a.repos {
        r.engine_state_available = true;
        r.fetch_error = None;
        r.closed_error = None;
    }
    snap_a.generated_at = ts("2026-12-16T10:00:00Z");
    snap_a.closed_since = Some(snap_a.generated_at - TimeDelta::days(30));
    for p in &mut snap_a.prs {
        if p.key == format!("{PLATFORM}#3000") {
            p.updated_at = Some(ts("2026-12-16T10:02:00Z"));
        }
        if p.key == format!("{PLATFORM}#1234") {
            p.updated_at = Some(ts("2026-12-16T10:05:00Z"));
        }
    }
    store
        .import(
            &snap_a,
            &serde_json::to_string(&snap_a).unwrap(),
            snap_a.generated_at,
        )
        .unwrap();

    // Partial run B started later (10:00:30Z) and read an OLDER unmerged closure of #3000 at 10:01Z
    // (< A's confirmed reopen updated_at = 10:02Z). Must NOT exclude or persist #3000.
    let mut snap_b = snap_a.clone();
    snap_b.generated_at = ts("2026-12-16T10:00:30Z");
    for r in &mut snap_b.repos {
        if r.repo == PLATFORM {
            r.engine_state_available = false;
        }
    }
    snap_b.closed.push(ClosedPr {
        key: format!("{PLATFORM}#3000"),
        repo: PLATFORM.into(),
        number: 3000,
        author: Some("carol".into()),
        author_id: Some(2),
        created_at: ts("2026-12-10T00:00:00Z"),
        ready_at: Some(ts("2026-12-10T00:00:00Z")),
        merged_at: None,
        closed_at: ts("2026-12-16T10:01:00Z"),
        reviews: vec![],
    });
    store
        .import(
            &snap_b,
            &serde_json::to_string(&snap_b).unwrap(),
            snap_b.generated_at,
        )
        .unwrap();

    let (status_b, v2_b) = get_json(&app, "/api/v1/people/alice?format=slack-blocks-v2").await;
    assert_eq!(status_b, StatusCode::OK, "{v2_b}");
    assert_eq!(
        v2_list_count(&v2_b, "Reviews you owe"),
        1,
        "older unmerged closure must not hide a confirmed reopen: {v2_b}"
    );
    assert!(v2_b["blocks"].to_string().contains("platform#3000"));

    // Subsequent fetch failure C (empty `closed`): #3000 must still be visible.
    let mut snap_c = snap_b.clone();
    snap_c.generated_at = ts("2026-12-16T10:03:00Z");
    snap_c.prs.retain(|p| p.repo != PLATFORM);
    snap_c.closed.clear();
    for r in &mut snap_c.repos {
        if r.repo == PLATFORM {
            r.fetch_error = Some("502".into());
            r.engine_state_available = false;
        }
    }
    store
        .import(
            &snap_c,
            &serde_json::to_string(&snap_c).unwrap(),
            snap_c.generated_at,
        )
        .unwrap();
    let (_, v2_c) = get_json(&app, "/api/v1/people/alice?format=slack-blocks-v2").await;
    assert_eq!(
        v2_list_count(&v2_c, "Reviews you owe"),
        1,
        "subsequent fetch failure must not inherit rejected older unmerged closure: {v2_c}"
    );

    // Partial run D: NEWER unmerged closure of #3000 (closed_at = 10:04Z > 10:02Z) AND true merge
    // of #1234 (merged_at = 10:04Z, even though #1234 updated_at was 10:05Z). Both MUST persist.
    let mut snap_d = snap_b.clone();
    snap_d.generated_at = ts("2026-12-16T10:05:00Z");
    snap_d.closed = vec![
        ClosedPr {
            key: format!("{PLATFORM}#3000"),
            repo: PLATFORM.into(),
            number: 3000,
            author: Some("carol".into()),
            author_id: Some(2),
            created_at: ts("2026-12-10T00:00:00Z"),
            ready_at: Some(ts("2026-12-10T00:00:00Z")),
            merged_at: None,
            closed_at: ts("2026-12-16T10:04:00Z"),
            reviews: vec![],
        },
        ClosedPr {
            key: format!("{PLATFORM}#1234"),
            repo: PLATFORM.into(),
            number: 1234,
            author: Some("alice".into()),
            author_id: Some(1001),
            created_at: ts("2026-04-01T10:00:00Z"),
            ready_at: Some(ts("2026-04-01T10:00:00Z")),
            merged_at: Some(ts("2026-12-16T10:04:00Z")),
            closed_at: ts("2026-12-16T10:04:00Z"),
            reviews: vec![],
        },
    ];
    store
        .import(
            &snap_d,
            &serde_json::to_string(&snap_d).unwrap(),
            snap_d.generated_at,
        )
        .unwrap();

    // Subsequent fetch failure E (empty `closed`): both newer closure #3000 and true merge #1234
    // must remain excluded.
    let mut snap_e = snap_c.clone();
    snap_e.generated_at = ts("2026-12-16T10:06:00Z");
    store
        .import(
            &snap_e,
            &serde_json::to_string(&snap_e).unwrap(),
            snap_e.generated_at,
        )
        .unwrap();
    let (_, v2_e) = get_json(&app, "/api/v1/people/alice?format=slack-blocks-v2").await;
    assert_eq!(v2_list_count(&v2_e, "Reviews you owe"), 0, "{v2_e}");
    assert_eq!(v2_list_count(&v2_e, "Your move"), 0, "{v2_e}");
    assert_eq!(v2_e["blocks"][0]["rows"][1][1]["text"], "3", "{v2_e}");
}

#[tokio::test]
async fn personal_blocks_v2_preserves_known_closure_on_engine_only_refresh_with_closed_error_and_clears_on_github_reopen(
) {
    use chrono::{DateTime, TimeDelta, Utc};
    use pr_hygiene::dashboard::{ClosedPr, Stage};
    use pr_hygiene_service::store::Store;

    let ts = |s: &str| s.parse::<DateTime<Utc>>().unwrap();
    let app = app();
    let mut store = Store::open(&app.db).unwrap();

    // Snapshot A: healthy baseline with #1234 (alice's move) and #3000 (alice owes).
    let mut snap_a = snapshot(5);
    for r in &mut snap_a.repos {
        r.engine_state_available = true;
        r.fetch_error = None;
        r.closed_error = None;
    }
    snap_a.generated_at = ts("2026-12-16T10:00:00Z");
    snap_a.closed_since = Some(snap_a.generated_at - TimeDelta::days(30));
    store
        .import(
            &snap_a,
            &serde_json::to_string(&snap_a).unwrap(),
            snap_a.generated_at,
        )
        .unwrap();

    // Snapshot B: partial run records #1234 as MERGED and #3000 as CLOSED WITHOUT MERGE.
    let mut snap_b = snap_a.clone();
    snap_b.generated_at = ts("2026-12-16T10:05:00Z");
    for r in &mut snap_b.repos {
        if r.repo == PLATFORM {
            r.engine_state_available = false;
        }
    }
    snap_b.closed = vec![
        ClosedPr {
            key: format!("{PLATFORM}#1234"),
            repo: PLATFORM.into(),
            number: 1234,
            author: Some("alice".into()),
            author_id: Some(1001),
            created_at: ts("2026-04-01T10:00:00Z"),
            ready_at: Some(ts("2026-04-01T10:00:00Z")),
            merged_at: Some(ts("2026-12-16T10:04:00Z")),
            closed_at: ts("2026-12-16T10:04:00Z"),
            reviews: vec![],
        },
        ClosedPr {
            key: format!("{PLATFORM}#3000"),
            repo: PLATFORM.into(),
            number: 3000,
            author: Some("carol".into()),
            author_id: Some(2),
            created_at: ts("2026-04-15T00:00:00Z"),
            ready_at: Some(ts("2026-04-15T00:00:00Z")),
            merged_at: None,
            closed_at: ts("2026-12-16T10:04:00Z"),
            reviews: vec![],
        },
    ];
    store
        .import(
            &snap_b,
            &serde_json::to_string(&snap_b).unwrap(),
            snap_b.generated_at,
        )
        .unwrap();

    // Snapshot C: is_good = true, closed_error = Some("502"), closed = []:
    // - #1234 was omitted by GitHub open fetch and survives ONLY as an engine-only row
    //   (tracked=false, created_at=None, updated_at=None, milestone=None, priority=None, author_id=None).
    // - #3000 reopened on GitHub and was freshly observed open (tracked=true, updated_at=10:06Z).
    let mut snap_c = snap_a.clone();
    snap_c.generated_at = ts("2026-12-16T10:10:00Z");
    snap_c.closed.clear();
    for r in &mut snap_c.repos {
        if r.repo == PLATFORM {
            r.closed_error = Some("502 Bad Gateway".into());
        }
    }
    for p in &mut snap_c.prs {
        if p.key == format!("{PLATFORM}#1234") {
            p.tracked = false;
            p.created_at = None;
            p.updated_at = None;
            p.milestone = None;
            p.priority = None;
            p.author_id = None;
            p.stage = Stage::Mergeable;
            p.engine_state = Some("ready-to-merge".into());
            p.ci_failing = false;
            p.merge_conflict = false;
            p.changes_requested = false;
        }
        if p.key == format!("{PLATFORM}#3000") {
            p.tracked = true;
            p.updated_at = Some(ts("2026-12-16T10:06:00Z"));
        }
    }
    store
        .import(
            &snap_c,
            &serde_json::to_string(&snap_c).unwrap(),
            snap_c.generated_at,
        )
        .unwrap();

    let (status_c, v2_c) = get_json(&app, "/api/v1/people/alice?format=slack-blocks-v2").await;
    assert_eq!(status_c, StatusCode::OK, "{v2_c}");
    assert_eq!(
        v2_list_count(&v2_c, "Your move"),
        0,
        "engine-only row with failed closed fetch must not clear known merge #1234: {v2_c}"
    );
    assert_eq!(
        v2_c["blocks"][0]["rows"][1][1]["text"], "3",
        "known merged engine-only #1234 must stay out of Open on board: {v2_c}"
    );
    assert!(
        !v2_c["blocks"].to_string().contains("platform#1234"),
        "known merged engine-only #1234 must stay out of v2 lists and Best next action: {v2_c}"
    );
    assert_eq!(
        v2_list_count(&v2_c, "Reviews you owe"),
        1,
        "fresh GitHub open observation of unmerged #3000 must clear its exclusion: {v2_c}"
    );
    assert!(v2_c["blocks"].to_string().contains("platform#3000"));

    // Snapshot C2: even if an overlapping healthy run with closed_error still lists merged #1234
    // as tracked=true (read open before merge), irreversible merge keeps #1234 excluded.
    let mut snap_c2 = snap_a.clone();
    snap_c2.generated_at = ts("2026-12-16T10:15:00Z");
    snap_c2.closed.clear();
    for r in &mut snap_c2.repos {
        if r.repo == PLATFORM {
            r.closed_error = Some("502 Bad Gateway".into());
        }
    }
    store
        .import(
            &snap_c2,
            &serde_json::to_string(&snap_c2).unwrap(),
            snap_c2.generated_at,
        )
        .unwrap();
    let (_, v2_c2) = get_json(&app, "/api/v1/people/alice?format=slack-blocks-v2").await;
    assert_eq!(
        v2_list_count(&v2_c2, "Your move"),
        0,
        "irreversible merge #1234 must stay excluded even on tracked row with closed_error: {v2_c2}"
    );
    assert_eq!(v2_c2["blocks"][0]["rows"][1][1]["text"], "3", "{v2_c2}");
    assert!(!v2_c2["blocks"].to_string().contains("platform#1234"));

    // Snapshot D: once #1234 is gone from a normal healthy refresh, closed_overlap clears
    // while pr_evidence retains the bounded merge record for 30 days.
    let mut snap_d = snap_a.clone();
    snap_d.generated_at = ts("2026-12-16T10:20:00Z");
    snap_d.closed.clear();
    snap_d.prs.retain(|p| p.key != format!("{PLATFORM}#1234"));
    for p in &mut snap_d.people {
        p.authored.retain(|k| k != &format!("{PLATFORM}#1234"));
    }
    store
        .import(
            &snap_d,
            &serde_json::to_string(&snap_d).unwrap(),
            snap_d.generated_at,
        )
        .unwrap();
    drop(store);

    let conn = rusqlite::Connection::open(&app.db).unwrap();
    let persisted: String = conn
        .query_row(
            "SELECT data FROM repos WHERE repo = ?1",
            [PLATFORM],
            |row| row.get(0),
        )
        .unwrap();
    drop(conn);
    assert!(!persisted.contains("closed_overlap"));
    let persisted_val: Value = serde_json::from_str(&persisted).unwrap();
    assert_eq!(
        persisted_val["pr_evidence"][format!("{PLATFORM}#1234")]["closed"]["merged"],
        serde_json::json!(true)
    );
}

#[tokio::test]
async fn personal_blocks_v2_marks_change_unavailable_when_prior_morning_had_closed_error() {
    use chrono::{DateTime, TimeDelta, Utc};
    use pr_hygiene::dashboard::{ClosedPr, Stage};
    use pr_hygiene_service::store::Store;

    let ts = |s: &str| s.parse::<DateTime<Utc>>().unwrap();
    let app = app();
    let mut store = Store::open(&app.db).unwrap();

    // Prior day snapshot 0: healthy baseline with #1234 (alice's move).
    let mut prev_0 = snapshot(5);
    for r in &mut prev_0.repos {
        r.engine_state_available = true;
        r.fetch_error = None;
        r.closed_error = None;
    }
    prev_0.generated_at = ts("2026-12-15T06:00:00Z");
    prev_0.closed_since = Some(prev_0.generated_at - TimeDelta::days(30));
    store
        .import(
            &prev_0,
            &serde_json::to_string(&prev_0).unwrap(),
            prev_0.generated_at,
        )
        .unwrap();

    // Partial snapshot records #1234 merged before morning cutoff.
    let mut partial = prev_0.clone();
    partial.generated_at = ts("2026-12-15T06:30:00Z");
    partial.repos[0].engine_state_available = false;
    partial.closed.push(ClosedPr {
        key: format!("{PLATFORM}#1234"),
        repo: PLATFORM.into(),
        number: 1234,
        author: Some("alice".into()),
        author_id: Some(1001),
        created_at: ts("2026-04-01T10:00:00Z"),
        ready_at: Some(ts("2026-04-01T10:00:00Z")),
        merged_at: Some(ts("2026-12-15T06:20:00Z")),
        closed_at: ts("2026-12-15T06:20:00Z"),
        reviews: vec![],
    });
    store
        .import(
            &partial,
            &serde_json::to_string(&partial).unwrap(),
            partial.generated_at,
        )
        .unwrap();

    // Prior morning cutoff (Dec 15 07:05 UTC): healthy engine + open fetch, but closed_error failed
    // while #1234 lingered as an engine-only ghost (so Dec 15's real Your move count was 0).
    let mut prev_morning = prev_0.clone();
    prev_morning.generated_at = ts("2026-12-15T07:05:00Z");
    prev_morning.repos[0].closed_error = Some("502 Bad Gateway".into());
    for p in &mut prev_morning.prs {
        if p.key == format!("{PLATFORM}#1234") {
            p.tracked = false;
            p.created_at = None;
            p.updated_at = None;
            p.milestone = None;
            p.priority = None;
            p.author_id = None;
            p.stage = Stage::Mergeable;
            p.engine_state = Some("ready-to-merge".into());
        }
    }
    store
        .import(
            &prev_morning,
            &serde_json::to_string(&prev_morning).unwrap(),
            prev_morning.generated_at,
        )
        .unwrap();

    // Today's morning (Dec 16 07:05 UTC): healthy, #1234 gone (Your move is still 0).
    let mut today = prev_0.clone();
    today.generated_at = ts("2026-12-16T07:05:00Z");
    today.closed_since = Some(today.generated_at - TimeDelta::days(30));
    today.prs.retain(|p| p.key != format!("{PLATFORM}#1234"));
    for p in &mut today.people {
        p.authored.retain(|k| k != &format!("{PLATFORM}#1234"));
    }
    store
        .import(
            &today,
            &serde_json::to_string(&today).unwrap(),
            today.generated_at,
        )
        .unwrap();

    let (status, v2) = get_json(&app, "/api/v1/people/alice?format=slack-blocks-v2").await;
    assert_eq!(status, StatusCode::OK, "{v2}");
    let rows = v2["blocks"][0]["rows"].as_array().unwrap();
    assert_eq!(rows[1][1]["text"], "3");
    assert_eq!(
        rows[1][2]["text"], "—",
        "incomplete prior morning closed_error must render em-dash instead of fake -1 movement: {v2}"
    );
    assert_eq!(v2_list_count(&v2, "Your move"), 0);
    assert!(
        v2["blocks"][1]["elements"][0]["text"]
            .as_str()
            .unwrap()
            .starts_with(
                "Queue changes unavailable since yesterday morning (incomplete snapshot coverage)"
            ),
        "Block 1 must honestly state incomplete snapshot coverage: {v2}"
    );
}

#[tokio::test]
async fn personal_blocks_v2_keeps_unmerged_closure_on_older_open_read_and_clears_on_newer_partial_or_healthy_reopen(
) {
    use chrono::{DateTime, TimeDelta, Utc};
    use pr_hygiene::dashboard::ClosedPr;
    use pr_hygiene_service::store::Store;

    let ts = |s: &str| s.parse::<DateTime<Utc>>().unwrap();
    let app = app();
    let mut store = Store::open(&app.db).unwrap();

    // Snapshot A (10:00Z): healthy baseline with #3000 (alice owes) and #1234 (alice's move).
    let mut snap_a = snapshot(5);
    for r in &mut snap_a.repos {
        r.engine_state_available = true;
        r.fetch_error = None;
        r.closed_error = None;
    }
    snap_a.generated_at = ts("2026-12-16T10:00:00Z");
    snap_a.closed_since = Some(snap_a.generated_at - TimeDelta::days(30));
    for p in &mut snap_a.prs {
        p.updated_at = Some(ts("2026-12-16T09:50:00Z"));
    }
    store
        .import(
            &snap_a,
            &serde_json::to_string(&snap_a).unwrap(),
            snap_a.generated_at,
        )
        .unwrap();

    // Snapshot B (10:04Z): partial run records unmerged closure of #3000 at 10:04Z and
    // confirmed merge of #1234 at 10:04Z.
    let mut snap_b = snap_a.clone();
    snap_b.generated_at = ts("2026-12-16T10:04:00Z");
    snap_b.repos[0].engine_state_available = false;
    snap_b.closed = vec![
        ClosedPr {
            key: format!("{PLATFORM}#3000"),
            repo: PLATFORM.into(),
            number: 3000,
            author: Some("carol".into()),
            author_id: Some(2),
            created_at: ts("2026-04-15T00:00:00Z"),
            ready_at: Some(ts("2026-04-15T00:00:00Z")),
            merged_at: None,
            closed_at: ts("2026-12-16T10:04:00Z"),
            reviews: vec![],
        },
        ClosedPr {
            key: format!("{PLATFORM}#1234"),
            repo: PLATFORM.into(),
            number: 1234,
            author: Some("alice".into()),
            author_id: Some(1001),
            created_at: ts("2026-04-01T10:00:00Z"),
            ready_at: Some(ts("2026-04-01T10:00:00Z")),
            merged_at: Some(ts("2026-12-16T10:04:00Z")),
            closed_at: ts("2026-12-16T10:04:00Z"),
            reviews: vec![],
        },
    ];
    store
        .import(
            &snap_b,
            &serde_json::to_string(&snap_b).unwrap(),
            snap_b.generated_at,
        )
        .unwrap();

    // Snapshot C (10:05Z): overlapping healthy run that read #3000 open at 10:02Z (< 10:04Z)
    // and then failed its closed-PR fetch. Must NOT clear #3000's 10:04Z closure!
    let mut snap_c = snap_a.clone();
    snap_c.generated_at = ts("2026-12-16T10:05:00Z");
    snap_c.closed.clear();
    snap_c.repos[0].closed_error = Some("502 Bad Gateway".into());
    for p in &mut snap_c.prs {
        if p.key == format!("{PLATFORM}#3000") {
            p.updated_at = Some(ts("2026-12-16T10:02:00Z"));
        }
    }
    store
        .import(
            &snap_c,
            &serde_json::to_string(&snap_c).unwrap(),
            snap_c.generated_at,
        )
        .unwrap();

    let (_, v2_c) = get_json(&app, "/api/v1/people/alice?format=slack-blocks-v2").await;
    assert_eq!(
        v2_list_count(&v2_c, "Reviews you owe"),
        0,
        "open read at 10:02Z predating 10:04Z unmerged closure must NOT clear exclusion: {v2_c}"
    );
    assert_eq!(
        v2_list_count(&v2_c, "Your move"),
        0,
        "confirmed merge #1234 must stay excluded: {v2_c}"
    );
    assert_eq!(v2_c["blocks"][0]["rows"][1][1]["text"], "3", "{v2_c}");

    let conn = rusqlite::Connection::open(&app.db).unwrap();
    let (sid_c, good_c): (i64, String) = conn
        .query_row(
            "SELECT snapshot_id, good_at FROM repos WHERE repo = ?1",
            [PLATFORM],
            |row| Ok((row.get(0)?, row.get(1)?)),
        )
        .unwrap();
    drop(conn);

    // Snapshot D (10:07Z): partial run (fetch_error = None, engine_state_available = false)
    // sees #3000 reopened at 10:06Z (> 10:04Z) and also lists #1234 with 10:06Z.
    // Must clear unmerged #3000 WITHOUT advancing good_at/snapshot_id, and NEVER clear merged #1234!
    let mut snap_d = snap_a.clone();
    snap_d.generated_at = ts("2026-12-16T10:07:00Z");
    snap_d.closed.clear();
    snap_d.repos[0].engine_state_available = false;
    for p in &mut snap_d.prs {
        if p.key == format!("{PLATFORM}#3000") || p.key == format!("{PLATFORM}#1234") {
            p.updated_at = Some(ts("2026-12-16T10:06:00Z"));
        }
    }
    store
        .import(
            &snap_d,
            &serde_json::to_string(&snap_d).unwrap(),
            snap_d.generated_at,
        )
        .unwrap();

    let (_, v2_d) = get_json(&app, "/api/v1/people/alice?format=slack-blocks-v2").await;
    assert_eq!(
        v2_list_count(&v2_d, "Reviews you owe"),
        1,
        "partial run with newer 10:06Z GitHub reopen must clear 10:04Z unmerged closure: {v2_d}"
    );
    assert_eq!(
        v2_list_count(&v2_d, "Your move"),
        0,
        "partial run reopen observation must NEVER clear confirmed merge #1234: {v2_d}"
    );
    assert_eq!(v2_d["blocks"][0]["rows"][1][1]["text"], "3", "{v2_d}");
    let conn = rusqlite::Connection::open(&app.db).unwrap();
    let (sid_d, good_d): (i64, String) = conn
        .query_row(
            "SELECT snapshot_id, good_at FROM repos WHERE repo = ?1",
            [PLATFORM],
            |row| Ok((row.get(0)?, row.get(1)?)),
        )
        .unwrap();
    drop(conn);
    assert_eq!(sid_d, sid_c, "partial reopen must not advance snapshot_id");
    assert_eq!(good_d, good_c, "partial reopen must not advance good_at");
}

#[tokio::test]
async fn personal_blocks_v2_stale_recovery_resolves_immutable_snapshot_even_after_concurrent_refresh_and_deduplicates_reads(
) {
    use chrono::{DateTime, TimeDelta, Utc};
    use pr_hygiene::dashboard::ClosedPr;
    use pr_hygiene_service::store::{Reader, Store};

    let ts = |s: &str| s.parse::<DateTime<Utc>>().unwrap();
    let app = app();
    let mut store = Store::open(&app.db).unwrap();

    // Snapshot A (07:05Z): both repos healthy; platform#3000 merged mid-run.
    let mut snap_a = snapshot(5);
    for r in &mut snap_a.repos {
        r.engine_state_available = true;
        r.fetch_error = None;
        r.closed_error = None;
    }
    snap_a.generated_at = ts("2026-12-16T07:05:00Z");
    snap_a.closed_since = Some(snap_a.generated_at - TimeDelta::days(30));
    snap_a.closed.push(ClosedPr {
        key: format!("{PLATFORM}#3000"),
        repo: PLATFORM.into(),
        number: 3000,
        author: Some("carol".into()),
        author_id: Some(2),
        created_at: ts("2026-12-10T00:00:00Z"),
        ready_at: Some(ts("2026-12-10T00:00:00Z")),
        merged_at: Some(ts("2026-12-16T07:04:00Z")),
        closed_at: ts("2026-12-16T07:04:00Z"),
        reviews: vec![],
    });
    store
        .import(
            &snap_a,
            &serde_json::to_string(&snap_a).unwrap(),
            snap_a.generated_at,
        )
        .unwrap();

    // Snapshot B (08:05Z): BOTH repos fail fetch, sharing data_as_of = 07:05Z.
    let mut snap_b = snap_a.clone();
    snap_b.generated_at = ts("2026-12-16T08:05:00Z");
    snap_b.prs.clear();
    snap_b.closed.clear();
    for r in &mut snap_b.repos {
        r.fetch_error = Some("502".into());
        r.engine_state_available = false;
    }
    store
        .import(
            &snap_b,
            &serde_json::to_string(&snap_b).unwrap(),
            snap_b.generated_at,
        )
        .unwrap();

    // Strip closed_overlap and closures_reconciled from view B to simulate a pre-upgrade captured View.
    let conn = rusqlite::Connection::open(&app.db).unwrap();
    let view_raw: String = conn
        .query_row("SELECT body FROM view WHERE id = 1", [], |row| row.get(0))
        .unwrap();
    let mut view_val: Value = serde_json::from_str(&view_raw).unwrap();
    view_val
        .as_object_mut()
        .unwrap()
        .remove("closures_reconciled");
    view_val.as_object_mut().unwrap().remove("closed_overlap");
    conn.execute(
        "UPDATE view SET body = ?1 WHERE id = 1",
        [serde_json::to_string(&view_val).unwrap()],
    )
    .unwrap();
    drop(conn);

    // Capture View B, THEN concurrently ingest healthy Snapshot C (09:05Z) replacing `repos` rows.
    let reader = Reader::open(&app.db).unwrap();
    let view_b = reader.view().unwrap().unwrap();
    assert_eq!(view_b.stale_repos().len(), 2);

    let mut snap_c = snap_a.clone();
    snap_c.generated_at = ts("2026-12-16T09:05:00Z");
    snap_c.closed.clear();
    store
        .import(
            &snap_c,
            &serde_json::to_string(&snap_c).unwrap(),
            snap_c.generated_at,
        )
        .unwrap();

    // Lookup against immutable `snapshots` must still find Snapshot A once (deduplicated
    // across both stale repos sharing data_as_of = 07:05Z) even though `repos` moved to C.
    let stale_as_of: Vec<DateTime<Utc>> = view_b
        .repos
        .iter()
        .filter(|r| r.stale)
        .filter_map(|r| r.data_as_of)
        .collect();
    let rows = reader
        .stale_repo_raw_snapshots(&stale_as_of, view_b.version)
        .unwrap();
    assert_eq!(
        rows.len(),
        1,
        "stale recovery must resolve immutable Snapshot A after concurrent refresh and deduplicate shared data_as_of"
    );
    assert_eq!(rows[0].0, snap_a.generated_at);
    assert!(rows[0].2.contains(&format!("{PLATFORM}#3000")));
}

#[tokio::test]
async fn personal_blocks_v2_partial_reopen_clearing_last_good_closure_stays_open_in_response_and_after_failed_ingest(
) {
    use chrono::{DateTime, TimeDelta, Utc};
    use pr_hygiene::dashboard::ClosedPr;
    use pr_hygiene_service::store::Store;

    let ts = |s: &str| s.parse::<DateTime<Utc>>().unwrap();
    let app = app();
    let mut store = Store::open(&app.db).unwrap();

    // Snapshot A (10:00Z): healthy run with #3000 open at 09:59Z AND mid-run unmerged closure at 10:01Z.
    let mut snap_a = snapshot(5);
    for r in &mut snap_a.repos {
        r.engine_state_available = true;
        r.fetch_error = None;
        r.closed_error = None;
    }
    snap_a.generated_at = ts("2026-12-16T10:00:00Z");
    snap_a.closed_since = Some(snap_a.generated_at - TimeDelta::days(30));
    for p in &mut snap_a.prs {
        if p.key == format!("{PLATFORM}#3000") {
            p.updated_at = Some(ts("2026-12-16T09:59:00Z"));
        }
    }
    snap_a.closed.push(ClosedPr {
        key: format!("{PLATFORM}#3000"),
        repo: PLATFORM.into(),
        number: 3000,
        author: Some("carol".into()),
        author_id: Some(2),
        created_at: ts("2026-04-15T00:00:00Z"),
        ready_at: Some(ts("2026-04-15T00:00:00Z")),
        merged_at: None,
        closed_at: ts("2026-12-16T10:01:00Z"),
        reviews: vec![],
    });
    store
        .import(
            &snap_a,
            &serde_json::to_string(&snap_a).unwrap(),
            snap_a.generated_at,
        )
        .unwrap();

    let (_, v2_a) = get_json(&app, "/api/v1/people/alice?format=slack-blocks-v2").await;
    assert_eq!(v2_list_count(&v2_a, "Reviews you owe"), 0);

    // Snapshot B (10:07Z): partial run (fetch_error = None, engine_state_available = false)
    // observes #3000 reopened at 10:06Z (> 10:01Z). Must clear #3000 AND show it immediately in v2!
    let mut snap_b = snap_a.clone();
    snap_b.generated_at = ts("2026-12-16T10:07:00Z");
    snap_b.closed.clear();
    snap_b.repos[0].engine_state_available = false;
    for p in &mut snap_b.prs {
        if p.key == format!("{PLATFORM}#3000") {
            p.updated_at = Some(ts("2026-12-16T10:06:00Z"));
        }
    }
    store
        .import(
            &snap_b,
            &serde_json::to_string(&snap_b).unwrap(),
            snap_b.generated_at,
        )
        .unwrap();

    let (_, v2_b) = get_json(&app, "/api/v1/people/alice?format=slack-blocks-v2").await;
    assert_eq!(
        v2_list_count(&v2_b, "Reviews you owe"),
        1,
        "partial reopen clearing last-good closure must immediately restore PR in v2 response: {v2_b}"
    );
    assert!(v2_b["blocks"].to_string().contains("platform#3000"));
    assert!(
        !v2_b["blocks"].to_string().contains("*Best next action*"),
        "stale-repo guard must still suppress Best next action: {v2_b}"
    );

    // Snapshot C (10:15Z): next fetch fails completely (empty `closed`), while Snapshot A's raw
    // body is STILL retained on disk. Must NOT replay A's old 10:01Z closure!
    let mut snap_c = snap_a.clone();
    snap_c.generated_at = ts("2026-12-16T10:15:00Z");
    snap_c.prs.retain(|p| p.repo != PLATFORM);
    snap_c.closed.clear();
    snap_c.repos[0].fetch_error = Some("502 Bad Gateway".into());
    snap_c.repos[0].engine_state_available = false;
    store
        .import(
            &snap_c,
            &serde_json::to_string(&snap_c).unwrap(),
            snap_c.generated_at,
        )
        .unwrap();

    let (_, v2_c) = get_json(&app, "/api/v1/people/alice?format=slack-blocks-v2").await;
    assert_eq!(
        v2_list_count(&v2_c, "Reviews you owe"),
        1,
        "subsequent failed ingest must NOT replay cleared closure from Snapshot A raw: {v2_c}"
    );
    assert!(v2_c["blocks"].to_string().contains("platform#3000"));
}

#[tokio::test]
async fn personal_blocks_v2_retains_newer_partial_open_activity_even_without_existing_closure() {
    use chrono::{DateTime, TimeDelta, Utc};
    use pr_hygiene::dashboard::ClosedPr;
    use pr_hygiene_service::store::Store;

    let ts = |s: &str| s.parse::<DateTime<Utc>>().unwrap();
    let app = app();
    let mut store = Store::open(&app.db).unwrap();

    // Snapshot A (09:59Z): healthy baseline, #3000 and #1234 open at 09:59Z, no closures.
    let mut snap_a = snapshot(5);
    for r in &mut snap_a.repos {
        r.engine_state_available = true;
        r.fetch_error = None;
        r.closed_error = None;
    }
    snap_a.generated_at = ts("2026-12-16T09:59:00Z");
    snap_a.closed_since = Some(snap_a.generated_at - TimeDelta::days(30));
    for p in &mut snap_a.prs {
        p.updated_at = Some(ts("2026-12-16T09:59:00Z"));
    }
    store
        .import(
            &snap_a,
            &serde_json::to_string(&snap_a).unwrap(),
            snap_a.generated_at,
        )
        .unwrap();

    // Partial Run B (started 10:00Z): observes #3000 and #1234 open at 10:06Z (no existing closure).
    let mut snap_b = snap_a.clone();
    snap_b.generated_at = ts("2026-12-16T10:00:00Z");
    snap_b.repos[0].engine_state_available = false;
    for p in &mut snap_b.prs {
        if p.key == format!("{PLATFORM}#3000") || p.key == format!("{PLATFORM}#1234") {
            p.updated_at = Some(ts("2026-12-16T10:06:00Z"));
        }
    }
    store
        .import(
            &snap_b,
            &serde_json::to_string(&snap_b).unwrap(),
            snap_b.generated_at,
        )
        .unwrap();

    // Partial Run C (started 10:02Z > 10:00Z): reports OLDER 10:04Z unmerged closure for #3000
    // (< 10:06Z retained open activity) and 10:04Z TRUE MERGE for #1234.
    let mut snap_c = snap_a.clone();
    snap_c.generated_at = ts("2026-12-16T10:02:00Z");
    snap_c.repos[0].engine_state_available = false;
    snap_c.closed = vec![
        ClosedPr {
            key: format!("{PLATFORM}#3000"),
            repo: PLATFORM.into(),
            number: 3000,
            author: Some("carol".into()),
            author_id: Some(2),
            created_at: ts("2026-04-15T00:00:00Z"),
            ready_at: Some(ts("2026-04-15T00:00:00Z")),
            merged_at: None,
            closed_at: ts("2026-12-16T10:04:00Z"),
            reviews: vec![],
        },
        ClosedPr {
            key: format!("{PLATFORM}#1234"),
            repo: PLATFORM.into(),
            number: 1234,
            author: Some("alice".into()),
            author_id: Some(1001),
            created_at: ts("2026-04-01T10:00:00Z"),
            ready_at: Some(ts("2026-04-01T10:00:00Z")),
            merged_at: Some(ts("2026-12-16T10:04:00Z")),
            closed_at: ts("2026-12-16T10:04:00Z"),
            reviews: vec![],
        },
    ];
    store
        .import(
            &snap_c,
            &serde_json::to_string(&snap_c).unwrap(),
            snap_c.generated_at,
        )
        .unwrap();

    let (_, v2_c) = get_json(&app, "/api/v1/people/alice?format=slack-blocks-v2").await;
    assert_eq!(
        v2_list_count(&v2_c, "Reviews you owe"),
        1,
        "retained 10:06Z partial open activity must reject older 10:04Z unmerged closure: {v2_c}"
    );
    assert_eq!(
        v2_list_count(&v2_c, "Your move"),
        0,
        "irreversible merge #1234 must still win over 10:06Z open activity: {v2_c}"
    );
    assert_eq!(v2_c["blocks"][0]["rows"][1][1]["text"], "3", "{v2_c}");

    // Partial Run D (10:08Z): strictly newer 10:07Z unmerged closure for #3000 (> 10:06Z) takes effect.
    let mut snap_d = snap_a.clone();
    snap_d.generated_at = ts("2026-12-16T10:08:00Z");
    snap_d.repos[0].engine_state_available = false;
    snap_d.closed = vec![ClosedPr {
        key: format!("{PLATFORM}#3000"),
        repo: PLATFORM.into(),
        number: 3000,
        author: Some("carol".into()),
        author_id: Some(2),
        created_at: ts("2026-04-15T00:00:00Z"),
        ready_at: Some(ts("2026-04-15T00:00:00Z")),
        merged_at: None,
        closed_at: ts("2026-12-16T10:07:00Z"),
        reviews: vec![],
    }];
    store
        .import(
            &snap_d,
            &serde_json::to_string(&snap_d).unwrap(),
            snap_d.generated_at,
        )
        .unwrap();
    let (_, v2_d) = get_json(&app, "/api/v1/people/alice?format=slack-blocks-v2").await;
    assert_eq!(v2_list_count(&v2_d, "Reviews you owe"), 0, "{v2_d}");
}

#[tokio::test]
async fn personal_blocks_v2_marks_change_unavailable_when_prior_morning_has_unverified_engine_only_pr(
) {
    use chrono::{DateTime, TimeDelta, Utc};
    use pr_hygiene::dashboard::{ClosedPr, Stage};
    use pr_hygiene_service::store::Store;

    let ts = |s: &str| s.parse::<DateTime<Utc>>().unwrap();
    let app = app();
    let mut store = Store::open(&app.db).unwrap();

    // Prior day baseline (Dec 15 06:00Z): healthy with #1234 open.
    let mut base = snapshot(5);
    for r in &mut base.repos {
        r.engine_state_available = true;
        r.fetch_error = None;
        r.closed_error = None;
    }
    base.generated_at = ts("2026-12-15T06:00:00Z");
    base.closed_since = Some(base.generated_at - TimeDelta::days(30));
    store
        .import(
            &base,
            &serde_json::to_string(&base).unwrap(),
            base.generated_at,
        )
        .unwrap();

    // Partial snapshot (Dec 15 06:30Z) records confirmed merge of #1234.
    let mut partial = base.clone();
    partial.generated_at = ts("2026-12-15T06:30:00Z");
    partial.repos[0].engine_state_available = false;
    partial.closed.push(ClosedPr {
        key: format!("{PLATFORM}#1234"),
        repo: PLATFORM.into(),
        number: 1234,
        author: Some("alice".into()),
        author_id: Some(1001),
        created_at: ts("2026-04-01T10:00:00Z"),
        ready_at: Some(ts("2026-04-01T10:00:00Z")),
        merged_at: Some(ts("2026-12-15T06:20:00Z")),
        closed_at: ts("2026-12-15T06:20:00Z"),
        reviews: vec![],
    });
    store
        .import(
            &partial,
            &serde_json::to_string(&partial).unwrap(),
            partial.generated_at,
        )
        .unwrap();

    // Prior morning (Dec 15 07:05Z): closed_error is None across all repos, #1234 is an
    // engine-only ghost absent from raw `closed`, excluded via carried-forward merge evidence.
    let mut prev = base.clone();
    prev.generated_at = ts("2026-12-15T07:05:00Z");
    prev.closed_since = Some(prev.generated_at - TimeDelta::days(30));
    for p in &mut prev.prs {
        if p.key == format!("{PLATFORM}#1234") {
            p.tracked = false;
            p.created_at = None;
            p.updated_at = None;
            p.milestone = None;
            p.priority = None;
            p.author_id = None;
            p.stage = Stage::Mergeable;
            p.engine_state = Some("ready-to-merge".into());
        }
    }
    store
        .import(
            &prev,
            &serde_json::to_string(&prev).unwrap(),
            prev.generated_at,
        )
        .unwrap();

    // Today (Dec 16 07:05Z): healthy, #1234 gone (Your move is still 0).
    let mut today = base.clone();
    today.generated_at = ts("2026-12-16T07:05:00Z");
    today.closed_since = Some(today.generated_at - TimeDelta::days(30));
    today.prs.retain(|p| p.key != format!("{PLATFORM}#1234"));
    for p in &mut today.people {
        p.authored.retain(|k| k != &format!("{PLATFORM}#1234"));
    }
    store
        .import(
            &today,
            &serde_json::to_string(&today).unwrap(),
            today.generated_at,
        )
        .unwrap();
    drop(store);

    // With recorded effective exclusions for Dec 15, Change matches the real 3 -> 3 Open on board baseline.
    let (status, v2) = get_json(&app, "/api/v1/people/alice?format=slack-blocks-v2").await;
    assert_eq!(status, StatusCode::OK, "{v2}");
    let rows = v2["blocks"][0]["rows"].as_array().unwrap();
    assert_eq!(rows[1][1]["text"], "3");
    assert_eq!(
        rows[1][2]["text"], "0",
        "recorded effective prior exclusions must keep carried-forward merge baseline at 0: {v2}"
    );
    assert_eq!(v2_list_count(&v2, "Your move"), 0);

    // Simulate a pre-upgrade prior morning (no snapshot_closed_overlap): without recorded
    // effective exclusions, the unverified engine-only PR must degrade honestly to em-dash.
    let conn = rusqlite::Connection::open(&app.db).unwrap();
    let view_raw: String = conn
        .query_row("SELECT body FROM view WHERE id = 1", [], |row| row.get(0))
        .unwrap();
    let mut view_val: Value = serde_json::from_str(&view_raw).unwrap();
    view_val
        .as_object_mut()
        .unwrap()
        .remove("snapshot_closed_overlap");
    conn.execute(
        "UPDATE view SET body = ?1 WHERE id = 1",
        [serde_json::to_string(&view_val).unwrap()],
    )
    .unwrap();
    drop(conn);

    let fresh = app_for_db(&app.db);
    let (status_pre, v2_pre) =
        get_json(&fresh, "/api/v1/people/alice?format=slack-blocks-v2").await;
    assert_eq!(status_pre, StatusCode::OK, "{v2_pre}");
    let rows_pre = v2_pre["blocks"][0]["rows"].as_array().unwrap();
    assert_eq!(rows_pre[1][1]["text"], "3");
    assert_eq!(
        rows_pre[1][2]["text"], "—",
        "unverified engine-only PR without recorded effective exclusions must render em-dash: {v2_pre}"
    );
    assert!(
        v2_pre["blocks"][1]["elements"][0]["text"]
            .as_str()
            .unwrap()
            .starts_with(
                "Queue changes unavailable since yesterday morning (incomplete snapshot coverage)"
            ),
        "{v2_pre}"
    );
}

#[tokio::test]
async fn personal_blocks_v2_healthy_to_healthy_and_partial_to_healthy_reopen_precedence_match() {
    use chrono::{DateTime, TimeDelta, Utc};
    use pr_hygiene::dashboard::ClosedPr;
    use pr_hygiene_service::store::Store;

    let ts = |s: &str| s.parse::<DateTime<Utc>>().unwrap();

    for first_run_is_healthy in [true, false] {
        let app = app();
        let mut store = Store::open(&app.db).unwrap();

        // Baseline healthy snapshot at 06:55Z so both branches start from identical retained rows.
        let mut base = snapshot(5);
        for r in &mut base.repos {
            r.engine_state_available = true;
            r.fetch_error = None;
            r.closed_error = None;
        }
        base.generated_at = ts("2026-12-15T06:55:00Z");
        base.closed_since = Some(base.generated_at - TimeDelta::days(30));
        for p in &mut base.prs {
            p.updated_at = Some(ts("2026-12-15T06:50:00Z"));
        }
        store
            .import(
                &base,
                &serde_json::to_string(&base).unwrap(),
                base.generated_at,
            )
            .unwrap();

        // Run A (started 07:00Z, healthy OR partial): observes #3000 and #1234 open at 07:06Z.
        let mut run_a = base.clone();
        run_a.generated_at = ts("2026-12-15T07:00:00Z");
        run_a.repos[0].engine_state_available = first_run_is_healthy;
        for p in &mut run_a.prs {
            if p.key == format!("{PLATFORM}#3000") || p.key == format!("{PLATFORM}#1234") {
                p.updated_at = Some(ts("2026-12-15T07:06:00Z"));
            }
        }
        store
            .import(
                &run_a,
                &serde_json::to_string(&run_a).unwrap(),
                run_a.generated_at,
            )
            .unwrap();

        // Run B (started 07:02Z > 07:00Z, healthy): read #3000 open at 07:03Z and closed without
        // merge at 07:04Z (< 07:06Z reopen), AND read a confirmed merge of #1234 at 07:04Z.
        let mut run_b = base.clone();
        run_b.generated_at = ts("2026-12-15T07:02:00Z");
        for p in &mut run_b.prs {
            if p.key == format!("{PLATFORM}#3000") || p.key == format!("{PLATFORM}#1234") {
                p.updated_at = Some(ts("2026-12-15T07:03:00Z"));
            }
        }
        run_b.closed = vec![
            ClosedPr {
                key: format!("{PLATFORM}#3000"),
                repo: PLATFORM.into(),
                number: 3000,
                author: Some("carol".into()),
                author_id: Some(2),
                created_at: ts("2026-04-15T00:00:00Z"),
                ready_at: Some(ts("2026-04-15T00:00:00Z")),
                merged_at: None,
                closed_at: ts("2026-12-15T07:04:00Z"),
                reviews: vec![],
            },
            ClosedPr {
                key: format!("{PLATFORM}#1234"),
                repo: PLATFORM.into(),
                number: 1234,
                author: Some("alice".into()),
                author_id: Some(1001),
                created_at: ts("2026-04-01T10:00:00Z"),
                ready_at: Some(ts("2026-04-01T10:00:00Z")),
                merged_at: Some(ts("2026-12-15T07:04:00Z")),
                closed_at: ts("2026-12-15T07:04:00Z"),
                reviews: vec![],
            },
        ];
        store
            .import(
                &run_b,
                &serde_json::to_string(&run_b).unwrap(),
                run_b.generated_at,
            )
            .unwrap();

        let (_, v2_b) = get_json(&app, "/api/v1/people/alice?format=slack-blocks-v2").await;
        assert_eq!(
            v2_list_count(&v2_b, "Reviews you owe"),
            1,
            "first_run_is_healthy={first_run_is_healthy}: 07:06Z reopen must beat 07:04Z unmerged closure: {v2_b}"
        );
        assert_eq!(
            v2_list_count(&v2_b, "Your move"),
            0,
            "first_run_is_healthy={first_run_is_healthy}: confirmed merge #1234 must win over 07:06Z open activity: {v2_b}"
        );
        assert_eq!(v2_b["blocks"][0]["rows"][1][1]["text"], "3", "{v2_b}");

        // Run C (07:08Z, healthy): strictly newer 07:07Z unmerged closure for #3000 (> 07:06Z)
        // must take effect identically in both branches.
        let mut run_c = base.clone();
        run_c.generated_at = ts("2026-12-15T07:08:00Z");
        run_c.closed = vec![ClosedPr {
            key: format!("{PLATFORM}#3000"),
            repo: PLATFORM.into(),
            number: 3000,
            author: Some("carol".into()),
            author_id: Some(2),
            created_at: ts("2026-04-15T00:00:00Z"),
            ready_at: Some(ts("2026-04-15T00:00:00Z")),
            merged_at: None,
            closed_at: ts("2026-12-15T07:07:00Z"),
            reviews: vec![],
        }];
        store
            .import(
                &run_c,
                &serde_json::to_string(&run_c).unwrap(),
                run_c.generated_at,
            )
            .unwrap();
        let (_, v2_c) = get_json(&app, "/api/v1/people/alice?format=slack-blocks-v2").await;
        assert_eq!(
            v2_list_count(&v2_c, "Reviews you owe"),
            0,
            "first_run_is_healthy={first_run_is_healthy}: newer 07:07Z closure must exclude #3000: {v2_c}"
        );
    }
}

#[tokio::test]
async fn personal_blocks_v2_change_uses_effective_prior_morning_exclusions_and_degrades_when_missing(
) {
    use chrono::{DateTime, TimeDelta, Utc};
    use pr_hygiene::dashboard::ClosedPr;
    use pr_hygiene_service::store::Store;

    let ts = |s: &str| s.parse::<DateTime<Utc>>().unwrap();
    let app = app();
    let mut store = Store::open(&app.db).unwrap();

    // Dec 15 06:55Z baseline.
    let mut base = snapshot(5);
    for r in &mut base.repos {
        r.engine_state_available = true;
        r.fetch_error = None;
        r.closed_error = None;
    }
    base.generated_at = ts("2026-12-15T06:55:00Z");
    base.closed_since = Some(base.generated_at - TimeDelta::days(30));
    store
        .import(
            &base,
            &serde_json::to_string(&base).unwrap(),
            base.generated_at,
        )
        .unwrap();

    // Dec 15 07:00Z partial run records alice's authored PR #1234 reopened at 07:06Z.
    let mut run_a = base.clone();
    run_a.generated_at = ts("2026-12-15T07:00:00Z");
    run_a.repos[0].engine_state_available = false;
    for p in &mut run_a.prs {
        if p.key == format!("{PLATFORM}#1234") {
            p.updated_at = Some(ts("2026-12-15T07:06:00Z"));
        }
    }
    store
        .import(
            &run_a,
            &serde_json::to_string(&run_a).unwrap(),
            run_a.generated_at,
        )
        .unwrap();

    // Dec 15 07:02Z healthy run (selected as Dec 15 canonical morning!): raw `closed` has
    // older 07:04Z unmerged closure for alice's #1234, which carry-forward rejects so Dec 15's
    // effective Open on board count is 4.
    let mut run_b = base.clone();
    run_b.generated_at = ts("2026-12-15T07:02:00Z");
    for p in &mut run_b.prs {
        if p.key == format!("{PLATFORM}#1234") {
            p.updated_at = Some(ts("2026-12-15T07:03:00Z"));
        }
    }
    run_b.closed = vec![ClosedPr {
        key: format!("{PLATFORM}#1234"),
        repo: PLATFORM.into(),
        number: 1234,
        author: Some("alice".into()),
        author_id: Some(1001),
        created_at: ts("2026-04-01T10:00:00Z"),
        ready_at: Some(ts("2026-04-01T10:00:00Z")),
        merged_at: None,
        closed_at: ts("2026-12-15T07:04:00Z"),
        reviews: vec![],
    }];
    store
        .import(
            &run_b,
            &serde_json::to_string(&run_b).unwrap(),
            run_b.generated_at,
        )
        .unwrap();

    // Dec 16 07:05Z healthy run: alice's authored queue is unchanged (Open on board is still 4).
    let mut today = base.clone();
    today.generated_at = ts("2026-12-16T07:05:00Z");
    today.closed_since = Some(today.generated_at - TimeDelta::days(30));
    store
        .import(
            &today,
            &serde_json::to_string(&today).unwrap(),
            today.generated_at,
        )
        .unwrap();
    drop(store);

    let (status, v2) = get_json(&app, "/api/v1/people/alice?format=slack-blocks-v2").await;
    assert_eq!(status, StatusCode::OK, "{v2}");
    let rows = v2["blocks"][0]["rows"].as_array().unwrap();
    assert_eq!(rows[1][1]["text"], "4");
    assert_eq!(
        rows[1][2]["text"], "0",
        "unchanged authored queue after rejected raw unmerged closure must show 0, not +1: {v2}"
    );
    assert_eq!(
        v2["blocks"][1]["elements"][0]["text"],
        "Changes since yesterday morning · 0 of your PRs merged."
    );

    // When effective exclusions for the selected prior morning are absent (pre-upgrade View
    // without snapshot_closed_overlap) and the prior raw snapshot has an unmerged overlap for
    // alice, degrade honestly to em-dash instead of inventing +1.
    let conn = rusqlite::Connection::open(&app.db).unwrap();
    let view_raw: String = conn
        .query_row("SELECT body FROM view WHERE id = 1", [], |row| row.get(0))
        .unwrap();
    let mut view_val: Value = serde_json::from_str(&view_raw).unwrap();
    view_val
        .as_object_mut()
        .unwrap()
        .remove("snapshot_closed_overlap");
    conn.execute(
        "UPDATE view SET body = ?1 WHERE id = 1",
        [serde_json::to_string(&view_val).unwrap()],
    )
    .unwrap();
    drop(conn);

    let fresh = app_for_db(&app.db);
    let (status_pre, v2_pre) =
        get_json(&fresh, "/api/v1/people/alice?format=slack-blocks-v2").await;
    assert_eq!(status_pre, StatusCode::OK, "{v2_pre}");
    assert_eq!(
        v2_pre["blocks"][0]["rows"][1][2]["text"], "—",
        "missing effective prior exclusions with raw unmerged overlap must degrade to em-dash: {v2_pre}"
    );
}

#[tokio::test]
async fn personal_blocks_v2_recovers_pre_upgrade_closures_on_healthy_tracked_replacement() {
    use chrono::{DateTime, TimeDelta, Utc};
    use pr_hygiene::dashboard::ClosedPr;
    use pr_hygiene_service::store::Store;

    let ts = |s: &str| s.parse::<DateTime<Utc>>().unwrap();

    for reopen_3000 in [false, true] {
        let app = app();
        let mut store = Store::open(&app.db).unwrap();

        // Pre-upgrade Run A (07:00Z): #1234 confirmed merged at 07:04Z, #3000 unmerged closed
        // at 07:04Z, both still listed in `prs`.
        let mut run_a = snapshot(5);
        for r in &mut run_a.repos {
            r.engine_state_available = true;
            r.fetch_error = None;
            r.closed_error = None;
        }
        run_a.generated_at = ts("2026-12-15T07:00:00Z");
        run_a.closed_since = Some(run_a.generated_at - TimeDelta::days(30));
        for p in &mut run_a.prs {
            p.updated_at = Some(ts("2026-12-15T07:01:00Z"));
        }
        run_a.closed = vec![
            ClosedPr {
                key: format!("{PLATFORM}#1234"),
                repo: PLATFORM.into(),
                number: 1234,
                author: Some("alice".into()),
                author_id: Some(1001),
                created_at: ts("2026-04-01T10:00:00Z"),
                ready_at: Some(ts("2026-04-01T10:00:00Z")),
                merged_at: Some(ts("2026-12-15T07:04:00Z")),
                closed_at: ts("2026-12-15T07:04:00Z"),
                reviews: vec![],
            },
            ClosedPr {
                key: format!("{PLATFORM}#3000"),
                repo: PLATFORM.into(),
                number: 3000,
                author: Some("carol".into()),
                author_id: Some(2),
                created_at: ts("2026-04-15T00:00:00Z"),
                ready_at: Some(ts("2026-04-15T00:00:00Z")),
                merged_at: None,
                closed_at: ts("2026-12-15T07:04:00Z"),
                reviews: vec![],
            },
        ];
        store
            .import(
                &run_a,
                &serde_json::to_string(&run_a).unwrap(),
                run_a.generated_at,
            )
            .unwrap();

        // Simulate a base-writer pre-upgrade `repos` row (closures_reconciled omitted,
        // no overlap fields persisted), while `snapshots.raw` still retains Run A.
        let conn = rusqlite::Connection::open(&app.db).unwrap();
        let data_raw: String = conn
            .query_row("SELECT data FROM repos WHERE repo = ?1", [PLATFORM], |r| {
                r.get(0)
            })
            .unwrap();
        let mut data_val: Value = serde_json::from_str(&data_raw).unwrap();
        let obj = data_val.as_object_mut().unwrap();
        for k in ["closures_reconciled", "closed_overlap", "pr_evidence"] {
            obj.remove(k);
        }
        conn.execute(
            "UPDATE repos SET data = ?1 WHERE repo = ?2",
            rusqlite::params![serde_json::to_string(&data_val).unwrap(), PLATFORM],
        )
        .unwrap();
        drop(conn);

        // New writer ingests overlapping healthy tracked Run B (started 07:02Z, closed_error=None,
        // empty `closed`). Either #3000 was read at 07:03Z (< 07:04Z closure) or reopened at 07:06Z.
        let mut run_b = run_a.clone();
        run_b.generated_at = ts("2026-12-15T07:02:00Z");
        run_b.closed.clear();
        for p in &mut run_b.prs {
            if p.key == format!("{PLATFORM}#1234") {
                p.updated_at = Some(ts("2026-12-15T07:03:00Z"));
            } else if p.key == format!("{PLATFORM}#3000") {
                p.updated_at = Some(ts(if reopen_3000 {
                    "2026-12-15T07:06:00Z"
                } else {
                    "2026-12-15T07:03:00Z"
                }));
            }
        }
        store
            .import(
                &run_b,
                &serde_json::to_string(&run_b).unwrap(),
                run_b.generated_at,
            )
            .unwrap();

        let (_, v2_b) = get_json(&app, "/api/v1/people/alice?format=slack-blocks-v2").await;
        assert_eq!(
            v2_list_count(&v2_b, "Your move"),
            0,
            "reopen_3000={reopen_3000}: pre-upgrade confirmed merge #1234 must stay excluded on healthy tracked replacement: {v2_b}"
        );
        assert_eq!(v2_b["blocks"][0]["rows"][1][1]["text"], "3", "{v2_b}");
        let expected_owed = if reopen_3000 { 1 } else { 0 };
        assert_eq!(
            v2_list_count(&v2_b, "Reviews you owe"),
            expected_owed,
            "reopen_3000={reopen_3000}: pre-upgrade unmerged closure #3000 precedence on healthy tracked replacement: {v2_b}"
        );

        // Subsequent failed ingest must retain Run B's reconciled state without replaying cleared reopen.
        let mut run_c = run_b.clone();
        run_c.generated_at = ts("2026-12-15T07:10:00Z");
        run_c.prs.retain(|p| p.repo != PLATFORM);
        run_c.repos[0].fetch_error = Some("502 Bad Gateway".into());
        run_c.repos[0].engine_state_available = false;
        store
            .import(
                &run_c,
                &serde_json::to_string(&run_c).unwrap(),
                run_c.generated_at,
            )
            .unwrap();
        let (_, v2_c) = get_json(&app, "/api/v1/people/alice?format=slack-blocks-v2").await;
        assert_eq!(v2_list_count(&v2_c, "Your move"), 0, "{v2_c}");
        assert_eq!(v2_c["blocks"][0]["rows"][1][1]["text"], "3", "{v2_c}");
        assert_eq!(
            v2_list_count(&v2_c, "Reviews you owe"),
            expected_owed,
            "{v2_c}"
        );
    }
}

#[tokio::test]
async fn personal_blocks_v2_marks_change_unavailable_when_rollback_erases_snapshot_exclusions() {
    use chrono::{DateTime, TimeDelta, Utc};
    use pr_hygiene::dashboard::ClosedPr;
    use pr_hygiene_service::store::Store;

    let ts = |s: &str| s.parse::<DateTime<Utc>>().unwrap();
    let app = app();
    let mut store = Store::open(&app.db).unwrap();

    // Dec 15 06:00Z healthy baseline.
    let mut base = snapshot(5);
    for r in &mut base.repos {
        r.engine_state_available = true;
        r.fetch_error = None;
        r.closed_error = None;
    }
    base.generated_at = ts("2026-12-15T06:00:00Z");
    base.closed_since = Some(base.generated_at - TimeDelta::days(30));
    store
        .import(
            &base,
            &serde_json::to_string(&base).unwrap(),
            base.generated_at,
        )
        .unwrap();

    // Dec 15 06:30Z partial snapshot records confirmed merge of #1234.
    let mut partial = base.clone();
    partial.generated_at = ts("2026-12-15T06:30:00Z");
    partial.repos[0].engine_state_available = false;
    partial.closed.push(ClosedPr {
        key: format!("{PLATFORM}#1234"),
        repo: PLATFORM.into(),
        number: 1234,
        author: Some("alice".into()),
        author_id: Some(1001),
        created_at: ts("2026-04-01T10:00:00Z"),
        ready_at: Some(ts("2026-04-01T10:00:00Z")),
        merged_at: Some(ts("2026-12-15T06:20:00Z")),
        closed_at: ts("2026-12-15T06:20:00Z"),
        reviews: vec![],
    });
    store
        .import(
            &partial,
            &serde_json::to_string(&partial).unwrap(),
            partial.generated_at,
        )
        .unwrap();

    // Dec 15 07:05Z healthy morning: #1234 is STILL tracked in raw `prs` with empty raw `closed`
    // (overlapping earlier read), but carry-forward excludes #1234 so Dec 15 live Your move is 0.
    let mut prev_morning = base.clone();
    prev_morning.generated_at = ts("2026-12-15T07:05:00Z");
    prev_morning.closed.clear();
    store
        .import(
            &prev_morning,
            &serde_json::to_string(&prev_morning).unwrap(),
            prev_morning.generated_at,
        )
        .unwrap();

    // Simulate a base-writer rollback at 14:00Z that replaces view.body without snapshot_closed_overlap.
    let conn = rusqlite::Connection::open(&app.db).unwrap();
    let view_raw: String = conn
        .query_row("SELECT body FROM view WHERE id = 1", [], |row| row.get(0))
        .unwrap();
    let mut view_val: Value = serde_json::from_str(&view_raw).unwrap();
    view_val
        .as_object_mut()
        .unwrap()
        .remove("snapshot_closed_overlap");
    conn.execute(
        "UPDATE view SET body = ?1 WHERE id = 1",
        [serde_json::to_string(&view_val).unwrap()],
    )
    .unwrap();
    drop(conn);

    // Dec 16 07:05Z roll-forward healthy morning: #1234 gone (live Your move stays 0 -> 0).
    let mut today = base.clone();
    today.generated_at = ts("2026-12-16T07:05:00Z");
    today.closed_since = Some(today.generated_at - TimeDelta::days(30));
    today.prs.retain(|p| p.key != format!("{PLATFORM}#1234"));
    for p in &mut today.people {
        p.authored.retain(|k| k != &format!("{PLATFORM}#1234"));
    }
    store
        .import(
            &today,
            &serde_json::to_string(&today).unwrap(),
            today.generated_at,
        )
        .unwrap();
    drop(store);

    // Missing snapshot_closed_overlap for Dec 15 must degrade honestly to em-dash instead of fake -1.
    let (status, v2) = get_json(&app, "/api/v1/people/alice?format=slack-blocks-v2").await;
    assert_eq!(status, StatusCode::OK, "{v2}");
    let rows = v2["blocks"][0]["rows"].as_array().unwrap();
    assert_eq!(rows[1][1]["text"], "3");
    assert_eq!(
        rows[1][2]["text"], "—",
        "rollback erasing snapshot_closed_overlap must render em-dash rather than fake -1: {v2}"
    );
    assert_eq!(v2_list_count(&v2, "Your move"), 0);
    assert!(
        v2["blocks"][1]["elements"][0]["text"]
            .as_str()
            .unwrap()
            .starts_with(
                "Queue changes unavailable since yesterday morning (incomplete snapshot coverage)"
            ),
        "{v2}"
    );
}

#[tokio::test]
async fn personal_blocks_v2_recovers_pre_upgrade_merge_present_only_in_incoming_replacement() {
    use chrono::{DateTime, TimeDelta, Utc};
    use pr_hygiene::dashboard::ClosedPr;
    use pr_hygiene_service::store::Store;

    let ts = |s: &str| s.parse::<DateTime<Utc>>().unwrap();

    for reopen_3000 in [false, true] {
        let app = app();
        let mut store = Store::open(&app.db).unwrap();

        // Pre-upgrade Run A (started 07:00Z): #1234 merged at 07:04Z and #3000 closed without
        // merge at 07:04Z; NEITHER is in Run A's `prs` (both only appear in Run A's `closed`).
        let mut run_a = snapshot(5);
        for r in &mut run_a.repos {
            r.engine_state_available = true;
            r.fetch_error = None;
            r.closed_error = None;
        }
        run_a.generated_at = ts("2026-12-15T07:00:00Z");
        run_a.closed_since = Some(run_a.generated_at - TimeDelta::days(30));
        run_a
            .prs
            .retain(|p| p.key != format!("{PLATFORM}#1234") && p.key != format!("{PLATFORM}#3000"));
        for person in &mut run_a.people {
            person.authored.retain(|k| k != &format!("{PLATFORM}#1234"));
            person.owes.retain(|o| o.pr != format!("{PLATFORM}#3000"));
        }
        run_a.closed = vec![
            ClosedPr {
                key: format!("{PLATFORM}#1234"),
                repo: PLATFORM.into(),
                number: 1234,
                author: Some("alice".into()),
                author_id: Some(1001),
                created_at: ts("2026-04-01T10:00:00Z"),
                ready_at: Some(ts("2026-04-01T10:00:00Z")),
                merged_at: Some(ts("2026-12-15T07:04:00Z")),
                closed_at: ts("2026-12-15T07:04:00Z"),
                reviews: vec![],
            },
            ClosedPr {
                key: format!("{PLATFORM}#3000"),
                repo: PLATFORM.into(),
                number: 3000,
                author: Some("carol".into()),
                author_id: Some(2),
                created_at: ts("2026-04-15T00:00:00Z"),
                ready_at: Some(ts("2026-04-15T00:00:00Z")),
                merged_at: None,
                closed_at: ts("2026-12-15T07:04:00Z"),
                reviews: vec![],
            },
        ];
        store
            .import(
                &run_a,
                &serde_json::to_string(&run_a).unwrap(),
                run_a.generated_at,
            )
            .unwrap();

        // Simulate a base-writer pre-upgrade `repos` row (closures_reconciled omitted).
        let conn = rusqlite::Connection::open(&app.db).unwrap();
        let data_raw: String = conn
            .query_row("SELECT data FROM repos WHERE repo = ?1", [PLATFORM], |r| {
                r.get(0)
            })
            .unwrap();
        let mut data_val: Value = serde_json::from_str(&data_raw).unwrap();
        let obj = data_val.as_object_mut().unwrap();
        for k in ["closures_reconciled", "closed_overlap", "pr_evidence"] {
            obj.remove(k);
        }
        conn.execute(
            "UPDATE repos SET data = ?1 WHERE repo = ?2",
            rusqlite::params![serde_json::to_string(&data_val).unwrap(), PLATFORM],
        )
        .unwrap();
        drop(conn);

        // New writer ingests overlapping healthy Run B (started 07:02Z, empty `closed`) that
        // STILL lists #1234 and #3000 in `prs` (present only in incoming PRs, not in Run A's prs).
        let mut run_b = snapshot(5);
        for r in &mut run_b.repos {
            r.engine_state_available = true;
            r.fetch_error = None;
            r.closed_error = None;
        }
        run_b.generated_at = ts("2026-12-15T07:02:00Z");
        run_b.closed_since = Some(run_b.generated_at - TimeDelta::days(30));
        run_b.closed.clear();
        for p in &mut run_b.prs {
            if p.key == format!("{PLATFORM}#1234") {
                p.updated_at = Some(ts("2026-12-15T07:03:00Z"));
            } else if p.key == format!("{PLATFORM}#3000") {
                p.updated_at = Some(ts(if reopen_3000 {
                    "2026-12-15T07:06:00Z"
                } else {
                    "2026-12-15T07:03:00Z"
                }));
            }
        }
        store
            .import(
                &run_b,
                &serde_json::to_string(&run_b).unwrap(),
                run_b.generated_at,
            )
            .unwrap();

        let (_, v2_b) = get_json(&app, "/api/v1/people/alice?format=slack-blocks-v2").await;
        assert_eq!(
            v2_list_count(&v2_b, "Your move"),
            0,
            "reopen_3000={reopen_3000}: pre-upgrade confirmed merge #1234 absent from prev.prs must still be excluded from incoming prs: {v2_b}"
        );
        assert_eq!(v2_b["blocks"][0]["rows"][1][1]["text"], "3", "{v2_b}");
        let expected_owed = if reopen_3000 { 1 } else { 0 };
        assert_eq!(
            v2_list_count(&v2_b, "Reviews you owe"),
            expected_owed,
            "reopen_3000={reopen_3000}: pre-upgrade unmerged closure #3000 absent from prev.prs must respect reopen precedence: {v2_b}"
        );

        // Once reconciled, a subsequent failed ingest retains Run B's state without replaying a cleared reopen.
        let mut run_c = run_b.clone();
        run_c.generated_at = ts("2026-12-15T07:10:00Z");
        run_c.prs.retain(|p| p.repo != PLATFORM);
        run_c.repos[0].fetch_error = Some("502 Bad Gateway".into());
        run_c.repos[0].engine_state_available = false;
        store
            .import(
                &run_c,
                &serde_json::to_string(&run_c).unwrap(),
                run_c.generated_at,
            )
            .unwrap();
        let (_, v2_c) = get_json(&app, "/api/v1/people/alice?format=slack-blocks-v2").await;
        assert_eq!(v2_list_count(&v2_c, "Your move"), 0, "{v2_c}");
        assert_eq!(v2_c["blocks"][0]["rows"][1][1]["text"], "3", "{v2_c}");
        assert_eq!(
            v2_list_count(&v2_c, "Reviews you owe"),
            expected_owed,
            "{v2_c}"
        );
    }
}

#[tokio::test]
async fn personal_blocks_v2_preserves_pre_upgrade_incoming_only_merge_across_failed_refreshes() {
    use chrono::{DateTime, TimeDelta, Utc};
    use pr_hygiene::dashboard::ClosedPr;
    use pr_hygiene_service::store::Store;

    let ts = |s: &str| s.parse::<DateTime<Utc>>().unwrap();

    for (empty_retained_prs, failed_count) in [(false, 1usize), (true, 1usize), (false, 2usize)] {
        let app = app();
        let mut store = Store::open(&app.db).unwrap();

        // Pre-upgrade Run A (07:00Z): #1234 confirmed merged at 07:04Z and absent from Run A's
        // `prs`; when !empty_retained_prs, #3000 is in Run A's `prs` with an unmerged closure at
        // 07:04Z so we also prove a cleared reopen is never replayed.
        let mut run_a = snapshot(5);
        for r in &mut run_a.repos {
            r.engine_state_available = true;
            r.fetch_error = None;
            r.closed_error = None;
        }
        run_a.generated_at = ts("2026-12-15T07:00:00Z");
        run_a.closed_since = Some(run_a.generated_at - TimeDelta::days(30));
        if empty_retained_prs {
            run_a.prs.retain(|p| p.repo != PLATFORM);
            for person in &mut run_a.people {
                person.authored.retain(|k| !k.starts_with(PLATFORM));
                person.owes.retain(|o| !o.pr.starts_with(PLATFORM));
            }
        } else {
            run_a.prs.retain(|p| p.key != format!("{PLATFORM}#1234"));
            for person in &mut run_a.people {
                person.authored.retain(|k| k != &format!("{PLATFORM}#1234"));
            }
            for p in &mut run_a.prs {
                if p.key == format!("{PLATFORM}#3000") {
                    p.updated_at = Some(ts("2026-12-15T07:01:00Z"));
                }
            }
        }
        run_a.closed = vec![
            ClosedPr {
                key: format!("{PLATFORM}#1234"),
                repo: PLATFORM.into(),
                number: 1234,
                author: Some("alice".into()),
                author_id: Some(1001),
                created_at: ts("2026-04-01T10:00:00Z"),
                ready_at: Some(ts("2026-04-01T10:00:00Z")),
                merged_at: Some(ts("2026-12-15T07:04:00Z")),
                closed_at: ts("2026-12-15T07:04:00Z"),
                reviews: vec![],
            },
            ClosedPr {
                key: format!("{PLATFORM}#3000"),
                repo: PLATFORM.into(),
                number: 3000,
                author: Some("carol".into()),
                author_id: Some(2),
                created_at: ts("2026-04-15T00:00:00Z"),
                ready_at: Some(ts("2026-04-15T00:00:00Z")),
                merged_at: None,
                closed_at: ts("2026-12-15T07:04:00Z"),
                reviews: vec![],
            },
        ];
        store
            .import(
                &run_a,
                &serde_json::to_string(&run_a).unwrap(),
                run_a.generated_at,
            )
            .unwrap();

        // Simulate a base-writer pre-upgrade `repos` row (closures_reconciled omitted).
        let conn = rusqlite::Connection::open(&app.db).unwrap();
        let data_raw: String = conn
            .query_row("SELECT data FROM repos WHERE repo = ?1", [PLATFORM], |r| {
                r.get(0)
            })
            .unwrap();
        let mut data_val: Value = serde_json::from_str(&data_raw).unwrap();
        let obj = data_val.as_object_mut().unwrap();
        for k in ["closures_reconciled", "closed_overlap", "pr_evidence"] {
            obj.remove(k);
        }
        conn.execute(
            "UPDATE repos SET data = ?1 WHERE repo = ?2",
            rusqlite::params![serde_json::to_string(&data_val).unwrap(), PLATFORM],
        )
        .unwrap();
        drop(conn);

        // Intervening failed/partial refreshes before the healthy replacement arrives.
        // On F1 (when !empty_retained_prs), a partial GitHub open fetch also observes #3000
        // reopened at 07:06Z (> 07:04Z), clearing its unmerged closure.
        for i in 0..failed_count {
            let mut failed = snapshot(5);
            for r in &mut failed.repos {
                r.engine_state_available = true;
                r.fetch_error = None;
                r.closed_error = None;
            }
            failed.generated_at = ts("2026-12-15T07:01:00Z") + TimeDelta::seconds((i as i64) * 20);
            failed.closed.clear();
            failed.repos[0].engine_state_available = false;
            if i == 0 && !empty_retained_prs {
                for p in &mut failed.prs {
                    if p.key == format!("{PLATFORM}#3000") {
                        p.updated_at = Some(ts("2026-12-15T07:06:00Z"));
                    }
                }
            } else {
                failed.repos[0].fetch_error = Some("502 Bad Gateway".into());
                failed.prs.retain(|p| p.repo != PLATFORM);
            }
            store
                .import(
                    &failed,
                    &serde_json::to_string(&failed).unwrap(),
                    failed.generated_at,
                )
                .unwrap();
        }

        // Overlapping healthy Run B (07:02Z, empty `closed`) brings back #1234 (older 07:03Z
        // read) and #3000 (07:03Z). Confirmed merge #1234 must still be excluded, while #3000's
        // 07:06Z reopen (when !empty_retained_prs) must NOT be overridden by Run A's old 07:04Z
        // unmerged closure!
        let mut run_b = snapshot(5);
        for r in &mut run_b.repos {
            r.engine_state_available = true;
            r.fetch_error = None;
            r.closed_error = None;
        }
        run_b.generated_at = ts("2026-12-15T07:02:00Z");
        run_b.closed_since = Some(run_b.generated_at - TimeDelta::days(30));
        run_b.closed.clear();
        for p in &mut run_b.prs {
            if p.key == format!("{PLATFORM}#1234") || p.key == format!("{PLATFORM}#3000") {
                p.updated_at = Some(ts("2026-12-15T07:03:00Z"));
            }
        }
        store
            .import(
                &run_b,
                &serde_json::to_string(&run_b).unwrap(),
                run_b.generated_at,
            )
            .unwrap();
        drop(store);

        let (_, v2_b) = get_json(&app, "/api/v1/people/alice?format=slack-blocks-v2").await;
        assert_eq!(
            v2_list_count(&v2_b, "Your move"),
            0,
            "empty={empty_retained_prs}, failed={failed_count}: incoming-only confirmed merge #1234 must stay excluded after failed refresh(es): {v2_b}"
        );
        assert_eq!(v2_b["blocks"][0]["rows"][1][1]["text"], "3", "{v2_b}");
        if !empty_retained_prs {
            assert_eq!(
                v2_list_count(&v2_b, "Reviews you owe"),
                1,
                "empty={empty_retained_prs}, failed={failed_count}: cleared unmerged closure #3000 must NOT replay: {v2_b}"
            );
        } else {
            assert_eq!(
                v2_list_count(&v2_b, "Reviews you owe"),
                0,
                "empty={empty_retained_prs}, failed={failed_count}: unmerged 07:04Z closure of absent #3000 must survive failed fetch and beat 07:03Z open read: {v2_b}"
            );
        }

        // Healthy handoff keeps #1234 confirmed merged in pr_evidence and derived in closed_overlap.
        let conn = rusqlite::Connection::open(&app.db).unwrap();
        let after_data: String = conn
            .query_row("SELECT data FROM repos WHERE repo = ?1", [PLATFORM], |r| {
                r.get(0)
            })
            .unwrap();
        drop(conn);
        let after_val: Value = serde_json::from_str(&after_data).unwrap();
        assert_eq!(
            after_val["pr_evidence"][format!("{PLATFORM}#1234")]["closed"]["merged"],
            serde_json::json!(true),
            "confirmed merge #1234 must remain in pr_evidence after healthy handoff: {after_data}"
        );
        assert!(
            after_val["closed_overlap"]
                .as_array()
                .is_some_and(|arr| arr.iter().any(|v| v == &format!("{PLATFORM}#1234"))),
            "derived closed_overlap must include #1234 after healthy handoff: {after_data}"
        );
    }
}

#[tokio::test]
async fn personal_blocks_v2_retains_unmatched_current_writer_closures_and_open_evidence_with_pruning(
) {
    use chrono::{DateTime, TimeDelta, Utc};
    use pr_hygiene::dashboard::{ClosedPr, Stage};
    use pr_hygiene_service::store::Store;

    let ts = |s: &str| s.parse::<DateTime<Utc>>().unwrap();

    // Part A: Current-writer healthy snapshot reports #1234 (merged) and #3000 (unmerged)
    // ONLY in `closed` (absent from `prs`, with empty platform PRs), plus another repo's closure.
    // Test both direct healthy replacement and intervening failed fetch, and both older read
    // (07:03Z) and newer reopen (07:06Z) for #3000.
    for (intervening_fail, reopen_3000) in
        [(false, false), (false, true), (true, false), (true, true)]
    {
        let app = app();
        let mut store = Store::open(&app.db).unwrap();

        let mut run_a = snapshot(5);
        for r in &mut run_a.repos {
            r.engine_state_available = true;
            r.fetch_error = None;
            r.closed_error = None;
        }
        run_a.generated_at = ts("2026-12-15T07:00:00Z");
        run_a.closed_since = Some(run_a.generated_at - TimeDelta::days(30));
        run_a.prs.retain(|p| p.repo != PLATFORM);
        for person in &mut run_a.people {
            person.authored.retain(|k| !k.starts_with(PLATFORM));
            person.owes.retain(|o| !o.pr.starts_with(PLATFORM));
        }
        run_a.closed = vec![
            ClosedPr {
                key: format!("{PLATFORM}#1234"),
                repo: PLATFORM.into(),
                number: 1234,
                author: Some("alice".into()),
                author_id: Some(1001),
                created_at: ts("2026-04-01T10:00:00Z"),
                ready_at: Some(ts("2026-04-01T10:00:00Z")),
                merged_at: Some(ts("2026-12-15T07:04:00Z")),
                closed_at: ts("2026-12-15T07:04:00Z"),
                reviews: vec![],
            },
            ClosedPr {
                key: format!("{PLATFORM}#3000"),
                repo: PLATFORM.into(),
                number: 3000,
                author: Some("carol".into()),
                author_id: Some(2),
                created_at: ts("2026-04-15T00:00:00Z"),
                ready_at: Some(ts("2026-04-15T00:00:00Z")),
                merged_at: None,
                closed_at: ts("2026-12-15T07:04:00Z"),
                reviews: vec![],
            },
            ClosedPr {
                key: format!("{DASHCORE}#102"),
                repo: DASHCORE.into(),
                number: 102,
                author: Some("alice".into()),
                author_id: Some(1001),
                created_at: ts("2026-04-01T10:00:00Z"),
                ready_at: Some(ts("2026-04-01T10:00:00Z")),
                merged_at: Some(ts("2026-12-15T07:04:00Z")),
                closed_at: ts("2026-12-15T07:04:00Z"),
                reviews: vec![],
            },
        ];
        store
            .import(
                &run_a,
                &serde_json::to_string(&run_a).unwrap(),
                run_a.generated_at,
            )
            .unwrap();

        // No cross-repo pollution: platform row must not store rust-dashcore#102.
        let conn = rusqlite::Connection::open(&app.db).unwrap();
        let plat_raw: String = conn
            .query_row("SELECT data FROM repos WHERE repo = ?1", [PLATFORM], |r| {
                r.get(0)
            })
            .unwrap();
        drop(conn);
        assert!(
            !plat_raw.contains("rust-dashcore#102"),
            "repo-scoped closure evidence must never pollute another repository: {plat_raw}"
        );

        if intervening_fail {
            let mut failed = run_a.clone();
            failed.generated_at = ts("2026-12-15T07:01:00Z");
            failed.closed.clear();
            failed.repos[0].fetch_error = Some("502 Bad Gateway".into());
            failed.repos[0].engine_state_available = false;
            store
                .import(
                    &failed,
                    &serde_json::to_string(&failed).unwrap(),
                    failed.generated_at,
                )
                .unwrap();
        }

        let mut run_b = snapshot(5);
        for r in &mut run_b.repos {
            r.engine_state_available = true;
            r.fetch_error = None;
            r.closed_error = None;
        }
        run_b.generated_at = ts("2026-12-15T07:02:00Z");
        run_b.closed_since = Some(run_b.generated_at - TimeDelta::days(30));
        run_b.closed.clear();
        for p in &mut run_b.prs {
            if p.key == format!("{PLATFORM}#1234") {
                p.updated_at = Some(ts("2026-12-15T07:03:00Z"));
            } else if p.key == format!("{PLATFORM}#3000") {
                p.updated_at = Some(ts(if reopen_3000 {
                    "2026-12-15T07:06:00Z"
                } else {
                    "2026-12-15T07:03:00Z"
                }));
            }
        }
        store
            .import(
                &run_b,
                &serde_json::to_string(&run_b).unwrap(),
                run_b.generated_at,
            )
            .unwrap();
        drop(store);

        let (_, v2_b) = get_json(&app, "/api/v1/people/alice?format=slack-blocks-v2").await;
        assert_eq!(
            v2_list_count(&v2_b, "Your move"),
            0,
            "fail={intervening_fail}, reopen={reopen_3000}: unmatched current-writer merge #1234 must beat older open row: {v2_b}"
        );
        assert_eq!(v2_b["blocks"][0]["rows"][1][1]["text"], "2", "{v2_b}");
        let expected_owed = if reopen_3000 { 1 } else { 0 };
        assert_eq!(
            v2_list_count(&v2_b, "Reviews you owe"),
            expected_owed,
            "fail={intervening_fail}, reopen={reopen_3000}: unmatched current-writer unmerged closure #3000 precedence: {v2_b}"
        );
    }

    // Part B: Partial snapshot reports unmatched merge (#1234) and unmerged closure (#3000)
    // while platform's retained prs are empty; a second partial snapshot observes #3000 (and
    // #1234) open at 07:06Z BEFORE either enters retained prs; then healthy Run B with
    // closed_error brings back #1234 (engine-only) and #3000 (older 07:03Z read).
    {
        let app = app();
        let mut store = Store::open(&app.db).unwrap();

        let mut base = snapshot(5);
        for r in &mut base.repos {
            r.engine_state_available = true;
            r.fetch_error = None;
            r.closed_error = None;
        }
        base.generated_at = ts("2026-12-15T07:00:00Z");
        base.closed_since = Some(base.generated_at - TimeDelta::days(30));
        base.prs.retain(|p| p.repo != PLATFORM);
        for person in &mut base.people {
            person.authored.retain(|k| !k.starts_with(PLATFORM));
            person.owes.retain(|o| !o.pr.starts_with(PLATFORM));
        }
        store
            .import(
                &base,
                &serde_json::to_string(&base).unwrap(),
                base.generated_at,
            )
            .unwrap();

        // Partial F1 (07:01Z): unmatched merge #1234 and unmerged closure #3000 at 07:04Z.
        let mut f1 = base.clone();
        f1.generated_at = ts("2026-12-15T07:01:00Z");
        f1.repos[0].engine_state_available = false;
        f1.closed = vec![
            ClosedPr {
                key: format!("{PLATFORM}#1234"),
                repo: PLATFORM.into(),
                number: 1234,
                author: Some("alice".into()),
                author_id: Some(1001),
                created_at: ts("2026-04-01T10:00:00Z"),
                ready_at: Some(ts("2026-04-01T10:00:00Z")),
                merged_at: Some(ts("2026-12-15T07:04:00Z")),
                closed_at: ts("2026-12-15T07:04:00Z"),
                reviews: vec![],
            },
            ClosedPr {
                key: format!("{PLATFORM}#3000"),
                repo: PLATFORM.into(),
                number: 3000,
                author: Some("carol".into()),
                author_id: Some(2),
                created_at: ts("2026-04-15T00:00:00Z"),
                ready_at: Some(ts("2026-04-15T00:00:00Z")),
                merged_at: None,
                closed_at: ts("2026-12-15T07:04:00Z"),
                reviews: vec![],
            },
        ];
        store
            .import(&f1, &serde_json::to_string(&f1).unwrap(), f1.generated_at)
            .unwrap();

        // Partial F2 (07:01:30Z): observes #3000 and #1234 open at 07:06Z BEFORE entering retained prs.
        let mut f2 = snapshot(5);
        for r in &mut f2.repos {
            r.engine_state_available = true;
            r.fetch_error = None;
            r.closed_error = None;
        }
        f2.generated_at = ts("2026-12-15T07:01:30Z");
        f2.repos[0].engine_state_available = false;
        f2.closed.clear();
        for p in &mut f2.prs {
            if p.key == format!("{PLATFORM}#1234") || p.key == format!("{PLATFORM}#3000") {
                p.updated_at = Some(ts("2026-12-15T07:06:00Z"));
            }
        }
        store
            .import(&f2, &serde_json::to_string(&f2).unwrap(), f2.generated_at)
            .unwrap();

        // Healthy Run B (07:02Z) with closed_error brings back #1234 (engine-only) and #3000 (07:03Z).
        let mut run_b = snapshot(5);
        for r in &mut run_b.repos {
            r.engine_state_available = true;
            r.fetch_error = None;
            r.closed_error = None;
        }
        run_b.generated_at = ts("2026-12-15T07:02:00Z");
        run_b.repos[0].closed_error = Some("502 Bad Gateway".into());
        run_b.closed.clear();
        for p in &mut run_b.prs {
            if p.key == format!("{PLATFORM}#1234") {
                p.tracked = false;
                p.created_at = None;
                p.updated_at = None;
                p.milestone = None;
                p.priority = None;
                p.author_id = None;
                p.stage = Stage::Mergeable;
                p.engine_state = Some("ready-to-merge".into());
            } else if p.key == format!("{PLATFORM}#3000") {
                p.updated_at = Some(ts("2026-12-15T07:03:00Z"));
            }
        }
        store
            .import(
                &run_b,
                &serde_json::to_string(&run_b).unwrap(),
                run_b.generated_at,
            )
            .unwrap();
        drop(store);

        let (_, v2_b) = get_json(&app, "/api/v1/people/alice?format=slack-blocks-v2").await;
        assert_eq!(
            v2_list_count(&v2_b, "Your move"),
            0,
            "partial unmatched merge #1234 must exclude engine-only row on healthy handoff: {v2_b}"
        );
        assert_eq!(v2_b["blocks"][0]["rows"][1][1]["text"], "3", "{v2_b}");
        assert_eq!(
            v2_list_count(&v2_b, "Reviews you owe"),
            1,
            "partial 07:06Z reopen observed before #3000 entered retained prs must beat 07:04Z closure: {v2_b}"
        );
    }

    // Part C: Bounded lifetime pruning — unmatched evidence survives healthy refreshes
    // within and at the 30-day window and expires past 30 days.
    {
        let app = app();
        let mut store = Store::open(&app.db).unwrap();

        let mut day0 = snapshot(5);
        for r in &mut day0.repos {
            r.engine_state_available = true;
            r.fetch_error = None;
            r.closed_error = None;
        }
        day0.generated_at = ts("2026-12-01T07:00:00Z");
        day0.prs.retain(|p| p.key != format!("{PLATFORM}#1234"));
        day0.closed = vec![ClosedPr {
            key: format!("{PLATFORM}#1234"),
            repo: PLATFORM.into(),
            number: 1234,
            author: Some("alice".into()),
            author_id: Some(1001),
            created_at: ts("2026-04-01T10:00:00Z"),
            ready_at: Some(ts("2026-04-01T10:00:00Z")),
            merged_at: Some(ts("2026-12-01T06:55:00Z")),
            closed_at: ts("2026-12-01T06:55:00Z"),
            reviews: vec![],
        }];
        store
            .import(
                &day0,
                &serde_json::to_string(&day0).unwrap(),
                day0.generated_at,
            )
            .unwrap();

        // Within-window healthy refresh (day 15) and exact 30-day boundary refresh with #1234
        // absent from both prs and closed must retain #1234 in pr_evidence.
        for within_ts in ["2026-12-16T07:00:00Z", "2026-12-31T06:55:00Z"] {
            let mut within = day0.clone();
            within.generated_at = ts(within_ts);
            within.closed.clear();
            store
                .import(
                    &within,
                    &serde_json::to_string(&within).unwrap(),
                    within.generated_at,
                )
                .unwrap();

            let conn = rusqlite::Connection::open(&app.db).unwrap();
            let mid_raw: String = conn
                .query_row("SELECT data FROM repos WHERE repo = ?1", [PLATFORM], |r| {
                    r.get(0)
                })
                .unwrap();
            drop(conn);
            let mid_val: Value = serde_json::from_str(&mid_raw).unwrap();
            assert_eq!(
                mid_val["pr_evidence"][format!("{PLATFORM}#1234")]["closed"]["merged"],
                serde_json::json!(true),
                "unmatched evidence must survive healthy refresh at {within_ts}: {mid_raw}"
            );
        }

        let mut day31 = day0.clone();
        day31.generated_at = ts("2027-01-01T07:00:00Z");
        day31.closed.clear();
        store
            .import(
                &day31,
                &serde_json::to_string(&day31).unwrap(),
                day31.generated_at,
            )
            .unwrap();
        drop(store);

        let conn = rusqlite::Connection::open(&app.db).unwrap();
        let persisted: String = conn
            .query_row("SELECT data FROM repos WHERE repo = ?1", [PLATFORM], |r| {
                r.get(0)
            })
            .unwrap();
        drop(conn);
        assert!(
            !persisted.contains("pr_evidence"),
            "unmatched evidence older than 30 days must be pruned: {persisted}"
        );
    }
}

#[tokio::test]
async fn personal_blocks_v2_preserves_evidence_across_present_absent_transitions_and_cutoff() {
    use chrono::{DateTime, Utc};
    use pr_hygiene::dashboard::{ClosedPr, Stage};
    use pr_hygiene_service::store::Store;

    let ts = |s: &str| s.parse::<DateTime<Utc>>().unwrap();

    let make_healthy = |generated_at: &str| {
        let mut d = snapshot(5);
        for r in &mut d.repos {
            r.engine_state_available = true;
            r.fetch_error = None;
            r.closed_error = None;
        }
        d.generated_at = ts(generated_at);
        d.closed.clear();
        d
    };

    let make_engine_only = |pr: &mut pr_hygiene::dashboard::PrOut| {
        pr.tracked = false;
        pr.created_at = None;
        pr.updated_at = None;
        pr.milestone = None;
        pr.priority = None;
        pr.author_id = None;
    };

    // 1. Present -> Absent (with closed_error) -> Present:
    //    both confirmed merges and unmerged closures survive an inconclusive disappearance,
    //    while a strictly newer reopen clears only the unmerged closure (never a merge),
    //    and foreign-repo entries stay isolated.
    {
        let app = app();
        let mut store = Store::open(&app.db).unwrap();

        let mut snap_a = make_healthy("2026-12-16T10:00:00Z");
        for p in &mut snap_a.prs {
            if p.key == format!("{PLATFORM}#3000") {
                p.updated_at = Some(ts("2026-12-16T09:50:00Z"));
            }
        }
        snap_a.closed = vec![
            ClosedPr {
                key: format!("{PLATFORM}#1234"),
                repo: PLATFORM.into(),
                number: 1234,
                author: Some("alice".into()),
                author_id: Some(1001),
                created_at: ts("2026-04-01T10:00:00Z"),
                ready_at: Some(ts("2026-04-01T10:00:00Z")),
                merged_at: Some(ts("2026-12-16T09:55:00Z")),
                closed_at: ts("2026-12-16T09:55:00Z"),
                reviews: vec![],
            },
            ClosedPr {
                key: format!("{PLATFORM}#3000"),
                repo: PLATFORM.into(),
                number: 3000,
                author: Some("bob".into()),
                author_id: Some(1002),
                created_at: ts("2026-04-01T10:00:00Z"),
                ready_at: Some(ts("2026-04-01T10:00:00Z")),
                merged_at: None,
                closed_at: ts("2026-12-16T09:55:00Z"),
                reviews: vec![],
            },
            // Foreign-repo closure must not leak into platform.
            ClosedPr {
                key: format!("{DASHCORE}#9999"),
                repo: DASHCORE.into(),
                number: 9999,
                author: Some("alice".into()),
                author_id: Some(1001),
                created_at: ts("2026-04-01T10:00:00Z"),
                ready_at: Some(ts("2026-04-01T10:00:00Z")),
                merged_at: Some(ts("2026-12-16T09:55:00Z")),
                closed_at: ts("2026-12-16T09:55:00Z"),
                reviews: vec![],
            },
        ];
        store
            .import(
                &snap_a,
                &serde_json::to_string(&snap_a).unwrap(),
                snap_a.generated_at,
            )
            .unwrap();

        // Snapshot B: healthy replacement omitting both #1234 and #3000 while closed-PR fetch failed.
        let mut snap_b = make_healthy("2026-12-16T10:10:00Z");
        snap_b.prs.retain(|p| p.repo != PLATFORM);
        for p in &mut snap_b.people {
            p.authored.retain(|k| !k.starts_with(PLATFORM));
            p.owes.retain(|o| !o.pr.starts_with(PLATFORM));
        }
        for r in &mut snap_b.repos {
            if r.repo == PLATFORM {
                r.closed_error = Some("rate limit".into());
            }
        }
        store
            .import(
                &snap_b,
                &serde_json::to_string(&snap_b).unwrap(),
                snap_b.generated_at,
            )
            .unwrap();

        // Snapshot C: later healthy snapshot re-introducing #1234 (engine-only) and #3000
        // (older 09:52Z open read <= 09:55Z close) with closed_error.
        let mut snap_c = make_healthy("2026-12-16T10:20:00Z");
        for p in &mut snap_c.prs {
            if p.key == format!("{PLATFORM}#1234") {
                p.stage = Stage::Mergeable;
                make_engine_only(p);
            } else if p.key == format!("{PLATFORM}#3000") {
                p.updated_at = Some(ts("2026-12-16T09:52:00Z"));
            }
        }
        for r in &mut snap_c.repos {
            if r.repo == PLATFORM {
                r.closed_error = Some("rate limit".into());
            }
        }
        store
            .import(
                &snap_c,
                &serde_json::to_string(&snap_c).unwrap(),
                snap_c.generated_at,
            )
            .unwrap();

        let (st_c, v2_c) = get_json(&app, "/api/v1/people/alice?format=slack-blocks-v2").await;
        assert_eq!(st_c, StatusCode::OK, "{v2_c}");
        assert_eq!(
            v2_list_count(&v2_c, "Your move"),
            0,
            "confirmed merge #1234 must survive present->absent(closed_error)->present: {v2_c}"
        );
        assert_eq!(v2_c["blocks"][0]["rows"][1][1]["text"], "3", "{v2_c}");
        assert_eq!(
            v2_list_count(&v2_c, "Reviews you owe"),
            0,
            "unmerged closure #3000 must survive present->absent(closed_error)->present against older open read: {v2_c}"
        );

        // Snapshot D: strictly newer 10:25Z GitHub reopen clears unmerged #3000, while
        // confirmed merge #1234 stays excluded even with a newer timestamp.
        let mut snap_d = make_healthy("2026-12-16T10:30:00Z");
        for p in &mut snap_d.prs {
            if p.key == format!("{PLATFORM}#1234") || p.key == format!("{PLATFORM}#3000") {
                p.updated_at = Some(ts("2026-12-16T10:25:00Z"));
            }
        }
        for r in &mut snap_d.repos {
            if r.repo == PLATFORM {
                r.closed_error = Some("rate limit".into());
            }
        }
        store
            .import(
                &snap_d,
                &serde_json::to_string(&snap_d).unwrap(),
                snap_d.generated_at,
            )
            .unwrap();
        drop(store);

        let (st_d, v2_d) = get_json(&app, "/api/v1/people/alice?format=slack-blocks-v2").await;
        assert_eq!(st_d, StatusCode::OK, "{v2_d}");
        assert_eq!(
            v2_list_count(&v2_d, "Your move"),
            0,
            "confirmed merge #1234 must never be cleared by a newer open timestamp: {v2_d}"
        );
        assert_eq!(v2_d["blocks"][0]["rows"][1][1]["text"], "3", "{v2_d}");
        assert_eq!(
            v2_list_count(&v2_d, "Reviews you owe"),
            1,
            "strictly newer 10:25Z reopen must clear unmerged 09:55Z closure of #3000: {v2_d}"
        );

        // Cross-repository isolation: foreign DASHCORE#9999 must never enter PLATFORM's persisted evidence.
        let conn = rusqlite::Connection::open(&app.db).unwrap();
        let platform_raw: String = conn
            .query_row("SELECT data FROM repos WHERE repo = ?1", [PLATFORM], |r| {
                r.get(0)
            })
            .unwrap();
        drop(conn);
        assert!(
            !platform_raw.contains(&format!("{DASHCORE}#9999")),
            "foreign repository closure must never leak into platform repos.data: {platform_raw}"
        );
    }

    // 2. Present (healthy open OR partial open) -> Absent (closed_error) -> Present
    //    (older 07:03Z open + 07:04Z unmerged close vs newer 07:08Z close vs 07:04Z merge).
    for use_partial_open in [false, true] {
        for mode in ["older_unmerged", "newer_unmerged", "confirmed_merge"] {
            let app = app();
            let mut store = Store::open(&app.db).unwrap();

            let mut snap_a = make_healthy("2026-12-16T07:10:00Z");
            for p in &mut snap_a.prs {
                if p.key == format!("{PLATFORM}#3000") {
                    p.updated_at = Some(if use_partial_open {
                        ts("2026-12-16T07:02:00Z")
                    } else {
                        ts("2026-12-16T07:06:00Z")
                    });
                }
            }
            store
                .import(
                    &snap_a,
                    &serde_json::to_string(&snap_a).unwrap(),
                    snap_a.generated_at,
                )
                .unwrap();

            if use_partial_open {
                let mut snap_p = make_healthy("2026-12-16T07:12:00Z");
                for r in &mut snap_p.repos {
                    if r.repo == PLATFORM {
                        r.engine_state_available = false;
                        r.closed_error = Some("rate limit".into());
                    }
                }
                for p in &mut snap_p.prs {
                    if p.key == format!("{PLATFORM}#3000") {
                        p.updated_at = Some(ts("2026-12-16T07:06:00Z"));
                    }
                }
                store
                    .import(
                        &snap_p,
                        &serde_json::to_string(&snap_p).unwrap(),
                        snap_p.generated_at,
                    )
                    .unwrap();
            }

            // Snapshot B: healthy snapshot omitting #3000 with closed_error.
            let mut snap_b = make_healthy("2026-12-16T07:15:00Z");
            snap_b.prs.retain(|p| p.key != format!("{PLATFORM}#3000"));
            for p in &mut snap_b.people {
                p.owes.retain(|o| o.pr != format!("{PLATFORM}#3000"));
            }
            for r in &mut snap_b.repos {
                if r.repo == PLATFORM {
                    r.closed_error = Some("rate limit".into());
                }
            }
            store
                .import(
                    &snap_b,
                    &serde_json::to_string(&snap_b).unwrap(),
                    snap_b.generated_at,
                )
                .unwrap();

            // Snapshot C: lists #3000 open at 07:03Z with a closure depending on `mode`.
            let mut snap_c = make_healthy("2026-12-16T07:20:00Z");
            for p in &mut snap_c.prs {
                if p.key == format!("{PLATFORM}#3000") {
                    p.updated_at = Some(ts("2026-12-16T07:03:00Z"));
                }
            }
            let (merged_at, closed_at) = match mode {
                "older_unmerged" => (None, ts("2026-12-16T07:04:00Z")),
                "newer_unmerged" => (None, ts("2026-12-16T07:08:00Z")),
                "confirmed_merge" => (Some(ts("2026-12-16T07:04:00Z")), ts("2026-12-16T07:04:00Z")),
                _ => unreachable!(),
            };
            snap_c.closed = vec![ClosedPr {
                key: format!("{PLATFORM}#3000"),
                repo: PLATFORM.into(),
                number: 3000,
                author: Some("bob".into()),
                author_id: Some(1002),
                created_at: ts("2026-04-01T10:00:00Z"),
                ready_at: Some(ts("2026-04-01T10:00:00Z")),
                merged_at,
                closed_at,
                reviews: vec![],
            }];
            store
                .import(
                    &snap_c,
                    &serde_json::to_string(&snap_c).unwrap(),
                    snap_c.generated_at,
                )
                .unwrap();
            drop(store);

            let (st_c, v2_c) = get_json(&app, "/api/v1/people/alice?format=slack-blocks-v2").await;
            assert_eq!(st_c, StatusCode::OK, "{v2_c}");
            let expected = if mode == "older_unmerged" { 1 } else { 0 };
            assert_eq!(
                v2_list_count(&v2_c, "Reviews you owe"),
                expected,
                "partial={use_partial_open} mode={mode}: unexpected owed count: {v2_c}"
            );
        }
    }

    // 3. Cutoff boundaries: Absent->Present at exact day 30 still excludes,
    //    Absent->Present after day 30 (day 31) does NOT promote expired absent closure,
    //    and Present->Present past day 30 keeps matched closure until disappearance.
    for (at_day_30_exact, expected_move, expected_open) in
        [(true, 0usize, "3"), (false, 1usize, "4")]
    {
        let app = app();
        let mut store = Store::open(&app.db).unwrap();

        let mut day0 = make_healthy("2026-12-01T07:00:00Z");
        day0.prs.retain(|p| p.key != format!("{PLATFORM}#1234"));
        for p in &mut day0.people {
            p.authored.retain(|k| k != &format!("{PLATFORM}#1234"));
        }
        day0.closed = vec![ClosedPr {
            key: format!("{PLATFORM}#1234"),
            repo: PLATFORM.into(),
            number: 1234,
            author: Some("alice".into()),
            author_id: Some(1001),
            created_at: ts("2026-04-01T10:00:00Z"),
            ready_at: Some(ts("2026-04-01T10:00:00Z")),
            merged_at: Some(ts("2026-12-01T06:55:00Z")),
            closed_at: ts("2026-12-01T06:55:00Z"),
            reviews: vec![],
        }];
        store
            .import(
                &day0,
                &serde_json::to_string(&day0).unwrap(),
                day0.generated_at,
            )
            .unwrap();

        // Day 29 healthy refresh with #1234 still absent from both prs and closed.
        let mut day29 = day0.clone();
        day29.generated_at = ts("2026-12-30T06:55:00Z");
        day29.closed.clear();
        store
            .import(
                &day29,
                &serde_json::to_string(&day29).unwrap(),
                day29.generated_at,
            )
            .unwrap();

        // Healthy replacement re-introducing #1234 as engine-only with closed_error,
        // either at exact day 30 (closed_at == cutoff) or after day 30 (closed_at < cutoff).
        let mut snap_target = make_healthy(if at_day_30_exact {
            "2026-12-31T06:55:00Z"
        } else {
            "2027-01-01T07:00:00Z"
        });
        for p in &mut snap_target.prs {
            if p.key == format!("{PLATFORM}#1234") {
                p.stage = Stage::Mergeable;
                make_engine_only(p);
            }
        }
        for r in &mut snap_target.repos {
            if r.repo == PLATFORM {
                r.closed_error = Some("rate limit".into());
            }
        }
        store
            .import(
                &snap_target,
                &serde_json::to_string(&snap_target).unwrap(),
                snap_target.generated_at,
            )
            .unwrap();
        drop(store);

        let (st, v2) = get_json(&app, "/api/v1/people/alice?format=slack-blocks-v2").await;
        assert_eq!(st, StatusCode::OK, "{v2}");
        assert_eq!(
            v2_list_count(&v2, "Your move"),
            expected_move,
            "at_day_30_exact={at_day_30_exact}: unexpected move count for absent->present cutoff: {v2}"
        );
        assert_eq!(
            v2["blocks"][0]["rows"][1][1]["text"], expected_open,
            "at_day_30_exact={at_day_30_exact}: unexpected Open on board count: {v2}"
        );
    }

    // Present -> Present past day 30 keeps matched closure until disappearance.
    {
        let app = app();
        let mut store = Store::open(&app.db).unwrap();

        let mut day0 = make_healthy("2026-12-01T07:00:00Z");
        day0.closed = vec![ClosedPr {
            key: format!("{PLATFORM}#1234"),
            repo: PLATFORM.into(),
            number: 1234,
            author: Some("alice".into()),
            author_id: Some(1001),
            created_at: ts("2026-04-01T10:00:00Z"),
            ready_at: Some(ts("2026-04-01T10:00:00Z")),
            merged_at: Some(ts("2026-12-01T06:55:00Z")),
            closed_at: ts("2026-12-01T06:55:00Z"),
            reviews: vec![],
        }];
        store
            .import(
                &day0,
                &serde_json::to_string(&day0).unwrap(),
                day0.generated_at,
            )
            .unwrap();

        let mut day31 = make_healthy("2027-01-01T07:00:00Z");
        for p in &mut day31.prs {
            if p.key == format!("{PLATFORM}#1234") {
                p.stage = Stage::Mergeable;
                make_engine_only(p);
            }
        }
        for r in &mut day31.repos {
            if r.repo == PLATFORM {
                r.closed_error = Some("rate limit".into());
            }
        }
        store
            .import(
                &day31,
                &serde_json::to_string(&day31).unwrap(),
                day31.generated_at,
            )
            .unwrap();
        drop(store);

        let (st, v2) = get_json(&app, "/api/v1/people/alice?format=slack-blocks-v2").await;
        assert_eq!(st, StatusCode::OK, "{v2}");
        assert_eq!(
            v2_list_count(&v2, "Your move"),
            0,
            "matched closure staying continuously present in prs past 30 days must stay excluded: {v2}"
        );
        assert_eq!(v2["blocks"][0]["rows"][1][1]["text"], "3", "{v2}");

        // Day 32: once #1234 leaves prs cleanly past 30 days, its expired evidence is pruned.
        let mut day32 = make_healthy("2027-01-02T07:00:00Z");
        day32.prs.retain(|p| p.key != format!("{PLATFORM}#1234"));
        for p in &mut day32.people {
            p.authored.retain(|k| k != &format!("{PLATFORM}#1234"));
        }
        let mut store = Store::open(&app.db).unwrap();
        store
            .import(
                &day32,
                &serde_json::to_string(&day32).unwrap(),
                day32.generated_at,
            )
            .unwrap();
        drop(store);

        let conn = rusqlite::Connection::open(&app.db).unwrap();
        let day32_raw: String = conn
            .query_row("SELECT data FROM repos WHERE repo = ?1", [PLATFORM], |r| {
                r.get(0)
            })
            .unwrap();
        drop(conn);
        let day32_val: Value = serde_json::from_str(&day32_raw).unwrap();
        assert!(
            day32_val["pr_evidence"]
                .get(format!("{PLATFORM}#1234"))
                .is_none(),
            "expired closure must be pruned once PR leaves prs past 30 days: {day32_raw}"
        );
    }
}

#[tokio::test]
async fn personal_blocks_v2_your_prs_table_matches_team_predicates_and_separate_timing_coverage() {
    use chrono::{DateTime, TimeDelta, Utc};
    use pr_hygiene::dashboard::{ClosedPr, Kind, Lateness, PersonOut, PrOut, SinceBasis, Stage};
    use pr_hygiene_service::store::Store;

    let ts = |s: &str| s.parse::<DateTime<Utc>>().unwrap();

    let make_healthy = |generated_at: &str| {
        let mut d = snapshot(5);
        for r in &mut d.repos {
            r.engine_state_available = true;
            r.fetch_error = None;
            r.closed_error = None;
            r.stage_times_error = None;
        }
        d.generated_at = ts(generated_at);
        d.closed_since = Some(d.generated_at - TimeDelta::days(30));
        d.closed.clear();
        d
    };

    let clone_pr = |template: &PrOut,
                    number: u64,
                    author: Option<&str>,
                    author_kind: Kind,
                    stage: Stage,
                    since_basis: Option<SinceBasis>,
                    lateness: Option<Lateness>| {
        let mut p = template.clone();
        p.key = format!("{PLATFORM}#{number}");
        p.number = number;
        p.author = author.map(String::from);
        p.author_kind = author_kind;
        p.draft = stage == Stage::Draft;
        p.stage = stage;
        p.since_basis = since_basis;
        p.lateness = lateness;
        p.since = since_basis.map(|_| ts("2026-12-10T00:00:00Z"));
        p
    };

    // Part A: Live Now counts, list divergence, author filtering (mixed case, engine-only,
    // null author, other author's PR where recipient owes a review), non-author-owned overdue,
    // parked/unrecorded exclusions, closed exclusions, and bot-author waits_on_people filtering.
    {
        let app = app();
        let mut store = Store::open(&app.db).unwrap();
        let mut d = make_healthy("2026-12-16T07:00:00Z");
        let tpl = d.prs.iter().find(|p| p.number == 1234).unwrap().clone();
        d.prs
            .retain(|p| p.key == format!("{PLATFORM}#1234") || p.key == format!("{PLATFORM}#3000"));
        for p in &mut d.people {
            if p.login == "alice" {
                p.authored = vec![format!("{PLATFORM}#1234")];
            }
        }

        // Carol's PR #3000 (alice owes review on it, overdue) stays in d.prs & alice.owes.
        for p in &mut d.prs {
            if p.key == format!("{PLATFORM}#3000") {
                p.since_basis = Some(SinceBasis::Engine);
                p.lateness = Some(Lateness::Late);
            }
            if p.key == format!("{PLATFORM}#1234") {
                p.author = Some("ALICE".into());
                p.stage = Stage::Mergeable;
                p.since_basis = Some(SinceBasis::Engine);
                p.lateness = Some(Lateness::Ok);
            }
        }

        // #1235: engine-only PR authored by "Alice" in Review, Late -> Open, Awaiting review, Overdue.
        let mut p1235 = clone_pr(
            &tpl,
            1235,
            Some("Alice"),
            Kind::Human,
            Stage::Review,
            Some(SinceBasis::Engine),
            Some(Lateness::Late),
        );
        p1235.tracked = false;
        p1235.created_at = None;
        p1235.updated_at = None;
        p1235.milestone = None;
        p1235.priority = None;
        p1235.author_id = None;

        // #1236: non-author-owned (Maintainers) Blocked, VeryLate -> Open, Overdue (not Awaiting review).
        let p1236 = clone_pr(
            &tpl,
            1236,
            Some("alice"),
            Kind::Human,
            Stage::Blocked,
            Some(SinceBasis::Engine),
            Some(Lateness::VeryLate),
        );

        // #1237: Draft (parked, !in_flow), Late -> Open ONLY (not Overdue).
        let p1237 = clone_pr(
            &tpl,
            1237,
            Some("alice"),
            Kind::Human,
            Stage::Draft,
            Some(SinceBasis::Engine),
            Some(Lateness::Late),
        );

        // #1238: Queued, unrecorded stage start (since_basis: None) -> Open ONLY (not Overdue).
        let p1238 = clone_pr(
            &tpl,
            1238,
            Some("alice"),
            Kind::Human,
            Stage::Queued,
            None,
            Some(Lateness::Late),
        );

        // #1239: null author in Review, Late -> must NOT count for alice.
        let p1239 = clone_pr(
            &tpl,
            1239,
            None,
            Kind::Human,
            Stage::Review,
            Some(SinceBasis::Engine),
            Some(Lateness::Late),
        );

        // #1240: alice's PR in Review, Late, ALSO merged in `closed` -> excluded by closed_keys.
        let p1240 = clone_pr(
            &tpl,
            1240,
            Some("alice"),
            Kind::Human,
            Stage::Review,
            Some(SinceBasis::Engine),
            Some(Lateness::Late),
        );

        // Bot-author PRs to verify waits_on_people overdue predicate:
        // #1241: bot in SelfReview (Owner::Author), Late -> Open only (not Overdue).
        let p1241 = clone_pr(
            &tpl,
            1241,
            Some("dependabot[bot]"),
            Kind::Bot,
            Stage::SelfReview,
            Some(SinceBasis::Engine),
            Some(Lateness::Late),
        );
        // #1242: bot in Review (Owner::Reviewers), Late -> Open, Awaiting review, Overdue.
        let p1242 = clone_pr(
            &tpl,
            1242,
            Some("dependabot[bot]"),
            Kind::Bot,
            Stage::Review,
            Some(SinceBasis::Engine),
            Some(Lateness::Late),
        );

        d.prs
            .extend([p1235, p1236, p1237, p1238, p1239, p1240, p1241, p1242]);
        for p in &mut d.people {
            if p.login == "alice" {
                p.authored.extend([
                    format!("{PLATFORM}#1235"),
                    format!("{PLATFORM}#1236"),
                    format!("{PLATFORM}#1237"),
                    format!("{PLATFORM}#1238"),
                    format!("{PLATFORM}#1240"),
                ]);
            }
        }
        d.people.push(PersonOut {
            login: "dependabot[bot]".into(),
            kind: Kind::Bot,
            roles: vec![],
            owes: vec![],
            authored: vec![format!("{PLATFORM}#1241"), format!("{PLATFORM}#1242")],
            wip: Default::default(),
            review_slots: Default::default(),
            areas: Default::default(),
        });
        d.closed.push(ClosedPr {
            key: format!("{PLATFORM}#1240"),
            repo: PLATFORM.into(),
            number: 1240,
            author: Some("alice".into()),
            author_id: Some(1001),
            created_at: ts("2026-12-01T10:00:00Z"),
            ready_at: Some(ts("2026-12-01T10:00:00Z")),
            merged_at: Some(ts("2026-12-16T06:55:00Z")),
            closed_at: ts("2026-12-16T06:55:00Z"),
            reviews: vec![],
        });

        store
            .import(&d, &serde_json::to_string(&d).unwrap(), d.generated_at)
            .unwrap();
        drop(store);

        let (st, v2) = get_json(&app, "/api/v1/people/alice?format=slack-blocks-v2").await;
        assert_eq!(st, StatusCode::OK, "{v2}");
        let rows = v2["blocks"][0]["rows"].as_array().unwrap();
        assert_eq!(rows[0][0]["text"], "Your PRs");
        assert_eq!(rows[0][1]["text"], "Now");
        assert_eq!(rows[0][2]["text"], "Change");
        assert_eq!(rows[1][0]["text"], "Open on board");
        assert_eq!(rows[1][1]["text"], "5");
        assert_eq!(rows[1][2]["text"], "—");
        assert_eq!(rows[2][0]["text"], "Awaiting review");
        assert_eq!(rows[2][1]["text"], "1");
        assert_eq!(rows[2][2]["text"], "—");
        assert_eq!(rows[3][0]["text"], "Overdue PRs");
        assert_eq!(rows[3][1]["text"], "2");
        assert_eq!(rows[3][2]["text"], "—");

        let text = v2["text"].as_str().unwrap();
        assert!(
            text.starts_with(
                "*Your PRs*\nOpen on board: 5 (—)\nAwaiting review: 1 (—)\nOverdue PRs: 2 (—)\n"
            ),
            "plain-text scorecard must align with Your PRs table: {text}"
        );
        // Work lists stay independent (owed review on Carol's #3000 is 1, Your move is 1, Waiting on others is 1).
        assert!(text.contains("*Reviews you owe (1)*"), "{text}");
        assert!(text.contains("*Your move (1)*"), "{text}");
        assert!(text.contains("*Waiting on others (1)*"), "{text}");

        // Bot author: 2 open, 1 awaiting review, 1 overdue (SelfReview excluded by waits_on_people).
        let (bot_st, bot_v2) = get_json(
            &app,
            "/api/v1/people/dependabot%5Bbot%5D?format=slack-blocks-v2",
        )
        .await;
        assert_eq!(bot_st, StatusCode::OK, "{bot_v2}");
        let bot_rows = bot_v2["blocks"][0]["rows"].as_array().unwrap();
        assert_eq!(bot_rows[1][1]["text"], "2");
        assert_eq!(bot_rows[2][1]["text"], "1");
        assert_eq!(bot_rows[3][1]["text"], "1");
    }

    // Part B: Prior canonical morning deltas + separate overdue timing coverage (stage_times_error).
    for mode in ["both_complete", "cur_stage_error", "prev_stage_error"] {
        let app = app();
        let mut store = Store::open(&app.db).unwrap();

        let mut prev = make_healthy("2026-12-15T07:00:00Z");
        let tpl = prev.prs.iter().find(|p| p.number == 1234).unwrap().clone();
        prev.prs
            .retain(|p| p.key == format!("{PLATFORM}#1234") || p.key == format!("{PLATFORM}#3000"));
        for p in &mut prev.people {
            if p.login == "alice" {
                p.authored = vec![format!("{PLATFORM}#1234")];
            }
        }
        for p in &mut prev.prs {
            if p.key == format!("{PLATFORM}#1234") {
                p.author = Some("alice".into());
                p.stage = Stage::Mergeable;
                p.since_basis = Some(SinceBasis::Engine);
                p.lateness = Some(Lateness::Ok);
            }
        }
        // Prior: alice has #1234 (Mergeable fresh), #1235 (Review Late), #1236 (Blocked fresh),
        // plus #1240 merged in closed (excluded via snapshot_closed_overlap) => 3 / 1 / 1.
        let prev_1235 = clone_pr(
            &tpl,
            1235,
            Some("ALICE"),
            Kind::Human,
            Stage::Review,
            Some(SinceBasis::Engine),
            Some(Lateness::Late),
        );
        let prev_1236 = clone_pr(
            &tpl,
            1236,
            Some("alice"),
            Kind::Human,
            Stage::Blocked,
            Some(SinceBasis::Engine),
            Some(Lateness::Ok),
        );
        let prev_1240 = clone_pr(
            &tpl,
            1240,
            Some("alice"),
            Kind::Human,
            Stage::Review,
            Some(SinceBasis::Engine),
            Some(Lateness::Late),
        );
        prev.prs.extend([prev_1235, prev_1236, prev_1240]);
        prev.closed.push(ClosedPr {
            key: format!("{PLATFORM}#1240"),
            repo: PLATFORM.into(),
            number: 1240,
            author: Some("alice".into()),
            author_id: Some(1001),
            created_at: ts("2026-12-01T10:00:00Z"),
            ready_at: Some(ts("2026-12-01T10:00:00Z")),
            merged_at: Some(ts("2026-12-15T06:55:00Z")),
            closed_at: ts("2026-12-15T06:55:00Z"),
            reviews: vec![],
        });
        if mode == "prev_stage_error" {
            for r in &mut prev.repos {
                if r.repo == PLATFORM {
                    r.stage_times_error = Some("timeline rate limit".into());
                }
            }
        }
        store
            .import(
                &prev,
                &serde_json::to_string(&prev).unwrap(),
                prev.generated_at,
            )
            .unwrap();

        // Current: alice has #1234 (Mergeable fresh), #1235 (Review Late), #1236 (Blocked VeryLate),
        // #1237 (Draft Late, parked) => 4 / 1 / 2 -> expected deltas: +1 / 0 / (+1 or —).
        let mut cur = make_healthy("2026-12-16T07:00:00Z");
        cur.prs
            .retain(|p| p.key == format!("{PLATFORM}#1234") || p.key == format!("{PLATFORM}#3000"));
        for p in &mut cur.people {
            if p.login == "alice" {
                p.authored = vec![format!("{PLATFORM}#1234")];
            }
        }
        for p in &mut cur.prs {
            if p.key == format!("{PLATFORM}#1234") {
                p.author = Some("alice".into());
                p.stage = Stage::Mergeable;
                p.since_basis = Some(SinceBasis::Engine);
                p.lateness = Some(Lateness::Ok);
            }
        }
        let cur_1235 = clone_pr(
            &tpl,
            1235,
            Some("alice"),
            Kind::Human,
            Stage::Review,
            Some(SinceBasis::Engine),
            Some(Lateness::Late),
        );
        let cur_1236 = clone_pr(
            &tpl,
            1236,
            Some("alice"),
            Kind::Human,
            Stage::Blocked,
            Some(SinceBasis::Engine),
            Some(Lateness::VeryLate),
        );
        let cur_1237 = clone_pr(
            &tpl,
            1237,
            Some("alice"),
            Kind::Human,
            Stage::Draft,
            Some(SinceBasis::Engine),
            Some(Lateness::Late),
        );
        cur.prs.extend([cur_1235, cur_1236, cur_1237]);
        if mode == "cur_stage_error" {
            for r in &mut cur.repos {
                if r.repo == PLATFORM {
                    r.stage_times_error = Some("timeline rate limit".into());
                }
            }
        }
        store
            .import(
                &cur,
                &serde_json::to_string(&cur).unwrap(),
                cur.generated_at,
            )
            .unwrap();
        drop(store);

        let (st, v2) = get_json(&app, "/api/v1/people/alice?format=slack-blocks-v2").await;
        assert_eq!(st, StatusCode::OK, "{mode}: {v2}");
        let rows = v2["blocks"][0]["rows"].as_array().unwrap();
        assert_eq!(rows[1][1]["text"], "4", "{mode}: {v2}");
        assert_eq!(rows[1][2]["text"], "+1", "{mode}: {v2}");
        assert_eq!(rows[2][1]["text"], "1", "{mode}: {v2}");
        assert_eq!(rows[2][2]["text"], "0", "{mode}: {v2}");
        assert_eq!(rows[3][1]["text"], "2", "{mode}: {v2}");
        let ctx = v2["blocks"][1]["elements"].as_array().unwrap();
        match mode {
            "both_complete" => {
                assert_eq!(rows[3][2]["text"], "+1", "{mode}: {v2}");
                assert_eq!(ctx.len(), 1, "{mode}: {v2}");
            }
            "cur_stage_error" => {
                assert_eq!(rows[3][2]["text"], "—", "{mode}: {v2}");
                assert_eq!(ctx.len(), 2, "{mode}: {v2}");
                assert!(
                    ctx[1]["text"]
                        .as_str()
                        .unwrap()
                        .contains("Stage entry times incomplete"),
                    "{mode}: {v2}"
                );
            }
            "prev_stage_error" => {
                assert_eq!(rows[3][2]["text"], "—", "{mode}: {v2}");
                assert_eq!(ctx.len(), 2, "{mode}: {v2}");
                assert!(
                    ctx[1]["text"]
                        .as_str()
                        .unwrap()
                        .contains("Prior stage entry times incomplete"),
                    "{mode}: {v2}"
                );
            }
            _ => unreachable!(),
        }
    }
}

#[tokio::test]
async fn personal_blocks_v2_review_slot_footer_excludes_closed_overlaps_while_legacy_stays_unchanged(
) {
    use chrono::{DateTime, TimeDelta, Utc};
    use pr_hygiene::dashboard::{refresh_review_slots, ClosedPr, RepoOut, Stage};
    use pr_hygiene_service::store::Store;

    let ts = |s: &str| s.parse::<DateTime<Utc>>().unwrap();
    let app = app();
    let mut store = Store::open(&app.db).unwrap();

    let mut d = snapshot(6);
    d.generated_at = ts("2026-12-16T08:00:00Z");
    d.closed_since = Some(d.generated_at - TimeDelta::days(30));
    for r in &mut d.repos {
        r.engine_state_available = true;
        r.fetch_error = None;
        r.closed_error = None;
    }
    if !d.repos.iter().any(|r| r.repo == "dashpay/tenderdash") {
        d.repos.push(RepoOut {
            repo: "dashpay/tenderdash".into(),
            engine_state_available: true,
            fetch_error: None,
            stage_times_error: None,
            slot_limit: 5,
            closed_error: None,
        });
    }
    let template = d.prs.iter().find(|p| p.number == 3000).unwrap().clone();
    let mut p501 = template.clone();
    p501.key = format!("{PLATFORM}#501");
    p501.repo = PLATFORM.into();
    p501.number = 501;
    p501.author = Some("alice".into());
    p501.stage = Stage::Review;
    p501.slot_occupied = Some(true);

    let mut p502 = p501.clone();
    p502.key = format!("{PLATFORM}#502");
    p502.number = 502;

    let mut t601 = p501.clone();
    t601.key = "dashpay/tenderdash#601".into();
    t601.repo = "dashpay/tenderdash".into();
    t601.number = 601;

    d.prs = vec![p501, p502, t601];
    d.closed = vec![
        ClosedPr {
            key: format!("{PLATFORM}#501"),
            repo: PLATFORM.into(),
            number: 501,
            author: Some("alice".into()),
            author_id: Some(1),
            created_at: ts("2026-12-10T08:00:00Z"),
            ready_at: Some(ts("2026-12-10T08:00:00Z")),
            merged_at: Some(ts("2026-12-16T07:59:00Z")),
            closed_at: ts("2026-12-16T07:59:00Z"),
            reviews: vec![],
        },
        ClosedPr {
            key: "dashpay/tenderdash#601".into(),
            repo: "dashpay/tenderdash".into(),
            number: 601,
            author: Some("alice".into()),
            author_id: Some(1),
            created_at: ts("2026-12-10T08:00:00Z"),
            ready_at: Some(ts("2026-12-10T08:00:00Z")),
            merged_at: Some(ts("2026-12-16T07:59:00Z")),
            closed_at: ts("2026-12-16T07:59:00Z"),
            reviews: vec![],
        },
    ];
    let alice = d.people.iter_mut().find(|p| p.login == "alice").unwrap();
    alice.owes.clear();
    alice.authored = d.prs.iter().map(|p| p.key.clone()).collect();
    refresh_review_slots(&mut d.people, &d.prs);
    store
        .import(&d, &serde_json::to_string(&d).unwrap(), d.generated_at)
        .unwrap();
    drop(store);

    let (st_v2, v2) = get_json(&app, "/api/v1/people/alice?format=slack-blocks-v2").await;
    assert_eq!(st_v2, StatusCode::OK, "{v2}");
    assert_eq!(v2["blocks"][0]["rows"][1][1]["text"], "1", "{v2}");
    let v2_blocks = v2["blocks"].to_string();
    let v2_text = v2["text"].as_str().unwrap();
    assert!(
        v2_blocks.contains("dashpay/platform: 1 of 5 review slots occupied; 0 queued"),
        "{v2_blocks}"
    );
    assert!(
        v2_text.contains("dashpay/platform: 1 of 5 review slots occupied; 0 queued"),
        "{v2_text}"
    );
    assert!(!v2_blocks.contains("dashpay/tenderdash:"), "{v2_blocks}");
    assert!(!v2_text.contains("dashpay/tenderdash:"), "{v2_text}");

    // Legacy plain Slack, v1 blocks, and JSON keep View.people untouched.
    let slack_res = get(&app, "/api/v1/people/alice?format=slack").await;
    assert_eq!(slack_res.status(), StatusCode::OK);
    let slack_text = text_body(slack_res).await;
    assert!(
        slack_text.contains("dashpay/platform: 2 of 5 review slots occupied; 0 queued"),
        "{slack_text}"
    );
    assert!(
        slack_text.contains("dashpay/tenderdash: 1 of 5 review slots occupied; 0 queued"),
        "{slack_text}"
    );

    let (st_v1, v1) = get_json(&app, "/api/v1/people/alice?format=slack-blocks").await;
    assert_eq!(st_v1, StatusCode::OK);
    assert!(v1["blocks"]
        .to_string()
        .contains("dashpay/platform: 2 of 5 review slots occupied; 0 queued"));
    assert!(v1["blocks"]
        .to_string()
        .contains("dashpay/tenderdash: 1 of 5 review slots occupied; 0 queued"));

    let (st_json, person_json) = get_json(&app, "/api/v1/people/alice").await;
    assert_eq!(st_json, StatusCode::OK);
    assert_eq!(
        person_json["person"]["review_slots"][PLATFORM]["occupied"],
        2
    );
    assert_eq!(
        person_json["person"]["review_slots"]["dashpay/tenderdash"]["occupied"],
        1
    );
}
