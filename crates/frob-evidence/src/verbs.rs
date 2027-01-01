//! The `ticket evidence add`, `list`, `fetch` and `waive` verbs.

use frob_ledger::TicketId;
use gob_cli::clap::{ArgAction, ArgMatches, builder::PossibleValuesParser};
use gob_cli::{CliError, Command, Context, Outcome, Payload};
use schemars::JsonSchema;
use serde::Serialize;

use crate::attestation::{self, Presence, Request};
use crate::error::EvidenceError;
use crate::events::{self, StoredEvidence};
use crate::provider;
use crate::record::{CoverageStatus, EvidenceRecord, Provider, Status};
use crate::reuse;
use crate::store::Fetched;
use crate::workspace::Workspace;

fn cli(e: impl Into<EvidenceError>) -> CliError {
    e.into().into_cli()
}

fn resolve(ws: &Workspace, input: &str) -> Result<TicketId, CliError> {
    ws.ledger.resolve(input).map_err(cli)
}

/// Output of `ticket evidence add`.
#[derive(Debug, Clone, Serialize, JsonSchema)]
pub struct AddData {
    /// Full ULID of the ticket.
    pub id: TicketId,
    /// Its handle with `~`.
    pub handle: String,
    /// The new event's id.
    pub event: String,
    /// The ledger commit holding it.
    pub commit: String,
    /// The record that was written.
    pub record: EvidenceRecord,
}

/// The `add` action: capture evidence with a provider and append it to a ticket.
#[derive(Debug, Clone)]
struct EvidenceAdd {
    ticket: String,
    args: CaptureArgs,
    /// `--accepts-all`: offer the evidence for every criterion the ticket has.
    accepts_all: bool,
    // frob:ticket 01MAMTBJ8H9FENRB8E0AP6H2TT
    /// `--review`, `--reviewer`, `--verdict`: a reviewer agent attests.
    review: ReviewFlags,
    // frob:ticket 01MAMTBNNEKD7BRJSB81G4J6DE
    /// `--from-summary [OID]`: bind the tests from a stored run summary instead of running them (`Some("")` takes the newest that holds the work).
    from_summary: Option<String>,
    // frob:ticket 01MAMTBQ1PC6MBZYSX7N3R3DHS
    /// `--regression-test ID`: the record names this test as the ticket's regression test.
    regression_test: Option<String>,
    // frob:ticket 01MAMTBS2DWCGD9Y81QJD9KGJA
    /// `--defer`: write the record unmeasured; the merge train runs the tests once and resolves it.
    defer: bool,
}

// frob:ticket 01MAMTBJ8H9FENRB8E0AP6H2TT
/// The reviewer-agent flags of `ticket evidence add`.
#[derive(Debug, Clone, Default)]
struct ReviewFlags {
    on: bool,
    reviewer: Option<String>,
    verdict: Option<std::path::PathBuf>,
}

impl EvidenceAdd {
    // frob:ticket 01M9GB7B3HWS0A4KYVA6XFR1MB
    fn run(&self, ctx: &Context) -> Result<Payload<AddData>, CliError> {
        let ws = Workspace::open(&ctx.cwd, ctx.clock.clone()).map_err(EvidenceError::into_cli)?;
        frob_lease::heartbeat(&ctx.cwd, ctx.clock.clone());
        let id = resolve(&ws, &self.ticket)?;
        let view = ws.ledger.show(id).map_err(cli)?;
        let criteria = view.ticket.front.acceptance.len();
        let mut args = self.args.clone();
        if self.accepts_all {
            if criteria == 0 {
                return Err(cli(EvidenceError::BadAccepts(format!(
                    "--accepts-all but {} has no acceptance criteria; add some with `frob ticket update {} --add-acceptance TEXT`",
                    view.summary.handle, view.summary.handle
                ))));
            }
            args.accepts = (1..=criteria).collect();
        }
        if let Some(bad) = args.accepts.iter().find(|n| **n == 0 || **n > criteria) {
            return Err(cli(EvidenceError::BadAccepts(format!(
                "--accepts {bad} but {} has {criteria} acceptance criteria (1-based)",
                view.summary.handle
            ))));
        }
        let (mut record, reused) = if self.review.on {
            (self.reviewed(&ws, id, &view, &args).map_err(cli)?, false)
        } else if self.defer {
            // frob:ticket 01MAMTBS2DWCGD9Y81QJD9KGJA
            let handle = &view.summary.handle;
            let record = crate::commit::defer::deferred_record(
                &ws,
                handle,
                args.provider,
                &args.reference,
                &args.accepts,
            );
            (record.map_err(cli)?, false)
        } else if let Some(from) = &self.from_summary {
            // frob:ticket 01MAMTBNNEKD7BRJSB81G4J6DE
            let record = Self::bound_from_summary(&ws, id, &view.summary.handle, &args, from);
            (record.map_err(cli)?, false)
        } else if args.provider == Provider::Commit {
            // frob:ticket 01MAMTBGK3DYJY0179CC5P70VP
            let handle = &view.summary.handle;
            let record = crate::commit::record(&ws, id, handle, &args.reference, &args.accepts);
            (record.map_err(cli)?, false)
        } else {
            args.capture_noting(&ws, &Presence::detect()).map_err(cli)?
        };
        // frob:ticket 01M6BYM60R2RRMEKJ5ZVJ5RP7R
        crate::design::stamp(&ws, id, &mut record);
        // frob:ticket 01MAMTBM969N4SD4CW62M8SCPG
        tie_check(&ws, id, &view.summary.handle, &record).map_err(cli)?;

        // frob:ticket 01MAMTBQ1PC6MBZYSX7N3R3DHS
        if let Some(test) = &self.regression_test {
            crate::commit::regression::check_added(
                &ws.ledger,
                &ws.store,
                id,
                &view.summary.handle,
                &record,
                test,
            )
            .map_err(cli)?;
            record.regression = Some(crate::record::RegressionBlock {
                test: test.clone(),
                tier: crate::record::RegressionTier::Added,
                patch: None,
                before: None,
            });
        }
        let appended = events::append(&ws.ledger, id, &record).map_err(cli)?;
        let payload = Payload::new(AddData {
            id,
            handle: view.summary.handle,
            event: appended.event.to_string(),
            commit: appended.commit.to_string(),
            record: record.clone(),
        });
        Ok(with_reuse_note(
            with_record_warnings(payload, &record),
            reused,
        ))
    }
}

