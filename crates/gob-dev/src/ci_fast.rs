//! `cargo dev ci --fast --since <ref>`: the pre-push gate (docs/design/shared/throughput.md
//! section 6, items a1 and b1).
//!
//! It runs the cheap CI checks that make most red runs red: rustfmt, typos, clippy and rustdoc on
//! the packages changed since `<ref>` plus their reverse dependencies, and the gob-dev and
//! frob-docgen suites (the `ci.yml` parity tests, profile scenario coverage, generated-doc
//! checks). Every step is a CI step from [`crate::ci::steps`] narrowed by [`narrow`], which only
//! adds `-p` pairs and drops whole-workspace flags; `tests/it/ci_parity.rs` keeps it that way.
//! The package set comes from [`gob_check::touched_packages`], the analysis `frob check` narrows
//! its `{packages}` stages with. What `--fast` does not run is listed after every run.
// frob:ticket 01MA66P18EYMJEN7QTANAPCWE9

use std::collections::BTreeSet;
use std::path::Path;

use crate::changes::{self, ChangesError};
use crate::ci::{Step, StepResult, StepStatus};

/// The CI steps `--fast` runs, cheapest first so a failure surfaces early.
pub const FAST_STEPS: [&str; 5] = ["fmt", "typos", "clippy", "docs", "nextest"];

/// The CI steps `--fast` narrows to the packages the diff touches.
const PACKAGE_STEPS: [&str; 2] = ["clippy", "docs"];

/// Packages whose suites `--fast` always runs: the `ci.yml` parity tests and profile scenario
/// coverage (gob-dev), the generated-doc and profile coverage checks (frob-docgen).
pub const TEST_PACKAGES: [&str; 2] = ["gob-dev", "frob-docgen"];

/// Arguments that widen a step to the whole workspace; [`narrow`] drops them.
const WORKSPACE_FLAGS: [&str; 1] = ["--workspace"];

/// Flags whose value is a whole-workspace setting; [`narrow`] drops the flag and its value.
const WORKSPACE_PAIRS: [&str; 2] = ["--features", "--unreferenced"];

/// What the diff since the base touches.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Scope {
    /// These packages and their reverse dependencies (possibly none).
    Packages(Vec<String>),
    /// A workspace-level file changed: package steps run as CI runs them.
    Workspace,
}

