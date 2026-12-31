//! `status ID` reports a screen's handoff standing; `handoff ready ID` is the handoff gate (crunk.md 4.1, 5, 8).
//!
//! `handoff ready` refuses, naming every reason at once, unless the screen has no open blocking comment
//! (`design/review/*.toml`), no stale export, a code mapping and green lints. On success it
//! records the screen's content hash in `crunk.lock` as a `[[ready]]` row and locks the screen
//! file (`status = "ready"` plus its `content_hash`). `status` reports where the
//! screen stands and marks a ready screen whose content moved as `changed`. It never writes a
//! `[[review]]` row: human acks stay person-only.

// frob:ticket 01M5XCZ18GTA7MKKF4Z0MD95W3
// frob:ticket 01MA2PVKNN3GZG47E0KHZ5XPY0

use std::path::{Path, PathBuf};

use crunk_rules::component_files::TokenLookup;
use crunk_rules::handoff::{Facts, Standing, judge, standing};
use crunk_rules::screen_files::{ScreenFacts, content_hash};
use crunk_rules::token_files::TokenFacts;
use crunk_spec::table::ScreenStatus;
use gob_cli::clap::ArgMatches;
use gob_cli::{CliError, Command, Context, Outcome, Payload, Refusal, RefusalClass};
use serde::Serialize;

use crate::PRODUCT;
use crate::edit::match_line_endings;
use crate::stamp::set_content_hash;

/// Report where a screen stands on handoff; `handoff ready` hands it off.
#[derive(Debug, Clone, Default, gob_cli::Command)]
#[command(
    verb = "status",
    next = "handoff ready <id>",
    topic = "menu",
    example = "status <id>",
    product = "crunk",
    idempotent = true,
    dry_run,
    exits(ok, refused, usage, internal)
)]
pub struct Status {
    id: String,
}

/// Hand a screen off: record its content hash and lock the screen file.
#[derive(Debug, Clone, Default, gob_cli::Command)]
#[command(
    verb = "handoff ready",
    next = "status <id>",
    topic = "menu",
    example = "handoff ready <id> --dry-run",
    product = "crunk",
    idempotent = true,
    dry_run,
    exits(ok, refused, usage, internal)
)]
pub struct HandoffReady {
    id: String,
}

/// `Status` arguments.
#[derive(Debug, Clone, clap::Args)]
#[command(about = None, long_about = None)]
struct StatusArgs {
    #[arg(value_name = "ID", help = "The screen id")]
    id: String,
}

/// The report of `status`.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, schemars::JsonSchema)]
pub struct StatusData {
    /// The screen id.
    pub id: String,
    /// `draft`, `ready` or `changed`.
    pub status: String,
    /// The content hash now recorded for the handoff, when one is.
    pub content_hash: Option<String>,
    /// Comments anchored to a deleted state; reported, never blocking.
    pub orphaned: Vec<String>,
    /// True when nothing was written.
    pub dry_run: bool,
}

/// Why `status` refused, with a stable code.
#[derive(Debug, thiserror::Error)]
pub enum StatusError {
    /// The spec, a screen file or the lock would not load.
    #[error("{0}")]
    Load(String),
    /// The id names no screen file.
    #[error("no screen with id `{0}` under design/screens")]
    Unknown(String),
    /// The screen is not ready for handoff; each reason is named.
    #[error("screen `{id}` is not ready: {}", .reasons.join("; "))]
    NotReady {
        /// The screen id.
        id: String,
        /// One line per reason.
        reasons: Vec<String>,
    },
    /// A write failed.
    #[error("cannot write {0}: {1}")]
    Write(String, String),
}

impl StatusError {
    /// The stable refusal code.
    #[must_use]
    pub fn code(&self) -> &'static str {
        match self {
            Self::Load(_) => "E-STATUS-LOAD",
            Self::Unknown(_) => "E-STATUS-UNKNOWN",
            Self::NotReady { .. } => "E-STATUS-NOT-READY",
            Self::Write(..) => "E-STATUS-WRITE",
        }
    }
}

impl From<StatusError> for CliError {
    fn from(err: StatusError) -> Self {
        tracing::info!(code = err.code(), error = %err, "status refused");
        let (class, remedy) = match err {
            StatusError::Unknown(_) => (RefusalClass::UsageError, "fix the screen id"),
            _ => (
                RefusalClass::GuardNeedsAction,
                "clear each reason named, then rerun; nothing was recorded",
            ),
        };
        Refusal::new(err.code(), class, err.to_string())
            .with_remedy(remedy)
            .into()
    }
}

/// `text` with its top-level `status` set to `word`; comments and line endings are kept.
fn set_status(text: &str, word: &str) -> Result<String, String> {
    let mut doc: toml_edit::DocumentMut = text.parse().map_err(|e| format!("{e}"))?;
    let decor = doc
        .get("status")
        .and_then(toml_edit::Item::as_value)
        .map(|v| v.decor().clone());
    let mut value = toml_edit::value(word);
    if let (Some(decor), Some(v)) = (decor, value.as_value_mut()) {
        *v.decor_mut() = decor;
    }
    doc["status"] = value;
    Ok(match_line_endings(text, &doc.to_string()))
}

