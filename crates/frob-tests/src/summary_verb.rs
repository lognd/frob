//! Run summaries on the command line: `frob test record`, `frob test show`, and the summary
//! `frob test run` writes after every run (design: `evidence-classes.md` section 5; the manifest
//! and its store are `frob_evidence::summary`).

use frob_evidence::summary::{self, Header, Identity, Loaded, Manifest, Source};
use frob_evidence::{EvidenceError, Workspace, events};
use gob_cli::clap::ArgMatches;
use gob_cli::{CliError, Command, Context, Outcome, Payload};
use gob_diagnostics::RemedyCommand;
use schemars::JsonSchema;
use serde::Serialize;

use crate::run::RunReport;

/// The most failing and flaky test names `frob test show` lists per summary unless `--limit` says otherwise.
const SHOWN: usize = 20;

/// The largest junit report `frob test record` reads.
const MAX_JUNIT_BYTES: u64 = 64 * 1024 * 1024;

pub(crate) fn refuse(code: &'static str, message: String, remedy: String) -> CliError {
    EvidenceError::Summary {
        code,
        message,
        remedy,
    }
    .into_cli()
}

// frob:ticket 01MAMTBMZ7ATAJJD0T98KCBY15
/// The full commit and tree of `rev` in `repo`.
pub(crate) fn commit_and_tree(
    repo: &gob_git::Repo,
    rev: &str,
) -> Result<(String, String), CliError> {
    let commit = repo.rev_parse(&format!("{rev}^{{commit}}")).map_err(|e| {
        refuse(
            "E-TESTS-SUMMARY-COMMIT",
            format!("E-TESTS-SUMMARY-COMMIT: `{rev}` is not a commit here: {e}"),
            "name a commit of this repository: frob test record --junit PATH --commit <sha>"
                .to_owned(),
        )
    })?;
    let tree = repo
        .rev_parse(&format!("{commit}^{{tree}}"))
        .map_err(EvidenceError::from)
        .map_err(EvidenceError::into_cli)?;
    Ok((commit.to_string(), tree.to_string()))
}

/// True when a tracked file differs from `HEAD`.
fn tracked_changes(repo: &gob_git::Repo) -> bool {
    repo.status(&gob_git::StatusOptions {
        include_untracked: false,
    })
    .map_or(true, |s| !s.is_empty())
}

// frob:ticket 01MAMTBMZ7ATAJJD0T98KCBY15
/// The identity of a summary of the tests that ran at `commit`.
pub(crate) fn identity(
    ws: &Workspace,
    (commit, tree): (String, String),
    suite: String,
    toolchain: String,
    partial: bool,
) -> Identity {
    Identity {
        commit,
        tree,
        suite,
        platform: summary::platform(),
        toolchain,
        source: Source::Local,
        partial,
        recorded_at: ws.ledger.clock().now().to_string(),
    }
}

// frob:ticket 01MAMTBMZ7ATAJJD0T98KCBY15
// frob:ticket 01MB6VTA2NPB3Z0YPZ4772XKXX
/// Write the summary of a finished `frob test run`: every executed test with its outcome, at `HEAD`.
///
/// Returns the header, or the reason none was written (a dirty tree would make the manifest claim a
/// commit it was not measured on; a `https://` store cannot hold it). The run itself never fails
/// because of it.
///
/// # Errors
///
/// The reason no summary was written, as text.
pub fn write_run_summary(ws: &Workspace, report: &RunReport, all: bool) -> Result<Header, String> {
    let at = clean_head(ws.ledger.repo())?;
    let (manifest, suite) = (captured_manifest(report), suite_name(report));
    let id = identity(ws, at, suite, "unknown".to_owned(), !all);
    summary::write(&ws.store, &id, &manifest).map_err(|e| format!("no run summary written: {e}"))
}

// frob:ticket 01MB6VTA2NPB3Z0YPZ4772XKXX
/// The commit and tree of `HEAD`, or why a run summary cannot claim it (tracked files differ).
fn clean_head(repo: &gob_git::Repo) -> Result<(String, String), String> {
    if tracked_changes(repo) {
        return Err(
            "no run summary written: tracked files differ from HEAD, so a manifest would claim a commit it was not measured on; commit the change and run `frob test run` again"
                .to_owned(),
        );
    }
    commit_and_tree(repo, "HEAD").map_err(|e| format!("no run summary written: {e}"))
}

