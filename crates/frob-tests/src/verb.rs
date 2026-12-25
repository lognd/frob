//! The `test run` verb: `frob test run --base <ref> [--all] [--dry-run]`.

use frob_evidence::guard::command_evidence;
use frob_evidence::provider::{build_record, pytest_runner};
use frob_evidence::{EvidenceError, Workspace, events};
use gob_cli::clap::ArgMatches;
use gob_cli::{CliError, Command, Context, Outcome, Payload};
use gob_diagnostics::RemedyCommand;
use schemars::JsonSchema;
use serde::Serialize;

use crate::error::TestsError;
use crate::lease::lease_ticket;
// frob:ticket 01M4CTTRCCJMVJDYVEJZWTT8J3
use crate::run::{RunOptions, RunReport, failure_cause, run};
use crate::select::{Framework, TestTarget, select_tests};
use crate::summary_verb::{write_run_summary, written_note};
use crate::touched::{TouchedSet, build_repo_graph, bump_mtimes, touched_set};

/// The evidence event a run appended to the leased ticket.
#[derive(Debug, Clone, Serialize, JsonSchema)]
pub struct EvidenceAdded {
    /// The ticket's handle with `~`.
    pub ticket: String,
    /// The new event's id.
    pub event: String,
    /// The ledger commit holding it.
    pub commit: String,
}

// frob:ticket 01M9GMH3YGY83QZM9W7QB2P78J
/// The languages among `files` that have no test selection (Go, Java, C, C++), by file extension, each once.
fn unselectable_languages(files: &[String]) -> Vec<&'static str> {
    const BY_EXT: &[(&str, &str)] = &[
        ("go", "Go"),
        ("java", "Java"),
        ("c", "C"),
        ("h", "C"),
        ("cc", "C++"),
        ("cpp", "C++"),
        ("hpp", "C++"),
    ];
    let mut out: Vec<&'static str> = Vec::new();
    for file in files {
        let ext = file.rsplit_once('.').map_or("", |(_, e)| e);
        if let Some((_, lang)) = BY_EXT.iter().find(|(e, _)| e.eq_ignore_ascii_case(ext))
            && !out.contains(lang)
        {
            out.push(lang);
        }
    }
    out
}

// frob:ticket 01M9GMH3YGY83QZM9W7QB2P78J
// frob:ticket 01M9R5HB8BWCAVWPSTM1JPCB3Z
/// The warning when selection found no tests: plain when the touched files are all selectable languages, and naming the languages `frob test run` cannot select for otherwise.
fn nothing_selected_warning(touched: &[String]) -> String {
    let base = "no tests reach the touched set; nothing was run";
    let langs = unselectable_languages(touched);
    if langs.is_empty() {
        return base.to_owned();
    }
    format!(
        "{base}. `frob test run` selects tests for Rust, Python, TypeScript/JavaScript and C# only, so touched {} files cannot be mapped to tests; run that language's own test command through a `command` evidence provider (see docs/guides/coverage.md#6-languages-without-a-provider)",
        langs.join(", ")
    )
}

// frob:ticket 01MA5Z17XE8CJTEA2E22NTKGVJ
/// Why selection found nothing: no change against `base`, or the touched files reach no test.
fn nothing_selected_reason(base: Option<&str>, touched: &[String]) -> String {
    const SHOWN: usize = 5;
    if touched.is_empty() {
        return format!(
            "nothing differs from {}, so there is no change to select tests for",
            base.unwrap_or("the base")
        );
    }
    let listed = touched
        .iter()
        .take(SHOWN)
        .map(String::as_str)
        .collect::<Vec<_>>()
        .join(", ");
    let more = touched.len().saturating_sub(SHOWN);
    let tail = if more > 0 {
        format!(" and {more} more")
    } else {
        String::new()
    };
    format!(
        "no test reaches the {} touched file(s): {listed}{tail}",
        touched.len()
    )
}

