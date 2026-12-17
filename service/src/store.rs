//! SQLite: the snapshots received, each repository's last good data, the
//! view assembled from them, every stage change observed, the verdicts and
//! open PRs pushed since, sign-in, and the inputs of each person's speed.
//!
//! One writer, in `BEGIN IMMEDIATE` transactions, so the "is it newer"
//! check and the write cannot interleave with another ingest. The API reads
//! through its own read-only connection.

use crate::overlay::{OpenList, StoredVerdict};
use crate::push::Push;
use crate::speed::{self, ClosedRecorded, Speed};
use crate::view::{self, Kept, RepoData, View};
use anyhow::Context;
use chrono::{DateTime, Months, SecondsFormat, TimeDelta, Utc};
use pr_hygiene::dashboard::{self as board, Dashboard, PrOut, SinceBasis, Stage};
use rusqlite::{
    params, Connection, OpenFlags, OptionalExtension, Transaction, TransactionBehavior,
};
use serde::Serialize;
use sha2::{Digest, Sha256};
use std::collections::{BTreeMap, HashMap, HashSet};
use std::fmt::Write;
use std::path::Path;
use std::time::Duration;

/// Raw snapshots are kept this long, for debugging and replaying a view.
pub const RAW_RETENTION: TimeDelta = TimeDelta::days(30);

/// Stage history and speed inputs are kept this long after the time that
/// dates each row.
pub const HISTORY_RETENTION: Months = Months::new(13);

const BUSY_TIMEOUT: Duration = Duration::from_secs(5);

/// Bumped with every change to the tables below.
///
/// Changes are additive only: new tables and their indexes, and columns
/// through `ADDED_COLUMNS`. Nothing new may constrain or trigger on writes
/// to an existing table (a unique index, a trigger, a foreign key with an
/// action). So a release runs unharmed on the schema of the release after
/// it, and a rollback, which goes one release back, can start.
///
/// That holds only one bump at a time: a release that changes the schema
/// must be deployed and running before the next one that changes it is
/// merged, or a failed deploy rolls back across two versions and the
/// release it returns to refuses to start.
const SCHEMA_VERSION: i64 = 4;

/// Columns added to a table after its `CREATE TABLE` below first shipped,
/// as (table, column, definition), oldest first. A database may already
/// have one, added at an earlier start or by a newer release that was then
/// rolled back, so each is added only if the table lacks it. SQLite adds a
/// column only if it may be NULL or has a default, so the release before
/// still inserts rows without knowing it. `SCHEMA` runs first, so an index
/// on an added column cannot go there: create it after these are added.
const ADDED_COLUMNS: &[(&str, &str, &str)] = &[];

const SCHEMA: &str = "
CREATE TABLE IF NOT EXISTS snapshots (
    id            INTEGER PRIMARY KEY,
    received_at   TEXT NOT NULL,
    generated_at  TEXT NOT NULL,
    commit_sha    TEXT,
    -- The snapshot as received; cleared once older than the retention.
    raw           TEXT
);
-- Each repository's part of the latest snapshot that read it.
CREATE TABLE IF NOT EXISTS repos (
    repo          TEXT PRIMARY KEY,
    snapshot_id   INTEGER NOT NULL REFERENCES snapshots (id),
    good_at       TEXT NOT NULL,
    data          TEXT NOT NULL
);
-- One row each time a PR is first seen in a stage, engine state or
-- recorded entry time.
CREATE TABLE IF NOT EXISTS stage_changes (
    id            INTEGER PRIMARY KEY,
    repo          TEXT NOT NULL,
    number        INTEGER NOT NULL,
    stage         TEXT NOT NULL,
    engine_state  TEXT,
    -- When the PR entered the stage, where that is recorded; otherwise
    -- only `observed_at` (the generation time of the snapshot that first
    -- showed it) bounds it.
    since         TEXT,
    observed_at   TEXT NOT NULL,
    snapshot_id   INTEGER NOT NULL REFERENCES snapshots (id)
);
CREATE INDEX IF NOT EXISTS stage_changes_by_pr ON stage_changes (repo, number, id);
CREATE INDEX IF NOT EXISTS stage_changes_by_time ON stage_changes (observed_at);
-- What the API serves, assembled at each ingest.
CREATE TABLE IF NOT EXISTS view (
    id            INTEGER PRIMARY KEY CHECK (id = 1),
    version       INTEGER NOT NULL,
    body          TEXT NOT NULL
);
-- The id (`jti`) of every token that has posted, so none posts twice.
CREATE TABLE IF NOT EXISTS used_tokens (
    jti           TEXT PRIMARY KEY,
    used_at       TEXT NOT NULL
);
-- Sign-ins under way: the `state` and PKCE verifier each was sent to
-- GitHub with, keyed by the SHA-256 of the random id in its cookie. A row
-- is taken (deleted) by the first callback that names it.
CREATE TABLE IF NOT EXISTS prelogins (
    id_hash       TEXT PRIMARY KEY,
    state         TEXT NOT NULL,
    verifier      TEXT NOT NULL,
    created_at    TEXT NOT NULL
);
-- Starting a sign-in needs no account: clearing old rows on each start
-- must not scan the whole table.
CREATE INDEX IF NOT EXISTS prelogins_by_age ON prelogins (created_at);
-- Signed-in browsers, keyed by the SHA-256 of the random id in their
-- cookie: whoever reads this table cannot use what is in it.
CREATE TABLE IF NOT EXISTS sessions (
    id_hash       TEXT PRIMARY KEY,
    user_id       INTEGER NOT NULL,
    login         TEXT NOT NULL,
    created_at    TEXT NOT NULL,
    expires_at    TEXT NOT NULL
);
CREATE INDEX IF NOT EXISTS sessions_by_user ON sessions (user_id, created_at);
-- GitHub user ids of the people who opted out. Kept when they delete
-- their account, so the opt-out goes on being honoured.
CREATE TABLE IF NOT EXISTS opt_outs (
    user_id       INTEGER PRIMARY KEY,
    opted_out_at  TEXT NOT NULL
);
-- Speed inputs (see speed.rs): keyed by GitHub user id, never recorded
-- under an id in opt_outs, kept 13 months.
--
-- Each open PR's author, from the PR itself. `seen_at` is when it was last
-- seen, and dates the row for retention.
CREATE TABLE IF NOT EXISTS pr_authors (
    repo          TEXT NOT NULL,
    number        INTEGER NOT NULL,
    author_id     INTEGER NOT NULL,
    seen_at       TEXT NOT NULL,
    PRIMARY KEY (repo, number)
);
CREATE INDEX IF NOT EXISTS pr_authors_by_author ON pr_authors (author_id);
-- A person asked to review a PR, from `asked_at` until `ended_at` (NULL
-- while open). While open it is matched by the login asked; `person_id` is
-- filled once an event of the same snapshot ties that login to an account,
-- and an ask that ends without one is deleted. `timed` is 0 when its start
-- is not known or it ran through a gap in reading its repository: counted,
-- never timed.
CREATE TABLE IF NOT EXISTS asks (
    id            INTEGER PRIMARY KEY,
    repo          TEXT NOT NULL,
    number        INTEGER NOT NULL,
    person_id     INTEGER,
    login         TEXT,
    asked_at      TEXT NOT NULL,
    ended_at      TEXT,
    outcome       TEXT CHECK (outcome IN ('answered', 'covered', 'left')),
    timed         INTEGER NOT NULL,
    CHECK ((ended_at IS NULL) = (outcome IS NULL)),
    CHECK (ended_at IS NULL OR (person_id IS NOT NULL AND login IS NULL)),
    CHECK (ended_at IS NOT NULL OR login IS NOT NULL)
);
CREATE UNIQUE INDEX IF NOT EXISTS asks_open ON asks (repo, number, login)
    WHERE ended_at IS NULL;
CREATE INDEX IF NOT EXISTS asks_by_person ON asks (person_id);
CREATE INDEX IF NOT EXISTS asks_by_start ON asks (asked_at);
-- A PR's time in its author's stage. `author_secs` sums its stretches
-- there that are over; `resumed_at` is when the current one began (NULL
-- while bots or a build have the PR, since `paused_at`).
CREATE TABLE IF NOT EXISTS turns (
    id            INTEGER PRIMARY KEY,
    repo          TEXT NOT NULL,
    number        INTEGER NOT NULL,
    author_id     INTEGER NOT NULL,
    started_at    TEXT NOT NULL,
    ended_at      TEXT,
    author_secs   INTEGER NOT NULL DEFAULT 0,
    resumed_at    TEXT,
    paused_at     TEXT,
    timed         INTEGER NOT NULL
);
CREATE UNIQUE INDEX IF NOT EXISTS turns_open ON turns (repo, number)
    WHERE ended_at IS NULL;
CREATE INDEX IF NOT EXISTS turns_by_author ON turns (author_id);
CREATE INDEX IF NOT EXISTS turns_by_end ON turns (ended_at);
-- A merged PR: first ready for review, and merged.
CREATE TABLE IF NOT EXISTS merges (
    repo          TEXT NOT NULL,
    number        INTEGER NOT NULL,
    author_id     INTEGER NOT NULL,
    ready_at      TEXT NOT NULL,
    merged_at     TEXT NOT NULL,
    PRIMARY KEY (repo, number)
);
CREATE INDEX IF NOT EXISTS merges_by_author ON merges (author_id);
CREATE INDEX IF NOT EXISTS merges_by_time ON merges (merged_at);
-- A decisive review as GitHub reports it; a dismissal adds a row.
CREATE TABLE IF NOT EXISTS reviews (
    repo          TEXT NOT NULL,
    number        INTEGER NOT NULL,
    reviewer_id   INTEGER NOT NULL,
    state         TEXT NOT NULL,
    at            TEXT NOT NULL,
    PRIMARY KEY (repo, number, reviewer_id, at, state)
);
CREATE INDEX IF NOT EXISTS reviews_by_reviewer ON reviews (reviewer_id);
CREATE INDEX IF NOT EXISTS reviews_by_time ON reviews (at);
-- Each repository's last read for speed, and whether a snapshot has since
-- failed to read it. Names no one.
CREATE TABLE IF NOT EXISTS speed_reads (
    repo          TEXT PRIMARY KEY,
    read_at       TEXT NOT NULL,
    stale         INTEGER NOT NULL
);
-- The newest verdict pushed for each PR, shown over the snapshot's while
-- it is the newer of the two.
CREATE TABLE IF NOT EXISTS verdicts (
    repo          TEXT NOT NULL,
    number        INTEGER NOT NULL,
    head          TEXT NOT NULL,
    -- When the run that pushed it started reading GitHub.
    read_at       TEXT NOT NULL,
    -- The engine's verdict, as JSON.
    verdict       TEXT NOT NULL,
    -- The stage that verdict puts the PR in.
    stage         TEXT NOT NULL,
    -- The `read_at` of the push that first showed the PR in `stage`; NULL
    -- while that was the PR's first push, whose stage may be older.
    stage_seen_at TEXT,
    PRIMARY KEY (repo, number)
);
-- Each repository's open PRs as of the newest push: those missing from it
-- are hidden until the next snapshot.
CREATE TABLE IF NOT EXISTS open_lists (
    repo          TEXT PRIMARY KEY,
    read_at       TEXT NOT NULL,
    -- The PR numbers, as a JSON array.
    numbers       TEXT NOT NULL
);
";

