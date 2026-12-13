//! Native stack membership sampled independently of PR Hygiene policy.
use crate::dashboard::{Dashboard, PrOut};
use crate::fetcher::Fetcher;
use anyhow::{ensure, Result};
use reqwest::Client;
use serde::{Deserialize, Deserializer, Serialize};
use std::collections::{HashMap, HashSet};
use std::time::Duration;

#[derive(Clone, Copy, Debug, Eq, PartialEq, Serialize, Deserialize)]
pub struct Stack {
    pub number: u32,
    pub position: u32,
    pub size: u32,
    #[serde(default, skip_serializing_if = "is_zero")]
    pub closed: u32,
}

/// A malformed optional field must not discard the PR. Keep a known group number
/// so normalization can also suppress its contradictory siblings.
pub fn deserialize_stack<'de, D: Deserializer<'de>>(d: D) -> Result<Option<Stack>, D::Error> {
    let v = serde_json::Value::deserialize(d)?;
    let integer = |key: &str| v[key].as_u64().and_then(|n| u32::try_from(n).ok());
    Ok(integer("number").map(|number| Stack {
        number,
        position: integer("position").unwrap_or_default(),
        size: integer("size").unwrap_or_default(),
        closed: if v.get("closed").is_none() {
            0
        } else {
            integer("closed").unwrap_or(u32::MAX)
        },
    }))
}

fn is_zero(n: &u32) -> bool {
    *n == 0
}

impl Stack {
    fn valid(self) -> bool {
        self.number > 0
            && self.position > 0
            && self.position <= self.size
            && self.size <= 10_000
            && self.closed < self.size
    }
}

/// Discard contradictory observations before any recipient or filter can hide the conflict.
pub fn normalize(prs: &mut [PrOut]) {
    let mut groups = HashMap::new();
    let mut invalid = HashSet::new();
    for p in prs.iter() {
        let Some(s) = p.stack else { continue };
        let key = (p.repo.as_str(), s.number);
        let (size, closed, positions) = groups
            .entry(key)
            .or_insert_with(|| (s.size, s.closed, HashSet::new()));
        if !s.valid()
            || *size != s.size
            || *closed != s.closed
            || !positions.insert(s.position)
            || positions.len() > s.size.saturating_sub(s.closed) as usize
        {
            invalid.insert((p.repo.clone(), s.number));
        }
    }
    if !invalid.is_empty() {
        for p in prs {
            if p.stack
                .is_some_and(|s| invalid.contains(&(p.repo.clone(), s.number)))
            {
                p.stack = None;
            }
        }
    }
}

#[derive(Deserialize)]
struct Roster {
    url: String,
    number: u32,
    open: bool,
    pull_requests: Vec<Member>,
}

#[derive(Deserialize)]
struct Member {
    number: u64,
    state: String,
}

fn memberships(repo: &str, rosters: Vec<Roster>) -> HashMap<u64, Stack> {
    let mut seen = HashSet::new();
    let mut invalid = HashSet::new();
    let mut claimed = HashMap::new();
    let mut members = HashMap::new();
    for r in rosters {
        if !seen.insert(r.number) {
            invalid.insert(r.number);
        }
        if !r.open {
            continue;
        }
        let size = r.pull_requests.len() as u32;
        let closed = r
            .pull_requests
            .iter()
            .filter(|p| p.state == "closed")
            .count() as u32;
        if r.number == 0
            || !(1..=10_000).contains(&size)
            || !r.url.eq_ignore_ascii_case(&format!(
                "https://api.github.com/repos/{repo}/stacks/{}",
                r.number
            ))
        {
            invalid.insert(r.number);
        }
        for (i, p) in r.pull_requests.into_iter().enumerate() {
            if let Some(other) = claimed.insert(p.number, r.number) {
                invalid.extend([other, r.number]);
            }
            if p.number == 0 || !matches!(p.state.as_str(), "closed" | "open") {
                invalid.insert(r.number);
            }
            if p.state == "open" {
                members.insert(
                    p.number,
                    Stack {
                        number: r.number,
                        position: i as u32 + 1,
                        size,
                        closed,
                    },
                );
            }
        }
    }
    members.retain(|_, s| !invalid.contains(&s.number));
    members
}

async fn read(client: &Client, url: &str) -> Result<Vec<Roster>> {
    let mut rosters = Vec::new();
    let mut remaining = 1024 * 1024;
    for page in 1..=2 {
        let mut response = client
            .get(url)
            .query(&[("per_page", 100), ("page", page)])
            .header("Accept", "application/vnd.github+json")
            .header("X-GitHub-Api-Version", "2026-03-10")
            .send()
            .await?
            .error_for_status()?;
        let more = response
            .headers()
            .get("link")
            .and_then(|v| v.to_str().ok())
            .is_some_and(|link| link.contains("rel=\"next\""));
        let mut bytes = vec![];
        while let Some(chunk) = response.chunk().await? {
            ensure!(chunk.len() <= remaining, "stack byte limit exceeded");
            remaining -= chunk.len();
            bytes.extend_from_slice(&chunk);
        }
        rosters.extend(serde_json::from_slice::<Vec<Roster>>(&bytes)?);
        if !more {
            break;
        }
        if page == 2 {
            tracing::info!(%url, "stack page limit reached");
        }
    }
    Ok(rosters)
}

