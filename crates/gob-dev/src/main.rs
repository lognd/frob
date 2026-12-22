//! `cargo dev`: developer task runner for the frob monorepo.

use std::path::PathBuf;
use std::time::Duration;

use clap::{Parser, Subcommand};
use gob_dev::out::emit;
use gob_dev::{
    Kind, bench_ic, changes, ci, ci_fast, genrun, isolation, new_rule, profile, publish, test_size,
    wheel, wheel_smoke, workspace_root,
};

/// Command-line interface of the developer task runner.
#[derive(Debug, Parser)]
#[command(
    name = "gob-dev",
    about = "Developer task runner for the frob monorepo"
)]
struct Cli {
    /// The task to run.
    #[command(subcommand)]
    command: Task,
}

/// Tasks the runner can perform.
#[derive(Debug, Subcommand)]
enum Task {
    /// Regenerate derived files; with `--check`, diff instead of writing (GEN001).
    Gen {
        /// Which family of files to generate.
        kind: Kind,
        /// Write nothing; exit 1 with a unified diff if any file differs.
        #[arg(long)]
        check: bool,
        /// Output root (defaults to the workspace root).
        #[arg(long)]
        root: Option<PathBuf>,
    },
    /// Report the design page register against the files and headers (WORK020, read-only; never fails).
    Pages,
    /// Run locally exactly the checks `.github/workflows/ci.yml` runs (all, or the named steps).
    Ci {
        /// Run only this step (repeatable); `ci.yml` runs one step per workflow step.
        #[arg(long = "step")]
        steps: Vec<String>,
        /// Run every step even after a failure, then report them all.
        #[arg(long)]
        keep_going: bool,
        /// Print the step names and exit.
        #[arg(long)]
        list: bool,
        /// Run offloadable steps on a goway host: a bare name or path (default `goway`; also `CARGO_DEV_CI_REMOTE`).
        #[arg(long, value_name = "GOWAY", num_args = 0..=1, default_missing_value = "goway")]
        remote: Option<String>,
        /// Run only the steps a diff against this base needs (a docs-only diff runs fmt, gen and check).
        #[arg(long, value_name = "BASE")]
        since: Option<String>,
        /// Pre-push gate: fmt, typos, clippy and rustdoc on the packages changed since `--since`
        /// plus reverse deps, and the gob-dev and frob-docgen suites; lists what only CI runs.
        #[arg(long, requires = "since")]
        fast: bool,
    },
    /// Scaffold a rule as its two colocated files (`.rs` and `.md`), regenerate the index and test it.
    NewRule {
        /// Rule id: capital letters then three digits (`COV007`).
        #[arg(required_unless_present = "prove", conflicts_with = "prove")]
        id: Option<String>,
        /// Kebab-case slug (`untested-thing`).
        #[arg(required_unless_present = "prove", conflicts_with = "prove")]
        slug: Option<String>,
        /// Prove the scaffold in a temporary copy of a rule crate instead of adding a rule (the CI step).
        #[arg(long)]
        prove: bool,
        /// The rule applies to every language that supplies the needed capabilities.
        #[arg(long, conflicts_with = "lang", required_unless_present_any = ["lang", "prove"])]
        universal: bool,
        /// The rule applies only to these `Lang` variants (repeatable, for example `Rust`).
        #[arg(long = "lang", value_name = "LANG", value_delimiter = ',')]
        lang: Vec<String>,
        /// File or repo scope.
        #[arg(long, value_enum, default_value = "file")]
        scope: new_rule::Scope,
        /// A `Capability` the rule reads (repeatable; default `Comments`).
        #[arg(long = "needs", value_name = "CAPABILITY", value_delimiter = ',')]
        needs: Vec<String>,
        /// Owning crate directory under `crates/` (default: the crate that lists the id's family).
        #[arg(long = "crate", value_name = "DIR")]
        krate: Option<String>,
        /// Host trait in the crate's `host` module (default: read from an existing rule).
        #[arg(long)]
        host: Option<String>,
    },
    /// Map a diff to the CI job sets (`key=value` lines): changed paths from `--base`, else stdin.
    Changes {
        /// Diff the head against this base (a git revision) instead of reading paths from stdin.
        #[arg(long, value_name = "BASE")]
        base: Option<String>,
    },
    /// Time every leaf command of frob, grimble and crunk against its budget in profile.toml.
    Profile {
        /// Warm runs timed per command (after one warm-up).
        #[arg(long, default_value_t = 5)]
        runs: u32,
        /// Multiply every budget (slow CI runners use more than 1).
        #[arg(long, default_value_t = 1.0)]
        budget_factor: f64,
        /// Compare against an earlier report.json and print per-command deltas (never fails).
        #[arg(long, value_name = "BASE.json")]
        compare: Option<PathBuf>,
        /// Profile only commands matching this glob (repeatable), for example 'frob ticket *'.
        #[arg(long)]
        only: Vec<String>,
        /// Use already built binaries from this directory instead of building the profiling profile.
        #[arg(long, value_name = "DIR")]
        bin_dir: Option<PathBuf>,
        /// Where to write the report (default: target/profile/report.json).
        #[arg(long)]
        out: Option<PathBuf>,
    },
    /// Sum the linked test executables of a build and fail when they exceed the disk budget (~ZM1HA1J).
    TestSize {
        /// Build profile directory under target/ whose deps/ is measured.
        #[arg(long, default_value = "debug")]
        profile: String,
        /// Budget in gigabytes (decimal).
        #[arg(long, default_value_t = 3.0)]
        budget_gb: f64,
    },
    /// Compare gungraun instruction counts of a base and a head run; print the PR comment (~N9G1JSM).
    BenchIc {
        /// Directory of the base run's gungraun summaries (for example target/gungraun).
        #[arg(long)]
        base: PathBuf,
        /// Directory of the head run's gungraun summaries.
        #[arg(long)]
        head: PathBuf,
        /// Flag a benchmark whose instruction count grew more than this many percent.
        #[arg(long, default_value_t = bench_ic::DEFAULT_THRESHOLD_PCT)]
        threshold_pct: f64,
        /// Exit 1 when any benchmark is flagged.
        #[arg(long)]
        fail_on_regression: bool,
    },
    /// Diff the findings of a base and a head build over the pinned corpus; print the PR comment (~9HS3VP7).
    Ecosystem {
        /// The pinned corpus file.
        #[arg(long, default_value = "ecosystem.toml")]
        corpus: PathBuf,
        /// Directory holding the base build's frob, grimble and crunk.
        #[arg(long)]
        base_bin: PathBuf,
        /// Directory holding the head build's frob, grimble and crunk.
        #[arg(long)]
        head_bin: PathBuf,
        /// Where the projects are checked out (default: target/ecosystem).
        #[arg(long, default_value = "target/ecosystem")]
        work: PathBuf,
        /// Only check these projects (repeatable).
        #[arg(long)]
        only: Vec<String>,
    },
    /// Publish the workspace crates to crates.io in dependency order; resumable.
    Publish {
        /// Print the order and publish nothing.
        #[arg(long)]
        dry_run: bool,
        /// Instead publish a 0.0.0 placeholder for each crate name missing from crates.io
        /// (paced to the new-crate limit, resumable); lists them unless `--apply`.
        #[arg(long)]
        reserve: bool,
        /// With `--reserve`: really publish the placeholders.
        #[arg(long, requires = "reserve")]
        apply: bool,
        /// Longest total wait for crates.io rate limits, in minutes, before stopping
        /// resumably (exit 75, naming the next crate and the retry time).
        #[arg(long, default_value_t = 30)]
        max_wait: u64,
    },
    /// Build the Python wheel of every product for this host (never publishes).
    Wheel {
        /// Directory the wheels are written to (default: target/wheels).
        #[arg(long)]
        out: Option<PathBuf>,
        /// Rust target triple for a cross build (for example x86_64-apple-darwin on an arm64 runner).
        #[arg(long)]
        target: Option<String>,
        /// Build only this product (repeatable; default: every product of products.toml).
        #[arg(long = "product")]
        products: Vec<String>,
    },
    /// Smoke a built wheel set from the local wheels only (grimble alone, crunk alone, frob, uv tool install).
    WheelSmoke {
        /// Directory holding the wheel set.
        dir: PathBuf,
        /// Version every tool must report.
        version: Option<String>,
    },
}

