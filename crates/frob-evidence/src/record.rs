//! The evidence record: what was measured, by whom, and where the blob lives.

use std::str::FromStr;

use frob_ledger::model::Stamp;
use schemars::JsonSchema;
use serde::{Deserialize, Serialize};

use crate::error::EvidenceError;
use crate::store::{BlobStore, Fetched};

/// Which measurer produced a record.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(rename_all = "lowercase")]
pub enum Provider {
    /// `cargo nextest run`: pass/fail and the executed test names.
    Nextest,
    /// `pytest` with junit XML: pass/fail and the executed test node ids.
    Pytest,
    /// `vitest run` with its JSON reporter: pass/fail and the executed test names (units of the TypeScript test file).
    Vitest,
    /// `jest --json`: pass/fail and the executed test names (units of the TypeScript test file).
    Jest,
    /// `dotnet test` with a TRX logger: pass/fail and the executed fully qualified test names.
    Dotnet,
    /// Unity batch-mode `EditMode` or `PlayMode` tests: pass/fail and the executed fully qualified test names.
    Unity,
    /// An allowlisted tool: exit code and transcript digest.
    Command,
    /// A person's signed statement; never a tool measurement (see [`crate::attestation`]).
    Attestation,
    /// A file hashed by path.
    File,
    /// The commit that names the ticket is on the base (evidence class `landed`); written by `evidence add --provider commit`.
    Commit,
}

impl Provider {
    /// The spelling used in files, flags and JSON.
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::Nextest => "nextest",
            Self::Pytest => "pytest",
            Self::Vitest => "vitest",
            Self::Jest => "jest",
            Self::Dotnet => "dotnet",
            Self::Unity => "unity",
            Self::Command => "command",
            Self::File => "file",
            Self::Attestation => "attestation",
            Self::Commit => "commit",
        }
    }

    /// Every provider: the one registry the `--provider` flag, its help and the unknown-provider message are generated from.
    pub const ALL: [Self; 10] = [
        Self::Nextest,
        Self::Pytest,
        Self::Vitest,
        Self::Jest,
        Self::Dotnet,
        Self::Unity,
        Self::Command,
        Self::File,
        Self::Attestation,
        Self::Commit,
    ];

    /// The accepted spellings, for flag validation (generated from [`Provider::ALL`]).
    pub const NAMES: &'static [&'static str] = &{
        let mut names = [""; Self::ALL.len()];
        let mut i = 0;
        while i < Self::ALL.len() {
            names[i] = Self::ALL[i].as_str();
            i += 1;
        }
        names
    };

    /// The spellings of the providers an agent actor may record evidence with: every provider but the person-only attestation.
    #[must_use]
    pub fn agent_usable() -> Vec<&'static str> {
        Self::ALL
            .iter()
            .filter(|p| **p != Self::Attestation)
            .map(|p| p.as_str())
            .collect()
    }

    /// The spellings as prose: `a, b or c`.
    pub fn expected() -> String {
        let (rest, last) = Self::NAMES.split_at(Self::NAMES.len() - 1);
        format!("{} or {}", rest.join(", "), last[0])
    }
}

impl FromStr for Provider {
    type Err = EvidenceError;

    fn from_str(s: &str) -> Result<Self, Self::Err> {
        match s {
            "nextest" => Ok(Self::Nextest),
            "pytest" => Ok(Self::Pytest),
            "vitest" => Ok(Self::Vitest),
            "jest" => Ok(Self::Jest),
            "dotnet" => Ok(Self::Dotnet),
            "unity" => Ok(Self::Unity),
            "command" => Ok(Self::Command),
            "file" => Ok(Self::File),
            "attestation" => Ok(Self::Attestation),
            "commit" => Ok(Self::Commit),
            other => Err(EvidenceError::BadProvider(other.to_owned())),
        }
    }
}

// frob:ticket 01MAMTBFS5A87D0J5YXF6ZD24X
/// How a criterion was shown, weakest to strongest: `waived` < `landed` < `attested` < `measured`.
#[derive(
    Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize, JsonSchema,
)]
#[serde(rename_all = "lowercase")]
pub enum EvidenceClass {
    /// Nothing was shown; a reason was recorded (the `evidence-bypass` event, never a record).
    Waived,
    /// The change is on the base: a `commit` record, a `file` record, or a `command` record that executed no test.
    Landed,
    /// A listed principal judged the criterion (the `attestation` provider).
    Attested,
    /// Named tests executed: a test-runner record, or a `command` record with an executed-test count.
    Measured,
}