// frob:ticket 01MA5Z17XE8CJTEA2E22NTKGVJ
/// The `ticket evidence add --provider command` line for the ticket this worktree leases (`<ticket>` without a
/// lease), offered for every criterion when the ticket has any.
fn command_evidence_line(ws: &Workspace) -> RemedyCommand {
    let leased = lease_ticket(ws.ledger.repo().common_dir(), &ws.root)
        .and_then(|reference| ws.ledger.resolve(&reference).ok())
        .and_then(|id| ws.ledger.show(id).ok());
    match leased {
        Some(view) => command_evidence(
            &view.summary.handle,
            !view.ticket.front.acceptance.is_empty(),
        ),
        None => command_evidence("<ticket>", true),
    }
}

// frob:ticket 01MA5Z17XE8CJTEA2E22NTKGVJ
/// The payload of a run that selected nothing: why, and the evidence line to run instead as the next command.
fn nothing_selected(
    ws: &Workspace,
    data: TestData,
    mut warnings: Vec<String>,
) -> Payload<TestData> {
    warnings.push(nothing_selected_warning(&data.touched.files));
    let next = command_evidence_line(ws);
    warnings.push(format!(
        "{}; record the check you ran instead with `{}`",
        nothing_selected_reason(data.base.as_deref(), &data.touched.files),
        next.render()
    ));
    with_warnings(data, warnings).with_next(next)
}

/// The failing test names for the refusal message, or a note that none were captured.
fn failed_names(failed: &[String]) -> String {
    if failed.is_empty() {
        "no failing test name captured".to_owned()
    } else {
        failed.join(", ")
    }
}

// frob:ticket 01M4CTTYH76JQASEJJQC02YD0F
/// Whether `run` becomes an evidence event: a pass always, a failure only under `--record-failures`.
fn recordable(run: &crate::run::FrameworkRun, record_failures: bool) -> bool {
    run.capture.passed || record_failures
}

/// Output of `frob test run`.
#[derive(Debug, Clone, Serialize, JsonSchema)]
pub struct TestData {
    /// The base ref the touched set was computed against (absent with `--all`).
    pub base: Option<String>,
    /// True when nothing was run.
    pub dry_run: bool,
    /// The touched set the selection came from.
    pub touched: TouchedSet,
    /// The selected tests.
    pub selected: Vec<TestTarget>,
    /// One plan line per selected test (`package test_path` for nextest, `pytest node_id`, `dotnet project id`, `unity assembly id`).
    pub plan: Vec<String>,
    // frob:ticket 01M4FDPNXX3X842GBA3FP0SDK3
    /// How pytest would be started (`.venv/bin/python -m pytest`, `[tests] python`, or `pytest`); absent when no Python test is planned.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub pytest_runner: Option<String>,
    /// Whether any runner ran.
    pub ran: bool,
    /// The verdict, when it ran.
    pub passed: Option<bool>,
    /// Names of the tests that executed.
    pub executed: Vec<String>,
    /// Names of the tests that failed, timed out or crashed.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub failed: Vec<String>,
    // frob:ticket 01M5B28YM1QJJ5PCZ7SJ5VX9W8
    /// Skipped, xfailed and xpassed counts, a distinct state from a pass (absent when all zero).
    #[serde(
        default,
        skip_serializing_if = "frob_evidence::NonPassingCounts::is_zero"
    )]
    pub non_passing: frob_evidence::NonPassingCounts,
    /// The first evidence event, when the run happened in a lease-holding worktree.
    pub evidence: Option<EvidenceAdded>,
    /// Every evidence event appended, one per runner that ran (nextest, then pytest).
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub evidence_all: Vec<EvidenceAdded>,
    // frob:ticket 01MAMTBMZ7ATAJJD0T98KCBY15
    /// The run summary this run wrote at `HEAD` (absent when none could be written; a warning says why).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub summary: Option<frob_evidence::summary::Header>,
}

// frob:ticket 01MADZCXGPZT31WX5RKMDVE2B2
/// Run only the tests that reach the files changed against a base, and record the evidence.
#[derive(Debug, Clone, gob_cli::Command)]
#[command(
    verb = "test run",
    next = "land <ticket>",
    topic = "tickets",
    example = "test run --base main",
    product = "frob",
    dry_run,
    exits(ok, negative, refused, usage, internal)
)]
pub struct TestVerb {
    base: Option<String>,
    all: bool,
    record_failures: bool,
}