/// Failure outcome of a run; `main` returning it makes the process exit 1.
struct Failed(String);

impl std::fmt::Debug for Failed {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(&self.0)
    }
}

// Returning Err from main exits 1 without std::process (PROC001 keeps it out of this crate).
fn main() -> Result<std::process::ExitCode, Failed> {
    gob_git::install_content_backend();
    let cli = Cli::parse();
    if let Err(e) = gob_log::init("dev", 0, false) {
        emit(&format!("warning: logging not initialised: {e}"));
    }
    if cli.command.rebuilds_workspace() {
        let guard = workspace_root()
            .map_err(|e| Failed(format!("error: {e}")))
            .and_then(|root| {
                let exe = std::env::current_exe()
                    .map_err(|e| Failed(format!("error: current_exe: {e}")))?;
                isolation::check(cfg!(windows), true, &exe, &root).map_err(|e| {
                    tracing::error!(error = %e, "refusing to rebuild the running tool");
                    Failed(format!("error: {e}"))
                })
            });
        guard?;
    }
    run(cli.command)
}

impl Task {
    /// Whether the task runs a build that can replace the running gob-dev executable.
    fn rebuilds_workspace(&self) -> bool {
        matches!(self, Task::Ci { list: false, .. } | Task::Publish { .. })
    }
}