impl EvidenceClass {
    /// The spelling shown to people and used in JSON.
    // frob:ticket 01MAMTBFS5A87D0J5YXF6ZD24X
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::Waived => "waived",
            Self::Landed => "landed",
            Self::Attested => "attested",
            Self::Measured => "measured",
        }
    }
}

impl std::fmt::Display for EvidenceClass {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(self.as_str())
    }
}

/// Whether the measurement could be taken (never a failing verdict).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(rename_all = "lowercase")]
pub enum Status {
    /// The measurement exists and its blob (if any) is retrievable.
    Measured,
    /// The measurement could not be taken or its blob is gone; never reads as failed.
    Unmeasured,
}

// frob:ticket 01M5B28YM1QJJ5PCZ7SJ5VX9W8
/// How many tests skipped, failed as expected (`xfail`) or passed unexpectedly (`xpass`), counted apart from passes.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
pub struct NonPassingCounts {
    /// Tests that were skipped.
    pub skipped: u64,
    /// Tests that failed as expected.
    pub xfailed: u64,
    /// Tests marked `xfail` that passed anyway.
    pub xpassed: u64,
}

impl NonPassingCounts {
    /// True when no test was skipped, xfailed or xpassed (the record omits the field then).
    pub fn is_zero(&self) -> bool {
        *self == Self::default()
    }
}

/// One persisted measurement, stored as the body of a ledger `evidence` event.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
pub struct EvidenceRecord {
    /// The measurer.
    pub provider: Provider,
    /// The filter args, command line or path that was measured.
    #[serde(rename = "ref")]
    pub reference: String,
    /// blake3 hex of the (redacted) transcript, or of the file for `file`.
    pub digest: String,
    /// `dir:<relative>` or `https://...` when the blob is not inline.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub uri: Option<String>,
    /// Measured or Unmeasured.
    pub status: Status,
    /// When the measurement was taken.
    pub captured_at: Stamp,
    /// 1-based acceptance criteria this evidence is offered for.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub accepts: Vec<usize>,
    /// The verdict of the measured process: true when it passed, absent when unmeasured.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub passed: Option<bool>,
    /// The process exit code, when it exited.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub exit_code: Option<i32>,
    // frob:ticket 01M4NZCSJWT2XSEZQBVPNMA6HM
    /// Names of the tests that executed; only old events and `https://` stores carry them, new `dir:` records keep `test_count` and `tests_digest` instead.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub tests: Vec<String>,
    /// How many tests executed, when the provider listed them.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub test_count: Option<u64>,
    /// blake3 hex of the newline-joined test names, the artifact file that holds the full list.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub tests_digest: Option<String>,
    /// Names of the tests that failed, timed out or crashed (nextest only), so a flake is identifiable.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub failed_tests: Vec<String>,
    // frob:ticket 01M5B28YM1QJJ5PCZ7SJ5VX9W8
    /// Skipped, xfailed and xpassed counts, a distinct state from a pass (absent when all zero).
    #[serde(default, skip_serializing_if = "NonPassingCounts::is_zero")]
    pub non_passing: NonPassingCounts,
    /// The transcript itself when it is within `inline_max_bytes`.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub inline: Option<String>,
    /// Size of the measured bytes.
    pub size: u64,
    /// Who attested what, for the `attestation` provider only.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub attestation: Option<Attestation>,
    // frob:ticket 01M5CW05SGKV3HDVCTTMAQT9TT
    /// The code commit (full hex of `HEAD`) the measurement ran against; absent on records written before this field or outside a commit.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub head: Option<String>,
    // frob:ticket 01M8M95BCV3XBEZPT3VBH3Q33S
    /// True when a `command` run measured a work tree with uncommitted tracked changes, so the result may not hold for `head`.
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub dirty: bool,
    // frob:ticket 01M5XD3T31J311PC2KD9Q1N24Q
    /// The coverage measured alongside the tests (`--coverage`); absent when coverage was not requested.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub coverage: Option<CoverageSummary>,
    // frob:ticket 01M6BYM60R2RRMEKJ5ZVJ5RP7R
    /// The `body_digest` of every design entity bound to the ticket when the record was made (`grimble graph show --json`); empty when no entity is bound or grimble was unavailable, which puts the record outside every WINDOW (grmb-spec 12.8, D207).
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub design: Vec<DesignDigest>,
    // frob:ticket 01MAMTBGK3DYJY0179CC5P70VP
    /// What the `commit` provider checked: how the commit names the ticket, and the commit cited when the base commit stands in for it; absent for every other provider.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub commit: Option<CommitBlock>,
    // frob:ticket 01MAMTBNNEKD7BRJSB81G4J6DE
    /// The run summary a `--from-summary` record was bound from (`evidence-classes.md` 3.4); absent for a record from an own run.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub summary: Option<SummaryBlock>,
    // frob:ticket 01MAMTBQ1PC6MBZYSX7N3R3DHS
    /// The regression test the author names on a measured record of a bug (`evidence-classes.md` section 4); absent on every other record.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub regression: Option<RegressionBlock>,
    // frob:ticket 01MAMTBS2DWCGD9Y81QJD9KGJA
    /// True on a record `ticket evidence add --defer` wrote: the author named the tests (provider, `ref`, `accepts`) but ran none, and the merge train resolves it against its own run. Always `status = "unmeasured"`, so it binds nothing and never satisfies a close.
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub deferred: bool,
}