/// Whether every path in `sources` exists under `root` (and there is at least one).
fn has_code_mapping(root: &Path, sources: Option<&[String]>) -> bool {
    sources.is_some_and(|s| !s.is_empty() && s.iter().all(|p| root.join(p).exists()))
}

/// Error-severity lint findings against `file`, as `RULE message`.
fn red_lints(root: &Path, file: &str) -> Result<Vec<String>, StatusError> {
    let opts = crunk_check::CheckOptions {
        only: Vec::new(),
        fail_on: None,
        base: None,
        ticket_scope: None,
        changed_only: false,
        static_tailwind: true,
        // frob:ticket 01M9R5FJNNZG9SGN75075G7HWS
        trust_node_tailwind: false,
        gate: gob_rules::Gate::resolve(None, None),
        // frob:ticket 01M912BCVEZBNHAVBT4J83C68P
        clock: None,
    };
    let run = crunk_check::run_to_tier(root, &opts, crunk_check::Tier::default())
        .map_err(|e| StatusError::Load(e.to_string()))?;
    let doc = crunk_check::sibling_document(&run);
    let found = doc["findings"]
        .as_array()
        .map(Vec::as_slice)
        .unwrap_or_default();
    Ok(found
        .iter()
        .filter(|f| f["severity"] == "error" && f["file"].as_str().is_some_and(|p| p == file))
        .map(|f| {
            format!(
                "{} {}",
                f["rule"].as_str().unwrap_or("?"),
                f["message"].as_str().unwrap_or("")
            )
        })
        .collect())
}

/// Generated export files that are missing or drifted.
// frob:ticket 01MB6X5Q17BG9F6M2R8FCZ9KZD
fn stale_exports(root: &Path, spec: &crunk_spec::DesignSpec) -> Result<Vec<String>, StatusError> {
    let report = crunk_tokens::export::check(spec).map_err(|e| StatusError::Load(e.to_string()))?;
    Ok(report.dirty().map(|f| relative_to(root, &f.path)).collect())
}

/// `path` under `root` with forward slashes, or whole when it is not under `root`.
// frob:ticket 01MB6X5Q17BG9F6M2R8FCZ9KZD
fn relative_to(root: &Path, path: &Path) -> String {
    gob_path::forward_slashes(path.strip_prefix(root).unwrap_or(path))
}

/// Write `text` to `path` atomically.
fn write(path: &Path, label: &str, text: &str) -> Result<(), StatusError> {
    gob_fs::write_atomic(path, text.as_bytes())
        .map_err(|e| StatusError::Write(label.to_owned(), e.to_string()))
}

impl Command for Status {
    type Data = StatusData;

    fn configure(cmd: gob_cli::clap::Command) -> gob_cli::clap::Command {
        gob_cli::augment::<StatusArgs>(cmd)
    }

    fn from_matches(m: &ArgMatches) -> Result<Self, CliError> {
        let a = gob_cli::parse::<StatusArgs>(m)?;
        Ok(Self { id: a.id })
    }

    fn run(&self, ctx: &Context) -> Outcome<StatusData> {
        run_gate(ctx, &self.id, false)
    }
}

impl Command for HandoffReady {
    type Data = StatusData;

    fn configure(cmd: gob_cli::clap::Command) -> gob_cli::clap::Command {
        gob_cli::augment::<StatusArgs>(cmd)
    }

    fn from_matches(m: &ArgMatches) -> Result<Self, CliError> {
        let a = gob_cli::parse::<StatusArgs>(m)?;
        Ok(Self { id: a.id })
    }

    fn run(&self, ctx: &Context) -> Outcome<StatusData> {
        run_gate(ctx, &self.id, true)
    }
}

/// A handoff the gate decided on and the caller still has to record.
struct PendingRecord {
    lock: gob_lock::LockFile,
    lock_path: PathBuf,
    subject: String,
    hash: String,
    screen: String,
    screen_path: PathBuf,
    file_path: String,
    text: String,
    completed: bool,
}

impl PendingRecord {
    /// Record the handoff: the lock entry first, then the screen file's hash and status.
    // frob:ticket 01MA2PVKNN3GZG47E0KHZ5XPY0
    fn apply(mut self, ctx: &Context) -> Result<(), StatusError> {
        self.lock.ready.insert(
            self.subject.clone(),
            gob_lock::ReadyEntry {
                hash: self.hash.clone(),
                at: ctx.clock.now().to_string(),
            },
        );
        self.lock
            .save(&self.lock_path)
            .map_err(|e| StatusError::Write(self.lock_path.display().to_string(), e.to_string()))?;
        let mut text = set_content_hash(&self.text, &self.hash).map_err(StatusError::Load)?;
        if !self.completed {
            text = set_status(&text, "ready").map_err(StatusError::Load)?;
        }
        if text != self.text {
            write(&self.screen_path, &self.file_path, &text)?;
        }
        tracing::info!(screen = %self.screen, hash = %self.hash, "status: handed off");
        Ok(())
    }
}