/// Run one task in this process; the exit code is success unless a task asks for another.
fn run(command: Task) -> Result<std::process::ExitCode, Failed> {
    let ok = std::process::ExitCode::SUCCESS;
    match command {
        Task::Profile {
            runs,
            budget_factor,
            compare,
            only,
            bin_dir,
            out,
        } => profile_commands(
            &profile::Options {
                root: workspace_root().map_err(|e| Failed(format!("error: {e}")))?,
                runs,
                budget_factor,
                only,
                bin_dir,
            },
            compare.as_deref(),
            out,
        )
        .map(|()| ok),
        Task::Publish {
            dry_run,
            reserve,
            apply,
            max_wait,
        } => publish_crates(dry_run, reserve, apply, Duration::from_mins(max_wait)),
        Task::Ci {
            steps,
            keep_going,
            list,
            remote,
            since,
            fast,
        } => ci_task(
            &steps,
            keep_going,
            list,
            remote.as_deref(),
            ci_run(since.as_deref(), fast),
        )
        .map(|()| ok),
        Task::NewRule {
            id,
            slug,
            prove,
            universal,
            lang,
            scope,
            needs,
            krate,
            host,
        } => {
            new_rule_task(id, slug, prove, universal, lang, scope, needs, krate, host).map(|()| ok)
        }
        Task::Pages => pages_task().map(|()| ok),
        Task::Changes { base } => changes_task(base.as_deref()).map(|()| ok),
        Task::Wheel {
            out,
            target,
            products,
        } => wheel_task(|root| wheel::build_from_env(root, out.as_deref(), target, products))
            .map(|()| ok),
        Task::WheelSmoke { dir, version } => {
            wheel_task(|root| wheel_smoke::smoke_from_env(root, &dir, version)).map(|()| ok)
        }
        Task::TestSize { profile, budget_gb } => test_size_task(&profile, budget_gb),
        Task::BenchIc {
            base,
            // Bound under another name: grimble's capability binder read a bare `head` value
            // here as a reference to a same-named function and charged it `net.connect`.
            head: head_dir,
            threshold_pct,
            fail_on_regression,
        } => bench_ic_task(&base, &head_dir, threshold_pct, fail_on_regression),
        Task::Ecosystem {
            corpus,
            base_bin,
            head_bin,
            work,
            only,
        } => ecosystem_task(&corpus, base_bin, head_bin, work, only),
        Task::Gen { kind, check, root } => genrun::delegate_to_docgen(kind, check, root.as_deref())
            .map(|()| ok)
            .map_err(Failed),
    }
}

/// Which run a `ci` task asks for.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum CiRun<'a> {
    /// `--fast --since <base>`: the pre-push gate over the diff since `base` forked.
    Fast(&'a str),
    /// The CI steps, narrowed to the diff since the base when one is given.
    Full(Option<&'a str>),
}

// frob:ticket 01MA3WD0MYGQ7GS70DPXHY6MP9
/// The run `--since` and `--fast` ask for: `--fast` only applies with a base.
fn ci_run(since: Option<&str>, fast: bool) -> CiRun<'_> {
    match since {
        Some(base) if fast => CiRun::Fast(base),
        _ => CiRun::Full(since),
    }
}

// frob:ticket 01MA3WD0MYGQ7GS70DPXHY6MP9
/// Perform the `ci` run `run` decided.
fn ci_task(
    steps: &[String],
    keep_going: bool,
    list: bool,
    remote: Option<&str>,
    run: CiRun<'_>,
) -> Result<(), Failed> {
    match run {
        CiRun::Fast(base) => ci_fast_checks(steps, keep_going, list, remote, base),
        CiRun::Full(since) => ci_checks(steps, keep_going, list, remote, since),
    }
}