/// The payload of `data` carrying `warnings`.
fn with_warnings(data: TestData, warnings: Vec<String>) -> Payload<TestData> {
    let mut payload = Payload::new(data);
    payload.warnings = warnings;
    payload
}

// frob:ticket 01M43A5MA7GRAACT7E0M525Y1M
/// Append one evidence event per run to the ticket the worktree's lease names; empty (with a warning) without one.
///
/// # Errors
///
/// The CLI error of a failed store or ledger append.
fn record_runs(
    ws: &Workspace,
    report: &RunReport,
    record_failures: bool,
    warnings: &mut Vec<String>,
) -> Result<Vec<EvidenceAdded>, CliError> {
    let repo = ws.ledger.repo();
    let mut recorded: Vec<EvidenceAdded> = Vec::new();
    match lease_ticket(repo.common_dir(), &ws.root) {
        Some(reference) => match ws.ledger.resolve(&reference) {
            Ok(id) => {
                let handle = ws
                    .ledger
                    .show(id)
                    .map_or_else(|_| reference.clone(), |v| v.summary.handle);
                for one in &report.runs {
                    // frob:ticket 01M4CTTYH76JQASEJJQC02YD0F
                    if !recordable(one, record_failures) {
                        tracing::info!(
                            framework = ?one.framework,
                            "failing run not recorded (no ledger commit); pass --record-failures to keep it"
                        );
                        continue;
                    }
                    // frob:ticket 01M41PM9TCJ8MJQREJ733PZ67A
                    let record = build_record(
                        &ws.store,
                        &ws.scrub(),
                        one.provider(),
                        &one.reference(),
                        &one.capture,
                        &[],
                        ws.ledger.clock().now(),
                    )
                    .map_err(EvidenceError::into_cli)?;
                    let appended = events::append(&ws.ledger, id, &record)
                        .map_err(EvidenceError::into_cli)?;
                    recorded.push(EvidenceAdded {
                        ticket: handle.clone(),
                        event: appended.event.to_string(),
                        commit: appended.commit.to_string(),
                    });
                }
            }
            Err(e) => {
                tracing::warn!(error = %e, reference, "lease names an unknown ticket; no evidence recorded");
                warnings.push(format!("lease ticket `{reference}` not found; no evidence recorded"));
            }
        },
        None => warnings.push(
            "not in a lease-holding worktree; no evidence recorded (use `frob ticket evidence add`)"
                .to_owned(),
        ),
    }
    Ok(recorded)
}

/// The flags of `test`, declared once.
#[derive(Debug, Clone, clap::Args)]
#[command(about = None, long_about = None)]
struct TestArgs {
    #[arg(
        long,
        value_name = "REF",
        help = "Ref to diff the work tree against (required unless --all)"
    )]
    base: Option<String>,
    #[arg(
        long,
        help = "Run every test of the workspace instead of the touched set"
    )]
    all: bool,
    #[arg(
        long,
        help = "Also record failing runs as evidence (each is one ledger commit; by default only passing runs are recorded)"
    )]
    record_failures: bool,
}

// frob:ticket 01MAMTBMZ7ATAJJD0T98KCBY15
/// The outcome of a finished run: the data when every test passed, else the negative result naming what failed.
fn finish(
    report: &RunReport,
    data: TestData,
    warnings: Vec<String>,
    summary_note: &str,
) -> Outcome<TestData> {
    if report.passed() {
        let mut payload = Payload::new(data);
        payload.warnings = warnings;
        Ok(payload)
    } else {
        // frob:ticket 01M4CTTRCCJMVJDYVEJZWTT8J3
        let cause = failure_cause(report);
        Err(CliError::Negative(format!(
            "tests failed ({} executed, exit {:?}): {}{}{summary_note}\n{cause}",
            data.executed.len(),
            report.exit_code(),
            failed_names(&data.failed),
            data.evidence.as_ref().map_or_else(
                || "; not recorded as evidence (pass --record-failures to keep failing runs)"
                    .to_owned(),
                |e| format!(
                    "; evidence {} recorded on {} (see `frob ticket evidence list {}`)",
                    e.event, e.ticket, e.ticket
                )
            )
        )))
    }
}