// frob:ticket 01MB6VTA2NPB3Z0YPZ4772XKXX
/// The manifest of every capture in `report`.
fn captured_manifest(report: &RunReport) -> Manifest {
    let mut manifest = Manifest::default();
    for one in &report.runs {
        manifest.add_capture(&one.capture);
    }
    manifest
}

// frob:ticket 01MB6VTA2NPB3Z0YPZ4772XKXX
/// The `+`-joined, sorted names of the providers that ran.
fn suite_name(report: &RunReport) -> String {
    let mut suite: Vec<&str> = report.runs.iter().map(|r| r.provider().as_str()).collect();
    suite.sort_unstable();
    suite.dedup();
    suite.join("+")
}

/// The line that says where a run summary went, for the end of a `frob test run` message.
#[must_use]
pub fn written_note(header: &Header) -> String {
    format!(
        "run summary {} ({} tests, source {}) at {}; see it with `frob test show --commit {}`",
        short(&header.digest),
        header.counts.total(),
        header.source.as_str(),
        short(&header.commit),
        short(&header.commit)
    )
}

pub(crate) fn short(text: &str) -> String {
    text.chars().take(12).collect()
}

/// Output of `frob test record`.
#[derive(Debug, Clone, Serialize, JsonSchema)]
pub struct RecordData {
    /// True when nothing was written.
    pub dry_run: bool,
    /// The commit the report is recorded at.
    pub commit: String,
    /// The manifest's blake3 hex.
    pub digest: String,
    /// How many tests had each outcome.
    pub counts: summary::Counts,
    /// The stored header; absent on a dry run.
    pub summary: Option<Header>,
}

/// Turn a junit report into the run summary of a commit.
///
/// The summary is written with source `local`: your own process vouches for it. Use `--partial` for a report of a selected run.
#[derive(Debug, Clone, gob_cli::Command)]
#[command(
    verb = "test record",
    next = "test show",
    topic = "tickets",
    example = "test record --junit target/nextest/ci/junit.xml",
    product = "frob",
    dry_run,
    exits(ok, negative, refused, usage, internal)
)]
pub struct RecordVerb {
    junit: String,
    commit: Option<String>,
    suite: String,
    toolchain: String,
    partial: bool,
}

/// The flags of `test record`, declared once.
#[derive(Debug, Clone, clap::Args)]
#[command(about = None, long_about = None)]
struct RecordArgs {
    #[arg(
        long,
        value_name = "PATH",
        help = "The junit XML report to record (pytest --junitxml, nextest's junit.xml, vitest or jest-junit, dotnet)"
    )]
    junit: String,
    #[arg(
        long,
        value_name = "SHA",
        help = "The commit the report was measured on (default HEAD, which must have no uncommitted tracked changes)"
    )]
    commit: Option<String>,
    #[arg(
        long,
        value_name = "NAME",
        default_value = "junit",
        help = "The name of the suite the report covers (part of the summary's identity)"
    )]
    suite: String,
    #[arg(
        long,
        value_name = "TEXT",
        default_value = "unknown",
        help = "The toolchain that ran it, free text (rustc 1.90.0, python 3.12)"
    )]
    toolchain: String,
    #[arg(
        long,
        help = "The report is of a selected run, not the whole suite: a later partial report for the same commit is added to it"
    )]
    partial: bool,
}

impl Command for RecordVerb {
    type Data = RecordData;

    fn configure(cmd: gob_cli::clap::Command) -> gob_cli::clap::Command {
        gob_cli::augment::<RecordArgs>(cmd)
    }

    fn from_matches(m: &ArgMatches) -> Result<Self, CliError> {
        let RecordArgs {
            junit,
            commit,
            suite,
            toolchain,
            partial,
        } = gob_cli::parse::<RecordArgs>(m)?;
        Ok(Self {
            junit,
            commit,
            suite,
            toolchain,
            partial,
        })
    }