// frob:ticket 01MA4C4TRWFJAX0SK67A8S2DC5
/// Print the design page register findings; they are a report and never fail the run.
fn pages_task() -> Result<(), Failed> {
    let fail = |e: &dyn std::fmt::Display| {
        tracing::error!(error = %e, "pages report failed");
        Failed(format!("error: {e}"))
    };
    let root = workspace_root().map_err(|e| fail(&e))?;
    let found = gob_dev::pages::report(&root).map_err(|e| fail(&e))?;
    for f in &found {
        emit(&f.to_string());
    }
    emit(&format!("{} design page finding(s)", found.len()));
    Ok(())
}

// frob:ticket 01M47QV23EAN5DE6DDV9HS3VP7
/// Print the base-versus-head finding diff over the corpus; findings and crashes never fail the run.
fn ecosystem_task(
    corpus: &std::path::Path,
    base_bin: PathBuf,
    head_bin: PathBuf,
    work: PathBuf,
    only: Vec<String>,
) -> Result<std::process::ExitCode, Failed> {
    let corpus = gob_dev::ecosystem::Corpus::load(corpus).map_err(|e| {
        tracing::error!(error = %e, "ecosystem corpus unusable");
        Failed(format!("error: {e}"))
    })?;
    let mut opts = gob_dev::ecosystem::run::Options::new(corpus, base_bin, head_bin, work);
    opts.only = only;
    let report = gob_dev::ecosystem::run::run_corpus(&opts, &mut log_line);
    emit(&gob_dev::ecosystem::render(&report));
    Ok(std::process::ExitCode::SUCCESS)
}

// frob:ticket 01M47QVC49RXV29NCG3N9G1JSM
/// Print the base-versus-head instruction-count comment; with `fail_on_regression`, fail when flagged.
fn bench_ic_task(
    base: &std::path::Path,
    head: &std::path::Path,
    threshold_pct: f64,
    fail_on_regression: bool,
) -> Result<std::process::ExitCode, Failed> {
    let fail = |e: &dyn std::fmt::Display| {
        tracing::error!(error = %e, "bench-ic failed");
        Failed(format!("error: {e}"))
    };
    let base = bench_ic::collect(base).map_err(|e| fail(&e))?;
    let head = bench_ic::collect(head).map_err(|e| fail(&e))?;
    let deltas = bench_ic::compare(&base, &head);
    emit(&bench_ic::render(&deltas, threshold_pct));
    if fail_on_regression && deltas.iter().any(|d| d.regressed(threshold_pct)) {
        return Err(Failed("instruction-count regression".to_owned()));
    }
    Ok(std::process::ExitCode::SUCCESS)
}

// frob:ticket 01M4MGEZBQ9DD7BKKZ8ZM1HA1J
/// Measure `target/<profile>/deps` and fail (exit 1) when the executables exceed the budget.
fn test_size_task(profile: &str, budget_gb: f64) -> Result<std::process::ExitCode, Failed> {
    let fail = |e: &dyn std::fmt::Display| {
        tracing::error!(error = %e, "test-size failed");
        Failed(format!("error: {e}"))
    };
    let root = workspace_root().map_err(|e| fail(&e))?;
    let deps = root.join("target").join(profile).join("deps");
    let measured = test_size::measure(&deps).map_err(|e| fail(&e))?;
    #[expect(
        clippy::cast_possible_truncation,
        clippy::cast_sign_loss,
        reason = "a CLI budget in GB"
    )]
    let budget = (budget_gb * 1e9) as u64;
    let (line, ok) = test_size::summary(measured, budget);
    emit(&line);
    if ok {
        Ok(std::process::ExitCode::SUCCESS)
    } else {
        Err(Failed("test executables over budget".to_owned()))
    }
}

/// Run a wheel task from the workspace root, logging and reporting its error.
fn wheel_task(
    task: impl FnOnce(&std::path::Path) -> Result<(), wheel::WheelError>,
) -> Result<(), Failed> {
    let fail = |e: &dyn std::fmt::Display| {
        tracing::error!(error = %e, "wheel task failed");
        Failed(format!("error: {e}"))
    };
    let root = workspace_root().map_err(|e| fail(&e))?;
    task(&root).map_err(|e| fail(&e))
}