impl Command for TestVerb {
    type Data = TestData;

    fn configure(cmd: gob_cli::clap::Command) -> gob_cli::clap::Command {
        gob_cli::augment::<TestArgs>(cmd)
    }

    fn from_matches(m: &ArgMatches) -> Result<Self, CliError> {
        let TestArgs {
            base,
            all,
            record_failures,
        } = gob_cli::parse::<TestArgs>(m)?;
        // A missing --base is resolved in `run`: a leased worktree supplies the base its lease pinned.
        Ok(Self {
            base,
            all,
            record_failures,
        })
    }

    // frob:ticket 01M9GMH3YGY83QZM9W7QB2P78J
    // frob:ticket 01M9NNEE940FY8GG0M8DTWN9WW
    fn run(&self, ctx: &Context) -> Outcome<TestData> {
        let ws = Workspace::open(&ctx.cwd, ctx.clock.clone()).map_err(EvidenceError::into_cli)?;
        frob_lease::heartbeat(&ctx.cwd, ctx.clock.clone());
        let repo = ws.ledger.repo();
        let (base, inferred) = resolve_base(self.base.as_deref(), self.all, repo, ctx)?;
        let (touched, selected) = match (&base, self.all) {
            (Some(base), false) => {
                let base = &claim_base(&ws, base, ctx);
                let graph = build_repo_graph(&ws.root).map_err(TestsError::into_cli)?;
                let touched = touched_set(repo, &graph, base).map_err(TestsError::into_cli)?;
                let selected = select_tests(&ws.root, &graph, &touched);
                (touched, selected)
            }
            _ => (TouchedSet::default(), Vec::new()),
        };
        let plan: Vec<String> = selected.iter().map(TestTarget::plan_line).collect();
        let mut data = TestData {
            base: base.clone(),
            dry_run: ctx.dry_run,
            touched,
            selected,
            plan,
            pytest_runner: None,
            ran: false,
            passed: None,
            executed: Vec::new(),
            failed: Vec::new(),
            non_passing: frob_evidence::NonPassingCounts::default(),
            evidence: None,
            evidence_all: Vec::new(),
            summary: None,
        };
        let mut warnings: Vec<String> = data
            .touched
            .selection_findings()
            .into_iter()
            .map(|f| format!("unresolved {}: {}", f.rule, f.message))
            .collect();
        warnings.extend(inferred_note(inferred, base.as_deref()));
        // frob:ticket 01M4FDPNXX3X842GBA3FP0SDK3
        if self.all
            || data
                .selected
                .iter()
                .any(|t| t.framework == Framework::Pytest)
        {
            let launcher = pytest_runner(&ws.root, &ws.tests.python);
            tracing::info!(runner = launcher.label(), "resolved the pytest runner");
            data.pytest_runner = Some(launcher.label().to_owned());
        }
        if ctx.dry_run {
            tracing::info!(selected = data.selected.len(), "dry run: nothing executed");
            return Ok(with_warnings(data, warnings));
        }
        if !self.all && data.selected.is_empty() {
            tracing::info!("no tests reach the touched set; nothing to run");
            return Ok(nothing_selected(&ws, data, warnings));
        }
        let mut opts = RunOptions::new(
            ws.root.clone(),
            ws.timeout(),
            ws.evidence.nextest_profile.clone(),
            ws.evidence.allowed_tools.clone(),
            self.all,
        );
        // frob:ticket 01M44YQXBGJW1VKDF64YJ5RTJ6
        opts.dotnet_path.clone_from(&ws.dotnet.path);
        apply_tests_table(&mut opts, &ws);
        // frob:ticket 01M44YR0AAJ0X0BGXX7F17DMKH
        opts.unity_editor.clone_from(&ws.unity.editor);
        let ran = run(&ws.runner(), &data.selected, &opts);
        // frob:ticket 01M4VN38GBQAPJWK0FZPSDN1CC
        if base.is_some() {
            bump_mtimes(&ws.root, &data.touched.files);
        }
        let report = ran.map_err(TestsError::into_cli)?;
        data.ran = true;
        data.passed = Some(report.passed());
        data.executed = report.executed();
        data.failed = report.failed();
        data.non_passing = report.non_passing();
        let recorded = record_runs(&ws, &report, self.record_failures, &mut warnings)?;
        data.evidence = recorded.first().cloned();
        data.evidence_all = recorded;
        // frob:ticket 01MAMTBMZ7ATAJJD0T98KCBY15
        let mut summary_note = String::new();
        match write_run_summary(&ws, &report, self.all) {
            Ok(header) => {
                summary_note = format!("; {}", written_note(&header));
                data.summary = Some(header);
            }
            Err(why) => warnings.push(why),
        }
        finish(&report, data, warnings, &summary_note)
    }
}

