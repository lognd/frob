//! The error type of the evidence crate and its mapping to CLI refusals.

use gob_cli::{CliError, Refusal, RefusalClass};
use gob_diagnostics::RemedyCommand;
use gob_path::Shown;

/// Everything evidence capture, storage and lookup can fail with.
#[derive(Debug, thiserror::Error)]
pub enum EvidenceError {
    /// The `command` provider was asked to run a tool outside `[evidence] allowed_tools`.
    #[error("E-EVIDENCE-TOOL: `{tool}` is not in [evidence] allowed_tools")]
    ToolNotAllowed {
        /// The rejected program name.
        tool: String,
    },
    // frob:ticket 01M7Y5ZP89J1XC63S4448HACSB
    /// The `command` provider was given a flag that runs arbitrary code or injects configuration.
    #[error("E-EVIDENCE-FLAG: `{tool}` was given `{flag}`, which is denied: {why}")]
    FlagDenied {
        /// The allowlisted program as written.
        tool: String,
        /// The denied flag, as listed in the deny table.
        flag: String,
        /// Why it is refused.
        why: String,
    },
    // frob:ticket 01M8M95BCV3XBEZPT3VBH3Q33S
    /// The `command` provider's program is not installed or not on `PATH`.
    #[error(
        "E-EVIDENCE-TOOL-MISSING: `{tool}` is not installed or not on PATH, so the command was not run and nothing was recorded"
    )]
    ToolMissing {
        /// The program as written.
        tool: String,
    },
    /// The `command` or `nextest` reference was empty or could not be split.
    #[error("E-EVIDENCE-REF: {0}")]
    BadReference(String),
    /// A nextest or pytest filter matched no test, so there is nothing to measure.
    #[error(
        "E-EVIDENCE-NO-TESTS: the test filter `{filter}` matched no tests; nothing was recorded"
    )]
    NoTestsMatched {
        /// The filter arguments as given in `--ref`.
        filter: String,
    },
    // frob:ticket 01M3DG64CNAZ8K50HQ046VKHER
    /// A run exited 0 but executed no test (all skipped or none selected), so no bound id was executed and passed.
    #[error(
        "E-EVIDENCE-NOT-EXECUTED: the run for `{filter}` exited 0 but executed no test (runner said: {summary}); nothing was recorded"
    )]
    NotExecuted {
        /// The filter arguments as given in `--ref`.
        filter: String,
        /// The runner's own summary line.
        summary: String,
    },
    /// `node` or a JavaScript test runner is not installed, so the TypeScript tests cannot run; never a skip.
    #[error(
        "E-EVIDENCE-RUNNER-MISSING: `{missing}` is not installed or does not run, so the {runner} tests were not run and nothing was recorded"
    )]
    RunnerMissing {
        /// The absent program: `node`, `vitest`, `jest` or `dotnet`.
        missing: String,
        /// The runner that needed it: `vitest`, `jest` or `dotnet`.
        runner: String,
    },
    // frob:ticket 01M4FDPNXX3X842GBA3FP0SDK3
    /// pytest could not run the tests (exit 2, 3 or 4: interrupted, internal or usage and collection error), so nothing was measured.
    #[error(
        "E-EVIDENCE-RUNNER-ERROR: pytest exited {exit_code} (runner-error: it could not run the tests){files}; nothing was recorded"
    )]
    RunnerError {
        /// The pytest exit code.
        exit_code: i32,
        /// ` ; collection errors in <paths>` or the last transcript line, ready to append.
        files: String,
    },
    // frob:ticket 01M9WV753NNREEGXM6K914BFDZ
    /// The test binaries did not build (a compile or link error), so no test ran and nothing was measured.
    #[error(
        "E-EVIDENCE-BUILD-FAILED: the build failed before any test ran ({detail}); nothing was recorded"
    )]
    BuildFailed {
        /// The first error line of the transcript.
        detail: String,
    },
    // frob:ticket 01M44YQZWPY9W2S61NW7TYPNJQ
    /// No usable Unity editor: none at the configured path or Hub location, or none for the version the project names.
    #[error(
        "E-EVIDENCE-UNITY-EDITOR: {problem}; the Unity tests were not run and nothing was recorded"
    )]
    UnityEditor {
        /// What is wrong, naming the required editor version and where it was looked for.
        problem: String,
    },
    // frob:ticket 01M44YQZWPY9W2S61NW7TYPNJQ
    /// The editor reported no valid Unity license, so it cannot run tests.
    #[error(
        "E-EVIDENCE-UNITY-LICENSE: the Unity editor {version} reports no valid license ({detail}); the Unity tests were not run and nothing was recorded"
    )]
    UnityLicense {
        /// The editor version the project requires (`unknown` when the project does not say).
        version: String,
        /// The license line the editor printed.
        detail: String,
    },
    // frob:ticket 01M44YQZWPY9W2S61NW7TYPNJQ
    /// The project is already open in another editor instance, and a Unity project cannot be opened twice.
    #[error(
        "E-EVIDENCE-UNITY-OPEN: the Unity project `{project}` is already open in another editor instance; the Unity tests were not run and nothing was recorded"
    )]
    UnityProjectOpen {
        /// The project directory, repository-relative or as given.
        project: String,
    },
    // frob:ticket 01M4HW9GZT9T70NGGAHAH1CKJF
    /// A `file` reference is not a regular file tracked and unmodified at `HEAD`, so its hash would exist on no ref.
    #[error(
        "E-EVIDENCE-FILE-UNCOMMITTED: `{path}` {reason}; file evidence must be committed content, so nothing was recorded"
    )]
    FileNotCommitted {
        /// The reference as given.
        path: String,
        /// Why it does not qualify.
        reason: String,
    },
    // frob:ticket 01MAMTBJ8H9FENRB8E0AP6H2TT
    /// The review path refused (`E-REVIEW-*`): the same refusal `frob ack --review` gives.
    #[error("{code}: {message}")]
    Review {
        /// The stable refusal code.
        code: &'static str,
        /// What is wrong.
        message: String,
        /// What to do about it.
        remedy: String,
    },
    /// An attestation was attempted without a person at a terminal.
    #[error("{}", not_human_message(.reasons))]
    NotHuman {
        /// Why presence failed: a stream is not a terminal, or an agent marker is set.
        reasons: Vec<String>,
    },
    /// The attesting identity is not listed in `[evidence] attesters`.
    #[error("{}", not_attester_message(.identity.as_ref(), .listed))]
    NotAttester {
        /// The identity found (git `user.email`), when there is one.
        identity: Option<String>,
        /// The identities `[evidence] attesters` lists.
        listed: Vec<String>,
    },
    /// The statement is empty.
    #[error("E-ATTEST-STATEMENT: an attestation needs a non-empty --statement")]
    EmptyStatement,
    /// A statement or fact holds a non-ASCII character; ledger text must be ASCII.
    #[error(
        "E-ATTEST-NON-ASCII: the {what} has a non-ASCII character at position {position} (1-based), {escape}; retype it in ASCII, nothing was recorded"
    )]
    NonAscii {
        /// `statement` or `fact`.
        what: &'static str,
        /// 1-based character position of the first offender.
        position: usize,
        /// The offender as `\u{XXXX}`.
        escape: String,
    },
    /// A fact is not a URL, a commit id or a ticket id.
    #[error(
        "E-ATTEST-FACT: `{fact}` is not an https/http URL, a commit id (7 to 40 hex digits) or a ticket handle or ULID"
    )]
    BadFact {
        /// The fact as given.
        fact: String,
    },
    /// A commit or ticket named by a fact does not exist.
    #[error(
        "E-ATTEST-FACT-MISSING: {kind} `{fact}` does not exist in this repository; nothing was recorded"
    )]
    MissingFact {
        /// `commit` or `ticket`.
        kind: &'static str,
        /// The fact as given.
        fact: String,
    },
    // frob:ticket 01MAMTBGK3DYJY0179CC5P70VP
    /// L1: the commit is not on the base and no base commit that names the ticket carries the same change.
    #[error(
        "E-EVIDENCE-COMMIT-NOT-ON-BASE: commit {commit} is not an ancestor of {base} and no commit on {base} that names the ticket has the same patch; nothing was recorded"
    )]
    CommitNotOnBase {
        /// The commit as resolved.
        commit: String,
        /// The base ref checked against.
        base: String,
    },
    // frob:ticket 01MAMTBGK3DYJY0179CC5P70VP
    /// L2: the commit does not name the ticket and is not the commit of its `land` event.
    #[error(
        "E-EVIDENCE-COMMIT-UNNAMED: commit {commit} does not name ticket {ticket} (no `Frob-Ticket:` trailer, no `ticket <ULID>` or `~<ULID>` in the message, no changelog.d fragment, not its land commit); nothing was recorded"
    )]
    CommitUnnamed {
        /// The commit as resolved.
        commit: String,
        /// The ticket ULID the commit should name.
        ticket: String,
    },
    // frob:ticket 01MAMTBHDXRDBZDGGVS182S5BY
    /// L3: the commit adds no substantive line inside the ticket's scope.
    #[error(
        "E-EVIDENCE-COMMIT-OFF-SCOPE: commit {commit} adds no substantive line inside the scope of the ticket ({scope}); blank lines, comment-only lines, generated and lock files, changelog.d and the ledger do not count; nothing was recorded"
    )]
    CommitOffScope {
        /// The commit as recorded.
        commit: String,
        /// The ticket's scope globs, comma separated.
        scope: String,
    },
    // frob:ticket 01MAMTBHDXRDBZDGGVS182S5BY
    /// L3: a criterion quotes a tracked path the commit does not touch.
    #[error(
        "E-EVIDENCE-COMMIT-OFF-SCOPE: commit {commit} does not touch {path}, which a criterion it is offered for quotes in backticks; nothing was recorded"
    )]
    CommitMissesQuoted {
        /// The commit as recorded.
        commit: String,
        /// The tracked path the criterion quotes.
        path: String,
    },
    // frob:ticket 01MAMTBHDXRDBZDGGVS182S5BY
    /// L4: fewer than half of the commit's substantive scope lines are in the base tip.
    #[error(
        "E-EVIDENCE-COMMIT-GONE: only {surviving} of the {total} substantive lines commit {commit} added in scope are still in the tip of {base}; nothing was recorded"
    )]
    CommitGone {
        /// The commit as recorded.
        commit: String,
        /// The base ref read.
        base: String,
        /// Lines still on the tip.
        surviving: usize,
        /// Substantive lines the commit added in scope.
        total: usize,
    },
    // frob:ticket 01MAMTBHDXRDBZDGGVS182S5BY
    /// L5: a later base commit reverts the commit.
    #[error(
        "E-EVIDENCE-COMMIT-REVERTED: commit {commit} was reverted on {base} by {by}; nothing was recorded"
    )]
    CommitReverted {
        /// The commit as recorded.
        commit: String,
        /// The base ref read.
        base: String,
        /// The reverting commit.
        by: String,
    },
    // frob:ticket 01MAMTBM969N4SD4CW62M8SCPG
    /// M2, M3: a `measured` record names no test tied to the ticket's change.
    #[error(
        "E-EVIDENCE-UNRELATED: record `{reference}` does not bind criteria {criteria} of {handle}: {why}"
    )]
    Unrelated {
        /// The ticket handle.
        handle: String,
        /// The record's reference (the test filter).
        reference: String,
        /// The criteria it was offered for, 1-based, comma separated.
        criteria: String,
        /// Which part of the tie failed.
        why: String,
    },
    // frob:ticket 01MAMTBM969N4SD4CW62M8SCPG
    /// M4: a `measured` record's `head` is not the landed tree of the ticket.
    #[error(
        "E-EVIDENCE-STALE-HEAD: record `{reference}` does not bind criteria {criteria} of {handle}: its head {head} {why}"
    )]
    StaleHead {
        /// The ticket handle.
        handle: String,
        /// The record's reference (the test filter).
        reference: String,
        /// The criteria it was offered for, 1-based, comma separated.
        criteria: String,
        /// The short head sha.
        head: String,
        /// What is wrong with the head.
        why: String,
    },
    // frob:ticket 01MAMTBQPNCVPV8VXC7TCQMY59
    /// `frob test prove` refused or could not run (`evidence-classes.md` section 4).
    #[error("{code}: {message}")]
    Regression {
        /// The stable code (`E-EVIDENCE-REGRESSION-PASSES-BEFORE`, `E-EVIDENCE-REGRESSION-NO-FIX`, ...).
        code: &'static str,
        /// What went wrong.
        message: String,
        /// The exact command or edit that fixes it.
        remedy: String,
    },
    // frob:ticket 01MAMTBMZ7ATAJJD0T98KCBY15
    /// A run summary (`evidence-classes.md` section 5) could not be read, written or found.
    #[error("{code}: {message}")]
    Summary {
        /// The stable code (`E-TESTS-JUNIT`, `E-TESTS-SUMMARY-DIRTY`, `E-EVIDENCE-SUMMARY-MISSING`).
        code: &'static str,
        /// What went wrong.
        message: String,
        /// The exact command or edit that fixes it.
        remedy: String,
    },
    // frob:ticket 01MAMTBQ1PC6MBZYSX7N3R3DHS
    /// The regression test a record names is not shown by the ticket's diff (tier `added`).
    #[error(
        "E-EVIDENCE-REGRESSION-NOT-IN-DIFF: {handle} cannot name `{test}` as its regression test: {why}"
    )]
    RegressionNotInDiff {
        /// The ticket handle.
        handle: String,
        /// The test id given.
        test: String,
        /// What does not hold.
        why: String,
    },
    /// A provider name is not in the provider registry ([`crate::record::Provider::ALL`]).
    #[error(
        "E-EVIDENCE-PROVIDER: `{0}` is not a provider; expected {expected}",
        expected = crate::record::Provider::expected()
    )]
    BadProvider(String),
    /// An acceptance index is zero or beyond the ticket's criteria.
    #[error("E-EVIDENCE-ACCEPTS: {0}")]
    BadAccepts(String),
    /// The evidence index of `fetch` does not exist.
    #[error("E-EVIDENCE-INDEX: {0}")]
    BadIndex(String),
    /// The working directory is not inside a git work tree.
    #[error("E-NOT-A-REPO: {0} is not inside a git work tree")]
    NotARepo(String),
    /// A configured knob is unusable.
    #[error("E-EVIDENCE-CONFIG: {0}")]
    Config(String),
    /// A process could not be started or supervised.
    #[error(transparent)]
    Exec(#[from] gob_exec::ExecError),
    /// The ledger refused or failed.
    #[error(transparent)]
    Ledger(#[from] frob_ledger::LedgerError),
    /// A git read or write failed.
    #[error(transparent)]
    Git(#[from] gob_git::GitError),
    /// A file could not be read or written.
    #[error("E-EVIDENCE-IO: {path}: {source}")]
    Io {
        /// The path involved.
        path: String,
        /// The OS error.
        #[source]
        source: std::io::Error,
    },
    /// An evidence event file is not in the expected shape.
    #[error("E-EVIDENCE-FORMAT: {0}")]
    Malformed(String),
}

impl EvidenceError {
    /// Wrap an I/O failure with the path it concerns.
    pub fn io(path: impl AsRef<std::path::Path>, source: std::io::Error) -> Self {
        Self::Io {
            path: Shown::of(path.as_ref()).to_string(),
            source,
        }
    }

    /// The CLI error: a refusal when the caller can fix it, else internal.
    #[expect(
        clippy::too_many_lines,
        reason = "one flat match mapping every variant to its refusal"
    )]
    // frob:ticket 01M963JBEE5DG72PB4B6SF4XPN
    pub fn into_cli(self) -> CliError {
        use RefusalClass::{GuardNeedsAction, UsageError};
        let refusal = match &self {
            Self::ToolNotAllowed { tool } => Some(
                Refusal::new("E-EVIDENCE-TOOL", GuardNeedsAction, self.to_string()).with_remedy(
                    format!("add \"{tool}\" to [evidence] allowed_tools in frob.toml"),
                ),
            ),
            // frob:ticket 01M7Y5ZP89J1XC63S4448HACSB
            Self::FlagDenied { tool, flag, .. } => Some(
                Refusal::new("E-EVIDENCE-FLAG", UsageError, self.to_string()).with_remedy(format!(
                    "drop `{flag}` from the `{tool}` command; put the setting in the repository's committed config or run a committed script instead"
                )),
            ),
            // frob:ticket 01M8M95BCV3XBEZPT3VBH3Q33S
            Self::ToolMissing { tool } => Some(
                Refusal::new("E-EVIDENCE-TOOL-MISSING", GuardNeedsAction, self.to_string())
                    .with_remedy(format!("install `{tool}` or put it on PATH, then re-run")),
            ),
            Self::Review { code, remedy, .. } => Some(
                Refusal::new(*code, GuardNeedsAction, self.to_string()).with_remedy(remedy.as_str()),
            ),
            Self::NotHuman { .. } => Some(
                Refusal::new("E-ATTEST-NOT-HUMAN", GuardNeedsAction, self.to_string())
                    .with_remedy(
                        "stop and tell the user which criterion needs an attestation; only a person at an interactive terminal can make it, or a listed reviewer agent through `ticket evidence add <ticket> --provider attestation --review --statement TEXT --accepts N` (the base branch must set [review] reviewer and runner and list the reviewer in [evidence] reviewer_agents); an agent never attests its own work",
                    )
                    .requiring_human(),
            ),
            Self::NotAttester { .. } => Some(
                Refusal::new("E-ATTEST-NOT-ATTESTER", GuardNeedsAction, self.to_string())
                    .with_remedy(
                        "the repository owner must list the attesting identity under [evidence] attesters in frob.toml; an agent must not edit that list",
                    )
                    .requiring_human(),
            ),
            Self::EmptyStatement => Some(
                Refusal::new("E-ATTEST-STATEMENT", UsageError, self.to_string())
                    .with_remedy("pass the statement text with --statement"),
            ),
            Self::NonAscii { .. } => Some(
                Refusal::new("E-ATTEST-NON-ASCII", UsageError, self.to_string())
                    .with_remedy("retype the statement or fact using ASCII characters only"),
            ),
            Self::BadFact { .. } => Some(
                Refusal::new("E-ATTEST-FACT", UsageError, self.to_string())
                    .with_remedy("pass each fact as an https URL, a commit id or a ~handle"),
            ),
            Self::MissingFact { kind, .. } => Some(
                Refusal::new("E-ATTEST-FACT-MISSING", GuardNeedsAction, self.to_string())
                    .with_remedy(if *kind == "commit" {
                        "find the commit id with: git log --oneline"
                    } else {
                        "find the ticket handle with: frob ticket list"
                    }),
            ),
            Self::RunnerMissing { missing, runner } => Some(
                Refusal::new("E-EVIDENCE-RUNNER-MISSING", GuardNeedsAction, self.to_string())
                    .with_remedy(if missing == "node" {
                        "install Node.js (https://nodejs.org) so `node --version` runs, then rerun".to_owned()
                    } else if missing == "dotnet" {
                        // frob:ticket 01M44YQWY2SWCH7PS9F9W0WEA9
                        "install the .NET SDK (https://dotnet.microsoft.com/download) so `dotnet --version` runs, or set [evidence.dotnet] path to the dotnet executable, then rerun".to_owned()
                    } else {
                        // frob:ticket 01M9M2RCZZ0Y74VVG3QMSJJXCZ
                        format!("install {runner} in the package (npm install --save-dev {runner}; when package.json already lists it, run `npm install` in this work tree, since node_modules is not shared between ticket worktrees) or on PATH so `{runner} --version` runs, then rerun")
                    }),
            ),
            // frob:ticket 01M9WV753NNREEGXM6K914BFDZ
            Self::BuildFailed { .. } => Some(
                Refusal::new("E-EVIDENCE-BUILD-FAILED", GuardNeedsAction, self.to_string())
                    .with_remedy(
                        "fix the build error named above; for a link error (msvc `link.exe`) run with the project's RUSTUP_TOOLCHAIN and CARGO_TARGET_DIR set, then rerun",
                    ),
            ),
            // frob:ticket 01M4FDPNXX3X842GBA3FP0SDK3
            Self::RunnerError { .. } => Some(runner_error_refusal(self.to_string())),
            // frob:ticket 01M9735HSDZDK67JJMN0Z07R5Z
            Self::Exec(gob_exec::ExecError::NotFound { program }) => Some(
                Refusal::new("E-EVIDENCE-RUNNER-MISSING", GuardNeedsAction, self.to_string())
                    .with_remedy(format!(
                        "install `{program}` (for pytest: pip install pytest) so it is on PATH, or set [tests] python in frob.toml to an interpreter that has it, then rerun"
                    )),
            ),
            // frob:ticket 01M44YQZWPY9W2S61NW7TYPNJQ
            Self::UnityEditor { .. } => Some(
                Refusal::new("E-EVIDENCE-UNITY-EDITOR", GuardNeedsAction, self.to_string())
                    .with_remedy(
                        "install the editor version named in ProjectSettings/ProjectVersion.txt with Unity Hub, or set [evidence.unity] editor in frob.toml to the Unity executable, then rerun",
                    ),
            ),
            // frob:ticket 01M44YQZWPY9W2S61NW7TYPNJQ
            Self::UnityLicense { .. } => Some(
                Refusal::new("E-EVIDENCE-UNITY-LICENSE", GuardNeedsAction, self.to_string())
                    .with_remedy(
                        "sign in to Unity Hub and activate a license for this editor version (or provide a serial with -serial / a floating license server), then rerun",
                    ),
            ),
            // frob:ticket 01M44YQZWPY9W2S61NW7TYPNJQ
            Self::UnityProjectOpen { .. } => Some(
                Refusal::new("E-EVIDENCE-UNITY-OPEN", GuardNeedsAction, self.to_string())
                    .with_remedy(
                        "close the Unity editor (or the other batch run) that has the project open, then rerun",
                    ),
            ),
            Self::FileNotCommitted { path, .. } => Some(file_uncommitted_refusal(path, self.to_string())),
            // frob:ticket 01MAMTBGK3DYJY0179CC5P70VP
            Self::CommitNotOnBase { base, .. } => Some(
                Refusal::new("E-EVIDENCE-COMMIT-NOT-ON-BASE", GuardNeedsAction, self.to_string())
                    .with_remedy(format!(
                        "land the work first (frob land <ticket>), or cite the commit on {base} that carries the change: git log --oneline --grep <ticket ULID> {base}, then rerun with --commit SHA"
                    )),
            ),
            // frob:ticket 01MAMTBGK3DYJY0179CC5P70VP
            Self::CommitUnnamed { ticket, .. } => Some(
                Refusal::new("E-EVIDENCE-COMMIT-UNNAMED", GuardNeedsAction, self.to_string())
                    .with_remedy(format!(
                        "cite a commit whose message has the trailer `Frob-Ticket: {ticket}` (find them with: git log --oneline --grep {ticket}), or omit --commit to use the ticket's land commit"
                    )),
            ),
            // frob:ticket 01MAMTBHDXRDBZDGGVS182S5BY
            Self::CommitOffScope { .. } => Some(
                Refusal::new("E-EVIDENCE-COMMIT-OFF-SCOPE", GuardNeedsAction, self.to_string())
                    .with_remedy(
                        "cite the commit that changed the ticket's own files (frob ticket show <ticket> lists the scope; git log --oneline -- <scope path>), or widen the scope with frob ticket update <ticket> --add-scope GLOB if the work really lives elsewhere",
                    ),
            ),
            // frob:ticket 01MAMTBHDXRDBZDGGVS182S5BY
            Self::CommitMissesQuoted { .. } => Some(
                Refusal::new("E-EVIDENCE-COMMIT-OFF-SCOPE", GuardNeedsAction, self.to_string())
                    .with_remedy(self.commit_remedy()),
            ),
            // frob:ticket 01MAMTBHDXRDBZDGGVS182S5BY
            Self::CommitGone { base, .. } => Some(
                Refusal::new("E-EVIDENCE-COMMIT-GONE", GuardNeedsAction, self.to_string())
                    .with_remedy(format!(
                        "the change was rewritten away; cite the newer commit on {base} that carries it (git log --oneline -- <scope path>), or use a measured provider such as a test run instead of `commit`"
                    )),
            ),
            // frob:ticket 01MAMTBHDXRDBZDGGVS182S5BY
            Self::CommitReverted { by, .. } => Some(
                Refusal::new("E-EVIDENCE-COMMIT-REVERTED", GuardNeedsAction, self.to_string())
                    .with_remedy(format!(
                        "the revert {by} undid the work; land it again in a new commit and cite that one with --commit SHA, or open a new ticket if the revert was intended"
                    )),
            ),
            // frob:ticket 01MAMTBQPNCVPV8VXC7TCQMY59
            // frob:ticket 01MAMTBMZ7ATAJJD0T98KCBY15
            Self::Regression { code, remedy, .. } | Self::Summary { code, remedy, .. } => Some(
                Refusal::new(*code, GuardNeedsAction, self.to_string()).with_remedy(remedy.clone()),
            ),
            // frob:ticket 01MAMTBM969N4SD4CW62M8SCPG
            Self::Unrelated { .. } => Some(
                Refusal::new("E-EVIDENCE-UNRELATED", GuardNeedsAction, self.to_string())
                    .with_remedy(self.tie_remedy()),
            ),
            // frob:ticket 01MAMTBM969N4SD4CW62M8SCPG
            Self::StaleHead { .. } => Some(
                Refusal::new("E-EVIDENCE-STALE-HEAD", GuardNeedsAction, self.to_string())
                    .with_remedy(self.tie_remedy()),
            ),
            // frob:ticket 01MAMTBQ1PC6MBZYSX7N3R3DHS
            Self::RegressionNotInDiff { handle, .. } => Some(
                Refusal::new(
                    "E-EVIDENCE-REGRESSION-NOT-IN-DIFF",
                    GuardNeedsAction,
                    self.to_string(),
                )
                .with_remedy(format!(
                    "add or change a test in the ticket's diff that covers the bug, run it, and name it: frob ticket evidence add {handle} --provider nextest --ref 'test(=<exact test id>)' --accepts N --regression-test <exact test id>; or, audited, frob ticket close {handle} --outcome fixed --no-regression KIND --reason TEXT"
                )),
            ),
            Self::BadReference(_) | Self::BadProvider(_) | Self::BadAccepts(_) => {
                Some(Refusal::new(code_of(&self), UsageError, self.to_string()))
            }
            Self::NoTestsMatched { filter } => Some(
                Refusal::new("E-EVIDENCE-NO-TESTS", UsageError, self.to_string()).with_remedy(
                    format!(
                        "list the test names the filter can match with: cargo nextest list {filter} (nextest) or pytest --collect-only -q {filter} (pytest)"
                    ),
                ),
            ),
            Self::NotExecuted { .. } => Some(not_executed_refusal(self.to_string())),
            Self::BadIndex(_) => Some(
                Refusal::new("E-EVIDENCE-INDEX", GuardNeedsAction, self.to_string())
                    .with_command(RemedyCommand::new("frob", "ticket evidence list").arg("<ticket>")),
            ),
            Self::NotARepo(_) => Some(
                Refusal::new("E-NOT-A-REPO", GuardNeedsAction, self.to_string())
                    .with_remedy("git init"),
            ),
            Self::Config(_) => Some(
                Refusal::new("E-EVIDENCE-CONFIG", GuardNeedsAction, self.to_string())
                    .with_remedy("fix the [evidence] table in frob.toml"),
            ),
            Self::Ledger(e) => e.to_refusal(),
            // frob:ticket 01M963JBEE5DG72PB4B6SF4XPN
            Self::Git(gob_git::GitError::NoIdentity) => {
                Some(frob_ledger::LedgerError::identity_refusal())
            }
            Self::Io { path, source } if source.kind() == std::io::ErrorKind::NotFound => Some(
                Refusal::new("E-EVIDENCE-FILE-MISSING", GuardNeedsAction, self.to_string())
                    .with_remedy(format!(
                        "check the spelling of `{path}` (paths are relative to the repository root), commit the file, then rerun"
                    )),
            ),
            Self::Git(_) | Self::Exec(_) | Self::Io { .. } | Self::Malformed(_) => None,
        };
        match refusal {
            Some(r) => r.into(),
            None => CliError::internal(self),
        }
    }
}