/// The most tests one criterion may bind: the project's setting, else 50.
// frob:ticket 01MB6RH3F58HZZECPKMS30YMZY
fn max_tests_per_criterion(ws: &Workspace) -> usize {
    match frob_pm::PmConfig::load(&ws.root) {
        Ok(pm) => crate::done::max_tests_per_criterion(&ws.root, &ws.ledger.config().ref_name, &pm),
        Err(_) => 50,
    }
}

// frob:ticket 01MAMTBM969N4SD4CW62M8SCPG
// frob:ticket 01MB6RH3F58HZZECPKMS30YMZY
/// M2 to M4 at add: refuse a `measured` record offered for criteria when it is unrelated to the ticket's change or its head is stale.
pub(crate) fn tie_check(
    ws: &Workspace,
    id: TicketId,
    handle: &str,
    record: &EvidenceRecord,
) -> crate::error::Result<()> {
    if record.accepts.is_empty() {
        return Ok(());
    }
    let max = max_tests_per_criterion(ws);
    let subject = crate::commit::tie::Subject {
        handle,
        record,
        criteria: &record.accepts,
        max_tests: max,
    };
    crate::commit::tie::judge(
        &ws.ledger,
        &ws.store,
        id,
        &subject,
        &crate::commit::tie::NoGraph,
    )
}

impl EvidenceAdd {
    // frob:ticket 01MAMTBNNEKD7BRJSB81G4J6DE
    /// The `measured` record of the selected tests of a stored run summary (checks S1, S2, S4, S5; the tie check follows).
    fn bound_from_summary(
        ws: &Workspace,
        id: TicketId,
        handle: &str,
        args: &CaptureArgs,
        from: &str,
    ) -> crate::error::Result<EvidenceRecord> {
        let base = ws.ledger.config().ref_name.clone();
        let (max_tests, sources) = match frob_pm::PmConfig::load(&ws.root) {
            Ok(pm) => (
                crate::done::max_tests_per_criterion(&ws.root, &base, &pm),
                crate::done::summary_sources(&ws.root, &base, &pm),
            ),
            Err(_) => (
                50,
                vec!["local".to_owned(), "train".to_owned(), "ci".to_owned()],
            ),
        };
        let req = crate::commit::SummaryRequest {
            provider: args.provider,
            filter: &args.reference,
            accepts: &args.accepts,
            from: Some(from),
            max_tests,
            sources: &sources,
        };
        crate::commit::summary_record(ws, id, handle, &req, &crate::commit::tie::NoGraph)
    }

    // frob:ticket 01MAMTBJ8H9FENRB8E0AP6H2TT
    /// The attestation of the reviewer agent: `--review` is for `--provider attestation` alone.
    fn reviewed(
        &self,
        ws: &Workspace,
        id: TicketId,
        view: &frob_ledger::ops::TicketView,
        args: &CaptureArgs,
    ) -> crate::error::Result<EvidenceRecord> {
        if args.provider != Provider::Attestation {
            return Err(EvidenceError::BadProvider(
                "--review belongs to --provider attestation".to_owned(),
            ));
        }
        let request = Request {
            statement: args.statement.clone().unwrap_or_default(),
            facts: args.facts.clone(),
            accepts: args.accepts.clone(),
        };
        let criteria: Vec<String> = view
            .ticket
            .front
            .acceptance
            .iter()
            .map(|a| a.text.clone())
            .collect();
        let mut record = crate::review::attest_by_review(
            ws,
            id,
            &crate::review::Ask {
                handle: &view.summary.handle,
                criteria: &criteria,
                request: &request,
                reviewer: self.review.reviewer.as_deref(),
                verdict_file: self.review.verdict.as_deref(),
            },
        )?;
        record.head = crate::guard::head_of(ws.ledger.repo());
        Ok(record)
    }
}

// frob:ticket 01MA66P27SS4Q1GWMRS9HBWCYH
/// Tell the caller when the record is a shared run at this tree rather than a fresh measurement, and how to force one.
fn with_reuse_note(payload: Payload<AddData>, reused: bool) -> Payload<AddData> {
    if !reused {
        return payload;
    }
    payload.with_warning(
        "reused a passing run of this provider and ref at the same commit tree (no tests ran); add --fresh to measure again",
    )
}

/// A ref matching more tests than this draws a warning from `evidence add`.
pub const WIDE_REF_TESTS: u64 = 50;