// frob:ticket 01M4W7KGANMJNZYEBTTNW7Q9WN
/// Copy the `[tests]` table (python, non-passing counts, rust exclusions) into the run options.
fn apply_tests_table(opts: &mut RunOptions, ws: &Workspace) {
    // frob:ticket 01M4FDPNXX3X842GBA3FP0SDK3
    opts.python.clone_from(&ws.tests.python);
    // frob:ticket 01M5B28YM1QJJ5PCZ7SJ5VX9W8
    opts.non_passing_counts
        .clone_from(&ws.tests.non_passing_counts);
    opts.rust_exclude.clone_from(&ws.tests.rust_exclude);
}

/// The base to diff against: `base`, unless it names the current commit and `work --here` pinned an earlier one on this checkout's lease (frob:ticket 01M4CTV0F8HWA7DPXYYDBE4TDJ).
fn claim_base(ws: &Workspace, base: &str, ctx: &Context) -> String {
    if is_head(ws.ledger.repo(), base) {
        pinned_base(ws.ledger.repo(), base, ctx)
    } else {
        base.to_owned()
    }
}

/// The base `test` diffs against and whether it was inferred: the given `--base`, else (without `--all`) the
/// commit this checkout's lease pinned; a usage error when neither exists.
// frob:ticket 01M9NNEE940FY8GG0M8DTWN9WW
fn resolve_base(
    given: Option<&str>,
    all: bool,
    repo: &gob_git::Repo,
    ctx: &Context,
) -> Result<(Option<String>, bool), CliError> {
    if given.is_some() || all {
        return Ok((given.map(str::to_owned), false));
    }
    let pinned = frob_lease::open_store_from_repo(repo, ctx.clock.clone())
        .ok()
        .and_then(|(store, root)| store.base_for_worktree(&root).ok().flatten());
    match pinned {
        Some(p) => Ok((Some(p), true)),
        None => Err(CliError::Usage(
            "test needs --base <ref> (or --all); this checkout has no lease that pinned one"
                .to_owned(),
        )),
    }
}

/// The warning that says which base was used when `--base` was not given.
// frob:ticket 01M9NNEE940FY8GG0M8DTWN9WW
fn inferred_note(inferred: bool, base: Option<&str>) -> Option<String> {
    let b = base.filter(|_| inferred)?;
    Some(format!(
        "no --base given; using the base this lease pinned ({b})"
    ))
}

/// True when `base` names the current commit.
fn is_head(repo: &gob_git::Repo, base: &str) -> bool {
    matches!(
        (repo.rev_parse(base), repo.rev_parse("HEAD")),
        (Ok(a), Ok(b)) if a == b
    )
}

