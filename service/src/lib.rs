//! The read-only PR Hygiene service. The scheduled workflow posts the
//! analyzer's snapshot to `/ingest` with a GitHub OIDC token, and each
//! governed repository's PR Hygiene run pushes its newest verdicts to
//! `/ingest/verdicts`; the service keeps each repository's last good data in
//! SQLite, shows the newer verdicts over it, and serves it, publicly, under
//! `/api/v1`. It holds no credential with access to any repository.
//! It calls GitHub only to fetch GitHub's public token-signing keys and,
//! when sign-in is on, to sign people in through an App with no permissions.

pub mod api;
pub mod app;
pub mod auth;
pub mod config;
pub mod digest;
pub mod github;
pub mod oidc;
pub mod overlay;
pub mod personal_progress;
pub mod push;
pub mod slack;
pub mod snapshot;
pub mod speed;
mod stack_rows;
pub mod store;
pub mod team_progress;
pub mod view;

#[cfg(test)]
pub(crate) mod testdata {
    use chrono::TimeDelta;
    use pr_hygiene::dashboard::Dashboard;

    /// The analyzer's own end-to-end output, as its snapshot test records
    /// it: the real contract, two repositories, one without engine data.
    pub fn fixture() -> Dashboard {
        let snap = std::fs::read_to_string(concat!(
            env!("CARGO_MANIFEST_DIR"),
            "/../tests/snapshots/end_to_end__dashboard.snap"
        ))
        .unwrap();
        let body = snap.splitn(3, "---\n").nth(2).expect("insta front matter");
        serde_json::from_str(body).unwrap()
    }

    pub fn minutes(n: i64) -> TimeDelta {
        TimeDelta::minutes(n)
    }
}