/// Why the fast gate could not plan.
// frob:ticket 01MB6K95SHY0WCW6DPNJ0TGBSK
#[derive(Debug, thiserror::Error)]
pub enum FastError {
    /// The diff since the base could not be listed.
    #[error(
        "{0}; check the ref, for example: git fetch origin && cargo dev ci --fast --since origin/working"
    )]
    Diff(#[from] ChangesError),
    /// The workspace crates directory could not be listed.
    #[error("cannot list crates/: {0}")]
    Manifests(String),
    /// The CI step table lacks a step `--fast` derives from.
    #[error("ci.rs has no {0:?} step for --fast to derive from")]
    MissingStep(&'static str),
}

/// The steps a fast run executes and notes on the ones it left out.
#[derive(Debug, Clone, PartialEq)]
pub struct FastPlan {
    /// Steps to run, in order.
    pub run: Vec<Step>,
    /// One line per fast step skipped for this diff, with the reason.
    pub skipped: Vec<String>,
}

/// The repo-relative path and text of every `crates/*/Cargo.toml` (the workspace members).
fn read_manifests(root: &Path) -> Result<Vec<(String, String)>, FastError> {
    let dir = gob_fs::dir_entries(&root.join("crates")).map_err(|e| {
        tracing::error!(error = %e, "crates/ unreadable");
        FastError::Manifests(e.to_string())
    })?;
    let mut out = Vec::new();
    for entry in dir {
        let file_name = entry.file_name();
        let Some(name) = gob_path::exact_text(&file_name) else {
            tracing::warn!(dir = ?file_name, "crate directory name is not UTF-8; ignored");
            continue;
        };
        if let Ok(text) = std::fs::read_to_string(entry.path().join("Cargo.toml")) {
            out.push((format!("crates/{name}/Cargo.toml"), text));
        }
    }
    tracing::debug!(manifests = out.len(), "workspace manifests read");
    Ok(out)
}

/// The scope of the changes since `base` forked, uncommitted edits included, and the file count.
///
/// # Errors
/// [`FastError::Diff`] when `base` cannot be diffed, [`FastError::Manifests`] when `crates/` is unreadable.
pub fn scope_since(root: &Path, base: &str) -> Result<(Scope, usize), FastError> {
    let paths = changes::paths_since_fork(root, base)?;
    let files: BTreeSet<String> = paths.into_iter().collect();
    let manifests = read_manifests(root)?;
    let scope = gob_check::touched_packages(
        manifests.iter().map(|(p, t)| (p.as_str(), t.as_str())),
        &files,
    )
    .map_or(Scope::Workspace, Scope::Packages);
    tracing::info!(base, files = files.len(), ?scope, "fast gate scope");
    Ok((scope, files.len()))
}

/// How many arguments, from `arg` (followed by `next`), widen a step to the whole workspace: 0
/// keeps `arg`, 1 drops a workspace flag, 2 drops a workspace flag and its value. A
/// `--features <pkg>/<feature>` pair widens only when `pkg` is not among `packages`.
fn widening(arg: &str, next: Option<&str>, packages: &[String]) -> usize {
    if WORKSPACE_FLAGS.contains(&arg) {
        return 1;
    }
    let Some(value) = next.filter(|_| WORKSPACE_PAIRS.contains(&arg)) else {
        return 0;
    };
    let foreign = value
        .split_once('/')
        .is_none_or(|(pkg, _)| !packages.iter().any(|p| p == pkg));
    if arg != "--features" || foreign { 2 } else { 0 }
}

/// `step` over `packages` only: `-p` pairs before the first flag, whole-workspace flags dropped.
#[must_use]
pub fn narrow(step: &Step, packages: &[String]) -> Step {
    let mut args = Vec::new();
    let mut i = 0;
    while i < step.args.len() {
        let next = step.args.get(i + 1).map(String::as_str);
        match widening(&step.args[i], next, packages) {
            0 => {
                args.push(step.args[i].clone());
                i += 1;
            }
            n => i += n,
        }
    }
    let at = args
        .iter()
        .position(|a| a.starts_with('-'))
        .unwrap_or(args.len());
    let pairs = packages.iter().flat_map(|p| ["-p".to_owned(), p.clone()]);
    args.splice(at..at, pairs);
    Step {
        args,
        ..step.clone()
    }
}

/// The fast form of CI step `step` for `scope`, or why it is skipped.
fn fast_form(step: &Step, scope: &Scope) -> Result<Step, String> {
    let mut fast = match (step.name, scope) {
        ("nextest", _) => narrow(step, &TEST_PACKAGES.map(str::to_owned)),
        (name, Scope::Packages(p)) if PACKAGE_STEPS.contains(&name) && p.is_empty() => {
            return Err(format!("{name}: no workspace package changed"));
        }
        (name, Scope::Packages(p)) if PACKAGE_STEPS.contains(&name) => narrow(step, p),
        _ => step.clone(),
    };
    // rustfmt and typos are Linux-only in CI only because one job is enough; they run anywhere.
    fast.linux_only = false;
    Ok(fast)
}

/// The fast plan over CI's steps `all` for `scope`.
///
/// # Errors
/// [`FastError::MissingStep`] when `all` lacks one of [`FAST_STEPS`].
pub fn plan(all: &[Step], scope: &Scope) -> Result<FastPlan, FastError> {
    let mut out = FastPlan {
        run: Vec::new(),
        skipped: Vec::new(),
    };
    for name in FAST_STEPS {
        let step = all
            .iter()
            .find(|s| s.name == name)
            .ok_or(FastError::MissingStep(name))?;
        match fast_form(step, scope) {
            Ok(s) => out.run.push(s),
            Err(why) => out.skipped.push(why),
        }
    }
    Ok(out)
}

/// One line naming the packages clippy and rustdoc cover.
#[must_use]
pub fn scope_line(base: &str, files: usize, scope: &Scope) -> String {
    match scope {
        Scope::Workspace => format!(
            "fast: {files} files changed since {base}; a workspace-level file changed, so clippy and rustdoc cover the whole workspace"
        ),
        Scope::Packages(p) if p.is_empty() => {
            format!("fast: {files} files changed since {base}; no workspace package changed")
        }
        Scope::Packages(p) => format!(
            "fast: {files} files changed since {base}; clippy and rustdoc on {} packages (changed plus reverse dependencies): {}",
            p.len(),
            p.join(" ")
        ),
    }
}

/// What a fast run leaves to CI: every CI step not in `plan.run` (the steps that ran), and the
/// narrowing of those that did.
#[must_use]
pub fn not_run(all: &[Step], plan: &FastPlan) -> Vec<String> {
    let mut lines = vec![
        "not run by --fast (CI still runs these; a green --fast is not a green CI):".to_owned(),
    ];
    let ran = |name: &str| plan.run.iter().any(|s| s.name == name);
    if ran("nextest") {
        lines.push(format!(
            "  - workspace tests: nextest ran only -p {}",
            TEST_PACKAGES.join(" -p ")
        ));
    }
    if plan
        .run
        .iter()
        .any(|s| s.args.iter().any(|a| a == "-p") && PACKAGE_STEPS.contains(&s.name))
    {
        lines.push("  - clippy and rustdoc on packages the diff does not reach".to_owned());
    }
    lines.extend(plan.skipped.iter().map(|s| format!("  - {s}")));
    let skipped = |name: &str| {
        plan.skipped
            .iter()
            .any(|s| s.starts_with(&format!("{name}:")))
    };
    for step in all.iter().filter(|s| !ran(s.name) && !skipped(s.name)) {
        let what = match step.name {
            "nextest" => "nextest: workspace tests",
            "check" => "check: the repo self-check (frob check)",
            "ticket-doctor" => "ticket-doctor: the ticket doctor ratchet",
            "doctor" => "doctor: frob doctor",
            "gen" => "gen: generated files (cargo dev gen all --check)",
            "clippy-windows" => "clippy-windows: clippy for the Windows target",
            other => other,
        };
        lines.push(format!("  - {what}"));
    }
    lines
}

/// The verdict line of a fast run; a pass says it is not a CI pass.
#[must_use]
pub fn verdict(ok: bool) -> &'static str {
    if ok {
        "ci --fast: passed (the fast steps only; CI runs the list above too)"
    } else {
        "ci --fast: FAILED"
    }
}