    // frob:ticket 01MAMTBMZ7ATAJJD0T98KCBY15
    fn run(&self, ctx: &Context) -> Outcome<RecordData> {
        let ws = Workspace::open(&ctx.cwd, ctx.clock.clone()).map_err(EvidenceError::into_cli)?;
        let repo = ws.ledger.repo();
        let xml = read_junit(&ctx.cwd, &self.junit)?;
        let manifest = Manifest::from_junit(&xml);
        if manifest.is_empty() {
            return Err(refuse(
                "E-TESTS-JUNIT",
                format!(
                    "E-TESTS-JUNIT: `{}` holds no `<testcase>`, so there is no test to record",
                    self.junit
                ),
                "write a junit report and pass it: pytest --junitxml=PATH -o junit_family=xunit1, cargo nextest run --profile ci (junit.xml under target/nextest/ci), vitest run --reporter=junit; then frob test record --junit PATH"
                    .to_owned(),
            ));
        }
        if self.commit.is_none() && tracked_changes(repo) {
            return Err(refuse(
                "E-TESTS-SUMMARY-DIRTY",
                "E-TESTS-SUMMARY-DIRTY: tracked files differ from HEAD, so the report cannot be recorded at HEAD"
                    .to_owned(),
                "commit the change and rerun, or name the commit the report was measured on: frob test record --junit PATH --commit <sha>"
                    .to_owned(),
            ));
        }
        let at = commit_and_tree(repo, self.commit.as_deref().unwrap_or("HEAD"))?;
        let counts = manifest.counts();
        let digest = manifest.digest();
        let commit = at.0.clone();
        if ctx.dry_run {
            return Ok(Payload::new(RecordData {
                dry_run: true,
                commit,
                digest,
                counts,
                summary: None,
            }));
        }
        let id = identity(
            &ws,
            at,
            self.suite.clone(),
            self.toolchain.clone(),
            self.partial,
        );
        let header = summary::write(&ws.store, &id, &manifest).map_err(EvidenceError::into_cli)?;
        let next = RemedyCommand::new("frob", "test show").flag("commit", short(&header.commit));
        Ok(Payload::new(RecordData {
            dry_run: false,
            commit: header.commit.clone(),
            digest: header.digest.clone(),
            counts: header.counts,
            summary: Some(header),
        })
        .with_next(next))
    }
}

/// The text of the junit report at `path` (relative to the working directory).
pub(crate) fn read_junit(cwd: &std::path::Path, path: &str) -> Result<String, CliError> {
    let full = cwd.join(path);
    let meta = std::fs::metadata(&full).map_err(|e| {
        refuse(
            "E-TESTS-JUNIT",
            format!("E-TESTS-JUNIT: cannot read `{path}`: {e}"),
            "give the path of a junit XML report that exists: frob test record --junit PATH"
                .to_owned(),
        )
    })?;
    if meta.len() > MAX_JUNIT_BYTES {
        return Err(refuse(
            "E-TESTS-JUNIT",
            format!("E-TESTS-JUNIT: `{path}` is larger than {MAX_JUNIT_BYTES} bytes"),
            "record the report of one suite at a time: frob test record --junit PATH --suite NAME"
                .to_owned(),
        ));
    }
    std::fs::read_to_string(&full).map_err(|e| {
        refuse(
            "E-TESTS-JUNIT",
            format!("E-TESTS-JUNIT: cannot read `{path}`: {e}"),
            "give the path of a UTF-8 junit XML report: frob test record --junit PATH".to_owned(),
        )
    })
}

/// A test with a measured record bound to a summary's commit.
#[derive(Debug, Clone, Serialize, JsonSchema)]
pub struct BoundTicket {
    /// The ticket's handle with `~`.
    pub ticket: String,
    /// The evidence event.
    pub event: String,
    /// The record's provider.
    pub provider: String,
    /// The record's reference (the test filter).
    pub reference: String,
}

/// One stored summary as `frob test show` prints it.
#[derive(Debug, Clone, Serialize, JsonSchema)]
pub struct ShownSummary {
    /// The header.
    pub header: Header,
    /// Why the manifest cannot be read (missing or altered blob): the summary is Unmeasured, not failed.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub unmeasured: Option<String>,
    /// Tests that failed (up to `--limit`).
    pub failed: Vec<String>,
    /// Tests that passed on a retry (up to `--limit`).
    pub flaky: Vec<String>,
    /// How many failed or flaky tests are not listed.
    pub more: usize,
}

/// Output of `frob test show`.
#[derive(Debug, Clone, Serialize, JsonSchema)]
pub struct ShowData {
    /// The commit shown (full).
    pub commit: String,
    /// Every summary stored for it, oldest first.
    pub summaries: Vec<ShownSummary>,
    /// Tickets with a measured test record whose head is this commit.
    pub bound: Vec<BoundTicket>,
}

/// Print the run summaries stored for a commit and the tickets with test evidence measured at it.
#[derive(Debug, Clone, gob_cli::Command)]
#[command(
    verb = "test show",
    next = "land <ticket>",
    topic = "tickets",
    example = "test show --commit HEAD",
    product = "frob",
    exits(ok, negative, refused, usage, internal)
)]
pub struct ShowVerb {
    commit: Option<String>,
    limit: usize,
}