/// Scaffold one rule (or, with `prove`, prove the scaffold in a temporary copy) from the workspace root.
#[allow(clippy::too_many_arguments, reason = "one parameter per CLI flag")]
fn new_rule_task(
    id: Option<String>,
    slug: Option<String>,
    prove: bool,
    universal: bool,
    lang: Vec<String>,
    scope: new_rule::Scope,
    needs: Vec<String>,
    krate: Option<String>,
    host: Option<String>,
) -> Result<(), Failed> {
    let fail = |e: &dyn std::fmt::Display| {
        tracing::error!(error = %e, "new-rule failed");
        Failed(format!("error: {e}"))
    };
    let root = workspace_root().map_err(|e| fail(&e))?;
    if prove {
        new_rule::prove(&root).map_err(|e| fail(&e))?;
        emit("new-rule: the scaffold builds and passes in a temporary copy");
        return Ok(());
    }
    let (Some(id), Some(slug)) = (id, slug) else {
        return Err(fail(&"id and slug are required"));
    };
    let title = |names: Vec<String>| -> Vec<String> {
        names
            .into_iter()
            .map(|n| {
                let mut c = n.chars();
                c.next()
                    .map(|f| f.to_ascii_uppercase().to_string() + c.as_str())
                    .unwrap_or_default()
            })
            .collect()
    };
    let (lang, needs) = (title(lang), title(needs));
    let applies = if universal && lang.is_empty() {
        new_rule::Applies::Universal
    } else {
        new_rule::Applies::Languages(lang)
    };
    let spec = new_rule::RuleSpec {
        id,
        slug,
        applies,
        scope,
        needs,
        krate,
        host,
    };
    for path in new_rule::run(&spec, &root).map_err(|e| fail(&e))? {
        emit(&format!("wrote {}", gob_path::forward_slashes(&path)));
    }
    Ok(())
}

/// Run the CI checks from the workspace root and print the step summary; `remote` offloads via goway.
fn ci_checks(
    names: &[String],
    keep_going: bool,
    list: bool,
    remote: Option<&str>,
    since: Option<&str>,
) -> Result<(), Failed> {
    let fail = |e: &dyn std::fmt::Display| {
        tracing::error!(error = %e, "ci failed");
        Failed(format!("error: {e}"))
    };
    let root = workspace_root().map_err(|e| fail(&e))?;
    let mut selected =
        ci::select(ci::steps(&root).map_err(|e| fail(&e))?, names).map_err(|e| fail(&e))?;
    if let Some(base) = since {
        let map = changes::ChangeMap::builtin().map_err(|e| fail(&e))?;
        let plan = changes::diff_paths(&root, base).map_or_else(
            |e| {
                tracing::warn!(error = %e, "diff unreadable; running every step");
                changes::Plan::everything()
            },
            |paths| map.plan(&paths),
        );
        let keep = map.select_steps(
            &plan,
            &selected
                .iter()
                .map(|s| s.name.to_owned())
                .collect::<Vec<_>>(),
        );
        selected.retain(|s| keep.iter().any(|k| k == s.name));
        tracing::info!(
            base,
            kept = selected.len(),
            docs_only = plan.docs_only,
            "ci narrowed by diff"
        );
    }
    if list {
        for step in &selected {
            emit(step.name);
        }
        return Ok(());
    }
    let results = run_selected(&root, &selected, keep_going, remote);
    let (lines, ok) = ci::summary(&results);
    for line in &lines {
        emit(line);
    }
    if ok {
        Ok(())
    } else {
        Err(Failed("ci failed".to_owned()))
    }
}

/// Run `selected` locally, or the offloadable ones through goway when `remote` or
/// `CARGO_DEV_CI_REMOTE` names a runner.
fn run_selected(
    root: &std::path::Path,
    selected: &[ci::Step],
    keep_going: bool,
    remote: Option<&str>,
) -> Vec<ci::StepResult> {
    let from_env = std::env::var(ci::REMOTE_ENV).ok();
    let goway = remote
        .map(str::to_owned)
        .or(from_env)
        .filter(|bin| !bin.is_empty())
        .map(|bin| ci::GowayRunner::new(&bin, ci::RemoteOs::default()));
    let exec: &dyn ci::StepRunner = match &goway {
        Some(runner) => {
            tracing::info!(step_count = selected.len(), "ci offloading through goway");
            runner
        }
        None => &ci::ExecRunner,
    };
    ci::run_steps(
        root,
        selected,
        exec,
        keep_going,
        ci::host_is_linux(),
        &mut say_line,
    )
}