/// How long a sign-in may take between leaving for GitHub and coming back.
pub const PRELOGIN_LIFETIME: TimeDelta = TimeDelta::minutes(10);

/// The most sign-ins under way at once. Starting one needs no account, so
/// without a cap anyone could fill the disk; past it, the oldest go first.
const MAX_PRELOGINS: i64 = 10_000;

/// How long a session lasts from sign-in.
pub const SESSION_LIFETIME: TimeDelta = TimeDelta::days(30);

/// Sessions kept per person: one per browser they use, give or take. A new
/// sign-in past this ends their oldest session.
pub const MAX_SESSIONS_PER_USER: i64 = 5;

/// Long after any token has expired, its id is forgotten.
const USED_TOKEN_RETENTION: TimeDelta = TimeDelta::days(1);

/// Fixed-width UTC to the nanosecond, so the text sorts as the time does
/// and reads back as exactly the time written: the analyzer's clock has
/// nanoseconds, and a rounded copy of a snapshot's time would make the
/// same snapshot look newer than itself.
pub(crate) fn ts(t: DateTime<Utc>) -> String {
    t.to_rfc3339_opts(SecondsFormat::Nanos, true)
}

pub(crate) fn parse_ts(s: &str) -> anyhow::Result<DateTime<Utc>> {
    Ok(DateTime::parse_from_rfc3339(s)
        .with_context(|| format!("stored time {s:?}"))?
        .with_timezone(&Utc))
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Outcome {
    Stored {
        snapshot: i64,
        stale: Vec<String>,
        stage_changes: usize,
    },
    /// Not generated after the latest snapshot stored: a replay, or an
    /// older run arriving late. Nothing was written.
    NotNewer { latest: DateTime<Utc> },
    /// The token already posted once. Nothing was written.
    TokenUsed,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Pushed {
    /// Checked against what was stored: `verdicts` of the push's verdicts
    /// were newer and replaced the stored ones, and its open list did when
    /// `open` is true.
    Stored { verdicts: usize, open: bool },
    /// The token already posted once. Nothing was written.
    TokenUsed,
}

pub struct Store {
    conn: Connection,
}

impl Store {
    /// Open (creating if need be) the database for writing.
    pub fn open(path: &Path) -> anyhow::Result<Self> {
        let mut conn =
            Connection::open(path).with_context(|| format!("opening {}", path.display()))?;
        conn.busy_timeout(BUSY_TIMEOUT)?;
        let mode: String =
            conn.pragma_update_and_check(None, "journal_mode", "WAL", |row| row.get(0))?;
        anyhow::ensure!(
            mode.eq_ignore_ascii_case("wal"),
            "{}: WAL is not available (journal_mode={mode}); is it on a network file system?",
            path.display()
        );
        conn.pragma_update(None, "synchronous", "NORMAL")?;
        // What an opt-out, a deletion or a purge deletes is overwritten on
        // disk, not left in free pages for a copy of the file to carry.
        conn.pragma_update(None, "secure_delete", true)?;
        conn.pragma_update(None, "foreign_keys", true)?;
        migrate(&mut conn, ADDED_COLUMNS).with_context(|| path.display().to_string())?;
        Ok(Self { conn })
    }

    /// Store a checked snapshot and the view it makes: repositories it read
    /// replace their kept data and record their stage changes; those it
    /// could not read keep theirs, untouched. `token_id` is the posting
    /// token's `jti`, spent whatever the outcome; `None` for a local import.
    pub fn ingest(
        &mut self,
        d: &Dashboard,
        raw: &str,
        token_id: Option<&str>,
        received_at: DateTime<Utc>,
    ) -> anyhow::Result<Outcome> {
        let tx = self
            .conn
            .transaction_with_behavior(TransactionBehavior::Immediate)?;
        if let Some(jti) = token_id {
            if !spend_token(&tx, jti, received_at)? {
                return Ok(Outcome::TokenUsed);
            }
        }
        let latest: Option<String> = tx
            .query_row(
                "SELECT generated_at FROM snapshots ORDER BY id DESC LIMIT 1",
                [],
                |row| row.get(0),
            )
            .optional()?;
        let latest = latest.as_deref().map(parse_ts).transpose()?;
        if let Some(latest) = latest.filter(|latest| d.generated_at <= *latest) {
            // Committed so the token is spent: it cannot be tried again
            // with a body dated later.
            tx.commit()?;
            return Ok(Outcome::NotNewer { latest });
        }
        tx.execute(
            "INSERT INTO snapshots (received_at, generated_at, commit_sha, raw)
             VALUES (?1, ?2, ?3, ?4)",
            params![ts(received_at), ts(d.generated_at), d.commit, raw],
        )?;
        let id = tx.last_insert_rowid();

        let (mut kept, kept_snapshots) = load_kept(&tx)?;
        let mut stage_changes = 0;
        for status in d.repos.iter().filter(|r| view::is_good(r)) {
            let mut data = view::repo_part(d, status);
            if let Some(prev) = kept.get_mut(&status.repo) {
                if !prev.data.closures_reconciled {
                    if let Some(&prev_sid) = kept_snapshots.get(&status.repo) {
                        let _ = recover_pre_upgrade_overlap(
                            &tx,
                            prev_sid,
                            &mut prev.data,
                            d.generated_at,
                        )?;
                    }
                }
                view::carry_forward_closed_overlap(&mut data, &prev.data, d.generated_at);
            }
            let entries_read = status.stage_times_error.is_none();
            stage_changes +=
                record_stage_changes(&tx, id, d.generated_at, &data.prs, entries_read)?;
            tx.execute(
                "INSERT INTO repos (repo, snapshot_id, good_at, data) VALUES (?1, ?2, ?3, ?4)
                 ON CONFLICT (repo) DO UPDATE SET
                     snapshot_id = excluded.snapshot_id,
                     good_at = excluded.good_at,
                     data = excluded.data",
                params![
                    status.repo,
                    id,
                    ts(d.generated_at),
                    serde_json::to_string(&data)?
                ],
            )?;
            kept.insert(
                status.repo.clone(),
                Kept {
                    good_at: d.generated_at,
                    data,
                },
            );
        }
        // A partial snapshot (e.g. GitHub data fetched without engine verdicts)
        // keeps the repository's last-good data and `good_at`, but reconciles
        // newly observed closures and confirmed GitHub-open activity into
        // `RepoData.pr_evidence` (recovering any pre-upgrade overlap from the
        // retained row's raw snapshot once while still retained) until a healthy
        // refresh supersedes them. Repositories without a last-good `repos` row
        // yet (fresh onboarding before their first healthy snapshot) are skipped
        // here so `repos` never holds synthetic rows without `data_as_of`.
        for status in d.repos.iter().filter(|r| !view::is_good(r)) {
            if let Some(entry) = kept.get_mut(&status.repo) {
                let mut changed = false;
                if !entry.data.closures_reconciled {
                    if let Some(&prev_sid) = kept_snapshots.get(&status.repo) {
                        changed |= recover_pre_upgrade_overlap(
                            &tx,
                            prev_sid,
                            &mut entry.data,
                            d.generated_at,
                        )?;
                    }
                }
                changed |= view::record_closed_overlap(&mut entry.data, d);
                if changed {
                    tx.execute(
                        "UPDATE repos SET data = ?1 WHERE repo = ?2",
                        params![serde_json::to_string(&entry.data)?, status.repo],
                    )?;
                }
            }
        }
        // Every snapshot lists every governed repository; one it no longer
        // lists has left the registry, and its data goes with it.
        let listed: HashSet<&str> = d.repos.iter().map(|r| r.repo.as_str()).collect();
        let gone: Vec<String> = kept
            .keys()
            .filter(|r| !listed.contains(r.as_str()))
            .cloned()
            .collect();
        for repo in &gone {
            tx.execute("DELETE FROM repos WHERE repo = ?1", [repo])?;
            kept.remove(repo);
        }
        speed::record(&tx, d)?;

        let mut view = view::assemble(d, id, received_at, &kept);
        let mut snapshot_closed_overlap = load_snapshot_closed_overlap(&tx)?;
        let prune_before = ts(d.generated_at - TimeDelta::days(9));
        let cutoff_id: Option<i64> = tx
            .query_row(
                "SELECT id FROM snapshots WHERE generated_at < ?1 ORDER BY id DESC LIMIT 1",
                [prune_before],
                |row| row.get(0),
            )
            .optional()?;
        if let Some(cid) = cutoff_id {
            snapshot_closed_overlap.retain(|&sid, _| sid > cid);
        }
        snapshot_closed_overlap.insert(id, view.closed_overlap.clone());
        view.snapshot_closed_overlap = snapshot_closed_overlap;
        tx.execute(
            "INSERT INTO view (id, version, body) VALUES (1, ?1, ?2)
             ON CONFLICT (id) DO UPDATE SET version = excluded.version, body = excluded.body",
            params![id, serde_json::to_string(&view)?],
        )?;
        tx.execute(
            "UPDATE snapshots SET raw = NULL WHERE raw IS NOT NULL AND received_at < ?1",
            [ts(received_at - RAW_RETENTION)],
        )?;
        tx.commit()?;
        Ok(Outcome::Stored {
            snapshot: id,
            stale: view.stale_repos().into_iter().map(String::from).collect(),
            stage_changes,
        })
    }

    /// Store what of a checked push is newer than what is stored: per PR,
    /// the verdict read last wins; per repository, the open list read last.
    pub fn push(
        &mut self,
        push: &Push,
        token_id: &str,
        received_at: DateTime<Utc>,
    ) -> anyhow::Result<Pushed> {
        let tx = self
            .conn
            .transaction_with_behavior(TransactionBehavior::Immediate)?;
        if !spend_token(&tx, token_id, received_at)? {
            return Ok(Pushed::TokenUsed);
        }
        let read_at = ts(push.read_at);
        let open = tx.execute(
            "INSERT INTO open_lists (repo, read_at, numbers) VALUES (?1, ?2, ?3)
             ON CONFLICT (repo) DO UPDATE SET read_at = excluded.read_at, numbers = excluded.numbers
             WHERE excluded.read_at > open_lists.read_at",
            params![push.repo, read_at, serde_json::to_string(&push.open)?],
        )? == 1;
        let mut verdicts = 0;
        for v in &push.verdicts {
            let number = i64::try_from(v.number).context("PR number out of range")?;
            let stage = board::stage(false, true, true, Some(&v.verdict)).key();
            let stored: Option<(String, String, Option<String>)> = tx
                .query_row(
                    "SELECT read_at, stage, stage_seen_at FROM verdicts
                     WHERE repo = ?1 AND number = ?2",
                    params![push.repo, number],
                    |row| Ok((row.get(0)?, row.get(1)?, row.get(2)?)),
                )
                .optional()?;
            let stage_seen_at = match stored {
                None => None,
                Some((was_read_at, _, _)) if parse_ts(&was_read_at)? >= push.read_at => continue,
                Some((_, was_stage, seen)) if was_stage == stage => seen,
                Some(_) => Some(read_at.clone()),
            };
            tx.execute(
                "INSERT INTO verdicts (repo, number, head, read_at, verdict, stage, stage_seen_at)
                 VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7)
                 ON CONFLICT (repo, number) DO UPDATE SET
                     head = excluded.head, read_at = excluded.read_at,
                     verdict = excluded.verdict, stage = excluded.stage,
                     stage_seen_at = excluded.stage_seen_at",
                params![
                    push.repo,
                    number,
                    v.head,
                    read_at,
                    serde_json::to_string(&v.verdict)?,
                    stage,
                    stage_seen_at
                ],
            )?;
            verdicts += 1;
        }
        tx.commit()?;
        Ok(Pushed::Stored { verdicts, open })
    }

    /// Store a snapshot from a file, as `ingest` does with no token. One not
    /// newer than the latest still adds its closed PRs' merges, reviews and
    /// authors: a year's backfill is read once, too large to post, and
    /// imported after posting has begun.
    pub fn import(
        &mut self,
        d: &Dashboard,
        raw: &str,
        received_at: DateTime<Utc>,
    ) -> anyhow::Result<Imported> {
        let outcome = self.ingest(d, raw, None, received_at)?;
        let closed = match outcome {
            Outcome::NotNewer { .. } => {
                let tx = self
                    .conn
                    .transaction_with_behavior(TransactionBehavior::Immediate)?;
                let kept_from = received_at
                    .checked_sub_months(HISTORY_RETENTION)
                    .context("history retention cutoff")?;
                let added = speed::record_closed(&tx, d, kept_from)?;
                tx.commit()?;
                Some(added)
            }
            Outcome::Stored { .. } | Outcome::TokenUsed => None,
        };
        // A backfill reaches back further than the retention; what is past
        // it goes now, not at the service's next daily purge.
        self.purge_expired(received_at)?;
        Ok(Imported { outcome, closed })
    }

    /// Remember a sign-in under way under the random id its cookie carries,
    /// clearing those past their lifetime and, past the cap, the oldest.
    pub fn begin_signin(
        &mut self,
        id: &str,
        prelogin: &Prelogin,
        now: DateTime<Utc>,
    ) -> anyhow::Result<()> {
        let tx = self
            .conn
            .transaction_with_behavior(TransactionBehavior::Immediate)?;
        tx.execute(
            "DELETE FROM prelogins WHERE created_at <= ?1",
            [ts(now - PRELOGIN_LIFETIME)],
        )?;
        tx.execute(
            "DELETE FROM prelogins WHERE id_hash IN (
                 SELECT id_hash FROM prelogins
                 ORDER BY created_at DESC, rowid DESC LIMIT -1 OFFSET ?1)",
            [MAX_PRELOGINS - 1],
        )?;
        tx.execute(
            "INSERT INTO prelogins (id_hash, state, verifier, created_at) VALUES (?1, ?2, ?3, ?4)",
            params![secret_hash(id), prelogin.state, prelogin.verifier, ts(now)],
        )?;
        tx.commit()?;
        Ok(())
    }

    /// The sign-in under way that `id` names, deleted whatever comes of it:
    /// each can be completed, or failed, once. `None` when there is none or
    /// it outlived its lifetime.
    pub fn take_signin(
        &mut self,
        id: &str,
        now: DateTime<Utc>,
    ) -> anyhow::Result<Option<Prelogin>> {
        let tx = self
            .conn
            .transaction_with_behavior(TransactionBehavior::Immediate)?;
        let hash = secret_hash(id);
        let row: Option<(String, String, String)> = tx
            .query_row(
                "SELECT state, verifier, created_at FROM prelogins WHERE id_hash = ?1",
                [&hash],
                |row| Ok((row.get(0)?, row.get(1)?, row.get(2)?)),
            )
            .optional()?;
        tx.execute("DELETE FROM prelogins WHERE id_hash = ?1", [&hash])?;
        tx.commit()?;
        let Some((state, verifier, created_at)) = row else {
            return Ok(None);
        };
        if parse_ts(&created_at)? + PRELOGIN_LIFETIME <= now {
            return Ok(None);
        }
        Ok(Some(Prelogin { state, verifier }))
    }

    /// Start a session under the random id its cookie carries, ending the
    /// person's oldest sessions past the cap. `replacing` is the session
    /// the same browser held before, if any: its cookie is about to be
    /// overwritten, so nothing could end it later.
    pub fn create_session(
        &mut self,
        id: &str,
        user_id: i64,
        login: &str,
        replacing: Option<&str>,
        now: DateTime<Utc>,
    ) -> anyhow::Result<()> {
        let tx = self
            .conn
            .transaction_with_behavior(TransactionBehavior::Immediate)?;
        if let Some(old) = replacing {
            tx.execute(
                "DELETE FROM sessions WHERE id_hash = ?1",
                [secret_hash(old)],
            )?;
        }
        tx.execute(
            "INSERT INTO sessions (id_hash, user_id, login, created_at, expires_at)
             VALUES (?1, ?2, ?3, ?4, ?5)",
            params![
                secret_hash(id),
                user_id,
                login,
                ts(now),
                ts(now + SESSION_LIFETIME)
            ],
        )?;
        tx.execute(
            "DELETE FROM sessions WHERE user_id = ?1 AND id_hash NOT IN (
                 SELECT id_hash FROM sessions WHERE user_id = ?1
                 ORDER BY created_at DESC, rowid DESC LIMIT ?2)",
            params![user_id, MAX_SESSIONS_PER_USER],
        )?;
        tx.commit()?;
        Ok(())
    }

    /// End the session `id` names, if there is one.
    pub fn end_session(&mut self, id: &str) -> anyhow::Result<()> {
        self.conn
            .execute("DELETE FROM sessions WHERE id_hash = ?1", [secret_hash(id)])?;
        Ok(())
    }

    /// Record that `user_id` (signed in as `login`) opted out, and forget
    /// their speed inputs; every ingest from now on leaves them out. The
    /// public queue is a mirror of GitHub and is not touched.
    pub fn opt_out(&mut self, user_id: i64, login: &str, now: DateTime<Utc>) -> anyhow::Result<()> {
        let tx = self
            .conn
            .transaction_with_behavior(TransactionBehavior::Immediate)?;
        tx.execute(
            "INSERT OR IGNORE INTO opt_outs (user_id, opted_out_at) VALUES (?1, ?2)",
            params![user_id, ts(now)],
        )?;
        forget_speed_inputs(&tx, user_id, login)?;
        tx.commit()?;
        Ok(())
    }

    /// "Delete my account": every session of `user_id` (signed in as
    /// `login`) and their speed inputs. An opt-out is kept, or the next
    /// ingest would start recording them again.
    pub fn delete_user(&mut self, user_id: i64, login: &str) -> anyhow::Result<()> {
        let tx = self
            .conn
            .transaction_with_behavior(TransactionBehavior::Immediate)?;
        tx.execute("DELETE FROM sessions WHERE user_id = ?1", [user_id])?;
        forget_speed_inputs(&tx, user_id, login)?;
        tx.commit()?;
        Ok(())
    }

    /// Delete expired sessions, abandoned sign-ins, and stage history and
    /// speed inputs past their retention.
    ///
    /// A PR unchanged for longer than the retention loses its only stage
    /// row; the next ingest records it afresh, its recorded entry time (the
    /// engine's, not this table's) intact.
    pub fn purge_expired(&mut self, now: DateTime<Utc>) -> anyhow::Result<Purged> {
        let history_cutoff = now
            .checked_sub_months(HISTORY_RETENTION)
            .context("history retention cutoff")?;
        let tx = self
            .conn
            .transaction_with_behavior(TransactionBehavior::Immediate)?;
        let sessions = tx.execute("DELETE FROM sessions WHERE expires_at <= ?1", [ts(now)])?;
        let prelogins = tx.execute(
            "DELETE FROM prelogins WHERE created_at <= ?1",
            [ts(now - PRELOGIN_LIFETIME)],
        )?;
        let stage_changes = tx.execute(
            "DELETE FROM stage_changes WHERE observed_at < ?1",
            [ts(history_cutoff)],
        )?;
        let speed_inputs = speed::purge(&tx, history_cutoff)?;
        tx.commit()?;
        Ok(Purged {
            sessions,
            prelogins,
            stage_changes,
            speed_inputs,
        })
    }
}