/// Run the gate, then record the handoff it decided on (if any).
// frob:ticket 01MA2PVKNN3GZG47E0KHZ5XPY0
fn run_gate(ctx: &Context, id: &str, ready: bool) -> Outcome<StatusData> {
    let (payload, pending) = gate(ctx, id, ready)?;
    pending
        .map(|p| p.apply(ctx))
        .transpose()
        .map_err(CliError::from)?;
    Ok(payload)
}

/// Report a screen's standing, or with `ready` run the handoff gate and record it.
// frob:ticket 01MA2PVKNN3GZG47E0KHZ5XPY0
#[allow(clippy::too_many_lines)] // one linear gather, judge, record flow
fn gate(
    ctx: &Context,
    id: &str,
    ready: bool,
) -> Result<(Payload<StatusData>, Option<PendingRecord>), CliError> {
    {
        let root = gob_product::workspace::locate_root(PRODUCT, &ctx.cwd);
        let spec = crunk_spec::load_spec(&root).map_err(|e| {
            StatusError::Load(format!("crunk.toml is not a valid design spec: {e}"))
        })?;
        let screens = ScreenFacts::load(&spec);
        if let Some(p) = screens.problems.first() {
            return Err(StatusError::Load(format!("{}: {}", p.path, p.message)).into());
        }
        let file = screens
            .files
            .iter()
            .find(|f| f.screen.id == id)
            .ok_or_else(|| StatusError::Unknown(id.to_owned()))?;
        let tokens = TokenLookup::new(Some(&spec), Some(&TokenFacts::load(&spec)));
        let hash = content_hash(&file.screen, &tokens);
        let lock_path = crunk_check::review::lock_path(&root);
        let lock =
            gob_lock::LockFile::load(&lock_path).map_err(|e| StatusError::Load(e.to_string()))?;
        let subject = format!("screen/{id}");
        let recorded = lock.ready.get(&subject).map(|e| e.hash.clone());
        let screen_path = root.join(&file.path);
        let states: Vec<&str> = file.screen.states.iter().map(|s| s.id.as_str()).collect();
        let (comments, review_problems) = crunk_spec::handoff::load_comments(&root);
        let orphaned = judge(&Facts {
            comments: &comments,
            screen: id,
            states: &states,
            stale_exports: &[],
            has_code_mapping: true,
            red_lints: &[],
        })
        .orphaned;

        if !ready {
            let now = standing(recorded.as_deref(), &hash);
            let locked = matches!(
                file.screen.status,
                Some(ScreenStatus::Ready | ScreenStatus::Completed)
            );
            if now == Standing::Changed && locked && !ctx.dry_run {
                write(
                    &screen_path,
                    &file.path,
                    &set_status(&file.text, "changed").map_err(StatusError::Load)?,
                )?;
                tracing::info!(screen = %id, "status: marked changed");
            }
            let data = StatusData {
                id: id.to_owned(),
                status: now.word().to_owned(),
                content_hash: recorded,
                orphaned,
                dry_run: ctx.dry_run,
            };
            let line = format!("{}: {}", data.id, data.status);
            return Ok((Payload::new(data).with_rendered(vec![line]), None));
        }

        if let Some(p) = review_problems.first() {
            return Err(StatusError::Load(format!(
                "review file problem, handoff is undecided: {p}"
            ))
            .into());
        }
        let reds = red_lints(&root, &file.path)?;
        let exports = stale_exports(&root, &spec)?;
        let verdict = judge(&Facts {
            comments: &comments,
            screen: id,
            states: &states,
            stale_exports: &exports,
            has_code_mapping: has_code_mapping(&root, file.screen.sources.as_deref()),
            red_lints: &reds,
        });
        if !verdict.reasons.is_empty() {
            return Err(StatusError::NotReady {
                id: id.to_owned(),
                reasons: verdict
                    .reasons
                    .iter()
                    .map(crunk_rules::handoff::Reason::line)
                    .collect(),
            }
            .into());
        }
        let already = recorded.as_deref() == Some(hash.as_str())
            && file.screen.status == Some(ScreenStatus::Ready);
        let pending = (!ctx.dry_run && !already).then(|| PendingRecord {
            lock,
            lock_path,
            subject,
            hash: hash.clone(),
            screen: id.to_owned(),
            screen_path,
            file_path: file.path.clone(),
            text: file.text.clone(),
            completed: file.screen.status == Some(ScreenStatus::Completed),
        });
        let data = StatusData {
            id: id.to_owned(),
            status: Standing::Ready.word().to_owned(),
            content_hash: Some(hash),
            orphaned: verdict.orphaned,
            dry_run: ctx.dry_run,
        };
        let line = format!("{}: ready", data.id);
        Ok((
            Payload::new(data)
                .with_rendered(vec![line])
                .with_already(already),
            pending,
        ))
    }
}