pub async fn enrich(board: &mut Dashboard, fetcher: &Fetcher) {
    let Ok(client) = fetcher.evidence_client() else {
        return;
    };
    for r in &board.repos {
        if r.fetch_error.is_some() || !board.prs.iter().any(|p| p.repo == r.repo) {
            continue;
        }
        let url = format!("https://api.github.com/repos/{}/stacks", r.repo);
        match tokio::time::timeout(Duration::from_secs(5), read(&client, &url)).await {
            Ok(Ok(rosters)) => {
                let members = memberships(&r.repo, rosters);
                for p in board.prs.iter_mut().filter(|p| p.repo == r.repo) {
                    p.stack = members.get(&p.number).copied();
                }
            }
            Ok(Err(e)) => tracing::warn!(repo=%r.repo, "stack membership unavailable: {e}"),
            Err(_) => tracing::warn!(repo=%r.repo, "stack observation timed out"),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const REPO: &str = "dashpay/platform";

    fn roster(number: u32, layers: &[u64]) -> Roster {
        Roster {
            number,
            open: true,
            url: format!("https://api.github.com/repos/{REPO}/stacks/{number}"),
            pull_requests: layers
                .iter()
                .map(|n| Member {
                    number: *n,
                    state: "open".into(),
                })
                .collect(),
        }
    }

    #[test]
    fn native_roster_preserves_positions_across_closed_and_replaced_layers() {
        let layers = [6795, 6800, 6810, 6821, 6830, 6834, 6896];
        let mut r = roster(6913, &layers);
        r.pull_requests[0].state = "closed".into();
        let m = memberships(REPO, vec![r]);
        assert_eq!(m.len(), 6);
        assert!(!m.contains_key(&6795));
        assert_eq!(
            m[&6896],
            Stack {
                number: 6913,
                position: 7,
                size: 7,
                closed: 1
            }
        );
        let changed = memberships(REPO, vec![roster(7000, &[6896, 6800])]);
        assert_eq!(changed.len(), 2);
        assert_eq!(
            changed[&6896],
            Stack {
                number: 7000,
                position: 1,
                size: 2,
                closed: 0
            }
        );
    }

    #[test]
    fn overlapping_rosters_duplicate_positions_and_foreign_identities_leave_prs_ungrouped() {
        let mut foreign = roster(6, &[10, 11]);
        foreign.url = "https://api.github.com/repos/other/repo/stacks/6".into();
        let m = memberships(
            REPO,
            vec![
                roster(1, &[2, 5]),
                roster(2, &[5, 3]),
                roster(3, &[8, 8]),
                roster(4, &[9]),
                roster(4, &[7]),
                foreign,
                roster(7, &[12, 13]),
            ],
        );
        assert_eq!(m.len(), 2);
        assert_eq!(m[&13].number, 7);
    }
    #[test]
    fn a_stack_closed_between_pages_cannot_keep_its_earlier_open_membership() {
        let mut closed = roster(9, &[41, 42]);
        closed.open = false;
        let members = memberships(
            REPO,
            vec![roster(9, &[41, 42]), closed, roster(10, &[43, 44])],
        );
        assert!(!members.contains_key(&41));
        assert_eq!(members[&43].number, 10);
    }
    #[tokio::test]
    async fn advertised_pagination_stops_at_two_pages_and_shares_one_decoded_byte_limit() {
        use std::io::{BufRead, BufReader, Write};
        use std::net::TcpListener;
        for padding in [0, 600_000] {
            let listener = TcpListener::bind("127.0.0.1:0").unwrap();
            let url = format!(
                "http://{}/repos/test/repo/stacks",
                listener.local_addr().unwrap()
            );
            let server = std::thread::spawn(move || {
                let mut paths = vec![];
                for stream in listener.incoming().take(2) {
                    let mut stream = stream.unwrap();
                    let mut reader = BufReader::new(&stream);
                    let mut line = String::new();
                    reader.read_line(&mut line).unwrap();
                    paths.push(line);
                    for header in reader.lines() {
                        if header.unwrap().is_empty() {
                            break;
                        }
                    }
                    let body = format!("[]{}", " ".repeat(padding));
                    let _ = write!(stream, "HTTP/1.1 200 OK\r\nConnection: close\r\nLink: </next>; rel=\"next\"\r\nContent-Length: {}\r\n\r\n{body}", body.len());
                }
                paths
            });
            let result = read(&Client::new(), &url).await;
            assert_eq!(result.is_ok(), padding == 0);
            if let Err(e) = result {
                assert!(e.to_string().contains("byte limit"));
            }
            let paths = server.join().unwrap();
            for (i, path) in paths.iter().enumerate() {
                assert!(path.starts_with(&format!(
                    "GET /repos/test/repo/stacks?per_page=100&page={} ",
                    i + 1
                )));
            }
        }
    }
}