/// The commit this checkout's lease started from, or `base` when there is none.
fn pinned_base(repo: &gob_git::Repo, base: &str, ctx: &Context) -> String {
    let pinned = frob_lease::open_store_from_repo(repo, ctx.clock.clone())
        .map_err(|e| e.to_string())
        .and_then(|(store, root)| store.base_for_worktree(&root).map_err(|e| e.to_string()));
    match pinned {
        Ok(Some(pinned)) => {
            tracing::info!(
                base,
                pinned,
                "base is the current commit; using the commit the claim started from"
            );
            pinned
        }
        Ok(None) => base.to_owned(),
        Err(err) => {
            tracing::debug!(%err, "no lease base lookup; using the given base");
            base.to_owned()
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::run::FrameworkRun;
    use frob_evidence::NonPassing;
    use frob_evidence::provider::Capture;

    fn run(passed: bool) -> FrameworkRun {
        FrameworkRun {
            framework: Framework::Nextest,
            args: Vec::new(),
            member: String::new(),
            capture: Capture {
                exit_code: Some(i32::from(!passed)),
                passed,
                measured: true,
                tests: Vec::new(),
                failed_tests: Vec::new(),
                non_passing: NonPassing::default(),
                transcript: String::new(),
            },
        }
    }

    // frob:ticket 01M9GMH3YGY83QZM9W7QB2P78J
    // frob:tests crates/frob-tests/src/verb.rs::nothing_selected_warning
    // frob:tests crates/frob-tests/src/verb.rs::unselectable_languages
    #[test]
    fn an_empty_selection_without_unselectable_files_is_plain() {
        let plain = nothing_selected_warning(&["src/lib.rs".to_owned()]);
        assert_eq!(plain, "no tests reach the touched set; nothing was run");
    }

    // frob:ticket 01M9GMH3YGY83QZM9W7QB2P78J
    // frob:tests crates/frob-tests/src/verb.rs::nothing_selected_warning
    // frob:tests crates/frob-tests/src/verb.rs::unselectable_languages
    #[test]
    fn an_empty_selection_names_the_languages_it_cannot_select_for() {
        let files = [
            "a/main.go".to_owned(),
            "b.go".to_owned(),
            "A.java".to_owned(),
        ];
        let text = nothing_selected_warning(&files);
        assert!(
            text.starts_with("no tests reach the touched set; nothing was run."),
            "{text}"
        );
        assert!(text.contains("touched Go, Java files"), "{text}");
    }

    // frob:ticket 01M9R5HB8BWCAVWPSTM1JPCB3Z
    // frob:tests crates/frob-tests/src/verb.rs::nothing_selected_warning
    #[test]
    fn the_unselectable_warning_links_the_recipe_section_of_the_coverage_guide() {
        let text = nothing_selected_warning(&["A.java".to_owned()]);
        assert!(
            text.contains("docs/guides/coverage.md#6-languages-without-a-provider"),
            "{text}"
        );
        let guide = std::fs::read_to_string(
            std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../../docs/guides/coverage.md"),
        )
        .expect("coverage guide");
        assert!(guide.contains("\n## 6. Languages without a provider\n"));
        assert!(
            guide.contains("--provider command"),
            "the guide has a recipe"
        );
    }

    // frob:ticket 01MA5Z17XE8CJTEA2E22NTKGVJ
    // frob:tests crates/frob-tests/src/verb.rs::nothing_selected_reason
    #[test]
    fn the_reason_for_an_empty_selection_tells_no_change_from_unreached_files() {
        assert_eq!(
            nothing_selected_reason(Some("main"), &[]),
            "nothing differs from main, so there is no change to select tests for"
        );
        let files: Vec<String> = (0..7).map(|i| format!("doc{i}.md")).collect();
        let text = nothing_selected_reason(Some("main"), &files);
        assert!(
            text.starts_with("no test reaches the 7 touched file(s): doc0.md, doc1.md"),
            "{text}"
        );
        assert!(text.ends_with("doc4.md and 2 more"), "{text}");
    }

    // frob:ticket 01M4CTTYH76JQASEJJQC02YD0F
    #[test]
    fn a_failing_run_is_recorded_only_when_asked() {
        // frob:tests crates/frob-tests/src/verb.rs::recordable
        assert!(recordable(&run(true), false));
        assert!(!recordable(&run(false), false));
        assert!(recordable(&run(false), true));
    }
}
