//! `frob test fetch`: admit the manifest a CI job uploaded as a run summary of source `ci`
//! (design: `evidence-classes.md` 5.3 and EC15).
//!
//! The CI step uploads a directory holding `junit.xml` and `run.json` (the sha the run tested, its
//! workflow, job and run id). Download it with `gh run download RUN_ID -n NAME -D DIR`, then
//! `frob test fetch --commit SHA --from DIR`. Anything absent, unreadable or naming another sha
//! writes nothing and fails closed.

use frob_evidence::summary::{self, Header, Manifest, Source};
use frob_evidence::{EvidenceError, Workspace};
use gob_cli::clap::ArgMatches;
use gob_cli::{CliError, Command, Context, Outcome, Payload};
use gob_diagnostics::RemedyCommand;
use schemars::JsonSchema;
use serde::{Deserialize, Serialize};

use crate::summary_verb::{commit_and_tree, identity, read_junit, refuse, short};

/// What the CI step wrote beside the junit report.
#[derive(Debug, Clone, Deserialize)]
pub struct RunMeta {
    /// The commit the run tested.
    pub sha: String,
    /// The workflow file or name.
    #[serde(default)]
    pub workflow: String,
    /// The job name.
    #[serde(default)]
    pub job: String,
    /// The forge's run id.
    #[serde(default)]
    pub run_id: String,
}

// frob:ticket 01MAMTBSRH0XM7FZAM6A9JS95F
/// Read `run.json` from the downloaded artifact directory `dir`.
fn read_meta(cwd: &std::path::Path, dir: &str) -> Result<RunMeta, CliError> {
    let path = cwd.join(dir).join("run.json");
    let text = std::fs::read_to_string(&path).map_err(|e| {
        refuse(
            "E-TESTS-FETCH-MISSING",
            format!("E-TESTS-FETCH-MISSING: no readable run.json in `{dir}`: {e}"),
            "download the CI artifact first: gh run download RUN_ID -n nextest-manifest-ubuntu-latest -D DIR; then frob test fetch --commit SHA --from DIR".to_owned(),
        )
    })?;
    serde_json::from_str(&text).map_err(|e| {
        refuse(
            "E-TESTS-FETCH-MISSING",
            format!("E-TESTS-FETCH-MISSING: `{dir}/run.json` is not a run description: {e}"),
            "download the artifact again; it is written by the CI step `Upload the test manifest`"
                .to_owned(),
        )
    })
}

// frob:ticket 01MAMTBSRH0XM7FZAM6A9JS95F
/// Refuse unless the run described by `meta` tested `commit`.
fn check_sha(meta: &RunMeta, commit: &str, dir: &str) -> Result<(), CliError> {
    if meta.sha == commit {
        return Ok(());
    }
    Err(refuse(
        "E-TESTS-FETCH-SHA",
        format!(
            "E-TESTS-FETCH-SHA: the run in `{dir}` tested {}, not {}",
            short(&meta.sha),
            short(commit)
        ),
        format!(
            "download the artifact of a run whose head sha is {}: gh run list --commit {commit}",
            short(commit)
        ),
    ))
}

/// Output of `frob test fetch`.
#[derive(Debug, Clone, Serialize, JsonSchema)]
pub struct FetchData {
    /// The commit the CI run tested.
    pub commit: String,
    /// The forge's run id, when the artifact named it.
    pub run_id: String,
    /// The stored header (source `ci`).
    pub summary: Header,
}

/// Admit the test manifest a CI job uploaded for a commit, as a run summary of source `ci`.
///
/// Fails closed: a missing artifact, an empty report or a run of another sha writes nothing.
#[derive(Debug, Clone, gob_cli::Command)]
#[command(
    verb = "test fetch",
    next = "test show",
    topic = "tickets",
    example = "test fetch --commit HEAD --from ci-artifact",
    product = "frob",
    exits(ok, negative, refused, usage, internal)
)]
pub struct FetchVerb {
    commit: String,
    from: String,
    suite: String,
}

/// The flags of `test fetch`, declared once.
#[derive(Debug, Clone, clap::Args)]
#[command(about = None, long_about = None)]
struct FetchArgs {
    #[arg(
        long,
        value_name = "SHA",
        help = "The commit the CI run must have tested"
    )]
    commit: String,
    #[arg(
        long,
        value_name = "DIR",
        help = "The downloaded artifact directory (gh run download RUN_ID -n NAME -D DIR) holding junit.xml and run.json"
    )]
    from: String,
    #[arg(
        long,
        value_name = "NAME",
        default_value = "nextest",
        help = "The suite name of the summary"
    )]
    suite: String,
}

impl Command for FetchVerb {
    type Data = FetchData;

    fn configure(cmd: gob_cli::clap::Command) -> gob_cli::clap::Command {
        gob_cli::augment::<FetchArgs>(cmd)
    }

    fn from_matches(m: &ArgMatches) -> Result<Self, CliError> {
        let FetchArgs {
            commit,
            from,
            suite,
        } = gob_cli::parse::<FetchArgs>(m)?;
        Ok(Self {
            commit,
            from,
            suite,
        })
    }

    // frob:ticket 01MAMTBSRH0XM7FZAM6A9JS95F
    fn run(&self, ctx: &Context) -> Outcome<FetchData> {
        let ws = Workspace::open(&ctx.cwd, ctx.clock.clone()).map_err(EvidenceError::into_cli)?;
        let at = commit_and_tree(ws.ledger.repo(), &self.commit)?;
        let meta = read_meta(&ctx.cwd, &self.from)?;
        check_sha(&meta, &at.0, &self.from)?;
        let xml = read_junit(&ctx.cwd, &format!("{}/junit.xml", self.from))?;
        let manifest = Manifest::from_junit(&xml);
        if manifest.is_empty() {
            return Err(refuse(
                "E-TESTS-JUNIT",
                format!(
                    "E-TESTS-JUNIT: `{}/junit.xml` holds no `<testcase>`",
                    self.from
                ),
                "the run produced no test report; fetch another run".to_owned(),
            ));
        }
        let mut id = identity(&ws, at, self.suite.clone(), "unknown".to_owned(), false);
        id.source = Source::Ci;
        let header = summary::write(&ws.store, &id, &manifest).map_err(EvidenceError::into_cli)?;
        let next = RemedyCommand::new("frob", "test show").flag("commit", short(&header.commit));
        Ok(Payload::new(FetchData {
            commit: header.commit.clone(),
            run_id: meta.run_id,
            summary: header,
        })
        .with_next(next))
    }
}
