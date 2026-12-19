//! `vet [--base REF]`: dependency vetting over `Cargo.lock` (cli.md, boundaries.md 2.3).
//!
//! Inputs: `Cargo.lock` at the root, the allowlist `grimble-vet.toml` (legacy `.grimble/vet.toml`) (`allow = ["serde"]`) and an
//! registry metadata `.grimble/vet-meta.toml` (VET005-VET007) and an offline `RustSec` snapshot directory (`--advisory-db`, default `.grimble/advisory-db`). With
//! `--base` only packages new relative to the lockfile at that ref are vetted. `grimble check
//! --base` also reports the same findings as warnings.

// frob:ticket 01M406M2HX6Z6SEGM6HRPQKHAV

use std::path::Path;

use gob_cli::clap::ArgMatches;
use gob_cli::{CliError, Command, Context, Outcome, Payload};
use gob_path::Shown;
use grimble_vet::{Allowlist, Meta, Snapshot, VetReport, parse_lockfile, vet_with_meta};
use schemars::JsonSchema;
use serde::Serialize;

use crate::workspace::locate_root;

const LOCKFILE: &str = "Cargo.lock";
const META: &str = ".grimble/vet-meta.toml";
const DEFAULT_DB: &str = ".grimble/advisory-db";

/// The local marker `vet` leaves once it ran, so `ADOPT003` is answered (`.grimble/` is git-ignored, like the snapshot).
pub const RAN_MARKER: &str = ".grimble/vet-ran";

/// The marker's text.
const RAN_TEXT: &str =
    "grimble vet ran in this checkout; frob next no longer offers it (ADOPT003)\n";

/// The command that fills the advisory snapshot, offered while there is none.
const REFRESH_COMMAND: &str = "grimble vet refresh <advisory-db-checkout>";

/// Vet the locked dependencies: advisories, unvetted additions, duplicate versions and registry metadata (.grimble/vet-meta.toml); the first run leaves the local marker .grimble/vet-ran.
#[derive(Debug, Clone, Default, gob_cli::Command)]
#[command(
    verb = "vet",
    next = "vet refresh",
    topic = "menu",
    example = "vet --base main",
    product = "grimble",
    dry_run,
    exits(ok, negative, refused, usage, internal)
)]
pub struct Vet {
    base: Option<String>,
    advisory_db: Option<String>,
}

/// `Vet` flags.
#[derive(Debug, Clone, clap::Args)]
#[command(about = None, long_about = None)]
struct VetArgs {
    #[arg(
        long,
        help = "Only vet packages that are new relative to Cargo.lock at this ref"
    )]
    base: Option<String>,
    #[arg(
        long,
        help = "Directory of RustSec advisory TOML files (default .grimble/advisory-db)"
    )]
    advisory_db: Option<String>,
}

/// Output of `vet`.
#[derive(Debug, Clone, Serialize, JsonSchema)]
pub struct VetData {
    /// The base ref, when delta mode was requested.
    pub base: Option<String>,
    /// Whether an advisory snapshot was available.
    pub advisories_checked: bool,
    /// The vetting report.
    #[serde(flatten)]
    pub report: VetReport,
    /// The marker this run wrote to record that vetting ran (first run only).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub recorded: Option<String>,
    /// The command to run next: `grimble vet refresh <advisory-db-checkout>` while no advisory snapshot exists.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub next_command: Option<String>,
}

/// Run the vetting pass for `root`; `Ok(None)` when there is no `Cargo.lock`.
///
/// # Errors
/// [`CliError`] for unreadable inputs or an unusable git base.
pub fn run_vet(
    root: &Path,
    base: Option<&str>,
    advisory_db: Option<&str>,
) -> Result<Option<VetData>, CliError> {
    let Some(head_text) = crate::workspace::repo_text(root, LOCKFILE) else {
        tracing::debug!(root = %Shown::of(root), "no Cargo.lock, nothing to vet");
        return Ok(None);
    };
    let bad = |e: grimble_vet::VetError| CliError::Usage(e.to_string());
    let head = parse_lockfile(&head_text).map_err(bad)?;
    let base_pkgs = match base {
        None => None,
        Some(rev) => {
            let repo = gob_git::Repo::discover(root)
                .map_err(|e| CliError::Usage(format!("vet --base needs a git repository: {e}")))?;
            let blob = repo
                .read_blob_at(rev, LOCKFILE)
                .map_err(|e| CliError::Usage(format!("cannot read {LOCKFILE} at {rev}: {e}")))?;
            let text = blob
                .map(|b| String::from_utf8_lossy(&b).into_owned())
                .unwrap_or_default();
            Some(parse_lockfile(&text).map_err(bad)?)
        }
    };
    let allow = match grimble_vet::read_allowlist(&|p| crate::workspace::repo_text(root, p)) {
        Some(t) => Allowlist::parse(&t).map_err(bad)?,
        None => Allowlist::default(),
    };
    let meta = if let Some(t) = crate::workspace::repo_text(root, META) {
        Some(Meta::parse(&t).map_err(bad)?)
    } else {
        tracing::debug!("no {META}; VET005-VET007 not checked");
        None
    };
    let db_dir = advisory_db.map_or_else(|| root.join(DEFAULT_DB), |d| root.join(d));
    let snapshot = if db_dir.is_dir() {
        Some(Snapshot::load(&db_dir).map_err(bad)?)
    } else if advisory_db.is_some() {
        return Err(CliError::Usage(format!(
            "no advisory snapshot at {}",
            Shown::of(&db_dir)
        )));
    } else {
        tracing::warn!(dir = %Shown::of(&db_dir), "no advisory snapshot; advisories not checked");
        None
    };
    let report = vet_with_meta(
        &head,
        base_pkgs.as_deref(),
        snapshot.as_ref().unwrap_or(&Snapshot::default()),
        &allow,
        meta.as_ref(),
    );
    Ok(Some(VetData {
        base: base.map(str::to_owned),
        advisories_checked: snapshot.is_some(),
        next_command: snapshot.is_none().then(|| REFRESH_COMMAND.to_owned()),
        report,
        recorded: None,
    }))
}