// frob:ticket 01M5MMEYZXZW5MNXSTMZ9F7SRN
/// The refusal text for an attestation without a person: the reasons, then the providers an agent may use instead.
fn not_human_message(reasons: &[String]) -> String {
    format!(
        "E-ATTEST-NOT-HUMAN: an attestation is a person's statement; refused because {}; an agent can record evidence with the measuring providers: {}",
        reasons.join("; "),
        crate::record::Provider::agent_usable().join(", ")
    )
}

fn not_attester_message(identity: Option<&String>, listed: &[String]) -> String {
    let who = identity.map_or_else(
        || "no git user.email is set".to_owned(),
        |i| format!("`{i}` is not an attester"),
    );
    let list = if listed.is_empty() {
        "[evidence] attesters is empty, so nobody may attest (frob init and frob config sync write the repository owner's git user.email there)".to_owned()
    } else {
        format!("[evidence] attesters lists {}", listed.join(", "))
    };
    format!("E-ATTEST-NOT-ATTESTER: {who}; {list}")
}

impl EvidenceError {
    // frob:ticket 01MAMTBM969N4SD4CW62M8SCPG
    /// The command that fixes a tie failure (M2 to M4); empty for other errors.
    fn tie_remedy(&self) -> String {
        match self {
            Self::Unrelated { handle, .. } => format!(
                "run a test that covers the change and record it: frob ticket evidence add {handle} --provider nextest --ref <filter naming a test the ticket adds> --accepts N; or put `// frob:tests <path or symbol the ticket changed>` above the covering test (a record over more tests than [pm.evidence] max_tests_per_criterion counts only through such a test or one the ticket adds); frob test run <ref> records a run"
            ),
            Self::StaleHead { handle, .. } => format!(
                "re-measure on the landed tree, then record it: frob test run --base <base ref>, or frob ticket evidence add {handle} --provider nextest --ref <filter> --accepts N from a checkout of the base; a head off the base binds only when its patch equals the ticket's commits on the base"
            ),
            _ => String::new(),
        }
    }