/// Note a token's id as used; false when it already was. Ids are forgotten
/// long after any token has expired.
fn spend_token(tx: &Transaction<'_>, jti: &str, now: DateTime<Utc>) -> anyhow::Result<bool> {
    let fresh = tx.execute(
        "INSERT OR IGNORE INTO used_tokens (jti, used_at) VALUES (?1, ?2)",
        params![jti, ts(now)],
    )? == 1;
    if fresh {
        tx.execute(
            "DELETE FROM used_tokens WHERE used_at < ?1",
            [ts(now - USED_TOKEN_RETENTION)],
        )?;
    }
    Ok(fresh)
}

/// Bring the schema up to this release's, adding `added` columns, in one
/// transaction: two processes opening the file at once cannot interleave
/// their checks and writes, and a failure leaves the schema as it was.
///
/// A schema one release newer is left as it is, its version included. The
/// version is what tells a release whether it may run on the schema at
/// all; lowered, a release two behind would pass the check and run on a
/// schema it was never shown to run on.
fn migrate(conn: &mut Connection, added: &[(&str, &str, &str)]) -> anyhow::Result<()> {
    let tx = conn.transaction_with_behavior(TransactionBehavior::Immediate)?;
    let version: i64 = tx.pragma_query_value(None, "user_version", |row| row.get(0))?;
    anyhow::ensure!(
        version <= SCHEMA_VERSION + 1,
        "schema version {version} is more than one release newer than this service ({SCHEMA_VERSION})"
    );
    tx.execute_batch(SCHEMA)?;
    for &(table, column, definition) in added {
        add_column(&tx, table, column, definition)?;
    }
    if version < SCHEMA_VERSION {
        tx.pragma_update(None, "user_version", SCHEMA_VERSION)?;
    }
    tx.commit()?;
    Ok(())
}