/// `word` quoted for a POSIX shell when it holds anything but plain characters.
fn shell_word(word: &str) -> String {
    let plain = !word.is_empty()
        && word
            .chars()
            .all(|c| c.is_ascii_alphanumeric() || "-_./=:@+,".contains(c));
    if plain {
        word.to_owned()
    } else {
        format!("'{}'", word.replace('\'', r"'\''"))
    }
}

/// The exact command line of `step`, environment first, as a POSIX shell runs it from the root.
#[must_use]
pub fn command_line(step: &Step) -> String {
    let env = step
        .env
        .iter()
        .map(|(k, v)| format!("{k}={}", shell_word(v)));
    let argv = std::iter::once(step.program.label()).chain(step.args.iter().map(|a| shell_word(a)));
    env.chain(argv).collect::<Vec<_>>().join(" ")
}

/// The `cargo dev` alias for this host: Windows cannot rebuild a running gob-dev.
fn dev_alias() -> &'static str {
    if cfg!(windows) {
        "cargo dev-isolated"
    } else {
        "cargo dev"
    }
}

/// The rerun command of the first failed step and the next command to run.
#[must_use]
pub fn next_lines(results: &[StepResult], run: &[Step], base: &str) -> Vec<String> {
    let failed = results.iter().find(|r| {
        matches!(
            r.status,
            StepStatus::Failed(_) | StepStatus::GowayFailed(_) | StepStatus::HostPrerequisite(_)
        )
    });
    let dev = dev_alias();
    match failed.and_then(|r| run.iter().find(|s| s.name == r.name)) {
        Some(step) => vec![
            format!("rerun {}: {}", step.name, command_line(step)),
            format!("next: fix it, rerun the command above, then: {dev} ci --fast --since {base}"),
        ],
        None => vec![format!(
            "next: push; CI runs the full set (everything locally: {dev} ci)"
        )],
    }
}