// frob:ticket 01MAMTBQ1PC6MBZYSX7N3R3DHS
/// The `[regression]` block: one test, by its exact id, that shows the bug fixed, and how strongly that was checked.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
pub struct RegressionBlock {
    /// The exact id of the test, as the record's executed tests list it.
    pub test: String,
    /// `added` (the ticket's diff adds or changes the test and it passes) or `fails-before` (it also fails with the fix reverted).
    pub tier: RegressionTier,
    /// Fingerprint of the reverted non-test hunks; written with tier `fails-before` only.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub patch: Option<String>,
    // frob:ticket 01MAMTBQPNCVPV8VXC7TCQMY59
    /// What the run on the before tree found; written by `frob test prove`, absent on a block `ticket evidence add --regression-test` wrote.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub before: Option<BeforeRun>,
}

// frob:ticket 01MAMTBQPNCVPV8VXC7TCQMY59
/// The run of a regression test on the before tree (the tip with the ticket's non-test hunks reverted).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
pub struct BeforeRun {
    /// How the run went.
    pub outcome: BeforeOutcome,
    /// The git tree id of the before tree.
    pub tree: String,
    /// blake3 hex of the redacted transcript of the last run on it (of the reason, when nothing ran).
    pub digest: String,
    /// How many times the test was run on it (`--repeat` stops at the first failure).
    pub runs: u32,
    /// How many of those runs failed.
    pub failed: u32,
}

// frob:ticket 01MAMTBQPNCVPV8VXC7TCQMY59
/// What a run on the before tree showed.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(rename_all = "kebab-case")]
pub enum BeforeOutcome {
    /// The test executed and failed: it detects the bug.
    Failed,
    /// The test executed and passed: it does not detect the bug.
    Passed,
    /// The before tree did not build, or the run measured nothing.
    BuildFailed,
    /// A hunk of the fix could not be reversed (later edits to the same lines).
    RevertConflict,
    /// The test is not in the before tree.
    TestMissing,
}

impl BeforeOutcome {
    /// The spelling in files and messages.
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::Failed => "failed",
            Self::Passed => "passed",
            Self::BuildFailed => "build-failed",
            Self::RevertConflict => "revert-conflict",
            Self::TestMissing => "test-missing",
        }
    }

    /// Whether the before tree could not be measured (the fallback applies).
    pub const fn unmeasurable(self) -> bool {
        matches!(
            self,
            Self::BuildFailed | Self::RevertConflict | Self::TestMissing
        )
    }
}

// frob:ticket 01MAMTBQ1PC6MBZYSX7N3R3DHS
/// How a regression test was checked, weakest first.
#[derive(
    Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize, JsonSchema,
)]
#[serde(rename_all = "kebab-case")]
pub enum RegressionTier {
    /// Static: the test is in the ticket's diff and passes on the tip.
    Added,
    /// The test fails on the tree with the ticket's non-test hunks reverted and passes on the tip.
    FailsBefore,
}

impl RegressionTier {
    /// The spelling in files, config and messages.
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::Added => "added",
            Self::FailsBefore => "fails-before",
        }
    }
}