/// `ALTER TABLE … ADD COLUMN`, unless the table already has the column.
/// `table_xinfo`, unlike `table_info`, also lists generated columns.
fn add_column(
    conn: &Connection,
    table: &str,
    column: &str,
    definition: &str,
) -> anyhow::Result<()> {
    let present = conn
        .query_row(
            "SELECT 1 FROM pragma_table_xinfo(?1) WHERE name = ?2 COLLATE NOCASE",
            [table, column],
            |_| Ok(()),
        )
        .optional()?
        .is_some();
    if !present {
        conn.execute_batch(&format!(
            r#"ALTER TABLE "{table}" ADD COLUMN "{column}" {definition}"#
        ))
        .with_context(|| format!("adding {table}.{column}"))?;
    }
    Ok(())
}

/// Delete what is stored about `user_id` for computing their speed, in the
/// transaction of the opt-out or deletion that asks for it: every row keyed
/// by their id, and the open asks known only by the login they signed in
/// with, which no id ties to anyone yet.
fn forget_speed_inputs(tx: &Transaction<'_>, user_id: i64, login: &str) -> anyhow::Result<()> {
    speed::forget(tx, user_id)?;
    speed::forget_login(tx, login)?;
    Ok(())
}

/// What a local import did: the snapshot stored or not and, when it was
/// not newer than the latest, what its closed PRs added.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Imported {
    pub outcome: Outcome,
    pub closed: Option<ClosedRecorded>,
}

/// The SHA-256, in hex, of a random id handed to a browser: the database
/// keeps this in the id's place, so a copy of it (a backup, say) holds no
/// usable session. The ids carry 256 random bits, so no salt or slow hash
/// is needed.
pub fn secret_hash(id: &str) -> String {
    let mut hex = String::with_capacity(64);
    for byte in Sha256::digest(id.as_bytes()) {
        // Writing to a String cannot fail.
        let _ = write!(hex, "{byte:02x}");
    }
    hex
}

/// A sign-in under way: what was sent to GitHub, to check what comes back.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Prelogin {
    /// The `state` GitHub must hand back unchanged.
    pub state: String,
    /// The PKCE verifier whose hash went to GitHub as the challenge.
    pub verifier: String,
}

/// Who a session belongs to.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Session {
    /// The GitHub user id: unlike the login, never reassigned.
    pub user_id: i64,
    /// The login at sign-in.
    pub login: String,
}

/// What a purge deleted.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Purged {
    pub sessions: usize,
    pub prelogins: usize,
    pub stage_changes: usize,
    pub speed_inputs: usize,
}

#[derive(serde::Deserialize)]
struct RawClosedOnly {
    #[serde(default)]
    closed: Vec<view::ClosureEvidence>,
}

fn read_retained_closures(
    tx: &Transaction<'_>,
    snapshot_id: i64,
) -> anyhow::Result<Option<Vec<view::ClosureEvidence>>> {
    let raw: Option<String> = tx
        .prepare_cached("SELECT raw FROM snapshots WHERE id = ?1")?
        .query_row([snapshot_id], |row| row.get::<_, Option<String>>(0))
        .optional()?
        .flatten();
    let Some(raw) = raw else {
        return Ok(None);
    };
    let parsed: RawClosedOnly = serde_json::from_str(&raw)
        .with_context(|| format!("retained raw snapshot {snapshot_id}"))?;
    Ok(Some(parsed.closed))
}

fn recover_pre_upgrade_overlap(
    tx: &Transaction<'_>,
    snapshot_id: i64,
    data: &mut RepoData,
    as_of: DateTime<Utc>,
) -> anyhow::Result<bool> {
    let Some(closed) = read_retained_closures(tx, snapshot_id)? else {
        return Ok(false);
    };
    Ok(view::record_closure_evidence(data, &closed, as_of))
}

fn load_kept(
    tx: &Transaction<'_>,
) -> anyhow::Result<(HashMap<String, Kept>, HashMap<String, i64>)> {
    let mut stmt = tx.prepare("SELECT repo, snapshot_id, good_at, data FROM repos")?;
    let rows = stmt.query_map([], |row| {
        Ok((
            row.get::<_, String>(0)?,
            row.get::<_, i64>(1)?,
            row.get::<_, String>(2)?,
            row.get::<_, String>(3)?,
        ))
    })?;
    let mut kept = HashMap::new();
    let mut snapshots = HashMap::new();
    for row in rows {
        let (repo, snapshot_id, good_at, data) = row?;
        let data: RepoData =
            serde_json::from_str(&data).with_context(|| format!("kept data of {repo}"))?;
        snapshots.insert(repo.clone(), snapshot_id);
        kept.insert(
            repo,
            Kept {
                good_at: parse_ts(&good_at)?,
                data,
            },
        );
    }
    Ok((kept, snapshots))
}

#[derive(serde::Deserialize)]
struct ViewSnapshotOverlaps {
    #[serde(default)]
    snapshot_closed_overlap: BTreeMap<i64, Vec<String>>,
}

fn load_snapshot_closed_overlap(
    tx: &Transaction<'_>,
) -> anyhow::Result<BTreeMap<i64, Vec<String>>> {
    let body: Option<String> = tx
        .query_row("SELECT body FROM view WHERE id = 1", [], |row| row.get(0))
        .optional()?;
    let Some(body) = body else {
        return Ok(BTreeMap::new());
    };
    let parsed: ViewSnapshotOverlaps =
        serde_json::from_str(&body).context("stored view snapshot_closed_overlap")?;
    Ok(parsed.snapshot_closed_overlap)
}

/// A row when a PR is first seen, or seen in another stage or engine state,
/// or with a recorded entry time other than the one last recorded (it left
/// and re-entered between two snapshots, or its entry has only now been
/// read). An entry time that could not be read this time is no change: the
/// PR has not moved, and recording it would make rows of read failures.
/// For the same reason, while some of a repository's stage records could
/// not be read (`entries_read` false) a new entry time alone is no change
/// either: the analyzer then falls back to other start times, such as the
/// engine's own start of a review, which may differ from the recorded one.
fn record_stage_changes(
    tx: &Transaction<'_>,
    snapshot_id: i64,
    observed_at: DateTime<Utc>,
    prs: &[PrOut],
    entries_read: bool,
) -> anyhow::Result<usize> {
    let mut last = tx.prepare_cached(
        "SELECT stage, engine_state, since FROM stage_changes
         WHERE repo = ?1 AND number = ?2 ORDER BY id DESC LIMIT 1",
    )?;
    let mut insert = tx.prepare_cached(
        "INSERT INTO stage_changes (repo, number, stage, engine_state, since, observed_at, snapshot_id)
         VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7)",
    )?;
    let mut written = 0;
    for pr in prs {
        let number = i64::try_from(pr.number).context("PR number out of range")?;
        let stage = pr.stage.key();
        let since = pr
            .since
            .filter(|_| pr.since_basis == Some(SinceBasis::Engine))
            .map(ts);
        let previous: Option<(String, Option<String>, Option<String>)> = last
            .query_row(params![pr.repo, number], |row| {
                Ok((row.get(0)?, row.get(1)?, row.get(2)?))
            })
            .optional()?;
        let changed = match previous {
            None => true,
            Some((was_stage, was_state, was_since)) => {
                was_stage != stage
                    || was_state != pr.engine_state
                    || (entries_read && since.is_some() && since != was_since)
            }
        };
        if changed {
            insert.execute(params![
                pr.repo,
                number,
                stage,
                pr.engine_state,
                since,
                ts(observed_at),
                snapshot_id
            ])?;
            written += 1;
        }
    }
    Ok(written)
}

/// One recorded stage change of a PR.
#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct StageChange {
    pub stage: Stage,
    pub engine_state: Option<String>,
    /// When the PR entered the stage, where recorded.
    pub since: Option<DateTime<Utc>>,
    /// The generation time of the snapshot that first showed it.
    pub observed_at: DateTime<Utc>,
}

/// The API's connection: read-only, so nothing it does can write.
pub struct Reader {
    conn: Connection,
}

impl Reader {
    pub fn open(path: &Path) -> anyhow::Result<Self> {
        let conn = Connection::open_with_flags(
            path,
            OpenFlags::SQLITE_OPEN_READ_ONLY | OpenFlags::SQLITE_OPEN_NO_MUTEX,
        )
        .with_context(|| format!("opening {} read-only", path.display()))?;
        conn.busy_timeout(BUSY_TIMEOUT)?;
        conn.pragma_update(None, "query_only", true)?;
        Ok(Self { conn })
    }

    pub fn ping(&self) -> anyhow::Result<()> {
        self.conn
            .query_row("SELECT count(*) FROM view", [], |row| row.get::<_, i64>(0))?;
        Ok(())
    }

    /// The unexpired session that `id` names, if any.
    pub fn session(&self, id: &str, now: DateTime<Utc>) -> anyhow::Result<Option<Session>> {
        Ok(self
            .conn
            .query_row(
                "SELECT user_id, login FROM sessions WHERE id_hash = ?1 AND expires_at > ?2",
                params![secret_hash(id), ts(now)],
                |row| {
                    Ok(Session {
                        user_id: row.get(0)?,
                        login: row.get(1)?,
                    })
                },
            )
            .optional()?)
    }

    /// Whether a sign-in under way goes by `id`: checked before taking it,
    /// so a made-up cookie costs a read, never a write.
    pub fn has_signin(&self, id: &str) -> anyhow::Result<bool> {
        Ok(self
            .conn
            .query_row(
                "SELECT 1 FROM prelogins WHERE id_hash = ?1",
                [secret_hash(id)],
                |_| Ok(()),
            )
            .optional()?
            .is_some())
    }

    /// Whether `user_id` opted out.
    pub fn opted_out(&self, user_id: i64) -> anyhow::Result<bool> {
        Ok(self
            .conn
            .query_row(
                "SELECT 1 FROM opt_outs WHERE user_id = ?1",
                [user_id],
                |_| Ok(()),
            )
            .optional()?
            .is_some())
    }

    /// The speed of `user_id` as of `now`, from their speed inputs.
    pub fn speed(&self, user_id: i64, now: DateTime<Utc>) -> anyhow::Result<Speed> {
        speed::speed(&self.conn, user_id, now)
    }

    /// The version of the view stored, if any.
    pub fn version(&self) -> anyhow::Result<Option<i64>> {
        Ok(self
            .conn
            .query_row("SELECT version FROM view WHERE id = 1", [], |row| {
                row.get(0)
            })
            .optional()?)
    }