/// The flags of `test show`, declared once.
#[derive(Debug, Clone, clap::Args)]
#[command(about = None, long_about = None)]
struct ShowArgs {
    #[arg(long, value_name = "REV", help = "The commit to show (default HEAD)")]
    commit: Option<String>,
    #[arg(
        long,
        value_name = "N",
        default_value_t = SHOWN,
        help = "List at most N failing and flaky tests per summary"
    )]
    limit: usize,
}

impl Command for ShowVerb {
    type Data = ShowData;

    fn configure(cmd: gob_cli::clap::Command) -> gob_cli::clap::Command {
        gob_cli::augment::<ShowArgs>(cmd)
    }

    fn from_matches(m: &ArgMatches) -> Result<Self, CliError> {
        let ShowArgs { commit, limit } = gob_cli::parse::<ShowArgs>(m)?;
        Ok(Self { commit, limit })
    }

    // frob:ticket 01MAMTBMZ7ATAJJD0T98KCBY15
    fn run(&self, ctx: &Context) -> Outcome<ShowData> {
        let ws = Workspace::open(&ctx.cwd, ctx.clock.clone()).map_err(EvidenceError::into_cli)?;
        let rev = self.commit.as_deref().unwrap_or("HEAD");
        let (commit, _) = commit_and_tree(ws.ledger.repo(), rev)?;
        let headers = summary::find(&ws.store, &commit);
        if headers.is_empty() {
            return Err(refuse(
                "E-EVIDENCE-SUMMARY-MISSING",
                format!(
                    "E-EVIDENCE-SUMMARY-MISSING: no run summary is stored for {}",
                    short(&commit)
                ),
                format!(
                    "write one at that commit: frob test run --all (the whole suite), or frob test record --junit PATH --commit {}",
                    short(&commit)
                ),
            ));
        }
        let summaries = headers
            .into_iter()
            .map(|h| shown(&ws, h, self.limit))
            .collect();
        let bound = bound_tickets(&ws, &commit);
        Ok(Payload::new(ShowData {
            commit,
            summaries,
            bound,
        }))
    }
}

/// `header` with the tests of its manifest that need a look.
fn shown(ws: &Workspace, header: Header, limit: usize) -> ShownSummary {
    let (unmeasured, failed, flaky) = match summary::load(&ws.store, &header) {
        Loaded::Manifest(m) => {
            let pick = |want: summary::Outcome| -> Vec<String> {
                m.iter()
                    .filter(|(_, o)| *o == want)
                    .map(|(id, _)| id.to_owned())
                    .collect()
            };
            (
                None,
                pick(summary::Outcome::Fail),
                pick(summary::Outcome::Flaky),
            )
        }
        Loaded::Unmeasured(reason) => (Some(reason), Vec::new(), Vec::new()),
    };
    let more = failed.len().saturating_sub(limit) + flaky.len().saturating_sub(limit);
    ShownSummary {
        header,
        unmeasured,
        failed: failed.into_iter().take(limit).collect(),
        flaky: flaky.into_iter().take(limit).collect(),
        more,
    }
}

// frob:ticket 01MAMTBMZ7ATAJJD0T98KCBY15
/// The tickets that have a measured test-runner record whose head is `commit`.
fn bound_tickets(ws: &Workspace, commit: &str) -> Vec<BoundTicket> {
    let Ok(all) = ws.ledger.list(&frob_ledger::index::ListFilter::default()) else {
        return Vec::new();
    };
    let mut out = Vec::new();
    for s in all {
        let Ok(stored) = events::list(&ws.ledger, s.id) else {
            continue;
        };
        for e in stored {
            let r = &e.record;
            let measured = r.status == frob_evidence::Status::Measured;
            // frob:ticket 01MAMTBNNEKD7BRJSB81G4J6DE
            // A `--from-summary` record names its summary in a `[summary]` block: it is bound by that commit even when
            // its test names live in a digest-addressed blob.
            let by_block = r.summary.as_ref().is_some_and(|b| b.at.commit == commit);
            if measured
                && (by_block || (r.head.as_deref() == Some(commit) && r.tests_executed() > 0))
            {
                out.push(BoundTicket {
                    ticket: s.handle.clone(),
                    event: e.event.clone(),
                    provider: r.provider.as_str().to_owned(),
                    reference: r.reference.clone(),
                });
            }
        }
    }
    out
}