/// Attach the warnings a non-binding `record` deserves, for any evidence target.
pub fn with_record_warnings<T>(mut payload: Payload<T>, record: &EvidenceRecord) -> Payload<T> {
    if record.passed == Some(false) {
        payload = payload.with_warning(
            "the measured process failed; this record does not satisfy the close guard",
        );
    }
    if let Some(label) = record.attestation_label() {
        payload = payload.with_warning(format!(
            "this is an attestation, not a tool measurement: {label}"
        ));
    }
    // frob:ticket 01M4NZCSJWT2XSEZQBVPNMA6HM
    if record.tests_executed() > WIDE_REF_TESTS {
        payload = payload.with_warning(format!(
            "this ref matched {} tests (more than {WIDE_REF_TESTS}); bind the criterion to an exact test name, e.g. -E 'test(=EXACT_TEST_NAME)'",
            record.tests_executed()
        ));
    }
    // frob:ticket 01MAMTBNNEKD7BRJSB81G4J6DE
    if let Some(block) = record.summary.as_ref().filter(|b| !b.flaky.is_empty()) {
        payload = payload.with_warning(format!(
            "{} selected test(s) are flaky in the run summary ({}); they bound, but rerun them green with `frob test run` before relying on this record",
            block.flaky.len(),
            block.flaky.join(", ")
        ));
    }
    // frob:ticket 01MAMTBS2DWCGD9Y81QJD9KGJA
    if record.deferred {
        payload = payload.with_warning(
            "deferred: no test ran and this record binds nothing yet; `frob land <ticket> --train` admits the ticket and resolves this record against the train's stored run summary of the candidate (a named test that failed or did not run sends the ticket back, E-LAND-CHECK-RED; with no stored run the ticket is evicted, never landed). A close outside the train refuses until a measured record exists",
        );
    } else if record.status == Status::Unmeasured {
        payload = payload.with_warning("the measurement could not be taken (timeout or signal)");
    }
    // frob:ticket 01M5XD3T31J311PC2KD9Q1N24Q
    if let Some(cov) = &record.coverage {
        let why = cov.reason.as_deref().unwrap_or("no reason given");
        match cov.status {
            CoverageStatus::Measured => {}
            CoverageStatus::NotRun => {
                payload =
                    payload.with_warning(format!("coverage not run for {}: {why}", cov.language));
            }
            CoverageStatus::MissingReport => {
                payload = payload.with_warning(format!(
                    "coverage report missing for {}: {why}; COV004 will flag it",
                    cov.language
                ));
            }
        }
    }
    payload
}

/// One row of `ticket evidence list`.
#[derive(Debug, Clone, Serialize, JsonSchema)]
pub struct Listed {
    /// 1-based position, the argument of `fetch`.
    pub index: usize,
    /// The status after checking the blob is still there.
    pub effective_status: Status,
    /// `[attested by X: "statement"]` (escaped) when the record is an attestation, so it never reads as a measurement.
    pub label: Option<String>,
    /// How the record shows its criteria: `measured`, `attested` or `landed`.
    pub class: crate::record::EvidenceClass,
    /// The criteria the record is offered for, renumbered to the ticket's acceptance list now.
    pub current_accepts: Vec<usize>,
    /// The recorded criterion positions whose criteria were since removed.
    pub removed_accepts: Vec<usize>,
    /// The event and record.
    #[serde(flatten)]
    pub stored: StoredEvidence,
}

impl Listed {
    /// Row `index` for `stored` with criteria mapped through `now` (`None` = removed since recorded).
    // frob:ticket 01M4061MSKNEMGBJ7C8AWA71KG
    pub fn new(
        index: usize,
        effective_status: Status,
        stored: StoredEvidence,
        now: &[Option<usize>],
    ) -> Self {
        let current_accepts = now.iter().flatten().copied().collect();
        let removed_accepts = stored
            .record
            .accepts
            .iter()
            .zip(now)
            .filter(|(_, n)| n.is_none())
            .map(|(a, _)| *a)
            .collect();
        Self {
            index,
            effective_status,
            label: stored.record.attestation_label(),
            class: stored.record.class(),
            current_accepts,
            removed_accepts,
            stored,
        }
    }
}

/// Output of `ticket evidence list`.
#[derive(Debug, Clone, Serialize, JsonSchema)]
pub struct ListData {
    /// Number of records.
    pub count: usize,
    /// The records, oldest first.
    pub records: Vec<Listed>,
}

/// The `list` action: the evidence records of a ticket with their effective status.
#[derive(Debug, Clone)]
struct EvidenceList {
    ticket: String,
}

impl EvidenceList {
    fn run(&self, ctx: &Context) -> Result<Payload<ListData>, CliError> {
        let ws = Workspace::open(&ctx.cwd, ctx.clock.clone()).map_err(EvidenceError::into_cli)?;
        let id = resolve(&ws, &self.ticket)?;
        let mut records = Vec::new();
        for (i, stored) in events::list(&ws.ledger, id)
            .map_err(cli)?
            .into_iter()
            .enumerate()
        {
            let event: frob_ledger::EventId = stored
                .event
                .parse()
                .map_err(|e: frob_ledger::id::ParseIdError| CliError::internal(e))?;
            let now = ws
                .ledger
                .criteria_now(id, event, &stored.record.accepts)
                .map_err(|e| cli(EvidenceError::from(e)))?;
            let status = stored.record.effective_status(&ws.store);
            tracing::debug!(ticket = %id, evidence = %stored.event, ?now, "evidence criteria mapped");
            records.push(Listed::new(i + 1, status, stored, &now));
        }
        Ok(Payload::new(ListData {
            count: records.len(),
            records,
        }))
    }
}

/// Output of `ticket evidence fetch`.
#[derive(Debug, Clone, Serialize, JsonSchema)]
pub struct FetchData {
    /// 1-based index that was fetched.
    pub index: usize,
    /// Measured when the blob was retrieved and its hash verified, else Unmeasured.
    pub status: Status,
    /// The blob URI, when the transcript is not inline.
    pub uri: Option<String>,
    /// The recorded digest.
    pub digest: String,
    /// The transcript text, when there is one.
    pub content: Option<String>,
    /// Why the record is unmeasured, when it is.
    pub reason: Option<String>,
}