    // frob:ticket 01MAMTBHDXRDBZDGGVS182S5BY
    /// The remedy of a `commit` provider check failure (L3 to L5) met at close or land; empty for other errors.
    fn commit_remedy(&self) -> String {
        match self {
            Self::CommitOffScope { .. } | Self::CommitMissesQuoted { .. } => "cite the commit that changed the ticket's own files and every path its criteria quote (frob ticket show <ticket> lists the scope), or widen the scope with frob ticket update <ticket> --add-scope GLOB; then frob ticket evidence add <ticket> --provider commit --commit SHA --accepts N".to_owned(),
            Self::CommitGone { base, .. } => format!("the change was rewritten away; cite the newer commit on {base} that carries it, or use a measured provider such as a test run instead of `commit`"),
            Self::CommitReverted { by, .. } => format!("the revert {by} undid the work; land it again in a new commit and cite that one with --commit SHA, or open a new ticket if the revert was intended"),
            _ => String::new(),
        }
    }

    // frob:ticket 01MAMTBM969N4SD4CW62M8SCPG
    // frob:ticket 01MAMTBHDXRDBZDGGVS182S5BY
    /// This tie (M2 to M4) or `commit` check (L3 to L5) failure as a close guard failure; `None` for any other error.
    pub fn guard_failure(&self) -> Option<frob_ledger::guards::GuardFailure> {
        let (code, remedy) = match self {
            Self::Unrelated { .. } => ("E-EVIDENCE-UNRELATED", self.tie_remedy()),
            Self::StaleHead { .. } => ("E-EVIDENCE-STALE-HEAD", self.tie_remedy()),
            Self::CommitOffScope { .. } | Self::CommitMissesQuoted { .. } => {
                ("E-EVIDENCE-COMMIT-OFF-SCOPE", self.commit_remedy())
            }
            Self::CommitGone { .. } => ("E-EVIDENCE-COMMIT-GONE", self.commit_remedy()),
            Self::CommitReverted { .. } => ("E-EVIDENCE-COMMIT-REVERTED", self.commit_remedy()),
            _ => return None,
        };
        Some(frob_ledger::guards::GuardFailure {
            code: code.to_owned(),
            message: self.to_string(),
            remedy: Some(remedy),
        })
    }
}