#[cfg(test)]
mod tests {
    use std::time::Duration;

    use gob_exec::Program;

    use super::*;

    fn step(name: &'static str, args: &[&str]) -> Step {
        Step {
            name,
            program: Program::Cargo,
            args: args.iter().map(|a| (*a).to_owned()).collect(),
            env: Vec::new(),
            linux_only: true,
            needs: Vec::new(),
            offload: false,
            uv_tools_on_path: false,
        }
    }

    fn names(p: &[&str]) -> Vec<String> {
        p.iter().map(|s| (*s).to_owned()).collect()
    }

    /// The workspace `nextest` step with a feature flag that names a package.
    fn nextest_step() -> Step {
        step(
            "nextest",
            &[
                "nextest",
                "run",
                "--profile",
                "ci",
                "--workspace",
                "--features",
                "crunk/gallery",
            ],
        )
    }

    // frob:tests crates/gob-dev/src/ci_fast.rs::narrow
    #[test]
    fn narrow_adds_package_pairs_before_the_first_flag() {
        let clippy = step(
            "clippy",
            &["clippy", "--all-targets", "--", "-D", "warnings"],
        );
        let got = narrow(&clippy, &names(&["a", "b"]));
        assert_eq!(
            got.args,
            [
                "clippy",
                "-p",
                "a",
                "-p",
                "b",
                "--all-targets",
                "--",
                "-D",
                "warnings"
            ]
        );
    }

    // frob:tests crates/gob-dev/src/ci_fast.rs::narrow
    #[test]
    fn narrow_drops_workspace_flags_and_a_feature_of_a_package_out_of_scope() {
        let got = narrow(&nextest_step(), &names(&["gob-dev"]));
        assert_eq!(
            got.args,
            ["nextest", "run", "-p", "gob-dev", "--profile", "ci"]
        );
    }

    // frob:tests crates/gob-dev/src/ci_fast.rs::narrow
    #[test]
    fn narrow_keeps_a_feature_of_a_package_in_scope() {
        let kept = narrow(&nextest_step(), &names(&["crunk"]));
        assert!(
            kept.args.iter().any(|a| a == "crunk/gallery"),
            "{:?}",
            kept.args
        );
    }

    // frob:tests crates/gob-dev/src/ci_fast.rs::narrow
    #[test]
    fn narrow_drops_the_unreferenced_flag_of_insta() {
        let insta = step(
            "nextest",
            &["insta", "test", "--check", "--unreferenced", "reject"],
        );
        assert_eq!(
            narrow(&insta, &names(&["x"])).args,
            ["insta", "test", "-p", "x", "--check"]
        );
    }