    pub fn view(&self) -> anyhow::Result<Option<View>> {
        let body: Option<String> = self
            .conn
            .query_row("SELECT body FROM view WHERE id = 1", [], |row| row.get(0))
            .optional()?;
        body.map(|b| serde_json::from_str(&b).context("stored view"))
            .transpose()
    }

    /// Snapshot ids and generation times at or before `as_of` whose raw body
    /// is still retained and dated at or after `since`, newest first.
    pub fn snapshot_headers_since(
        &self,
        as_of: i64,
        since: DateTime<Utc>,
    ) -> anyhow::Result<Vec<(i64, DateTime<Utc>)>> {
        let mut stmt = self.conn.prepare_cached(
            "SELECT id, generated_at FROM snapshots
             WHERE id <= ?1 AND raw IS NOT NULL AND generated_at >= ?2
             ORDER BY id DESC",
        )?;
        let rows = stmt.query_map(params![as_of, ts(since)], |row| {
            Ok((row.get::<_, i64>(0)?, row.get::<_, String>(1)?))
        })?;
        let mut out = vec![];
        for row in rows {
            let (id, generated_at) = row?;
            out.push((id, parse_ts(&generated_at)?));
        }
        Ok(out)
    }

    /// The stored raw JSON of snapshot `id`, if present and not yet purged.
    pub fn snapshot_raw(&self, id: i64) -> anyhow::Result<Option<String>> {
        Ok(self
            .conn
            .prepare_cached("SELECT raw FROM snapshots WHERE id = ?1")?
            .query_row([id], |row| row.get::<_, Option<String>>(0))
            .optional()?
            .flatten())
    }

    /// For each distinct `data_as_of` timestamp among stale repositories in a
    /// captured view, fetch the matching immutable raw snapshot strictly before
    /// `before_version` (without reading the mutable `repos` table and without
    /// duplicating raw JSON reads when multiple stale repos share a snapshot).
    /// Returns `(data_as_of, snapshot_id, raw)` rows.
    pub fn stale_repo_raw_snapshots(
        &self,
        stale_as_of: &[DateTime<Utc>],
        before_version: i64,
    ) -> anyhow::Result<Vec<(DateTime<Utc>, i64, String)>> {
        if stale_as_of.is_empty() {
            return Ok(vec![]);
        }
        let unique: std::collections::BTreeSet<DateTime<Utc>> =
            stale_as_of.iter().copied().collect();
        let mut stmt = self.conn.prepare_cached(
            "SELECT id, raw
             FROM snapshots
             WHERE id < ?1 AND generated_at = ?2 AND raw IS NOT NULL
             ORDER BY id DESC
             LIMIT 1",
        )?;
        let mut out = Vec::with_capacity(unique.len());
        for as_of in unique {
            let row: Option<(i64, String)> = stmt
                .query_row(params![before_version, ts(as_of)], |row| {
                    Ok((row.get::<_, i64>(0)?, row.get::<_, String>(1)?))
                })
                .optional()?;
            if let Some((snapshot_id, raw)) = row {
                out.push((as_of, snapshot_id, raw));
            }
        }
        Ok(out)
    }

    /// Every verdict pushed and every repository's open list.
    pub fn pushes(&self) -> anyhow::Result<(Vec<StoredVerdict>, Vec<OpenList>)> {
        let mut stmt = self
            .conn
            .prepare_cached("SELECT repo, number, read_at, verdict, stage_seen_at FROM verdicts")?;
        let rows = stmt.query_map([], |row| {
            Ok((
                row.get::<_, String>(0)?,
                row.get::<_, i64>(1)?,
                row.get::<_, String>(2)?,
                row.get::<_, String>(3)?,
                row.get::<_, Option<String>>(4)?,
            ))
        })?;
        let mut verdicts = vec![];
        for row in rows {
            let (repo, number, read_at, verdict, stage_seen_at) = row?;
            verdicts.push(StoredVerdict {
                number: u64::try_from(number).context("stored PR number")?,
                read_at: parse_ts(&read_at)?,
                verdict: serde_json::from_str(&verdict)
                    .with_context(|| format!("stored verdict of {repo}#{number}"))?,
                stage_seen_at: stage_seen_at.as_deref().map(parse_ts).transpose()?,
                repo,
            });
        }
        let mut stmt = self
            .conn
            .prepare_cached("SELECT repo, read_at, numbers FROM open_lists")?;
        let rows = stmt.query_map([], |row| {
            Ok((
                row.get::<_, String>(0)?,
                row.get::<_, String>(1)?,
                row.get::<_, String>(2)?,
            ))
        })?;
        let mut open = vec![];
        for row in rows {
            let (repo, read_at, numbers) = row?;
            open.push(OpenList {
                read_at: parse_ts(&read_at)?,
                numbers: serde_json::from_str(&numbers)
                    .with_context(|| format!("stored open list of {repo}"))?,
                repo,
            });
        }
        Ok((verdicts, open))
    }