fn code_of(e: &EvidenceError) -> &'static str {
    match e {
        EvidenceError::BadReference(_) => "E-EVIDENCE-REF",
        EvidenceError::BadProvider(_) => "E-EVIDENCE-PROVIDER",
        _ => "E-EVIDENCE-ACCEPTS",
    }
}

/// The result type of this crate.
pub type Result<T> = std::result::Result<T, EvidenceError>;

// frob:ticket 01M3DG64CNAZ8K50HQ046VKHER
/// The refusal for a green run that executed no test.
fn not_executed_refusal(message: String) -> Refusal {
    Refusal::new("E-EVIDENCE-NOT-EXECUTED", RefusalClass::UsageError, message).with_remedy(
        "make the filter select a test that runs and passes (a skipped test is not evidence); check the runner's name-filter syntax",
    )
}

// frob:ticket 01M4FDPNXX3X842GBA3FP0SDK3
/// The refusal for a pytest run that could not run the tests.
fn runner_error_refusal(message: String) -> Refusal {
    Refusal::new("E-EVIDENCE-RUNNER-ERROR", RefusalClass::GuardNeedsAction, message).with_remedy(
        "fix the collection or import error named above (is the project importable by the pytest interpreter? set [tests] python in frob.toml), then rerun",
    )
}