// frob:ticket 01MA66P18EYMJEN7QTANAPCWE9
/// The pre-push gate: CI's cheap steps narrowed to the diff since `base`, then what CI still runs.
fn ci_fast_checks(
    names: &[String],
    keep_going: bool,
    list: bool,
    remote: Option<&str>,
    base: &str,
) -> Result<(), Failed> {
    let fail = |e: &dyn std::fmt::Display| {
        tracing::error!(error = %e, "ci --fast failed");
        Failed(format!("error: {e}"))
    };
    let root = workspace_root().map_err(|e| fail(&e))?;
    let all = ci::steps(&root).map_err(|e| fail(&e))?;
    let (scope, files) = ci_fast::scope_since(&root, base).map_err(|e| fail(&e))?;
    let plan = ci_fast::plan(&all, &scope).map_err(|e| fail(&e))?;
    let selected = ci::select(plan.run.clone(), names).map_err(|e| fail(&e))?;
    if list {
        for step in &selected {
            emit(step.name);
        }
        return Ok(());
    }
    emit(&ci_fast::scope_line(base, files, &scope));
    let results = run_selected(&root, &selected, keep_going, remote);
    let (mut lines, ok) = ci::summary(&results);
    // The step table's verdict says "all steps passed"; a fast pass must never read as a CI pass.
    lines.pop();
    let ran = ci_fast::FastPlan {
        run: selected.clone(),
        skipped: plan.skipped,
    };
    lines.extend(ci_fast::not_run(&all, &ran));
    lines.push(ci_fast::verdict(ok).to_owned());
    lines.extend(ci_fast::next_lines(&results, &selected, base));
    for line in &lines {
        emit(line);
    }
    if ok {
        Ok(())
    } else {
        Err(Failed("ci --fast failed".to_owned()))
    }
}

// frob:ticket 01M47QVD03PGCAZ301WHC5Q4MF
/// Print the job sets a diff needs as `key=value` lines (paths from `--base` or stdin).
fn changes_task(base: Option<&str>) -> Result<(), Failed> {
    let fail = |e: &dyn std::fmt::Display| {
        tracing::error!(error = %e, "changes failed");
        Failed(format!("error: {e}"))
    };
    let map = changes::ChangeMap::builtin().map_err(|e| fail(&e))?;
    let paths = if let Some(base) = base {
        let root = workspace_root().map_err(|e| fail(&e))?;
        changes::diff_paths(&root, base).map_err(|e| fail(&e))?
    } else {
        std::io::read_to_string(std::io::stdin())
            .map_err(|e| fail(&e))?
            .lines()
            .map(|l| l.trim().to_owned())
            .collect()
    };
    for line in map.plan(&paths).render() {
        emit(&line);
    }
    Ok(())
}

// frob:ticket 01MAESBA5AGKRSEX7537RGA3ZV
// frob:ticket 01M4CS7ZMEY096RVK91RWD03DW
/// Profile every leaf command, write the report and summary, and fail on a budget or exit breach.
fn profile_commands(
    opts: &profile::Options,
    compare: Option<&std::path::Path>,
    out: Option<PathBuf>,
) -> Result<(), Failed> {
    let fail = |e: &dyn std::fmt::Display| {
        tracing::error!(error = %e, "profile failed");
        Failed(format!("error: {e}"))
    };
    let path = out.unwrap_or_else(|| opts.root.join(profile::REPORT_PATH));
    let report = profile::run_profile(opts, &mut profile_line).map_err(|e| fail(&e))?;
    profile::write_report(&path, &report).map_err(|e| fail(&e))?;
    let mut markdown = profile::render::table(&report);
    if let Some(base) = compare {
        match profile::read_report(base) {
            Ok(base) => {
                markdown.push('\n');
                markdown.push_str(&profile::render::compare(&base, &report));
            }
            // A missing or unreadable base never blocks: there may be no earlier artifact yet.
            Err(e) => tracing::warn!(error = %e, "no base report to compare against"),
        }
    }
    emit(&markdown);
    // frob:ticket 01M99MK2ZV40C4EKQ0QR1F0XYW
    // frob:accept COH002 because="the step summary is appended only when CI exports its path, so the environment picks the sink"
    if let Some(summary) = std::env::var_os("GITHUB_STEP_SUMMARY") {
        append_summary(std::path::Path::new(&summary), &markdown);
    }
    let breaches = profile::model::violations(&report);
    for line in &breaches {
        emit(&format!("PROFILE: {line}"));
    }
    if breaches.is_empty() {
        emit(&format!(
            "report written to {}",
            gob_path::Shown::with_home(&path, None)
        ));
        Ok(())
    } else {
        Err(Failed(format!(
            "profile failed: {} breach(es)",
            breaches.len()
        )))
    }
}

/// Append `markdown` to the GitHub step summary file; a write failure is logged, not fatal.
fn append_summary(path: &std::path::Path, markdown: &str) {
    use std::io::Write as _;
    let written = std::fs::OpenOptions::new()
        .create(true)
        .append(true)
        .open(path)
        .and_then(|mut f| writeln!(f, "{markdown}"));
    if let Err(e) = written {
        tracing::warn!(path = ?path, error = %e, "step summary not written");
    }
}