    /// A PR's stage changes as of snapshot `as_of`: the rows a later ingest
    /// adds meanwhile are not part of that snapshot's answer.
    pub fn stage_changes(
        &self,
        repo: &str,
        number: u64,
        as_of: i64,
    ) -> anyhow::Result<Vec<StageChange>> {
        let mut stmt = self.conn.prepare_cached(
            "SELECT stage, engine_state, since, observed_at FROM stage_changes
             WHERE repo = ?1 AND number = ?2 AND snapshot_id <= ?3 ORDER BY id",
        )?;
        let Ok(number) = i64::try_from(number) else {
            return Ok(vec![]);
        };
        let rows = stmt.query_map(params![repo, number, as_of], |row| {
            Ok((
                row.get::<_, String>(0)?,
                row.get::<_, Option<String>>(1)?,
                row.get::<_, Option<String>>(2)?,
                row.get::<_, String>(3)?,
            ))
        })?;
        let mut out = vec![];
        for row in rows {
            let (stage, engine_state, since, observed_at) = row?;
            out.push(StageChange {
                stage: serde_json::from_value(serde_json::Value::String(stage))
                    .context("stored stage")?,
                engine_state,
                since: since.as_deref().map(parse_ts).transpose()?,
                observed_at: parse_ts(&observed_at)?,
            });
        }
        Ok(out)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::testdata::{fixture, minutes};
    use pr_hygiene::dashboard::Stage;

    const PLATFORM: &str = "dashpay/platform";
    const DASHCORE: &str = "dashpay/rust-dashcore";

    struct Db {
        _dir: tempfile::TempDir,
        store: Store,
        reader: Reader,
    }

    fn db() -> Db {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("test.sqlite3");
        let store = Store::open(&path).unwrap();
        let reader = Reader::open(&path).unwrap();
        Db {
            _dir: dir,
            store,
            reader,
        }
    }

    /// The fixture with both repositories read, generated `at` minutes in.
    fn snapshot(at: i64) -> Dashboard {
        let mut d = fixture();
        for r in &mut d.repos {
            r.engine_state_available = true;
        }
        d.generated_at += minutes(at);
        d
    }

    fn ingest(db: &mut Db, d: &Dashboard) -> Outcome {
        let raw = serde_json::to_string(d).unwrap();
        db.store.ingest(d, &raw, None, d.generated_at).unwrap()
    }

    fn stored(o: &Outcome) -> (Vec<String>, usize) {
        match o {
            Outcome::Stored {
                stale,
                stage_changes,
                ..
            } => (stale.clone(), *stage_changes),
            _ => panic!("not stored: {o:?}"),
        }
    }

    #[test]
    fn a_token_is_spent_by_its_first_post_whatever_came_of_it() {
        let mut db = db();
        let posted = |db: &mut Db, d: &Dashboard, jti: &str| {
            let raw = serde_json::to_string(d).unwrap();
            db.store.ingest(d, &raw, Some(jti), d.generated_at).unwrap()
        };
        stored(&posted(&mut db, &snapshot(0), "a"));
        assert_eq!(posted(&mut db, &snapshot(15), "a"), Outcome::TokenUsed);
        // Not newer: ignored, and the token is spent all the same.
        assert!(matches!(
            posted(&mut db, &snapshot(-15), "b"),
            Outcome::NotNewer { .. }
        ));
        assert_eq!(posted(&mut db, &snapshot(30), "b"), Outcome::TokenUsed);
        stored(&posted(&mut db, &snapshot(30), "c"));
        assert_eq!(count(&db, "SELECT count(*) FROM snapshots"), 2);
    }

    /// A token lives minutes; its id need not be kept for ever, or the
    /// table would grow by one row every run.
    #[test]
    fn spent_token_ids_are_forgotten_after_a_day() {
        let mut db = db();
        let posted = |db: &mut Db, d: &Dashboard, jti: &str| {
            let raw = serde_json::to_string(d).unwrap();
            db.store.ingest(d, &raw, Some(jti), d.generated_at).unwrap()
        };
        stored(&posted(&mut db, &snapshot(0), "monday"));
        stored(&posted(&mut db, &snapshot(15), "monday-later"));
        assert_eq!(count(&db, "SELECT count(*) FROM used_tokens"), 2);
        let two_days = 2 * 24 * 60;
        stored(&posted(&mut db, &snapshot(two_days), "wednesday"));
        assert_eq!(
            count(&db, "SELECT count(*) FROM used_tokens"),
            1,
            "only the token used within the day is remembered"
        );
    }

    /// A PR's history is answered as of the view being served, so the same
    /// snapshot (and ETag) never gains rows from a later ingest.
    #[test]
    fn stage_changes_are_read_as_of_a_snapshot() {
        let mut db = db();
        ingest(&mut db, &snapshot(0));
        let mut moved = snapshot(15);
        let pr = moved.prs.iter_mut().find(|p| p.number == 3000).unwrap();
        pr.stage = Stage::Mergeable;
        pr.engine_state = Some("ready-to-merge".into());
        ingest(&mut db, &moved);
        assert_eq!(db.reader.stage_changes(PLATFORM, 3000, 1).unwrap().len(), 1);
        assert_eq!(db.reader.stage_changes(PLATFORM, 3000, 2).unwrap().len(), 2);
    }

    fn count(db: &Db, sql: &str) -> i64 {
        db.reader.conn.query_row(sql, [], |row| row.get(0)).unwrap()
    }

    #[test]
    fn stage_changes_are_written_only_when_something_changes() {
        let mut db = db();
        let first = snapshot(0);
        let (_, written) = stored(&ingest(&mut db, &first));
        assert_eq!(written, first.prs.len(), "first sighting of every PR");

        let (_, written) = stored(&ingest(&mut db, &snapshot(15)));
        assert_eq!(written, 0, "nothing moved: no rows");

        let mut moved = snapshot(30);
        let pr = moved.prs.iter_mut().find(|p| p.repo == PLATFORM).unwrap();
        let number = pr.number;
        pr.stage = Stage::Mergeable;
        pr.engine_state = Some("ready-to-merge".into());
        pr.since_basis = Some(SinceBasis::Engine);
        pr.since = Some(moved.generated_at - minutes(5));
        let (_, written) = stored(&ingest(&mut db, &moved));
        assert_eq!(written, 1, "one PR moved: one row");

        // Its entry time could not be read this time: it has not moved.
        let mut unread = snapshot(45);
        let same = unread.prs.iter_mut().find(|p| p.number == number).unwrap();
        same.stage = Stage::Mergeable;
        same.engine_state = Some("ready-to-merge".into());
        same.since_basis = Some(SinceBasis::Opened);
        let (_, written) = stored(&ingest(&mut db, &unread));
        assert_eq!(written, 0, "a lost entry time is not a move");

        let history = db.reader.stage_changes(PLATFORM, number, i64::MAX).unwrap();
        assert_eq!(history.len(), 2);
        assert_eq!(history[1].stage, Stage::Mergeable);
        assert_eq!(history[1].since, Some(moved.generated_at - minutes(5)));
        assert_eq!(history[1].observed_at, moved.generated_at);
    }

    #[test]
    fn a_failed_repository_keeps_its_data_and_records_nothing() {
        let mut db = db();
        let good = snapshot(0);
        ingest(&mut db, &good);
        let platform_rows = "SELECT count(*) FROM stage_changes WHERE repo = 'dashpay/platform'";
        let rows_before = count(&db, platform_rows);

        // The next run cannot fetch platform. What it still says about
        // platform — here an engine-only PR in another state — is not data.
        let mut failed = snapshot(15);
        failed.repos[0].fetch_error = Some("HTTP 502".into());
        let pr = failed.prs.iter_mut().find(|p| p.number == 9100).unwrap();
        pr.stage = Stage::Blocked;
        pr.engine_state = Some("configuration-error".into());
        let (stale, _) = stored(&ingest(&mut db, &failed));
        assert_eq!(stale, vec![PLATFORM.to_string()]);
        assert_eq!(
            count(&db, platform_rows),
            rows_before,
            "a repository that was not read records no stage changes"
        );

        let view = db.reader.view().unwrap().unwrap();
        let kept: Vec<_> = view.prs.iter().filter(|p| p.repo == PLATFORM).collect();
        let before: Vec<_> = good.prs.iter().filter(|p| p.repo == PLATFORM).collect();
        assert_eq!(kept, before, "its last good PRs are still served");
        let repo = view.repo(PLATFORM).unwrap();
        assert!(repo.stale);
        assert_eq!(repo.data_as_of, Some(good.generated_at));
        assert_eq!(repo.fetch_error.as_deref(), Some("HTTP 502"));
        assert!(!view.repo(DASHCORE).unwrap().stale);
    }

    #[test]
    fn a_snapshot_not_newer_than_the_latest_is_ignored() {
        let mut db = db();
        let d = snapshot(0);
        ingest(&mut db, &d);
        assert_eq!(
            ingest(&mut db, &d),
            Outcome::NotNewer {
                latest: d.generated_at
            }
        );
        assert_eq!(
            ingest(&mut db, &snapshot(-15)),
            Outcome::NotNewer {
                latest: d.generated_at
            }
        );
        assert_eq!(count(&db, "SELECT count(*) FROM snapshots"), 1);
    }

    /// The analyzer stamps `generated_at` from a clock with nanoseconds; a
    /// retried post of that very snapshot must still read as not newer.
    #[test]
    fn a_replay_of_a_snapshot_stamped_in_nanoseconds_is_ignored() {
        let mut db = db();
        let mut d = snapshot(0);
        d.generated_at += chrono::TimeDelta::nanoseconds(123_456_789);
        stored(&ingest(&mut db, &d));
        assert_eq!(
            ingest(&mut db, &d),
            Outcome::NotNewer {
                latest: d.generated_at
            }
        );
        assert_eq!(count(&db, "SELECT count(*) FROM snapshots"), 1);
    }

    /// Left and re-entered its stage between two snapshots: same stage, a
    /// new recorded entry.
    #[test]
    fn a_new_recorded_entry_alone_is_a_row() {
        let mut db = db();
        let first = snapshot(0);
        ingest(&mut db, &first);
        let pr = first.prs.iter().find(|p| p.number == 3000).unwrap();
        let mut reentered = snapshot(15);
        reentered
            .prs
            .iter_mut()
            .find(|p| p.number == 3000)
            .unwrap()
            .since = Some(pr.since.unwrap() + minutes(60 * 24));
        let (_, written) = stored(&ingest(&mut db, &reentered));
        assert_eq!(written, 1);
    }

    /// While some stage records cannot be read, the analyzer falls back to
    /// other start times; those flipping back and forth are not moves.
    #[test]
    fn entry_times_from_a_partial_read_record_no_change() {
        let mut db = db();
        ingest(&mut db, &snapshot(0));
        let mut partial = snapshot(15);
        partial.repos[0].stage_times_error = Some("1 of 9 PRs could not be read".into());
        let pr = partial.prs.iter_mut().find(|p| p.number == 3000).unwrap();
        pr.since = pr.since.map(|t| t + minutes(3));
        let (_, written) = stored(&ingest(&mut db, &partial));
        assert_eq!(written, 0, "the fallback start is not a re-entry");
        // A real move during a partial read is still recorded.
        let mut moved = snapshot(30);
        moved.repos[0].stage_times_error = Some("1 of 9 PRs could not be read".into());
        let pr = moved.prs.iter_mut().find(|p| p.number == 3000).unwrap();
        pr.stage = Stage::Mergeable;
        pr.engine_state = Some("ready-to-merge".into());
        let (_, written) = stored(&ingest(&mut db, &moved));
        assert_eq!(written, 1);
    }

    #[test]
    fn a_repository_dropped_from_the_registry_is_dropped() {
        let mut db = db();
        ingest(&mut db, &snapshot(0));
        let mut d = snapshot(15);
        d.repos.retain(|r| r.repo != DASHCORE);
        d.prs.retain(|p| p.repo != DASHCORE);
        for p in &mut d.people {
            p.owes
                .retain(|o| !o.pr.starts_with("dashpay/rust-dashcore#"));
            p.authored
                .retain(|k| !k.starts_with("dashpay/rust-dashcore#"));
            p.wip.remove(DASHCORE);
            p.areas.remove(DASHCORE);
        }
        d.people.retain(|p| {
            !(p.owes.is_empty() && p.authored.is_empty() && p.wip.is_empty() && p.areas.is_empty())
        });
        let (stale, _) = stored(&ingest(&mut db, &d));
        assert!(stale.is_empty());
        let view = db.reader.view().unwrap().unwrap();
        assert!(view.repo(DASHCORE).is_none());
        assert!(view.prs.iter().all(|p| p.repo != DASHCORE));
        assert_eq!(view.people, d.people, "nobody keeps a part in it");
        assert_eq!(count(&db, "SELECT count(*) FROM repos"), 1);
    }

    #[test]
    fn a_repository_never_read_is_listed_stale_with_no_data() {
        let mut db = db();
        // As in the fixture: no engine export for rust-dashcore.
        let d = fixture();
        let (stale, _) = stored(&ingest(&mut db, &d));
        assert_eq!(stale, vec![DASHCORE.to_string()]);
        let view = db.reader.view().unwrap().unwrap();
        assert!(view.prs.iter().all(|p| p.repo != DASHCORE));
        assert_eq!(view.repo(DASHCORE).unwrap().data_as_of, None);
    }

    fn session_id(n: u8) -> String {
        format!("{:0>43}", n)
    }

    /// Whoever gets a copy of the database (a backup, say) must not be
    /// able to sign in as anyone with what is in it.
    #[test]
    fn a_session_is_stored_under_a_hash_of_its_id_never_the_id() {
        let mut db = db();
        let now = Utc::now();
        let id = session_id(1);
        db.store
            .create_session(&id, 42, "alice", None, now)
            .unwrap();
        let stored: String = db
            .reader
            .conn
            .query_row("SELECT id_hash FROM sessions", [], |row| row.get(0))
            .unwrap();
        let expected: String = Sha256::digest(id.as_bytes())
            .iter()
            .map(|b| format!("{b:02x}"))
            .collect();
        assert_eq!(stored, expected);
        let dump: String = db
            .reader
            .conn
            .query_row(
                "SELECT id_hash || user_id || login || created_at || expires_at FROM sessions",
                [],
                |row| row.get(0),
            )
            .unwrap();
        assert!(!dump.contains(&id));
        let s = db.reader.session(&id, now).unwrap().unwrap();
        assert_eq!((s.user_id, s.login.as_str()), (42, "alice"));
        assert!(
            db.reader.session(&expected, now).unwrap().is_none(),
            "the hash is no key"
        );
    }

    #[test]
    fn a_session_lasts_thirty_days_and_is_then_purged() {
        let mut db = db();
        let start = Utc::now();
        let id = session_id(1);
        db.store
            .create_session(&id, 42, "alice", None, start)
            .unwrap();
        let almost = start + SESSION_LIFETIME - minutes(1);
        assert!(db.reader.session(&id, almost).unwrap().is_some());
        let over = start + SESSION_LIFETIME;
        assert!(
            db.reader.session(&id, over).unwrap().is_none(),
            "an expired session lets no one in, purged or not"
        );
        assert_eq!(db.store.purge_expired(almost).unwrap().sessions, 0);
        assert_eq!(db.store.purge_expired(over).unwrap().sessions, 1);
        assert_eq!(count(&db, "SELECT count(*) FROM sessions"), 0);
    }

    /// A person signing in again and again keeps a few sessions, not one
    /// per sign-in for a month; the newest are the ones in use.
    #[test]
    fn a_person_keeps_at_most_a_few_sessions_the_newest() {
        let mut db = db();
        let start = Utc::now();
        db.store
            .create_session(&session_id(99), 7, "bob", None, start)
            .unwrap();
        let n = u8::try_from(MAX_SESSIONS_PER_USER).unwrap() + 2;
        for i in 1..=n {
            db.store
                .create_session(&session_id(i), 42, "alice", None, start + minutes(i.into()))
                .unwrap();
        }
        let at = start + minutes(60);
        assert!(db.reader.session(&session_id(1), at).unwrap().is_none());
        assert!(db.reader.session(&session_id(2), at).unwrap().is_none());
        for i in 3..=n {
            assert!(
                db.reader.session(&session_id(i), at).unwrap().is_some(),
                "{i}"
            );
        }
        assert_eq!(
            count(&db, "SELECT count(*) FROM sessions WHERE user_id = 42"),
            MAX_SESSIONS_PER_USER
        );
        assert!(
            db.reader.session(&session_id(99), at).unwrap().is_some(),
            "someone else's sessions are untouched"
        );
    }

    #[test]
    fn a_prelogin_is_taken_once_and_not_after_its_lifetime() {
        let mut db = db();
        let start = Utc::now();
        let p = Prelogin {
            state: "s".into(),
            verifier: "v".into(),
        };
        db.store.begin_signin("one", &p, start).unwrap();
        assert_eq!(db.store.take_signin("one", start).unwrap(), Some(p.clone()));
        assert_eq!(db.store.take_signin("one", start).unwrap(), None, "used");

        db.store.begin_signin("two", &p, start).unwrap();
        let late = start + PRELOGIN_LIFETIME;
        assert_eq!(db.store.take_signin("two", late).unwrap(), None, "expired");
        assert_eq!(
            count(&db, "SELECT count(*) FROM prelogins"),
            0,
            "an expired one is deleted when it is tried"
        );

        db.store.begin_signin("three", &p, start).unwrap();
        assert_eq!(db.store.purge_expired(late).unwrap().prelogins, 1);
    }

    /// Starting a sign-in needs no account; a flood of them must not grow
    /// the table without bound.
    #[test]
    fn sign_ins_under_way_are_capped_oldest_first() {
        let mut db = db();
        let start = Utc::now();
        let p = Prelogin {
            state: "s".into(),
            verifier: "v".into(),
        };
        db.store
            .conn
            .execute(
                "WITH RECURSIVE n(i) AS (SELECT 1 UNION ALL SELECT i + 1 FROM n WHERE i < ?1)
                 INSERT INTO prelogins (id_hash, state, verifier, created_at)
                 SELECT 'old' || i, 's', 'v', ?2 FROM n",
                params![MAX_PRELOGINS, ts(start)],
            )
            .unwrap();
        db.store
            .begin_signin("newest", &p, start + minutes(1))
            .unwrap();
        assert_eq!(count(&db, "SELECT count(*) FROM prelogins"), MAX_PRELOGINS);
        assert_eq!(
            db.store.take_signin("newest", start + minutes(1)).unwrap(),
            Some(p)
        );
    }

    #[test]
    fn an_opt_out_outlasts_deleting_the_account() {
        let mut db = db();
        let now = Utc::now();
        db.store
            .create_session(&session_id(1), 42, "alice", None, now)
            .unwrap();
        db.store
            .create_session(&session_id(2), 42, "alice", None, now)
            .unwrap();
        db.store
            .create_session(&session_id(3), 7, "bob", None, now)
            .unwrap();
        db.store.opt_out(42, "alice", now).unwrap();
        db.store.opt_out(42, "alice", now + minutes(1)).unwrap();
        db.store.delete_user(42, "alice").unwrap();
        assert_eq!(
            count(&db, "SELECT count(*) FROM sessions WHERE user_id = 42"),
            0
        );
        assert_eq!(
            count(&db, "SELECT count(*) FROM sessions WHERE user_id = 7"),
            1
        );
        assert_eq!(
            count(&db, "SELECT count(*) FROM opt_outs WHERE user_id = 42"),
            1
        );
    }

    /// A database written before sign-in existed opens, and gains the
    /// sign-in tables.
    #[test]
    fn a_database_from_before_sign_in_is_upgraded() {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("old.sqlite3");
        {
            let conn = Connection::open(&path).unwrap();
            conn.execute_batch(
                "CREATE TABLE used_tokens (jti TEXT PRIMARY KEY, used_at TEXT NOT NULL);
                 PRAGMA user_version = 1;",
            )
            .unwrap();
        }
        let mut store = Store::open(&path).unwrap();
        store
            .create_session(&session_id(1), 42, "alice", None, Utc::now())
            .unwrap();
        let version: i64 = store
            .conn
            .pragma_query_value(None, "user_version", |row| row.get(0))
            .unwrap();
        assert_eq!(version, SCHEMA_VERSION);
    }

    fn push_of(read_at: DateTime<Utc>, state: &str) -> Push {
        serde_json::from_value(serde_json::json!({
            "repo": PLATFORM, "read_at": read_at, "open": [3000],
            "verdicts": [{"number": 3000, "head": "0".repeat(40),
                          "verdict": {"state": state}}],
        }))
        .unwrap()
    }

    fn pushed_3000(db: &Db) -> StoredVerdict {
        let (verdicts, _) = db.reader.pushes().unwrap();
        verdicts.into_iter().find(|v| v.number == 3000).unwrap()
    }

    /// The stage's first sighting is kept across pushes that leave it there,
    /// moves with a push that changes it, and is unknown after a first push.
    #[test]
    fn a_push_dates_a_stage_change_and_never_goes_back_in_time() {
        let mut db = db();
        let t0 = Utc::now() - minutes(30);
        let mut n = 0;
        let mut push = |db: &mut Db, at: DateTime<Utc>, state: &str| {
            n += 1;
            db.store
                .push(&push_of(at, state), &format!("jti-{n}"), Utc::now())
                .unwrap()
        };
        push(&mut db, t0, "ready-for-human");
        assert_eq!(pushed_3000(&db).stage_seen_at, None, "first push");
        push(&mut db, t0 + minutes(5), "ready-for-human");
        assert_eq!(pushed_3000(&db).stage_seen_at, None, "same stage: kept");
        push(&mut db, t0 + minutes(10), "ready-to-merge");
        assert_eq!(pushed_3000(&db).stage_seen_at, Some(t0 + minutes(10)));
        push(&mut db, t0 + minutes(15), "ready-to-merge");
        assert_eq!(pushed_3000(&db).stage_seen_at, Some(t0 + minutes(10)));
        let older = push(&mut db, t0 + minutes(1), "draft");
        assert_eq!(
            older,
            Pushed::Stored {
                verdicts: 0,
                open: false
            }
        );
        let kept = pushed_3000(&db);
        assert_eq!(kept.read_at, t0 + minutes(15));
        assert_eq!(kept.verdict.state, "ready-to-merge");
    }

    /// The release before this one never made the push tables; opening its
    /// database adds them and leaves its view as it was.
    #[test]
    fn a_database_from_before_pushes_gains_their_tables() {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("old.sqlite3");
        let d = snapshot(0);
        {
            let mut store = Store::open(&path).unwrap();
            store
                .ingest(
                    &d,
                    &serde_json::to_string(&d).unwrap(),
                    None,
                    d.generated_at,
                )
                .unwrap();
            store
                .conn
                .execute_batch(
                    "DROP TABLE verdicts; DROP TABLE open_lists; PRAGMA user_version = 3;",
                )
                .unwrap();
        }
        let before = Reader::open(&path).unwrap().view().unwrap();
        let mut store = Store::open(&path).unwrap();
        assert_eq!(user_version(&path), SCHEMA_VERSION);
        store
            .push(&push_of(Utc::now(), "ready-to-merge"), "jti", Utc::now())
            .unwrap();
        let reader = Reader::open(&path).unwrap();
        assert_eq!(reader.view().unwrap(), before);
        assert_eq!(reader.pushes().unwrap().0.len(), 1);
    }

    fn user_version(path: &Path) -> i64 {
        Connection::open(path)
            .unwrap()
            .pragma_query_value(None, "user_version", |row| row.get(0))
            .unwrap()
    }

    /// A database as the next release leaves it: this release's schema, a
    /// table and a column added, and the next version number.
    fn migrate_as_next_release(path: &Path) {
        drop(Store::open(path).unwrap());
        let conn = Connection::open(path).unwrap();
        conn.execute_batch(
            "CREATE TABLE added_next (id INTEGER PRIMARY KEY);
             ALTER TABLE snapshots ADD COLUMN added_next TEXT;",
        )
        .unwrap();
        conn.pragma_update(None, "user_version", SCHEMA_VERSION + 1)
            .unwrap();
    }

    /// A rollback runs this release on a database the next one migrated. It
    /// must start, and must leave the version as it found it: lowered, the
    /// next roll-forward would take the added columns for missing.
    #[test]
    fn a_schema_one_release_newer_opens_and_keeps_its_version() {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("next.sqlite3");
        migrate_as_next_release(&path);

        let mut store = Store::open(&path).unwrap();
        let d = snapshot(0);
        let raw = serde_json::to_string(&d).unwrap();
        stored(&store.ingest(&d, &raw, None, d.generated_at).unwrap());
        drop(store);
        assert_eq!(user_version(&path), SCHEMA_VERSION + 1);

        drop(Store::open(&path).unwrap());
        assert_eq!(
            user_version(&path),
            SCHEMA_VERSION + 1,
            "a restart on the rolled-back release leaves it too"
        );
    }

    /// A rollback goes one release back, never two: a schema further ahead
    /// is not one this release is known to run on unharmed.
    #[test]
    fn a_schema_two_releases_newer_is_refused() {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("later.sqlite3");
        drop(Store::open(&path).unwrap());
        Connection::open(&path)
            .unwrap()
            .pragma_update(None, "user_version", SCHEMA_VERSION + 2)
            .unwrap();

        let Err(e) = Store::open(&path) else {
            panic!("opened a schema two releases newer");
        };
        assert!(format!("{e:#}").contains("newer"), "{e:#}");
        assert_eq!(user_version(&path), SCHEMA_VERSION + 2, "left as found");
    }

    /// A column a migration adds may already be there: added at an earlier
    /// start, or by a newer release that was then rolled back. Adding it
    /// again changes nothing rather than failing the start.
    #[test]
    fn adding_a_column_already_there_is_a_no_op() {
        let mut db = db();
        let added = [
            ("snapshots", "note", "TEXT"),
            ("snapshots", "note_length", "INTEGER AS (length(note))"),
        ];
        migrate(&mut db.store.conn, &added).unwrap();
        migrate(&mut db.store.conn, &added).unwrap();
        // SQLite's names are case-insensitive: this is the same column.
        migrate(&mut db.store.conn, &[("snapshots", "NOTE", "TEXT")]).unwrap();
        let columns: Vec<String> = db
            .store
            .conn
            .prepare("SELECT name FROM pragma_table_xinfo('snapshots') WHERE name LIKE 'note%'")
            .unwrap()
            .query_map([], |row| row.get(0))
            .unwrap()
            .collect::<Result<_, _>>()
            .unwrap();
        assert_eq!(columns, ["note", "note_length"]);
        assert_eq!(
            db.store
                .conn
                .pragma_query_value(None, "user_version", |row| row.get::<_, i64>(0))
                .unwrap(),
            SCHEMA_VERSION
        );
    }

    /// A migration that fails part way leaves the database as it found it,
    /// version included, rather than half migrated.
    #[test]
    fn a_failed_migration_changes_nothing() {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("clash.sqlite3");
        // A table under the name of one of the schema's indexes: creating
        // that index fails after the tables before it were created.
        Connection::open(&path)
            .unwrap()
            .execute_batch("CREATE TABLE stage_changes_by_time (x);")
            .unwrap();

        assert!(Store::open(&path).is_err());
        let conn = Connection::open(&path).unwrap();
        let snapshots: i64 = conn
            .query_row(
                "SELECT count(*) FROM sqlite_schema WHERE name = 'snapshots'",
                [],
                |row| row.get(0),
            )
            .unwrap();
        assert_eq!(snapshots, 0, "no table of the failed migration is left");
        assert_eq!(user_version(&path), 0);
    }

    /// Signing in again in the same browser overwrites its cookie; the
    /// session that cookie named goes with it rather than lingering.
    #[test]
    fn a_new_session_in_the_same_browser_replaces_the_old_one() {
        let mut db = db();
        let now = Utc::now();
        db.store
            .create_session(&session_id(1), 42, "alice", None, now)
            .unwrap();
        db.store
            .create_session(&session_id(2), 7, "bob", Some(&session_id(1)), now)
            .unwrap();
        assert!(db.reader.session(&session_id(1), now).unwrap().is_none());
        assert!(db.reader.session(&session_id(2), now).unwrap().is_some());
    }

    /// Stage history is kept 13 months, like the speed inputs: a row first
    /// observed longer ago goes in the daily purge, a later one stays, and
    /// raw snapshots keep their own 30 days.
    #[test]
    fn stage_changes_are_purged_thirteen_months_after_they_were_observed() {
        let mut db = db();
        let first = snapshot(0);
        ingest(&mut db, &first);
        let mut moved = snapshot(0);
        moved.generated_at = first.generated_at + TimeDelta::days(60);
        let pr = moved.prs.iter_mut().find(|p| p.number == 3000).unwrap();
        pr.stage = Stage::Mergeable;
        pr.engine_state = Some("ready-to-merge".into());
        ingest(&mut db, &moved);
        let all = count(&db, "SELECT count(*) FROM stage_changes");
        let kept_until = first
            .generated_at
            .checked_add_months(HISTORY_RETENTION)
            .unwrap();

        let purged = db.store.purge_expired(kept_until - minutes(1)).unwrap();
        assert_eq!(purged.stage_changes, 0, "a minute short of 13 months: kept");
        let purged = db.store.purge_expired(kept_until + minutes(1)).unwrap();
        assert_eq!(purged.stage_changes as i64, all - 1);
        let left = db.reader.stage_changes(PLATFORM, 3000, i64::MAX).unwrap();
        assert_eq!(left.len(), 1, "the move two months later stays");
        assert_eq!(left[0].stage, Stage::Mergeable);
        assert_eq!(
            count(&db, "SELECT count(*) FROM snapshots WHERE raw IS NOT NULL"),
            1,
            "raw snapshots go by their own 30 days, at ingest"
        );
    }

    #[test]
    fn raw_snapshots_are_cleared_after_the_retention() {
        let mut db = db();
        let old = snapshot(0);
        ingest(&mut db, &old);
        let mut later = snapshot(1);
        later.generated_at = old.generated_at + RAW_RETENTION + minutes(1);
        ingest(&mut db, &later);
        assert_eq!(
            count(&db, "SELECT count(*) FROM snapshots WHERE raw IS NULL"),
            1
        );
        assert_eq!(
            count(&db, "SELECT count(*) FROM snapshots"),
            2,
            "metadata stays"
        );
    }

    #[test]
    fn partial_stale_closures_persist_without_advancing_good_at_and_respect_repo_boundaries() {
        use pr_hygiene::dashboard::ClosedPr;

        let mut db = db();
        let mut snap_a = snapshot(5);
        for r in &mut snap_a.repos {
            r.engine_state_available = true;
            r.fetch_error = None;
            r.closed_error = None;
        }
        ingest(&mut db, &snap_a);

        let read_repo = |db: &Db, repo: &str| -> Option<(i64, String, RepoData)> {
            let mut stmt = db
                .store
                .conn
                .prepare("SELECT snapshot_id, good_at, data FROM repos WHERE repo = ?1")
                .unwrap();
            let mut rows = stmt.query([repo]).unwrap();
            rows.next().unwrap().map(|row| {
                let sid: i64 = row.get(0).unwrap();
                let good_at: String = row.get(1).unwrap();
                let raw: String = row.get(2).unwrap();
                (sid, good_at, serde_json::from_str(&raw).unwrap())
            })
        };

        let (sid_a, good_a, data_a) = read_repo(&db, PLATFORM).unwrap();
        let (_, rust_good_a, _) = read_repo(&db, "dashpay/rust-dashcore").unwrap();
        assert!(data_a.closed_overlap.is_empty());

        // Rejected NotNewer partial snapshot must never mutate retained repos.data.
        let mut stale_older = snap_a.clone();
        for r in &mut stale_older.repos {
            if r.repo == PLATFORM {
                r.engine_state_available = false;
            }
        }
        stale_older.closed.push(ClosedPr {
            key: format!("{PLATFORM}#3000"),
            repo: PLATFORM.into(),
            number: 3000,
            author: Some("carol".into()),
            author_id: Some(2),
            created_at: snap_a.generated_at,
            ready_at: Some(snap_a.generated_at),
            merged_at: Some(snap_a.generated_at),
            closed_at: snap_a.generated_at,
            reviews: vec![],
        });
        assert!(matches!(
            ingest(&mut db, &stale_older),
            Outcome::NotNewer { .. }
        ));
        assert!(read_repo(&db, PLATFORM)
            .unwrap()
            .2
            .closed_overlap
            .is_empty());

        // Accepted partial snapshot on platform records retained #3000 (ignoring unretained #99999
        // and healthy rust-dashcore closures) without changing snapshot_id, good_at, prs, or people.
        let mut snap_b = stale_older.clone();
        snap_b.generated_at = snap_a.generated_at + minutes(60);
        snap_b.closed.push(ClosedPr {
            key: format!("{PLATFORM}#99999"),
            repo: PLATFORM.into(),
            number: 99999,
            author: Some("carol".into()),
            author_id: Some(2),
            created_at: snap_b.generated_at,
            ready_at: Some(snap_b.generated_at),
            merged_at: Some(snap_b.generated_at),
            closed_at: snap_b.generated_at,
            reviews: vec![],
        });
        snap_b.closed.push(ClosedPr {
            key: "dashpay/rust-dashcore#102".into(),
            repo: "dashpay/rust-dashcore".into(),
            number: 102,
            author: Some("alice".into()),
            author_id: Some(1001),
            created_at: snap_b.generated_at,
            ready_at: Some(snap_b.generated_at),
            merged_at: Some(snap_b.generated_at),
            closed_at: snap_b.generated_at,
            reviews: vec![],
        });
        ingest(&mut db, &snap_b);

        let (sid_b, good_b, data_b) = read_repo(&db, PLATFORM).unwrap();
        assert_eq!(sid_b, sid_a);
        assert_eq!(good_b, good_a);
        assert_eq!(data_b.prs, data_a.prs);
        assert_eq!(data_b.people, data_a.people);
        assert_eq!(data_b.status, data_a.status);
        assert_eq!(data_b.closed_overlap, vec![format!("{PLATFORM}#3000")]);
        let (_, rust_good_b, rust_data_b) = read_repo(&db, "dashpay/rust-dashcore").unwrap();
        assert_ne!(rust_good_b, rust_good_a);
        assert_eq!(
            rust_data_b.closed_overlap,
            vec!["dashpay/rust-dashcore#102".to_string()]
        );

        // Removing rust-dashcore from a later snapshot deletes its repos row while keeping
        // platform's stale closed_overlap intact across a fetch error.
        let mut snap_c = snap_b.clone();
        snap_c.generated_at = snap_b.generated_at + minutes(60);
        snap_c.closed.clear();
        snap_c.repos.retain(|r| r.repo == PLATFORM);
        snap_c.prs.retain(|p| p.repo == PLATFORM);
        snap_c.repos[0].fetch_error = Some("502".into());
        snap_c.repos[0].engine_state_available = false;
        ingest(&mut db, &snap_c);

        assert!(read_repo(&db, "dashpay/rust-dashcore").is_none());
        let (sid_c, good_c, data_c) = read_repo(&db, PLATFORM).unwrap();
        assert_eq!(sid_c, sid_a);
        assert_eq!(good_c, good_a);
        assert_eq!(data_c.closed_overlap, vec![format!("{PLATFORM}#3000")]);
        assert_eq!(
            db.reader.view().unwrap().unwrap().closed_overlap,
            vec![format!("{PLATFORM}#3000")]
        );
    }

    #[test]
    fn snapshot_closed_overlap_records_each_snapshot_and_prunes_past_nine_days() {
        use pr_hygiene::dashboard::ClosedPr;

        let mut db = db();

        // Snapshot 1 (day 0): records closed_overlap [#3000].
        let mut s1 = snapshot(0);
        s1.closed.push(ClosedPr {
            key: format!("{PLATFORM}#3000"),
            repo: PLATFORM.into(),
            number: 3000,
            author: Some("carol".into()),
            author_id: Some(2),
            created_at: s1.generated_at,
            ready_at: Some(s1.generated_at),
            merged_at: Some(s1.generated_at),
            closed_at: s1.generated_at,
            reviews: vec![],
        });
        let Outcome::Stored { snapshot: id1, .. } = ingest(&mut db, &s1) else {
            panic!("expected Stored");
        };

        // Snapshot 2 (day 5): records empty closed_overlap [] distinctly from absence.
        let mut s2 = snapshot(0);
        s2.generated_at = s1.generated_at + TimeDelta::days(5);
        s2.prs.retain(|p| p.key != format!("{PLATFORM}#3000"));
        let Outcome::Stored { snapshot: id2, .. } = ingest(&mut db, &s2) else {
            panic!("expected Stored");
        };

        let v2 = db.reader.view().unwrap().unwrap();
        assert_eq!(
            v2.snapshot_closed_overlap.get(&id1),
            Some(&vec![format!("{PLATFORM}#3000")])
        );
        assert_eq!(v2.snapshot_closed_overlap.get(&id2), Some(&vec![]));

        // Snapshot 3 (day 10): prunes id1 (10 days old > 9 days), retains id2 and id3.
        let mut s3 = s2.clone();
        s3.generated_at = s1.generated_at + TimeDelta::days(10);
        let Outcome::Stored { snapshot: id3, .. } = ingest(&mut db, &s3) else {
            panic!("expected Stored");
        };

        let v3 = db.reader.view().unwrap().unwrap();
        assert!(!v3.snapshot_closed_overlap.contains_key(&id1));
        assert_eq!(v3.snapshot_closed_overlap.get(&id2), Some(&vec![]));
        assert_eq!(v3.snapshot_closed_overlap.get(&id3), Some(&vec![]));
    }
}