/// The `fetch` action: one evidence blob, hash verified, Unmeasured when it is gone.
#[derive(Debug, Clone)]
struct EvidenceFetch {
    ticket: String,
    index: usize,
}

impl EvidenceFetch {
    fn run(&self, ctx: &Context) -> Result<Payload<FetchData>, CliError> {
        let ws = Workspace::open(&ctx.cwd, ctx.clock.clone()).map_err(EvidenceError::into_cli)?;
        let id = resolve(&ws, &self.ticket)?;
        let all = events::list(&ws.ledger, id).map_err(cli)?;
        let stored = self
            .index
            .checked_sub(1)
            .and_then(|i| all.get(i))
            .ok_or_else(|| {
                cli(EvidenceError::BadIndex(format!(
                    "{} has {} evidence record(s); index {} is out of range (1-based)",
                    self.ticket,
                    all.len(),
                    self.index
                )))
            })?;
        let r = &stored.record;
        let (status, content, reason) = match (&r.inline, &r.uri) {
            (Some(text), _) => {
                if crate::record::digest_hex(text.as_bytes()) == r.digest {
                    (Status::Measured, Some(text.clone()), None)
                } else {
                    (
                        Status::Unmeasured,
                        None,
                        Some("inline text does not match its digest".to_owned()),
                    )
                }
            }
            (None, Some(uri)) => match ws.store.fetch_verified(uri, &r.digest) {
                Fetched::Found(bytes) => (
                    Status::Measured,
                    Some(String::from_utf8_lossy(&bytes).into_owned()),
                    None,
                ),
                Fetched::Unmeasured { reason, .. } => (Status::Unmeasured, None, Some(reason)),
            },
            (None, None) => (r.status, None, None),
        };
        Ok(Payload::new(FetchData {
            index: self.index,
            status,
            uri: r.uri.clone(),
            digest: r.digest.clone(),
            content,
            reason,
        }))
    }
}

/// The positional ticket handle every evidence verb takes.
#[derive(Debug, Clone, clap::Args)]
#[command(about = None, long_about = None)]
struct TicketArg {
    #[arg(
        required = true,
        value_name = "TICKET",
        help = "Full ULID, ~handle or alias of the ticket"
    )]
    ticket: String,
}

/// Help text of `--provider`, listing the measurers.
fn provider_help() -> String {
    format!(
        "Measurer: {} (attestation is a person's statement and needs a terminal and a listed attester; commit says a commit that names the ticket is on the base, class landed, and takes --commit SHA)",
        Provider::expected()
    )
}

/// The `--provider`, `--ref` and `--accepts` flags every evidence-capturing verb shares.
#[derive(Debug, Clone, clap::Args)]
#[command(about = None, long_about = None)]
pub struct CaptureFlags {
    #[arg(
        long,
        required = true,
        value_name = "PROVIDER",
        value_parser = PossibleValuesParser::new(Provider::NAMES),
        help = provider_help()
    )]
    provider: String,
    #[arg(
        long = "ref",
        value_name = "REF",
        allow_hyphen_values = true,
        help = "Nextest filter args (a package is a crate name such as `-p frob-cli`, not a directory), pytest arguments (node ids), vitest or jest arguments (test files), dotnet arguments (fully qualified test ids, an optional project path, and the flags --no-build, --no-restore and -c or --configuration <name>), unity arguments (EditMode or PlayMode, .asmdef paths and fully qualified test ids) or the command line (POSIX shell quoting, no shell run), or the file path (not for attestation)"
    )]
    reference: Option<String>,
    // frob:ticket 01MAMTBGK3DYJY0179CC5P70VP
    #[arg(
        long,
        value_name = "SHA",
        help = "Commit provider only: the commit to cite (default: the ticket's land commit, else the newest base commit that names it). It must be on the base branch or have a patch-equal base commit (cherry-pick, rebase), and name the ticket by a `Frob-Ticket:` trailer, `ticket <ULID>`, a changelog.d fragment or its land event"
    )]
    commit: Option<String>,
    #[arg(
        long,
        value_name = "TEXT",
        allow_hyphen_values = true,
        help = "Attestation only: the statement, taken whole"
    )]
    statement: Option<String>,
    #[arg(
        long = "fact",
        value_name = "FACT",
        action = ArgAction::Append,
        help = "Attestation only: an https URL, commit id or ticket handle the statement rests on (repeatable)"
    )]
    facts: Vec<String>,
    #[arg(
        long,
        value_name = "N",
        action = ArgAction::Append,
        help = "1-based acceptance criterion this evidence is offered for (repeatable)"
    )]
    accepts: Vec<usize>,
    // frob:ticket 01M5XD3T31J311PC2KD9Q1N24Q
    #[arg(
        long,
        help = "Also measure coverage with the language's coverage tool and merge it into the [coverage] report (test providers, and `command` for C and C++ via gcov, llvm-cov or lcov; see docs/guides/coverage.md)"
    )]
    coverage: bool,
    // frob:ticket 01MA66P27SS4Q1GWMRS9HBWCYH
    #[arg(
        long,
        help = "Run the tests again even when a passing run of the same provider and ref at this commit's tree is already shared (use after a flaky pass)"
    )]
    fresh: bool,
}

// frob:ticket 01MAMTBGK3DYJY0179CC5P70VP
/// The reference of a capture: `--commit` for the commit provider (`--ref` is taken as the same commit), the `--ref` value otherwise.
fn commit_reference(
    provider: Provider,
    reference: Option<String>,
    commit: Option<String>,
) -> Result<Option<String>, CliError> {
    if provider != Provider::Commit {
        return match commit {
            Some(_) => Err(CliError::Usage(
                "--commit belongs to --provider commit".to_owned(),
            )),
            None => Ok(reference),
        };
    }
    match (commit, reference) {
        (Some(c), Some(r)) if c != r => Err(CliError::Usage(
            "give the commit once: --commit SHA (--ref is the same flag for this provider)"
                .to_owned(),
        )),
        (c, r) => Ok(c.or(r)),
    }
}