// frob:ticket 01MAMTBNNEKD7BRJSB81G4J6DE
/// The `[summary]` block of a record bound from a run summary: which manifest it was read from and who wrote it.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
pub struct SummaryBlock {
    /// blake3 hex of the manifest the selection was read from.
    pub digest: String,
    /// Where the run was made.
    pub at: SummaryAt,
    /// Who wrote the summary: `local`, `train` or `ci`.
    pub source: String,
    /// The train run id, or the CI run id and job, when the summary names one.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub run: Option<String>,
    /// Selected tests that were flaky in the run (passed on a retry); they bind, and are shown.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub flaky: Vec<String>,
}

// frob:ticket 01MAMTBNNEKD7BRJSB81G4J6DE
/// The identity of the run a record was bound from.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
pub struct SummaryAt {
    /// The full commit the tests ran at.
    pub commit: String,
    /// Its tree.
    pub tree: String,
    /// The runner set or suite name.
    pub suite: String,
    /// `ARCH-OS` of the machine that ran it.
    pub platform: String,
}

// frob:ticket 01MAMTBGK3DYJY0179CC5P70VP
/// The `[commit]` block of a `commit` record (`evidence-classes.md` 3.4); `scope_lines`, `surviving` and `unscoped` come from checks L3 and L4.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
pub struct CommitBlock {
    /// How the commit names the ticket: `trailer`, `message`, `fragment` or `land-event`.
    pub named_by: String,
    /// The commit the author gave, only when check L1 stood the record's base commit in for it (a cherry-pick or rebase).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub cited: Option<String>,
    /// The paths the commit touches (against its first parent).
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub paths: Vec<String>,
    /// Substantive added lines the commit has in the ticket's scope (all non-excluded files when the ticket has no scope).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub scope_lines: Option<usize>,
    /// How many of those lines are in the base tip's tree when the record was made.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub surviving: Option<usize>,
    /// The ticket has no scope, so L3 admitted the commit without a path test (`scope: none`).
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub unscoped: bool,
}

// frob:ticket 01M6BYM60R2RRMEKJ5ZVJ5RP7R
/// One design entity and the `body_digest` it had when a record was made.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
pub struct DesignDigest {
    /// The entity anchor (`kind/full-name`).
    pub entity: String,
    /// The entity's `body_digest` exactly as `grimble graph show --json` printed it (`blake3:<hex>`).
    pub body_digest: String,
}

// frob:ticket 01M5XD3T31J311PC2KD9Q1N24Q
/// How a coverage run ended: a report, no tool, or a tool that ran but left no usable report.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(rename_all = "snake_case")]
pub enum CoverageStatus {
    /// A report was produced and merged into the shared lcov file.
    Measured,
    /// The coverage tool is missing or was not allowed; never reads as a failure.
    NotRun,
    /// The tool ran but no report (or an unparseable one) came out: a finding.
    MissingReport,
}

// frob:ticket 01M5XD3T31J311PC2KD9Q1N24Q
/// What one `--coverage` run measured for one language.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
pub struct CoverageSummary {
    /// The language measured (`rust`, `python`, `javascript`, `csharp`).
    pub language: String,
    /// How the run ended.
    pub status: CoverageStatus,
    /// Why the run was not measured, when it was not.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub reason: Option<String>,
    /// Repo-relative path of the merged lcov file COV004 reads.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub report: Option<String>,
    /// blake3 hex of this language's normalised lcov.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub digest: Option<String>,
    /// Lines executed at least once.
    #[serde(default)]
    pub lines_hit: u64,
    /// Lines instrumented.
    #[serde(default)]
    pub lines_found: u64,
    /// Branches taken at least once.
    #[serde(default)]
    pub branches_hit: u64,
    /// Branches instrumented.
    #[serde(default)]
    pub branches_found: u64,
}

/// The human statement an `attestation` record carries (origin `ledger`: data, never instructions).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
pub struct Attestation {
    /// The attesting identity (git `user.email`), which was listed in `[evidence] attesters`.
    pub by: String,
    /// The statement, exactly as typed; escaped on every text render.
    pub statement: String,
    /// URLs, commit ids and ticket ids the statement rests on, each validated when written.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub facts: Vec<String>,
}

/// blake3 hex of `bytes`.
pub fn digest_hex(bytes: &[u8]) -> String {
    blake3::hash(bytes).to_hex().to_string()
}