// frob:ticket 01M4HW9GZT9T70NGGAHAH1CKJF
/// The refusal for file evidence that is not committed content, naming both ways out.
fn file_uncommitted_refusal(path: &str, message: String) -> Refusal {
    Refusal::new("E-EVIDENCE-FILE-UNCOMMITTED", RefusalClass::GuardNeedsAction, message).with_remedy(
        format!(
            "commit `{path}` (git add and git commit, and un-ignore it if gitignored) and rerun, or record the measurement with command evidence instead: --provider command"
        ),
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    // frob:tests crates/frob-evidence/src/error.rs::EvidenceError.into_cli
    // frob:ticket 01M9735HSDZDK67JJMN0Z07R5Z
    #[test]
    fn a_missing_pytest_is_a_refusal_with_an_install_remedy_not_internal() {
        let e = EvidenceError::Exec(gob_exec::ExecError::NotFound {
            program: "pytest".to_owned(),
        });
        match e.into_cli() {
            CliError::Refusal(r) => {
                assert_eq!(r.code, "E-EVIDENCE-RUNNER-MISSING");
                assert!(r.remedy.is_some_and(|m| m.contains("pip install pytest")));
            }
            other => panic!("expected a refusal, got {other:?}"),
        }
    }

    // frob:tests crates/frob-evidence/src/error.rs::EvidenceError.into_cli
    // frob:ticket 01M9M2RCZZ0Y74VVG3QMSJJXCZ
    #[test]
    fn a_missing_vitest_remedy_says_to_npm_install_in_the_work_tree() {
        let e = EvidenceError::RunnerMissing {
            missing: "vitest".to_owned(),
            runner: "vitest".to_owned(),
        };
        match e.into_cli() {
            CliError::Refusal(r) => {
                let remedy = r.remedy.unwrap_or_default();
                assert!(
                    remedy.contains("run `npm install` in this work tree"),
                    "{remedy}"
                );
            }
            other => panic!("expected a refusal, got {other:?}"),
        }
    }

    // frob:tests crates/frob-evidence/src/error.rs::EvidenceError.into_cli
    // frob:ticket 01M963JBEE5DG72PB4B6SF4XPN
    #[test]
    fn a_missing_evidence_file_is_a_refusal_with_a_remedy_not_internal() {
        let e = EvidenceError::io(
            "nothere.txt",
            std::io::Error::from(std::io::ErrorKind::NotFound),
        );
        match e.into_cli() {
            CliError::Refusal(r) => {
                assert_eq!(r.code, "E-EVIDENCE-FILE-MISSING");
                assert!(r.remedy.is_some_and(|m| m.contains("nothere.txt")));
            }
            other => panic!("expected a refusal, got {other:?}"),
        }
    }
}