// frob:ticket 01MA4J3XTHYEZYVWWA45BMM0FA
/// Print one progress line of a run through [`emit`]; the `say` callback of the runners.
fn say_line(line: &str) {
    emit(line);
}

// frob:ticket 01MAESBA5AGKRSEX7537RGA3ZV
/// Log one progress line of a profile run through tracing; the `say` callback of `run_profile`.
///
/// It does not go through [`emit`]: the profile runner takes the callback as a parameter, and a callback that writes stdout makes the runner's effect unbounded to the capability check.
fn profile_line(line: &str) {
    tracing::info!("{line}");
}

// frob:ticket 01MA4J3XTHYEZYVWWA45BMM0FA
/// Log one progress line through tracing; the `say` callback of the ecosystem run.
fn log_line(line: &str) {
    tracing::info!("{line}");
}

/// Sleep for `wait`; the pause the publisher is handed to wait out index propagation and rate limits.
// frob:ticket 01MA4J3XTHYEZYVWWA45BMM0FA
fn pause(wait: Duration) {
    std::thread::sleep(wait);
}

/// Plan and run the crates.io publish from the workspace root.
///
/// A run stopped by the rate limit prints its message and exits `RESUMABLE_EXIT`.
// frob:ticket 01MA4J3XTHYEZYVWWA45BMM0FA
fn publish_crates(
    dry_run: bool,
    reserve: bool,
    apply: bool,
    max_wait: Duration,
) -> Result<std::process::ExitCode, Failed> {
    let fail = |e: &dyn std::fmt::Display| {
        tracing::error!(error = %e, "publish failed");
        Failed(format!("error: {e}"))
    };
    let root = workspace_root().map_err(|e| fail(&e))?;
    let order = publish::read_metadata(&root)
        .and_then(|json| publish::plan(&json))
        .map_err(|e| fail(&e))?;
    let cargo = publish::CargoCli {
        root,
        clock: std::sync::Arc::new(gob_time::SystemClock::pin()),
    };
    let result = if reserve {
        let opts = publish::ReserveOptions {
            apply,
            max_wait,
            ..publish::ReserveOptions::default()
        };
        publish::reserve_names(
            &order,
            &publish::CratesIo,
            &cargo,
            &opts,
            &mut say_line,
            &pause,
        )
        .map(|_| ())
    } else {
        let opts = publish::Options {
            dry_run,
            max_wait,
            ..publish::Options::default()
        };
        publish::publish_all(
            &order,
            &publish::CratesIo,
            &cargo,
            &opts,
            &mut say_line,
            &pause,
        )
        .map(|_| ())
    };
    match result {
        Ok(()) => Ok(std::process::ExitCode::SUCCESS),
        Err(e @ publish::PublishError::RateLimitBudget { .. }) => {
            tracing::warn!(error = %e, "stopped on the rate limit; resumable");
            emit(&format!("stopped (resumable): {e}"));
            Ok(resumable_exit())
        }
        Err(e) => Err(fail(&e)),
    }
}

/// The exit status that tells the caller a publish stopped on the rate limit and can resume.
fn resumable_exit() -> std::process::ExitCode {
    std::process::ExitCode::from(publish::RESUMABLE_EXIT)
}

#[cfg(test)]
mod tests {
    use super::*;

    // frob:ticket 01MA3WD0MYGQ7GS70DPXHY6MP9
    // frob:tests crates/gob-dev/src/main.rs::ci_run
    #[test]
    fn fast_with_a_base_is_the_fast_run() {
        assert_eq!(ci_run(Some("o/b"), true), CiRun::Fast("o/b"));
    }

    // frob:ticket 01MA3WD0MYGQ7GS70DPXHY6MP9
    // frob:tests crates/gob-dev/src/main.rs::ci_run
    #[test]
    fn without_fast_the_base_narrows_the_full_run() {
        assert_eq!(ci_run(Some("o/b"), false), CiRun::Full(Some("o/b")));
    }

    // frob:ticket 01MA3WD0MYGQ7GS70DPXHY6MP9
    // frob:tests crates/gob-dev/src/main.rs::ci_run
    #[test]
    fn fast_without_a_base_is_the_full_run() {
        assert_eq!(ci_run(None, true), CiRun::Full(None));
    }