// frob:ticket 01MA5YTQZEBNDMWWPB52CKJ3GH
/// Record that vetting ran: write [`RAN_MARKER`] when it is missing; `None` when nothing was written.
///
/// The marker is what answers `ADOPT003` (otherwise `frob next` would offer `grimble vet` again
/// forever when no advisory snapshot exists). It changes nothing `vet` or `check` decide.
///
/// # Errors
/// [`CliError`] when the file cannot be written.
pub fn record_request(root: &Path, dry_run: bool) -> Result<Option<String>, CliError> {
    let path = root.join(RAN_MARKER);
    if dry_run || path.is_file() {
        return Ok(None);
    }
    let fail =
        |e: std::io::Error| CliError::internal(format!("cannot write {}: {e}", Shown::of(&path)));
    gob_fs::ensure_parent(&path).map_err(fail)?;
    std::fs::write(&path, RAN_TEXT).map_err(fail)?;
    tracing::info!(path = %Shown::of(&path), "vetting recorded");
    Ok(Some(RAN_MARKER.to_owned()))
}

impl Command for Vet {
    type Data = VetData;

    fn configure(cmd: gob_cli::clap::Command) -> gob_cli::clap::Command {
        gob_cli::augment::<VetArgs>(cmd)
    }

    fn from_matches(m: &ArgMatches) -> Result<Self, CliError> {
        let a = gob_cli::parse::<VetArgs>(m)?;
        Ok(Self {
            base: a.base,
            advisory_db: a.advisory_db,
        })
    }

    // frob:ticket 01MA5YTQZEBNDMWWPB52CKJ3GH
    fn run(&self, ctx: &Context) -> Outcome<VetData> {
        let root = locate_root(&ctx.cwd);
        let mut data = run_vet(&root, self.base.as_deref(), self.advisory_db.as_deref())?
            .ok_or_else(|| CliError::Usage(format!("no {LOCKFILE} at {}", Shown::of(&root))))?;
        data.recorded = record_request(&root, ctx.dry_run)?;
        let errors = data.report.errors();
        if errors > 0 {
            let message = format!("{errors} vetting error(s): {}", summary(&data.report));
            let value = serde_json::to_value(&data).map_err(CliError::internal)?;
            return Err(CliError::Gate {
                message,
                data: value,
                warnings: Vec::new(),
            });
        }
        let mut rows: Vec<String> = data
            .report
            .findings
            .iter()
            .map(|f| f.message.clone())
            .collect();
        rows.extend(data.recorded.iter().map(|p| format!("recorded: {p}")));
        rows.extend(
            data.next_command
                .iter()
                .map(|c| format!("no advisory snapshot; advisories not checked. next: {c}")),
        );
        Ok(Payload::new(data).with_rendered(rows))
    }
}

/// The finding messages joined for a gate message.
fn summary(report: &VetReport) -> String {
    report
        .findings
        .iter()
        .map(|f| format!("{:?} {}", f.rule, f.message))
        .collect::<Vec<_>>()
        .join("; ")
}

/// Finding lines for `grimble check --base`: one warning per finding, empty without a lockfile.
pub fn check_warnings(root: &Path, base: &str) -> Vec<String> {
    match run_vet(root, Some(base), None) {
        Ok(Some(data)) => data
            .report
            .findings
            .iter()
            .map(|f| format!("vet: {}", f.message))
            .collect(),
        Ok(None) => Vec::new(),
        Err(e) => vec![format!("vet: skipped: {e}")],
    }
}