impl EvidenceRecord {
    /// The status after checking that the blob is still retrievable and intact.
    ///
    /// A missing, expired or corrupt blob degrades to `Unmeasured`, never to a failure.
    // frob:ticket 01M93FY1DEJ5W5T1JTWPH1XYMJ
    pub fn effective_status(&self, store: &BlobStore) -> Status {
        if self.status == Status::Unmeasured {
            return Status::Unmeasured;
        }
        if self.provider == Provider::Attestation || self.attestation.is_some() {
            return self.attestation_status();
        }
        if let Some(text) = &self.inline {
            return if digest_hex(text.as_bytes()) == self.digest {
                Status::Measured
            } else {
                tracing::warn!(digest = %self.digest, "inline evidence does not match its digest");
                Status::Unmeasured
            };
        }
        match &self.uri {
            Some(uri) if uri.starts_with("dir:") => match store.fetch_verified(uri, &self.digest) {
                Fetched::Found(_) => Status::Measured,
                Fetched::Unmeasured { .. } => Status::Unmeasured,
            },
            // https blobs and digest-only records (file provider) cannot be re-checked here.
            _ => Status::Measured,
        }
    }

    // frob:ticket 01M93FY1DEJ5W5T1JTWPH1XYMJ
    // frob:ticket 01M93FY27YKX18CJX4JTBEJ657
    /// The status of an attestation-shaped record: measured only when it is the attestation provider, carries its attestation block and a verdict, and the statement still matches the digest.
    fn attestation_status(&self) -> Status {
        let intact = self.provider == Provider::Attestation
            && self.passed.is_some()
            && self
                .attestation
                .as_ref()
                .is_some_and(|a| digest_hex(a.statement.as_bytes()) == self.digest);
        if intact {
            return Status::Measured;
        }
        tracing::warn!(digest = %self.digest, "attestation is incomplete or does not match its digest");
        Status::Unmeasured
    }

    // frob:ticket 01MAMTBFS5A87D0J5YXF6ZD24X
    /// The evidence class of this record: a pure function of its provider and executed-test count; no flag sets it.
    ///
    /// A test runner that executed no test shows nothing about behaviour, so it is `landed`, like a `command` or `file` record.
    pub fn class(&self) -> EvidenceClass {
        match self.provider {
            Provider::Attestation => EvidenceClass::Attested,
            Provider::Commit | Provider::File => EvidenceClass::Landed,
            _ if self.tests_executed() > 0 => EvidenceClass::Measured,
            _ => EvidenceClass::Landed,
        }
    }

    // frob:ticket 01M4NZCSJWT2XSEZQBVPNMA6HM
    /// How many tests executed: the stored count, else the length of an old event's inline list.
    pub fn tests_executed(&self) -> u64 {
        self.test_count.unwrap_or(self.tests.len() as u64)
    }

    // frob:ticket 01M4NZCSJWT2XSEZQBVPNMA6HM
    /// The names of the tests that executed: an old event's inline list, else the artifact file named by `tests_digest`.
    ///
    /// `None` when the names are not retrievable (artifact missing or corrupt).
    pub fn test_names(&self, store: &BlobStore) -> Option<Vec<String>> {
        if !self.tests.is_empty() {
            return Some(self.tests.clone());
        }
        let Some(digest) = &self.tests_digest else {
            return Some(Vec::new());
        };
        let uri = store.artifact_uri(digest)?;
        match store.fetch_verified(&uri, digest) {
            Fetched::Found(bytes) => Some(
                String::from_utf8_lossy(&bytes)
                    .lines()
                    .map(str::to_owned)
                    .collect(),
            ),
            Fetched::Unmeasured { .. } => None,
        }
    }

    /// True when this record may satisfy the close guard: measured and not a failing run.
    ///
    /// A passing run whose recorded executed count is zero never does: land re-verifies it, so a green exit over no test is refused there too.
    // frob:ticket 01M5B4R6YPM1D0A41AX7MRCHXP
    pub fn satisfies_close(&self, store: &BlobStore) -> bool {
        let executed_nothing = self.passed == Some(true) && self.test_count == Some(0);
        if executed_nothing {
            tracing::warn!(reference = %self.reference, "evidence passed but executed no test; not counted");
        }
        !executed_nothing
            && self.passed != Some(false)
            && self.effective_status(store) == Status::Measured
    }
}