    #[test]
    fn gen_check_parses() {
        let cli = Cli::try_parse_from(["gob-dev", "gen", "all", "--check"]).expect("parses");
        let Task::Gen { kind, check, .. } = cli.command else {
            panic!("not a gen task");
        };
        assert_eq!(kind, Kind::All);
        assert!(check);
    }

    // frob:ticket 01M450VBPVEBZQZ5ANM1T8TCTA
    // frob:tests crates/gob-dev/src/main.rs::Task
    #[test]
    fn wheel_and_wheel_smoke_parse_the_workflow_arguments() {
        let cli = Cli::try_parse_from([
            "gob-dev",
            "wheel",
            "--out",
            "target/wheels",
            "--target",
            "x86_64-apple-darwin",
        ])
        .expect("parses");
        assert!(matches!(
            cli.command,
            Task::Wheel { out: Some(_), target: Some(_), ref products } if products.is_empty()
        ));
        let cli =
            Cli::try_parse_from(["gob-dev", "wheel-smoke", "wheels", "1.2.3"]).expect("parses");
        assert!(matches!(
            cli.command,
            Task::WheelSmoke {
                version: Some(_),
                ..
            }
        ));
    }

    // frob:ticket 01M42KHBJ5GC8DVKND63WK9JKE
    // frob:tests crates/gob-dev/src/main.rs::Task
    #[test]
    fn ci_remote_flag_takes_an_optional_runner_defaulting_to_goway() {
        let parse = |args: &[&str]| {
            let mut argv = vec!["gob-dev", "ci"];
            argv.extend_from_slice(args);
            match Cli::try_parse_from(argv).expect("parses").command {
                Task::Ci { remote, .. } => remote,
                _ => panic!("not a ci task"),
            }
        };
        assert_eq!(parse(&[]), None);
        assert_eq!(parse(&["--remote"]), Some("goway".to_owned()));
        assert_eq!(
            parse(&["--remote", "/opt/goway", "--step", "fmt"]),
            Some("/opt/goway".to_owned())
        );
    }

    // frob:tests crates/gob-dev/src/main.rs::profile_commands
    #[test]
    fn profile_parses_its_knobs() {
        let cli = Cli::try_parse_from([
            "gob-dev",
            "profile",
            "--runs",
            "3",
            "--budget-factor",
            "2.5",
            "--only",
            "frob ticket *",
            "--compare",
            "base.json",
        ])
        .expect("parses");
        let Task::Profile {
            runs,
            budget_factor,
            only,
            compare,
            ..
        } = cli.command
        else {
            panic!("not a profile task");
        };
        assert_eq!(
            (runs, only.as_slice()),
            (3, ["frob ticket *".to_owned()].as_slice())
        );
        assert!((budget_factor - 2.5).abs() < f64::EPSILON);
        assert_eq!(compare, Some(PathBuf::from("base.json")));
    }

    // frob:tests crates/gob-dev/src/main.rs::Task
    #[test]
    fn test_size_parses() {
        let cli =
            Cli::try_parse_from(["gob-dev", "test-size", "--budget-gb", "2"]).expect("parses");
        assert!(matches!(cli.command, Task::TestSize { .. }));
    }

    // frob:tests crates/gob-dev/src/main.rs::Task
    #[test]
    fn bench_ic_parses() {
        let cli = Cli::try_parse_from(["gob-dev", "bench-ic", "--base", "a", "--head", "b"])
            .expect("parses");
        assert!(matches!(cli.command, Task::BenchIc { .. }));
    }

    // frob:tests crates/gob-dev/src/main.rs::Task
    #[test]
    fn ecosystem_parses() {
        let cli = Cli::try_parse_from([
            "gob-dev",
            "ecosystem",
            "--base-bin",
            "a",
            "--head-bin",
            "b",
            "--only",
            "click",
        ])
        .expect("parses");
        assert!(matches!(cli.command, Task::Ecosystem { .. }));
    }

    #[test]
    fn publish_parses() {
        let cli = Cli::try_parse_from(["gob-dev", "publish", "--dry-run"]).expect("parses");
        assert!(matches!(
            cli.command,
            Task::Publish {
                dry_run: true,
                reserve: false,
                max_wait: 30,
                ..
            }
        ));
    }

    #[test]
    fn publish_reserve_parses_and_apply_needs_reserve() {
        let cli =
            Cli::try_parse_from(["gob-dev", "publish", "--reserve", "--apply"]).expect("parses");
        assert!(matches!(
            cli.command,
            Task::Publish {
                reserve: true,
                apply: true,
                ..
            }
        ));
        assert!(Cli::try_parse_from(["gob-dev", "publish", "--apply"]).is_err());
    }
}