/// The `--provider`, `--ref` and `--accepts` flags every evidence-capturing verb shares.
pub fn capture_args(cmd: gob_cli::clap::Command) -> gob_cli::clap::Command {
    gob_cli::augment::<CaptureFlags>(cmd)
}

/// The parsed capture flags of [`capture_args`].
#[derive(Debug, Clone)]
pub struct CaptureArgs {
    /// The measurer.
    pub provider: Provider,
    /// Nextest filter args, pytest arguments, the command line, or the file path (empty for an attestation).
    pub reference: String,
    /// 1-based criteria the evidence is offered for.
    pub accepts: Vec<usize>,
    /// The attestation statement (attestation only).
    pub statement: Option<String>,
    /// The attestation facts (attestation only).
    pub facts: Vec<String>,
    // frob:ticket 01M5XD3T31J311PC2KD9Q1N24Q
    /// Measure coverage alongside the tests (test-runner providers only).
    pub coverage: bool,
    // frob:ticket 01MA66P27SS4Q1GWMRS9HBWCYH
    /// Run again instead of reusing a shared passing run at the same tree.
    pub fresh: bool,
}

impl CaptureArgs {
    /// Read the flags of [`capture_args`] from `m`.
    ///
    /// # Errors
    ///
    /// [`CliError::Usage`] when a required flag is missing or the provider is unknown.
    pub fn from_matches(m: &ArgMatches) -> Result<Self, CliError> {
        Self::from_flags(gob_cli::parse::<CaptureFlags>(m)?)
    }

    /// Validate parsed capture flags against the provider they select.
    ///
    /// # Errors
    ///
    /// [`CliError::Usage`] when the provider is unknown or the flags do not belong to it.
    pub fn from_flags(flags: CaptureFlags) -> Result<Self, CliError> {
        let provider = flags
            .provider
            .parse::<Provider>()
            .map_err(|e| CliError::Usage(e.to_string()))?;
        let CaptureFlags {
            reference,
            commit,
            statement,
            facts,
            accepts,
            coverage,
            fresh,
            ..
        } = flags;
        let reference = commit_reference(provider, reference, commit)?;
        // frob:ticket 01M5XD3T31J311PC2KD9Q1N24Q
        if coverage
            && matches!(
                provider,
                Provider::File | Provider::Attestation | Provider::Commit
            )
        {
            return Err(CliError::Usage(
                "--coverage belongs to a test provider (nextest, pytest, vitest, jest, dotnet, unity) or `command` for C and C++ (gcov, llvm-cov or lcov; see docs/guides/coverage.md)".to_owned(),
            ));
        }
        let attesting = provider == Provider::Attestation;
        if attesting && reference.is_some() {
            return Err(CliError::Usage(
                "an attestation takes --statement and --fact, not --ref".to_owned(),
            ));
        }
        if !attesting && (statement.is_some() || !facts.is_empty()) {
            return Err(CliError::Usage(
                "--statement and --fact belong to --provider attestation".to_owned(),
            ));
        }
        if !attesting && provider != Provider::Commit && reference.is_none() {
            return Err(CliError::Usage("add needs --ref".to_owned()));
        }
        Ok(Self {
            provider,
            reference: reference.unwrap_or_default(),
            accepts,
            statement,
            facts,
            coverage,
            fresh,
        })
    }

    /// Capture the evidence these flags ask for; an attestation also needs `presence` to show a person.
    ///
    /// # Errors
    ///
    /// Whatever the provider or [`attestation::attest`] refuses with.
    pub fn capture(
        &self,
        ws: &Workspace,
        presence: &Presence,
    ) -> crate::error::Result<EvidenceRecord> {
        self.capture_noting(ws, presence).map(|(record, _)| record)
    }

    // frob:ticket 01MA66P27SS4Q1GWMRS9HBWCYH
    /// [`CaptureArgs::capture`], also saying whether a shared run at the same tree was reused instead of measuring again.
    ///
    /// # Errors
    ///
    /// Whatever the provider or [`attestation::attest`] refuses with.
    pub fn capture_noting(
        &self,
        ws: &Workspace,
        presence: &Presence,
    ) -> crate::error::Result<(EvidenceRecord, bool)> {
        if self.provider == Provider::Attestation {
            // frob:ticket 01M5CW05SGKV3HDVCTTMAQT9TT
            let mut record = attestation::attest(
                ws,
                presence,
                &Request {
                    statement: self.statement.clone().unwrap_or_default(),
                    facts: self.facts.clone(),
                    accepts: self.accepts.clone(),
                },
            )?;
            record.head = crate::guard::head_of(ws.ledger.repo());
            return Ok((record, false));
        }
        let shareable = !self.coverage && reuse::reusable_provider(self.provider);
        let reusable = (shareable && !self.fresh)
            .then(|| reuse::lookup(ws, self.provider, &self.reference, &self.accepts))
            .flatten();
        if let Some(shared) = reusable {
            return Ok((shared, true));
        }
        let record = provider::capture_with(
            ws,
            self.provider,
            &self.reference,
            &self.accepts,
            self.coverage,
        )?;
        if shareable {
            reuse::remember(ws, self.provider, &self.reference, &record);
        }
        Ok((record, false))
    }
}