    // frob:tests crates/gob-dev/src/ci_fast.rs::plan
    #[test]
    fn plan_skips_package_steps_when_no_package_changed_and_runs_them_whole_on_a_workspace_file() {
        let all = vec![
            step("fmt", &["fmt", "--all", "--check"]),
            step("typos", &[]),
            step("clippy", &["clippy", "--all-targets"]),
            step("docs", &["doc", "--no-deps"]),
            step("nextest", &["nextest", "run", "--workspace"]),
            step("check", &[]),
        ];
        let none = plan(&all, &Scope::Packages(Vec::new())).unwrap();
        let ran: Vec<_> = none.run.iter().map(|s| s.name).collect();
        assert_eq!(ran, ["fmt", "typos", "nextest"]);
        assert_eq!(none.skipped.len(), 2);
        assert!(none.run.iter().all(|s| !s.linux_only));
        let whole = plan(&all, &Scope::Workspace).unwrap();
        assert_eq!(whole.run[2].args, all[2].args);
        let lines = not_run(&all, &whole);
        assert!(lines.iter().any(|l| l.contains("self-check")), "{lines:?}");
        assert!(
            lines.iter().any(|l| l.contains("workspace tests")),
            "{lines:?}"
        );
        let only_fmt = FastPlan {
            run: whole.run[..1].to_vec(),
            skipped: Vec::new(),
        };
        let lines = not_run(&all, &only_fmt);
        assert!(lines.iter().any(|l| l == "  - clippy"), "{lines:?}");
        assert!(!lines.iter().any(|l| l.contains("ran only")), "{lines:?}");
        let missing = plan(&all[..2], &Scope::Workspace).unwrap_err();
        assert!(missing.to_string().contains("clippy"), "{missing}");
    }

    // frob:tests crates/gob-dev/src/ci_fast.rs::command_line
    #[test]
    fn the_rerun_command_quotes_env_and_args_for_a_shell() {
        let mut docs = step("docs", &["doc", "-p", "a"]);
        docs.env = vec![("RUSTDOCFLAGS".to_owned(), "-D warnings".to_owned())];
        assert_eq!(
            command_line(&docs),
            "RUSTDOCFLAGS='-D warnings' cargo doc -p a"
        );
    }

    // frob:tests crates/gob-dev/src/ci_fast.rs::next_lines
    #[test]
    fn a_failure_names_the_rerun_command_and_a_pass_names_the_push() {
        let run = vec![step("fmt", &["fmt", "--all", "--check"])];
        let result = |status| StepResult {
            name: "fmt",
            status,
            elapsed: Duration::from_secs(1),
            remote: None,
        };
        let lines = next_lines(
            &[result(StepStatus::Failed("exit 1".to_owned()))],
            &run,
            "o/b",
        );
        assert_eq!(lines[0], "rerun fmt: cargo fmt --all --check");
        assert!(lines[1].ends_with("ci --fast --since o/b"), "{lines:?}");
        let lines = next_lines(&[result(StepStatus::Passed)], &run, "o/b");
        assert!(lines[0].starts_with("next: push"), "{lines:?}");
    }

    // frob:tests crates/gob-dev/src/ci_fast.rs::scope_line
    #[test]
    fn the_scope_line_names_the_packages_or_the_widening() {
        let p = Scope::Packages(names(&["a", "b"]));
        assert!(scope_line("o/b", 3, &p).ends_with(": a b"));
        assert!(scope_line("o/b", 1, &Scope::Workspace).contains("whole workspace"));
        assert!(
            scope_line("o/b", 1, &Scope::Packages(Vec::new())).contains("no workspace package")
        );
    }

    // frob:ticket 01MA3WD0MYGQ7GS70DPXHY6MP9
    // frob:tests crates/gob-dev/src/ci_fast.rs::verdict
    #[test]
    fn a_passing_verdict_says_it_is_not_a_ci_pass() {
        let line = verdict(true);
        assert!(line.starts_with("ci --fast: passed"), "{line}");
        assert!(line.contains("CI runs the list above too"), "{line}");
    }

    // frob:ticket 01MA3WD0MYGQ7GS70DPXHY6MP9
    // frob:tests crates/gob-dev/src/ci_fast.rs::verdict
    #[test]
    fn a_failing_verdict_says_failed() {
        assert_eq!(verdict(false), "ci --fast: FAILED");
    }
}