/// The flags of `ticket evidence add`.
#[derive(Debug, Clone, clap::Args)]
#[command(about = None, long_about = None)]
struct AddFlags {
    #[command(flatten)]
    ticket: TicketArg,
    #[command(flatten)]
    capture: CaptureFlags,
    // frob:ticket 01M9GB7B3HWS0A4KYVA6XFR1MB
    #[arg(
        long = "accepts-all",
        conflicts_with = "accepts",
        help = "Offer this evidence for every acceptance criterion the ticket has now (instead of repeating --accepts N)"
    )]
    accepts_all: bool,
    // frob:ticket 01MAMTBJ8H9FENRB8E0AP6H2TT
    #[arg(
        long,
        help = "Attestation only: have the reviewer agent listed in [evidence] reviewer_agents judge the criteria (frob launches the [review] runner; the reviewer must not be an author of the ticket's files, and every answer must cite file, line and text). The record is by agent:NAME. --statement is the reason and --accepts names the criteria"
    )]
    review: bool,
    // frob:ticket 01MAMTBJ8H9FENRB8E0AP6H2TT
    #[arg(
        long,
        value_name = "NAME",
        requires = "review",
        help = "With --review: the reviewer name (default: [review] reviewer at the base ref); it must be listed in [evidence] reviewer_agents"
    )]
    reviewer: Option<String>,
    // frob:ticket 01MAMTBJ8H9FENRB8E0AP6H2TT
    #[arg(
        long,
        value_name = "FILE",
        requires = "review",
        help = "With --review: read one verdict document from FILE instead of launching the runner (one criterion only)"
    )]
    verdict: Option<std::path::PathBuf>,
    // frob:ticket 01MAMTBNNEKD7BRJSB81G4J6DE
    #[arg(
        long = "from-summary",
        value_name = "OID",
        num_args = 0..=1,
        default_missing_value = "",
        conflicts_with_all = ["review", "coverage", "fresh"],
        help = "Test providers only: bind the tests --ref selects from a stored run summary (no test runs) instead of measuring them. OID is the summary's commit; omitted, the newest summary whose commit is on the base and holds the ticket's work. Refused when the summary is stale (E-EVIDENCE-SUMMARY-STALE), a selected test did not pass (E-EVIDENCE-SUMMARY-TEST), a failed test reaches the diff (E-EVIDENCE-SUMMARY-RED) or its source is not in [pm.evidence] summary_sources (E-EVIDENCE-SUMMARY-SOURCE). --ref is test(=ID), test(~PART) or ids joined by `|`"
    )]
    from_summary: Option<String>,
    // frob:ticket 01MAMTBQ1PC6MBZYSX7N3R3DHS
    #[arg(
        long = "regression-test",
        value_name = "ID",
        conflicts_with = "review",
        help = "Test providers only: name ID (an exact id the run executed) as the ticket's regression test, the bug rule's proof (a bug or incident closes only with one; E-DONE-REGRESSION-MISSING). The ticket's diff must add or change that test (E-EVIDENCE-REGRESSION-NOT-IN-DIFF). Where no test is feasible, close with --no-regression KIND --reason TEXT instead"
    )]
    regression_test: Option<String>,
    // frob:ticket 01MAMTBS2DWCGD9Y81QJD9KGJA
    #[arg(
        long,
        conflicts_with_all = ["review", "coverage", "fresh", "from_summary", "regression_test"],
        help = "Test providers only: record the tests --ref names and --accepts criteria without running them (status unmeasured: it binds nothing and never closes a ticket alone). `frob land --train` admits the ticket and resolves this against the train's stored run summary, writing it as measured, or names the failing tests (E-LAND-CHECK-RED). --ref must be exact ids: test(=ID), test(~PART) or ids joined by `|`"
    )]
    defer: bool,
}

/// The flags of `ticket evidence fetch`.
#[derive(Debug, Clone, clap::Args)]
#[command(about = None, long_about = None)]
struct FetchFlags {
    #[command(flatten)]
    ticket: TicketArg,
    #[arg(
        required = true,
        value_name = "INDEX",
        help = "1-based position from `ticket evidence list`"
    )]
    index: usize,
}

/// Capture evidence with a provider and append it to a ticket: `ticket evidence add <ticket>`.
///
/// For work that is already landed and has no test to run, `--provider commit [--commit SHA]` records
/// that a commit naming the ticket is on the base branch (evidence class `landed`: presence, not behaviour).
/// A commit off the base counts when a base commit that names the ticket has the same patch.
///
/// For landed work whose tests already ran, `--provider nextest --ref 'test(=ID)' --accepts N --from-summary [OID]` binds
/// the named passing tests from a stored run summary without running them (see `frob test show`).
///
/// For work that will land through the merge train, `--provider nextest --ref 'test(=ID)' --accepts N --defer` records the
/// tests without running them; the train resolves the record against its stored run summary of the candidate, or sends the
/// ticket back with the names of the tests that failed or did not run (`E-LAND-CHECK-RED`).
///
/// For a bug or incident, add `--regression-test ID` to a test provider's record: the test the fix's diff adds or
/// changes, named by the exact id the run executed. Closing refuses without one (E-DONE-REGRESSION-MISSING) unless
/// `frob ticket close --no-regression KIND --reason TEXT` waives it.
#[derive(Debug, Clone, gob_cli::Command)]
#[command(
    verb = "ticket evidence add",
    next = "land <ticket>",
    topic = "tickets",
    example = "ticket evidence add <ticket> --provider command --ref \"cargo test\" --accepts-all",
    product = "frob",
    exits(ok, refused, usage, internal)
)]
pub struct AddVerb(EvidenceAdd);

impl Command for AddVerb {
    type Data = AddData;

    fn configure(cmd: gob_cli::clap::Command) -> gob_cli::clap::Command {
        gob_cli::augment::<AddFlags>(cmd)
    }

    fn from_matches(m: &ArgMatches) -> Result<Self, CliError> {
        let a = gob_cli::parse::<AddFlags>(m)?;
        let args = CaptureArgs::from_flags(a.capture)?;
        // frob:ticket 01MAMTBNNEKD7BRJSB81G4J6DE
        if a.from_summary.is_some()
            && !matches!(
                args.provider,
                Provider::Nextest
                    | Provider::Pytest
                    | Provider::Vitest
                    | Provider::Jest
                    | Provider::Dotnet
                    | Provider::Unity
            )
        {
            return Err(CliError::Usage(
                "--from-summary binds tests from a run summary, so it belongs to a test provider (nextest, pytest, vitest, jest, dotnet, unity); other evidence is measured with `ticket evidence add` without it".to_owned(),
            ));
        }
        // frob:ticket 01MAMTBS2DWCGD9Y81QJD9KGJA
        if a.defer && !is_test_provider(args.provider) {
            return Err(CliError::Usage(
                "--defer leaves the tests to the merge train, so it belongs to a test provider (nextest, pytest, vitest, jest, dotnet, unity); other evidence is measured with `ticket evidence add` without it".to_owned(),
            ));
        }
        // frob:ticket 01MAMTBQ1PC6MBZYSX7N3R3DHS
        if a.regression_test.is_some()
            && !matches!(
                args.provider,
                Provider::Nextest
                    | Provider::Pytest
                    | Provider::Vitest
                    | Provider::Jest
                    | Provider::Dotnet
                    | Provider::Unity
            )
        {
            return Err(CliError::Usage(
                "--regression-test names a test the run executed, so it belongs to a test provider (nextest, pytest, vitest, jest, dotnet, unity); where no test is feasible, close with --no-regression KIND --reason TEXT".to_owned(),
            ));
        }
        Ok(Self(EvidenceAdd {
            ticket: a.ticket.ticket,
            regression_test: a.regression_test,
            defer: a.defer,
            args,
            from_summary: a.from_summary,
            accepts_all: a.accepts_all,
            review: ReviewFlags {
                on: a.review,
                reviewer: a.reviewer,
                verdict: a.verdict,
            },
        }))
    }

    fn run(&self, ctx: &Context) -> Outcome<AddData> {
        self.0.run(ctx)
    }
}

/// List the evidence records of a ticket with their effective status: `ticket evidence list <ticket>`.
#[derive(Debug, Clone, gob_cli::Command)]
#[command(
    verb = "ticket evidence list",
    next = "land <ticket>",
    topic = "tickets",
    example = "ticket evidence list <ticket>",
    read_only,
    product = "frob",
    idempotent = true,
    exits(ok, refused, usage, internal)
)]
pub struct ListVerb(EvidenceList);

impl Command for ListVerb {
    type Data = ListData;

    fn configure(cmd: gob_cli::clap::Command) -> gob_cli::clap::Command {
        gob_cli::augment::<TicketArg>(cmd)
    }

    fn from_matches(m: &ArgMatches) -> Result<Self, CliError> {
        let a = gob_cli::parse::<TicketArg>(m)?;
        Ok(Self(EvidenceList { ticket: a.ticket }))
    }

    fn run(&self, ctx: &Context) -> Outcome<ListData> {
        self.0.run(ctx)
    }
}

/// Fetch one evidence blob, hash verified: `ticket evidence fetch <ticket> <index>`.
#[derive(Debug, Clone, gob_cli::Command)]
#[command(
    verb = "ticket evidence fetch",
    next = "ticket evidence list <ticket>",
    topic = "tickets",
    example = "ticket evidence fetch <ticket> 0",
    product = "frob",
    idempotent = true,
    exits(ok, refused, usage, internal)
)]
pub struct FetchVerb(EvidenceFetch);

impl Command for FetchVerb {
    type Data = FetchData;

    fn configure(cmd: gob_cli::clap::Command) -> gob_cli::clap::Command {
        gob_cli::augment::<FetchFlags>(cmd)
    }

    fn from_matches(m: &ArgMatches) -> Result<Self, CliError> {
        let a = gob_cli::parse::<FetchFlags>(m)?;
        Ok(Self(EvidenceFetch {
            ticket: a.ticket.ticket,
            index: a.index,
        }))
    }

    fn run(&self, ctx: &Context) -> Outcome<FetchData> {
        self.0.run(ctx)
    }
}

// frob:ticket 01MAMTBRC743WJYJW76RB1K4R0
/// Output of `ticket evidence waive`.
#[derive(Debug, Clone, Serialize, JsonSchema)]
pub struct WaiveData {
    /// Full ULID of the ticket.
    pub id: TicketId,
    /// Its handle with `~`.
    pub handle: String,
    /// The waiver the verdict covers: `regression` or `evidence`.
    pub scope: String,
    /// The `--no-regression` kind, absent for `evidence`.
    pub kind: Option<String>,
    /// The reviewer, as `agent:NAME`.
    pub reviewer: String,
    /// The new event's id.
    pub event: String,
    /// The ledger commit holding it.
    pub commit: String,
}

// frob:ticket 01MAMTBRC743WJYJW76RB1K4R0
/// The flags of `ticket evidence waive`.
#[derive(Debug, Clone, clap::Args)]
#[command(about = None, long_about = None)]
struct WaiveFlags {
    #[command(flatten)]
    ticket: TicketArg,
    #[arg(
        long,
        value_name = "SCOPE",
        value_parser = PossibleValuesParser::new([crate::waiver::SCOPE_REGRESSION, crate::waiver::SCOPE_EVIDENCE]),
        help = "What the waiver excuses: `regression` is --no-regression at close, `evidence` is --no-evidence"
    )]
    scope: String,
    #[arg(
        long,
        value_name = "KIND",
        value_parser = PossibleValuesParser::new(crate::commit::regression::WAIVER_KINDS),
        help = "With --scope regression: the --no-regression KIND (ci, infra, docs, flaky, environment, external, not-reproducible); it must match the close"
    )]
    kind: Option<String>,
    #[arg(
        long,
        value_name = "TEXT",
        help = "Why the waiver is right: what is not testable and what was done instead (a manual repro, a CI run URL, a monitor). It must match the close's --reason word for word and pass the review-reason check (E-EVIDENCE-WAIVER-REASON)"
    )]
    reason: String,
    #[arg(
        long,
        required = true,
        help = "Have the reviewer agent listed in [evidence] reviewer_agents judge the waiver (frob launches the [review] runner; the reviewer must not be an author of the ticket's files, and must answer whether the kind is right, whether the alternative is cited and whether a cheaper honest fix exists). A waiver is never self-approved"
    )]
    review: bool,
    #[arg(
        long,
        value_name = "NAME",
        help = "The reviewer name (default: [review] reviewer at the base ref); it must be listed in [evidence] reviewer_agents"
    )]
    reviewer: Option<String>,
    #[arg(
        long,
        value_name = "FILE",
        help = "Read one verdict document from FILE instead of launching the runner"
    )]
    verdict: Option<std::path::PathBuf>,
}

// frob:ticket 01MAMTBRC743WJYJW76RB1K4R0
/// The `waive` action: a reviewer agent judges a waiver and the verdict is recorded.
#[derive(Debug, Clone)]
struct EvidenceWaive {
    ticket: String,
    claim: crate::waiver::Claim,
    reviewer: Option<String>,
    verdict: Option<std::path::PathBuf>,
}

impl EvidenceWaive {
    // frob:ticket 01MAMTBRC743WJYJW76RB1K4R0
    fn run(&self, ctx: &Context) -> Result<Payload<WaiveData>, CliError> {
        let ws = Workspace::open(&ctx.cwd, ctx.clock.clone()).map_err(EvidenceError::into_cli)?;
        frob_lease::heartbeat(&ctx.cwd, ctx.clock.clone());
        let id = resolve(&ws, &self.ticket)?;
        // frob:ticket 01MB73H8MHV7X514ZFS0AFV3R8
        // Only the handle is needed: the summary row, not `show`'s links, children and incoming scans (slow on a ticket with many children).
        let handle = ws
            .ledger
            .summaries_of(&[id])
            .map_err(cli)?
            .remove(&id)
            .ok_or_else(|| frob_ledger::LedgerError::NotFound {
                input: id.to_string(),
            })
            .map_err(cli)?
            .handle;
        let ask = crate::waiver::Ask {
            handle: &handle,
            claim: &self.claim,
            reviewer: self.reviewer.as_deref(),
            verdict_file: self.verdict.as_deref(),
        };
        let done = crate::waiver::review_waiver(&ws, id, &ask).map_err(cli)?;
        Ok(Payload::new(WaiveData {
            id,
            handle,
            scope: self.claim.scope.clone(),
            kind: (!self.claim.kind.is_empty()).then(|| self.claim.kind.clone()),
            reviewer: done.reviewer,
            event: done.event,
            commit: done.commit,
        }))
    }
}

/// Have a reviewer agent judge a waiver before the close that uses it: `ticket evidence waive <ticket>`.
///
/// A ticket whose type is in `[pm.evidence] waiver_review` (default bug, incident, security) closes under
/// `--no-regression` or `--no-evidence` only when a listed reviewer agent, one that did not write the
/// change, judged that exact scope, kind and reason (E-DONE-WAIVER-UNREVIEWED otherwise). A waiver is never
/// self-approved. The reviewer answers whether the kind is right, whether what was done instead is cited
/// and whether a cheaper honest fix exists; every answer cites file, line and text.
#[derive(Debug, Clone, gob_cli::Command)]
#[command(
    verb = "ticket evidence waive",
    next = "ticket close <ticket>",
    topic = "tickets",
    example = "ticket evidence waive <ticket> --scope regression --kind environment --reason \"only reproduces on the vendor board; verified by hand on rev C, run log attached\" --review",
    product = "frob",
    exits(ok, refused, usage, internal)
)]
pub struct WaiveVerb(EvidenceWaive);

impl Command for WaiveVerb {
    type Data = WaiveData;

    fn configure(cmd: gob_cli::clap::Command) -> gob_cli::clap::Command {
        gob_cli::augment::<WaiveFlags>(cmd)
    }

    fn from_matches(m: &ArgMatches) -> Result<Self, CliError> {
        let a = gob_cli::parse::<WaiveFlags>(m)?;
        let regression = a.scope == crate::waiver::SCOPE_REGRESSION;
        if regression != a.kind.is_some() {
            return Err(CliError::Usage(
                "--kind KIND goes with --scope regression (the --no-regression kind) and with nothing else".to_owned(),
            ));
        }
        Ok(Self(EvidenceWaive {
            ticket: a.ticket.ticket,
            claim: crate::waiver::Claim::new(&a.scope, a.kind.as_deref(), &a.reason),
            reviewer: a.reviewer,
            verdict: a.verdict,
        }))
    }

    fn run(&self, ctx: &Context) -> Outcome<WaiveData> {
        self.0.run(ctx)
    }
}

// frob:ticket 01MAMTBS2DWCGD9Y81QJD9KGJA
/// True for the providers whose records name tests.
fn is_test_provider(provider: Provider) -> bool {
    matches!(
        provider,
        Provider::Nextest
            | Provider::Pytest
            | Provider::Vitest
            | Provider::Jest
            | Provider::Dotnet
            | Provider::Unity
    )
}
