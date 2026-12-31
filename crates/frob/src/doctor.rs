//! `frob doctor`: report the environment; findings never make it fail.

use crate::pretty::PrettyExt;
use gob_path::Shown;
use std::collections::BTreeMap;
use std::time::Duration;

use frob_obligations::tick_protect::{self, ProtectionProbe, Verdict};
use frob_worktree::gc::{self, Mode, pass::Report};
use gob_cache::{Cache, CacheConfig};
use gob_check::{OtherCopy, SiblingRow};
use gob_cli::{CliError, Context, Outcome, Payload};
use gob_exec::{Limits, Outcome as ExecOutcome, Program, Runner, Spec, find_sibling};
use gob_symbols::{Fidelity, adapter_for, fidelity_report};
use gob_walk::{WalkConfig, walk};
use schemars::JsonSchema;
use serde::Serialize;

use crate::PRODUCT;
use crate::config::FrobConfig;
use crate::init::{DriverVerdict, configured_driver, fix_command, judge_driver};
use crate::workspace::{Located, registered_tables, table_refs};

/// How long a `--version` probe may run.
const PROBE_TIMEOUT: Duration = Duration::from_secs(10);

/// One-line summary of `frob doctor` (the generic verb's metadata).
pub const SUMMARY: &str =
    "Report toolchain, git, cache, config and ledger health; never fails on findings.";

// frob:ticket 01M47QSHBWSGEYXJ56PR6FQBS9
/// The flags and survey behind `frob doctor`, run through the generic `gob-product` verb.
#[derive(Debug, Clone, Copy, Default)]
pub struct Doctor {
    /// Also run the dry-run garbage-collection plan (what a pass would reclaim); costly, so opt-in.
    gc_plan: bool,
    /// Also list every written grimble `sorry` grouped by its `ticket=` (runs `grimble graph show`); opt-in.
    sorries: bool,
}

/// One capability of an adapter with its precision label.
#[derive(Debug, Serialize, JsonSchema)]
pub struct CapabilityRow {
    /// Capability name (`resolve_ref`, `apply_targets`, ...).
    pub capability: String,
    /// Precision label (`lexical+imports`, `none`, `not-applicable`, ...).
    pub precision: String,
}

/// One language adapter.
#[derive(Debug, Serialize, JsonSchema)]
pub struct LanguageRow {
    /// Language tag (`rust`, `markdown`).
    pub language: String,
    /// Fidelity level, `F0` to `F4` (universal-model.md 3.3).
    pub fidelity: String,
    /// Adapter name, version and grammar identity (the cache key component).
    pub adapter: String,
    /// Walked files this adapter claims.
    pub files: usize,
    /// Capability precisions in table order.
    pub capabilities: Vec<CapabilityRow>,
}

/// A walked file extension no adapter claims: one opaque unit per file at F0.
#[derive(Debug, Serialize, JsonSchema)]
pub struct UnadaptedRow {
    /// The extension with its dot, or `(none)`.
    pub extension: String,
    /// Always `F0`.
    pub fidelity: String,
    /// Always `opaque(no-adapter)`.
    pub unit: String,
    /// Walked files with this extension.
    pub files: usize,
}

/// The `languages` section of `doctor`: adapters and the extensions that have none.
#[derive(Debug, Serialize, JsonSchema)]
pub struct LanguagesReport {
    /// Every adapter, then the F0 adapter.
    pub adapters: Vec<LanguageRow>,
    /// Extensions with no adapter, sorted.
    pub unadapted: Vec<UnadaptedRow>,
}

/// Versions of the tools frob shells out to.
// frob:ticket 01M97H3T8QATWW5QA5WZBTSVNB
#[derive(Debug, Serialize, JsonSchema)]
pub struct Toolchain {
    /// First line of `rustc --version`, when found.
    pub rustc: Option<String>,
    /// First line of `cargo --version`, when found.
    pub cargo: Option<String>,
    /// First line of `python3 --version` (else `python --version`), when found; the Python adapters and tool stages need it.
    pub python: Option<String>,
    /// First line of `pytest --version` as `frob test run` launches it (`[tests] python`, else the `.venv`, else `pytest` on `PATH`), when found; the Python coverage evidence needs it.
    pub pytest: Option<String>,
    /// How to install pytest, when it did not run.
    pub pytest_remedy: Option<String>,
    // frob:ticket 01M9GMGY3AKD20QGM9S3NAYZA9
    /// The tools the project's own languages need (Go, Java, .NET, Node, uv), each with its version or the way to install it; empty when the repository root names none. Executables the config declares (`[[check.tool]]` programs, `requires`, extra `[evidence] allowed_tools`, `cargo-nextest` for a Rust root) that are not on `PATH` are appended with `language` `check`, `evidence` or `rust` and an install hint.
    pub detected: Vec<DetectedTool>,
}

// frob:ticket 01M9GMGY3AKD20QGM9S3NAYZA9
/// One tool a detected project language needs, probed on `PATH`.
#[derive(Debug, Serialize, JsonSchema)]
pub struct DetectedTool {
    /// The language whose marker file was found (`go`, `java`, `csharp`, `node`, `python`).
    pub language: String,
    /// The program probed (`go`, `mvn`, `dotnet`, ...).
    pub tool: String,
    /// First line of its version output, when it runs.
    pub version: Option<String>,
    /// How to install it, when it did not run.
    pub remedy: Option<String>,
}

/// Git discovery result.
#[derive(Debug, Serialize, JsonSchema)]
pub struct GitInfo {
    /// True when `cwd` is inside a repository.
    pub discovered: bool,
    /// Work tree root.
    pub root: Option<String>,
    /// Checked-out branch; absent when detached or not a repository.
    pub branch: Option<String>,
    /// `HEAD` commit id; absent on an unborn branch.
    pub head: Option<String>,
    /// True when this checkout is a linked worktree.
    pub linked_worktree: bool,
    /// Why discovery or a read failed.
    pub error: Option<String>,
}

/// Cache health.
#[derive(Debug, Serialize, JsonSchema)]
pub struct CacheInfo {
    /// `ok`, `null-fallback` (could not open) or `skipped: <why>`.
    pub state: String,
    /// Cache directory.
    pub dir: Option<String>,
    /// Rows in the artifacts table.
    pub artifacts: u64,
    /// Rows in the findings table.
    pub findings: u64,
    /// Rows in the repo-rule table.
    pub repo_rule: u64,
    /// Size of the database file in bytes.
    pub db_bytes: u64,
    /// Bytes held by the artifact rows.
    pub artifact_bytes: u64,
    /// Artifact byte cap in force (`0` = off).
    pub max_artifact_bytes: u64,
    /// Row cap per small table in force (`0` = off).
    pub max_rows: u64,
    /// Age cap in days of the small tables in force (`0` = off).
    pub max_age_days: u64,
}

/// Config materialization status.
#[derive(Debug, Serialize, JsonSchema)]
pub struct ConfigInfo {
    /// The config file.
    pub path: String,
    /// True when it exists.
    pub present: bool,
    /// Materialized knobs absent from the file (each is a CFG001 finding).
    pub missing_knobs: usize,
}

/// Ledger ref reachability.
#[derive(Debug, Serialize, JsonSchema)]
pub struct LedgerInfo {
    /// The configured `[tickets] ref`.
    pub r#ref: String,
    /// True when the ref resolves to an object.
    pub reachable: bool,
    /// What it resolves to.
    pub oid: Option<String>,
    /// Why it does not resolve.
    pub error: Option<String>,
    /// Ledger-branch protection through the hosting API: `protected`, `unprotected`, `unresolved` or `skipped`.
    pub protection: String,
    /// What the hosting API said (or why it could not be asked) when `protection` is not `protected`.
    pub protection_detail: Option<String>,
}

/// The configured ledger merge driver against the running frob.
#[derive(Debug, Serialize, JsonSchema)]
pub struct DriverCheck {
    /// `ok`, `mismatch` (a different frob), `unresolvable`, `unset` or `skipped`.
    pub state: String,
    /// The configured driver command, when set.
    pub command: Option<String>,
    /// What went wrong, when not `ok`.
    pub detail: Option<String>,
    /// The exact command that fixes it, when not `ok`.
    pub fix: Option<String>,
}

/// Bytes and item count of one garbage-collection category.
#[derive(Debug, Serialize, JsonSchema)]
pub struct GcCategory {
    /// `worktrees`, `build`, `caches`, `artifacts` or `land-base`.
    pub category: String,
    /// How many items.
    pub items: usize,
    /// Their total bytes.
    pub bytes: u64,
}

/// What `init --fix` collected.
#[derive(Debug, Serialize, JsonSchema)]
pub struct GcFixed {
    /// Bytes reclaimed by the pass.
    pub reclaimed_bytes: u64,
    /// Reclaimed per category.
    pub by_category: Vec<GcCategory>,
    /// Problems the pass met (they never fail it).
    pub warnings: Vec<String>,
}

/// Garbage-collection state: the last pass, current usage, and what a pass would reclaim now.
#[derive(Debug, Serialize, JsonSchema)]
pub struct GcInfo {
    /// `ok`, or `skipped: <why>` when there is no repository or the report could not be built.
    pub state: String,
    /// Unix seconds of the last pass, absent when none ran.
    pub last_run_unix: Option<i64>,
    /// Bytes the last pass reclaimed.
    pub last_reclaimed_bytes: u64,
    /// Bytes reclaimed over all passes.
    pub total_reclaimed_bytes: u64,
    /// Passes so far.
    pub passes: u64,
    /// Current usage per category.
    pub usage: Vec<frob_worktree::gc::stamp::Usage>,
    /// What a pass would reclaim now (a dry run), per category.
    pub would_reclaim: Vec<GcCategory>,
    /// Total bytes a pass would reclaim now.
    pub would_reclaim_bytes: u64,
    /// Things a pass keeps on purpose, with reasons.
    pub kept: Vec<frob_worktree::gc::pass::Kept>,
    /// Present with `--fix`: what the pass just collected.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub fixed: Option<GcFixed>,
}

/// Lease-file health: unreadable lease files and what `--fix` did about them.
#[derive(Debug, Serialize, JsonSchema)]
pub struct LeaseInfo {
    /// `ok`, or `skipped: <why>` when there is no repository work tree or the store could not be read.
    pub state: String,
    /// Lease files that cannot be parsed (path and parse error); they are skipped by every verb.
    pub corrupt: Vec<frob_lease::CorruptLease>,
    /// Present with `--fix`: where each corrupt file was moved (`<name>.toml.corrupt`).
    #[serde(skip_serializing_if = "Option::is_none")]
    pub quarantined: Option<Vec<String>>,
}

/// Local lands not on origin: the row 52 count `frob remote refresh` prints, as a doctor section.
#[derive(Debug, Serialize, JsonSchema)]
pub struct LandsInfo {
    /// `ok`, or `skipped: <why>` when there is no work tree, remote base ref or readable ledger.
    pub state: String,
    /// Done tickets whose land commit origin's base lacks, as `<handle> at <commit>`.
    pub lands: Vec<String>,
    /// Tickets whose latest lease event is an eviction.
    pub evicted: usize,
}

/// Output of `doctor`.
#[derive(Debug, Serialize, JsonSchema)]
pub struct DoctorData {
    /// Tool versions.
    pub toolchain: Toolchain,
    /// Git discovery.
    pub git: GitInfo,
    /// Cache health.
    pub cache: CacheInfo,
    /// Config status.
    pub config: ConfigInfo,
    // frob:ticket 01MA10AFK1SG3YE218VRTVTDFS
    /// The host product and every old-layout file at the root (config-consolidation.md); reported only, nothing refuses yet.
    pub layout: gob_config::layout::Layout,
    /// Ledger ref.
    pub ledger: LedgerInfo,
    /// Merge driver resolution.
    pub driver: DriverCheck,
    /// Sibling binaries: which location is used and any second copy with its version.
    pub siblings: Vec<SiblingRow>,
    /// Garbage collection: last pass, usage and what a pass would reclaim.
    pub gc: GcInfo,
    /// Lease files: corrupt ones and their quarantine.
    pub leases: LeaseInfo,
    /// Local lands origin's base lacks (distributed-tickets.md row 52).
    pub lands: LandsInfo,
    /// Language adapters: fidelity and capability precisions.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub languages: Option<LanguagesReport>,
    /// Written `sorry` holes grouped by ticket; present with `--sorries`.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub sorries: Option<crate::doctor_sorries::SorriesReport>,
}

// frob:ticket 01M97H3T8QATWW5QA5WZBTSVNB
// frob:ticket 01M9BV34W5QX29CN38PFP3JPKA
/// First output line of `<program> --version` (stdout, else stderr: older Python and pytest print there), or `None` when it cannot run.
fn probe(runner: &Runner, program: Program, cwd: &std::path::Path) -> Option<String> {
    probe_with(runner, program, cwd, &["--version"])
}

// frob:ticket 01M9GMGY3AKD20QGM9S3NAYZA9
/// First output line of `<program> <args>` (stdout, else stderr), or `None` when it cannot run.
pub(crate) fn probe_with(
    runner: &Runner,
    program: Program,
    cwd: &std::path::Path,
    args: &[&str],
) -> Option<String> {
    let label = program.label();
    let spec = Spec {
        program,
        args: args.iter().map(|a| (*a).to_owned()).collect(),
        cwd: Some(cwd.to_path_buf()),
        env: Vec::new(),
        timeout: PROBE_TIMEOUT,
        capture: true,
    };
    match runner.run(&spec) {
        Ok(out) if out.status == ExecOutcome::Exited(0) => out
            .stdout
            .lines()
            .chain(out.stderr.lines())
            .find(|l| !l.trim().is_empty())
            .map(str::to_owned),
        Ok(out) => {
            tracing::info!(tool = %label, status = ?out.status, "version probe failed");
            None
        }
        Err(e) => {
            tracing::info!(tool = %label, error = %e, "version probe unavailable");
            None
        }
    }
}

/// How to get a pytest that `frob test run` can run, shown when the probe finds none.
const PYTEST_REMEDY: &str = "install it into the interpreter frob test run uses (`python -m pip install pytest`, in the repository `.venv` or the interpreter `[tests] python` names)";

/// The `[tests] python` interpreter name of the repository at `root`; empty when unset or unreadable.
// frob:ticket 01M9M2RG17WVCX54SN890AHWHM
fn tests_python_knob(root: &std::path::Path) -> String {
    gob_config::load::<frob_evidence::TestsTable>(root, PRODUCT).map_or_else(
        |e| {
            tracing::warn!(error = %e, "[tests] unreadable; probing pytest without it");
            String::new()
        },
        |l| l.value.python,
    )
}

/// The version line of the pytest `frob test run` would run (`[tests] python`, else the repository `.venv`, else `pytest` on `PATH`), probed the way it is launched.
// frob:ticket 01M9M2RG17WVCX54SN890AHWHM
fn probe_pytest(
    runner: &Runner,
    root: &std::path::Path,
    python: &str,
    cwd: &std::path::Path,
) -> Option<String> {
    let (program, prefix) = frob_evidence::provider::pytest_runner(root, python).into_parts();
    let mut args: Vec<&str> = prefix.iter().map(String::as_str).collect();
    args.push("--version");
    probe_with(runner, program, cwd, &args)
}

/// [`probe_pytest`] with the interpreter the repository's `[tests] python` names.
// frob:ticket 01M9M2RG17WVCX54SN890AHWHM
fn probe_repo_pytest(
    runner: &Runner,
    root: &std::path::Path,
    cwd: &std::path::Path,
) -> Option<String> {
    probe_pytest(runner, root, &tests_python_knob(root), cwd)
}

// frob:ticket 01M9GMGY3AKD20QGM9S3NAYZA9
/// Whether `path` is under a `WindowsApps` directory (the Microsoft Store `python.exe` alias, which only opens the Store when no Python is installed).
fn is_store_alias(path: &std::path::Path) -> bool {
    path.components()
        .any(|c| c.as_os_str().eq_ignore_ascii_case("WindowsApps"))
}

// frob:ticket 01M9GMGY3AKD20QGM9S3NAYZA9
/// What the Python probe found: the version of the first interpreter that runs, and whether a Store alias was skipped on the way.
struct PythonProbe {
    /// First line of `--version` of the first `python3`, `python` or `py` on `PATH` that runs.
    version: Option<String>,
    /// True when a Microsoft Store alias was on `PATH` and did not run.
    store_stub: bool,
}

// frob:ticket 01M9GMGY3AKD20QGM9S3NAYZA9
/// Try every `python3`, `python` and `py` on `PATH` in order, so a Store stub ahead of a real install does not hide it.
fn probe_python(runner: &Runner, cwd: &std::path::Path) -> PythonProbe {
    let mut store_stub = false;
    for name in ["python3", "python", "py"] {
        for path in which::which_all(name).into_iter().flatten() {
            let stub = is_store_alias(&path);
            if let Some(version) = probe(runner, Program::Hook { path }, cwd) {
                return PythonProbe {
                    version: Some(version),
                    store_stub,
                };
            }
            store_stub |= stub;
        }
    }
    PythonProbe {
        version: None,
        store_stub,
    }
}

// frob:ticket 01M9GMGY3AKD20QGM9S3NAYZA9
/// A tool a project language needs: how to probe it and what to do when it is missing.
struct Need {
    /// The language the marker file belongs to.
    language: &'static str,
    /// The program on `PATH`.
    tool: &'static str,
    /// The arguments that print its version.
    args: &'static [&'static str],
    /// How to install it.
    remedy: &'static str,
}

/// The tools each language marker file at the repository root asks for.
const NEEDS: &[(&str, Need)] = &[
    (
        "go.mod",
        Need {
            language: "go",
            tool: "go",
            args: &["version"],
            remedy: "install Go from https://go.dev/dl/",
        },
    ),
    (
        "pom.xml",
        Need {
            language: "java",
            tool: "java",
            args: &["--version"],
            remedy: "install a JDK (https://adoptium.net/)",
        },
    ),
    (
        "pom.xml",
        Need {
            language: "java",
            tool: "mvn",
            args: &["--version"],
            remedy: "install Maven (https://maven.apache.org/) or add the Maven wrapper",
        },
    ),
    (
        "build.gradle",
        Need {
            language: "java",
            tool: "java",
            args: &["--version"],
            remedy: "install a JDK (https://adoptium.net/)",
        },
    ),
    (
        "build.gradle",
        Need {
            language: "java",
            tool: "gradle",
            args: &["--version"],
            remedy: "install Gradle (https://gradle.org/) or add the Gradle wrapper",
        },
    ),
    (
        "build.gradle.kts",
        Need {
            language: "java",
            tool: "java",
            args: &["--version"],
            remedy: "install a JDK (https://adoptium.net/)",
        },
    ),
    (
        "build.gradle.kts",
        Need {
            language: "java",
            tool: "gradle",
            args: &["--version"],
            remedy: "install Gradle (https://gradle.org/) or add the Gradle wrapper",
        },
    ),
    (
        ".sln",
        Need {
            language: "csharp",
            tool: "dotnet",
            args: &["--version"],
            remedy: "install the .NET SDK from https://dotnet.microsoft.com/download",
        },
    ),
    (
        ".csproj",
        Need {
            language: "csharp",
            tool: "dotnet",
            args: &["--version"],
            remedy: "install the .NET SDK from https://dotnet.microsoft.com/download",
        },
    ),
    (
        "package.json",
        Need {
            language: "node",
            tool: "node",
            args: &["--version"],
            remedy: "install Node.js from https://nodejs.org/",
        },
    ),
    (
        "pyproject.toml",
        Need {
            language: "python",
            tool: "uvx",
            args: &["--version"],
            remedy: "install uv from https://docs.astral.sh/uv/ (the ruff stage `frob init` adds runs through uvx), or point that stage's `command` at an installed ruff",
        },
    ),
    (
        "requirements.txt",
        Need {
            language: "python",
            tool: "uvx",
            args: &["--version"],
            remedy: "install uv from https://docs.astral.sh/uv/ (the ruff stage `frob init` adds runs through uvx), or point that stage's `command` at an installed ruff",
        },
    ),
];

// frob:ticket 01M9GMGY3AKD20QGM9S3NAYZA9
/// The names of the entries directly in `root` (empty when it cannot be listed).
fn root_names(root: &std::path::Path) -> Vec<String> {
    std::fs::read_dir(root)
        .into_iter()
        .flatten()
        .flatten()
        .map(|e| crate::pathtext::name_text(&e.file_name()))
        .collect()
}

// frob:ticket 01M9GMGY3AKD20QGM9S3NAYZA9
/// The needs whose marker (a file name, or a `.ext` suffix) is among `names`, each tool once.
fn needs_for(names: &[String]) -> Vec<&'static Need> {
    let mut out: Vec<&'static Need> = Vec::new();
    for (marker, need) in NEEDS {
        let hit = if marker.starts_with('.') {
            names.iter().any(|n| n.ends_with(marker))
        } else {
            names.iter().any(|n| n == marker)
        };
        if hit && !out.iter().any(|o| o.tool == need.tool) {
            out.push(need);
        }
    }
    out
}

// frob:ticket 01M9GMGY3AKD20QGM9S3NAYZA9
// frob:ticket 01M9G9TGCR6ATKNGXNBYJZEH8P
/// Probe every tool the repository root's marker files ask for, then the declared vitest and jest.
fn detected_tools(
    runner: &Runner,
    root: &std::path::Path,
    cwd: &std::path::Path,
) -> Vec<DetectedTool> {
    needs_for(&root_names(root))
        .into_iter()
        .map(|need| {
            let program = Program::Tool {
                name: need.tool.to_owned(),
            };
            let version = probe_with(runner, program, cwd, need.args);
            DetectedTool {
                language: need.language.to_owned(),
                tool: need.tool.to_owned(),
                remedy: version.is_none().then(|| need.remedy.to_owned()),
                version,
            }
        })
        .chain(crate::doctor_js::runner_tools(runner, root, cwd))
        .collect()
}

// frob:ticket 01M9R5HCWYJK9JJ9MT9XAARQWP
/// Whether a Python marker file (`pyproject.toml`, `requirements.txt`, ...) sits at the repository root.
fn is_python_project(root: &std::path::Path) -> bool {
    needs_for(&root_names(root))
        .iter()
        .any(|n| n.language == "python")
}

// frob:ticket 01M9R5HCWYJK9JJ9MT9XAARQWP
/// The install remedy for a missing pytest, only when the root is a Python project.
fn pytest_remedy(root: &std::path::Path, missing: bool) -> Option<String> {
    (missing && is_python_project(root)).then(|| PYTEST_REMEDY.to_owned())
}

// frob:ticket 01M9GMGY3AKD20QGM9S3NAYZA9
/// The warning for a Python project with no runnable Python (naming the Store stub when that is what `PATH` holds), `None` otherwise.
fn python_warning(root: &std::path::Path, python: &PythonProbe) -> Option<String> {
    if python.version.is_some() || !is_python_project(root) {
        return None;
    }
    let found = if python.store_stub {
        "only the Microsoft Store python alias is on PATH, and it does not run"
    } else {
        "no python3, python or py runs from PATH"
    };
    Some(format!(
        "python: {found}; remedy: install Python from https://www.python.org/downloads/ (or `winget install Python.Python.3.12`) and put it on PATH"
    ))
}

/// The siblings frob spawns, in discovery order.
const SIBLING_PRODUCTS: [&str; 2] = ["grimble", "crunk"];

/// Discover `product` with [`find_sibling`] and probe the copy in use and any second copy.
// frob:ticket 01M421F7Q66MW38R7J1JS1VMBC
fn sibling_row(runner: &Runner, product: &str, cwd: &std::path::Path) -> SiblingRow {
    let version_of = |path: &std::path::Path| {
        probe(
            runner,
            Program::Hook {
                path: path.to_path_buf(),
            },
            cwd,
        )
    };
    let Ok(found) = find_sibling(product) else {
        return SiblingRow {
            product: product.to_owned(),
            location: "absent".to_owned(),
            path: None,
            version: None,
            other: None,
        };
    };
    let version = version_of(&found.path);
    let other = found.other.as_deref().map(|p| {
        let other_version = version_of(p);
        OtherCopy {
            path: Shown::of(p).to_string(),
            differs: other_version != version,
            version: other_version,
        }
    });
    SiblingRow {
        product: product.to_owned(),
        location: found.origin.label().to_owned(),
        path: Some(Shown::of(&found.path).to_string()),
        version,
        other,
    }
}

/// `Doctor` flags.
#[derive(Debug, Clone, clap::Args)]
#[command(about = None, long_about = None)]
struct DoctorArgs {
    #[arg(
        long,
        help = "Also run the dry-run garbage-collection plan (slower): what a pass would reclaim"
    )]
    gc_plan: bool,
    #[arg(
        long,
        help = "Also list every grimble `sorry` grouped by its ticket= (runs `grimble graph show`); a sorry with no open ticket= is flagged by PM040"
    )]
    sorries: bool,
}

impl Doctor {
    /// Add the `--gc-plan` and `--sorries` flags to the generic `doctor` verb.
    pub fn configure(cmd: gob_cli::clap::Command) -> gob_cli::clap::Command {
        gob_cli::augment::<DoctorArgs>(cmd)
    }

    /// Read the flags back from the parsed matches.
    ///
    /// # Errors
    ///
    /// Never today; the signature matches the verb contract.
    pub fn from_matches(matches: &gob_cli::clap::ArgMatches) -> Result<Self, CliError> {
        let a = gob_cli::parse::<DoctorArgs>(matches)?;
        Ok(Self {
            gc_plan: a.gc_plan,
            sorries: a.sorries,
        })
    }

    /// Survey the environment and return the report.
    ///
    /// # Errors
    ///
    /// A refusal when the merge-driver check cannot read the repository config.
    // frob:ticket 01M97H3T8QATWW5QA5WZBTSVNB
    // frob:ticket 01M9GMGY3AKD20QGM9S3NAYZA9
    // frob:ticket 01M9M2RG17WVCX54SN890AHWHM
    // frob:ticket 01M9PZC1D5XNS18HASX7SMYV48
    // frob:ticket 01M9R5HCWYJK9JJ9MT9XAARQWP
    // frob:ticket 01MA10AFK1SG3YE218VRTVTDFS
    // frob:ticket 01MA2NMH5VJVNZD6QAG16QRTD6
    pub fn run(&self, ctx: &Context) -> Outcome<DoctorData> {
        let runner = Runner::new(Limits { jobs: 2 });
        let located = Located::discover(&ctx.cwd);
        let python = probe_python(&runner, &ctx.cwd);
        let python_warning = python_warning(&located.root, &python);
        let pytest = probe_repo_pytest(&runner, &located.root, &ctx.cwd);
        let mut toolchain = Toolchain {
            rustc: probe(
                &runner,
                Program::Tool {
                    name: "rustc".to_owned(),
                },
                &ctx.cwd,
            ),
            cargo: probe(&runner, Program::Cargo, &ctx.cwd),
            python: python.version,
            pytest: pytest.clone(),
            pytest_remedy: pytest_remedy(&located.root, pytest.is_none()),
            detected: detected_tools(&runner, &located.root, &ctx.cwd),
        };
        let git = git_info(&located, &ctx.cwd);
        // frob:ticket 01M42EZ8J63P84XFKTR2GXRW72
        if let Some(repo) = &located.repo {
            frob_ledger::redact::RuleSet::mention_local_files(repo.common_dir());
        }

        let cfg = crate::workspace::load_config(&located.root)?;
        let declared_missing = crate::doctor_tools::missing_tools(&located.root, &cfg);
        let tool_warnings: Vec<String> = declared_missing
            .iter()
            .filter_map(|t| t.remedy.clone())
            .collect();
        toolchain.detected.extend(declared_missing);

        let cache = cache_info(&located, &cfg);

        let (config, findings) = config_info(&located.root);
        let layout = gob_config::layout::detect(&located.root);

        let (ledger, protection) = ledger_with_protection(&located, &cfg);
        let driver = driver_check(&located)?;
        let siblings: Vec<SiblingRow> = SIBLING_PRODUCTS
            .iter()
            .map(|p| sibling_row(&runner, p, &ctx.cwd))
            .collect();
        let gc = gc_info(&located, &cfg, false, self.gc_plan, &ctx.clock);
        let leases = lease_info(&located, &cfg, false, &ctx.clock);
        let lands = lands_info(&located, &cfg, &ctx.clock);
        let languages = Some(languages_report(&located.root, &cfg));
        let sorries = self.sorries.then(|| sorries_section(&located, &cfg, ctx));
        tracing::info!(
            git = git.discovered,
            cache = %cache.state,
            ledger = ledger.reachable,
            missing_knobs = config.missing_knobs,
            "doctor finished"
        );
        let mut warnings: Vec<String> = driver
            .detail
            .as_ref()
            .zip(driver.fix.as_ref())
            .map(|(d, f)| format!("{d}; fix: {f}"))
            .into_iter()
            .collect();
        for c in &leases.corrupt {
            warnings.push(format!(
                "corrupt lease file {} ({}); remedy: run `frob init --fix` to move it aside as <name>.toml.corrupt",
                Shown::of(&c.path),
                c.message
            ));
        }
        warnings.extend(python_warning);
        warnings.extend(tool_warnings);
        warnings.extend(lands_warning(&lands, &cfg.sync.remote));
        // frob:ticket 01M5BJ2EVKDA4RYRDFRVHZ1FDQ
        warnings.extend(crate::agent_cmd::drift_warnings(&located.root, &cfg));
        warnings.extend(sibling_warnings(&siblings));
        warnings.extend(demotion_warnings(&located.root, &cfg));
        // frob:ticket 01M7BP3DVBGTPRC7R3THSP1Y5P
        warnings.extend(attester_warnings(&runner, &located.root, &cfg));
        warnings.extend(located_base_warning(&runner, &located, &cfg));
        warnings.extend(layout_warnings(&layout));
        warnings.extend(cache_cap_warning(&cache));
        let payload = Payload::new(DoctorData {
            toolchain,
            git,
            cache,
            config,
            layout,
            ledger,
            driver,
            siblings,
            gc,
            leases,
            lands,
            languages,
            sorries,
        })
        .with_findings(findings.into_iter().chain(protection).collect());
        let payload = {
            let rows = crate::text_view::doctor_rows(&payload.data);
            payload.with_pretty(rows)
        };
        Ok(warnings
            .into_iter()
            .fold(payload, gob_cli::Payload::with_warning))
    }
}

// frob:ticket 01MAG8DHT9ZE1EHPTPTM0SRKEH
/// The `--sorries` section: the model's sorries grouped by ticket, judged against the ledger when it opens.
fn sorries_section(
    located: &Located,
    cfg: &FrobConfig,
    ctx: &Context,
) -> crate::doctor_sorries::SorriesReport {
    let ledger = located
        .repo
        .clone()
        .map(|r| frob_ledger::Ledger::open(r, cfg.ledger(), ctx.clock.clone()));
    match frob_ledger::design::DesignGraph::load(&located.root) {
        Ok(graph) => crate::doctor_sorries::report(&graph, ledger.as_ref()),
        Err(e) => crate::doctor_sorries::unavailable(&e.to_string()),
    }
}

/// The config section and its `CFG001` findings (none, logged, when the check cannot run).
// frob:ticket 01MA10AFK1SG3YE218VRTVTDFS
fn config_info(root: &std::path::Path) -> (ConfigInfo, Vec<gob_rules::Finding>) {
    let descs = registered_tables();
    let findings = match gob_config::check(root, PRODUCT, &table_refs(&descs)) {
        Ok(f) => f,
        Err(e) => {
            tracing::warn!(error = %e, "CFG001 check skipped");
            Vec::new()
        }
    };
    let path = root.join(format!("{PRODUCT}.toml"));
    let config = ConfigInfo {
        present: path.is_file(),
        path: Shown::of(&path).to_string(),
        missing_knobs: findings.len(),
    };
    (config, findings)
}

/// One warning per root path the layout scan could not judge; such a path is never read as absent.
// frob:ticket 01MA10AFK1SG3YE218VRTVTDFS
fn layout_warnings(layout: &gob_config::layout::Layout) -> Vec<String> {
    layout
        .unreadable
        .iter()
        .map(|u| {
            format!(
                "layout: cannot judge `{}` ({}), so it is not treated as absent; remedy: repair it (resolve conflict markers, replace a link or directory with the file) or remove it",
                u.path, u.reason
            )
        })
        .collect()
}

/// The warning for a repository where git has no author identity, which every ledger write needs; `None` when one is set or there is no repository.
// frob:ticket 01M963JBEE5DG72PB4B6SF4XPN
fn identity_warning(located: &Located) -> Option<String> {
    let repo = located.repo.as_ref()?;
    if repo.config_user().is_some() {
        return None;
    }
    Some(
        "git has no user.name/user.email, so ticket and cycle verbs will refuse (E-GIT-IDENTITY); fix: git config user.name \"Your Name\" and git config user.email \"you@example.com\" (add --global for every repository)"
            .to_owned(),
    )
}

// frob:ticket 01M7BP3DVBGTPRC7R3THSP1Y5P
/// Warnings for `[evidence] attesters` entries that match no committer in history; none when git history is unreadable.
fn attester_warnings(runner: &Runner, root: &std::path::Path, cfg: &FrobConfig) -> Vec<String> {
    if cfg.evidence.attesters.is_empty() {
        return Vec::new();
    }
    let spec = gob_git::git_spec(root, ["log", "--format=%ae%n%ce"], PROBE_TIMEOUT);
    match runner.run(&spec) {
        Ok(out) if out.status == ExecOutcome::Exited(0) => {
            let committers = committer_emails(&out.stdout);
            frob_release::criteria::attester_problems(&cfg.evidence.attesters, &committers)
        }
        other => {
            tracing::warn!(result = ?other.map(|o| o.status), "committer history unreadable; attesters not checked");
            Vec::new()
        }
    }
}

// frob:ticket 01M9PZC1D5XNS18HASX7SMYV48
// frob:ticket 01M9TRY860TJQJKAC5XCFM7989
/// The git identity warning, then `base_warning` for the configured base when the project is in a git work tree, then `implicit_orphan_warning`.
fn located_base_warning(runner: &Runner, located: &Located, cfg: &FrobConfig) -> Vec<String> {
    let base = located
        .repo
        .as_ref()
        .filter(|r| r.work_dir().is_some())
        .and_then(|repo| base_warning(runner, repo, &located.root, &cfg.check.base));
    identity_warning(located)
        .into_iter()
        .chain(base)
        .chain(implicit_orphan_warning(located, cfg))
        .collect()
}

// frob:ticket 01M9PZC1D5XNS18HASX7SMYV48
/// The warning for a `[check] base` that names no commit, which makes every changed-since check fail; `None` when it resolves, is unset, or the repository has no commits yet.
fn base_warning(
    runner: &Runner,
    repo: &gob_git::Repo,
    root: &std::path::Path,
    base: &str,
) -> Option<String> {
    if !base_names_no_commit(runner, root, base) {
        return None;
    }
    tracing::warn!(base, "check.base names no commit");
    Some(base_warning_text(repo, root, base))
}

// frob:ticket 01M9Q60VQFQEZP0SM24XSB73ZT
/// True when `base` is set, the repository has a commit, and `base` still names no commit.
fn base_names_no_commit(runner: &Runner, root: &std::path::Path, base: &str) -> bool {
    let resolves = |rev: &str| {
        let spec = gob_git::git_spec(
            root,
            ["rev-parse", "--verify", "--quiet", rev],
            PROBE_TIMEOUT,
        );
        matches!(runner.run(&spec), Ok(o) if o.status == ExecOutcome::Exited(0))
    };
    if base.trim().is_empty() || !resolves("HEAD^{commit}") {
        return false;
    }
    base.starts_with('-') || !resolves(&format!("{base}^{{commit}}"))
}

// frob:ticket 01M9Q60VQFQEZP0SM24XSB73ZT
/// The warning text for an unresolvable `[check] base`, with the detected default branch as a hint.
fn base_warning_text(repo: &gob_git::Repo, root: &std::path::Path, base: &str) -> String {
    let detected = crate::init::default_branch(repo, root).ok();
    let hint = detected.map_or_else(String::new, |d| {
        format!("; this repository's default branch is `{d}`")
    });
    format!(
        "[check] base `{base}` in frob.toml names no commit, so changed-since checks cannot run{hint}; fix: set `base` under [check] in frob.toml to your default branch"
    )
}

// frob:ticket 01M7BP3DVBGTPRC7R3THSP1Y5P
/// Distinct, sorted, non-empty emails from `git log --format=%ae%n%ce` output.
fn committer_emails(stdout: &str) -> Vec<String> {
    let set: std::collections::BTreeSet<String> = stdout
        .lines()
        .map(str::trim)
        .filter(|l| !l.is_empty())
        .map(str::to_owned)
        .collect();
    set.into_iter().collect()
}

/// Judge the configured merge driver; a missing repository or an unset driver is not a problem.
fn driver_check(located: &Located) -> Result<DriverCheck, CliError> {
    let mut check = DriverCheck {
        state: "skipped".to_owned(),
        command: None,
        detail: None,
        fix: None,
    };
    if located.repo.is_none() {
        return Ok(check);
    }
    let Some(command) = configured_driver(&located.root)? else {
        "unset".clone_into(&mut check.state);
        return Ok(check);
    };
    let (state, detail) = match judge_driver(&command)? {
        DriverVerdict::Same => ("ok", None),
        DriverVerdict::Other(p) => (
            "mismatch",
            Some(format!(
                "merge driver `{command}` resolves to {p}, a different frob than the running one"
            )),
        ),
        DriverVerdict::Unresolvable(why) => (
            "unresolvable",
            Some(format!("merge driver `{command}` does not resolve: {why}")),
        ),
    };
    if detail.is_some() {
        check.fix = Some(fix_command());
    }
    state.clone_into(&mut check.state);
    check.detail = detail;
    check.command = Some(command);
    tracing::info!(state = %check.state, "merge driver checked");
    Ok(check)
}

// frob:ticket 01MB6SF7NPGYQ66RVWZSGZ4KX7
/// Every file the check walk sees under `root`, none when the walk fails.
fn walked_files(root: &std::path::Path, cfg: &FrobConfig) -> Vec<gob_walk::FileEntry> {
    let mut exclude = vec!["/.frob/".to_owned(), "/target/".to_owned()];
    exclude.extend(cfg.check.exclude.iter().cloned());
    let walked = walk(
        root,
        &WalkConfig {
            exclude,
            size_cap: cfg.check.size_cap,
            ..WalkConfig::default()
        },
    );
    match walked {
        Ok(w) => w.files,
        Err(e) => {
            tracing::warn!(error = %e, "walk failed; language report has no file counts");
            Vec::new()
        }
    }
}

// frob:ticket 01MB6SF7NPGYQ66RVWZSGZ4KX7
/// Adapters with their fidelity and capabilities, plus the walked extensions with none.
fn languages_report(root: &std::path::Path, cfg: &FrobConfig) -> LanguagesReport {
    let files = walked_files(root, cfg);
    let mut claimed: BTreeMap<&'static str, usize> = BTreeMap::new();
    let mut unadapted: BTreeMap<String, usize> = BTreeMap::new();
    for f in &files {
        if let Some(a) = adapter_for(&f.language) {
            *claimed.entry(a.language()).or_default() += 1;
        } else {
            let ext = std::path::Path::new(&f.path)
                .extension()
                .map(crate::pathtext::name_text)
                .map_or_else(
                    || "(none)".to_owned(),
                    |e| format!(".{}", e.to_ascii_lowercase()),
                );
            *unadapted.entry(ext).or_default() += 1;
        }
    }
    let mut rows: Vec<LanguageRow> = fidelity_report()
        .into_iter()
        .map(|a| LanguageRow {
            language: a.language.to_owned(),
            fidelity: a.fidelity.to_string(),
            adapter: a.identity,
            files: claimed.get(a.language).copied().unwrap_or(0),
            capabilities: a
                .capabilities
                .into_iter()
                .map(|(c, p)| CapabilityRow {
                    capability: c.name().to_owned(),
                    precision: p.label().to_owned(),
                })
                .collect(),
        })
        .collect();
    for r in &mut rows {
        if r.language == "opaque" {
            r.files = unadapted.values().sum();
        }
    }
    tracing::info!(
        adapters = rows.len(),
        extensions = unadapted.len(),
        "language report"
    );
    LanguagesReport {
        adapters: rows,
        unadapted: unadapted
            .into_iter()
            .map(|(extension, files)| UnadaptedRow {
                extension,
                fidelity: Fidelity::F0.to_string(),
                unit: "opaque(no-adapter)".to_owned(),
                files,
            })
            .collect(),
    }
}

fn git_info(located: &Located, cwd: &std::path::Path) -> GitInfo {
    let Some(repo) = &located.repo else {
        return GitInfo {
            discovered: false,
            root: None,
            branch: None,
            head: None,
            linked_worktree: false,
            error: Some(format!("no git repository at or above {}", Shown::of(cwd))),
        };
    };
    let (branch, head, error) = match repo.head() {
        Ok(h) => (h.branch, h.oid.map(|o| o.to_string()), None),
        Err(e) => (None, None, Some(e.to_string())),
    };
    GitInfo {
        discovered: true,
        root: repo.work_dir().map(|p| Shown::of(p).to_string()),
        branch,
        head,
        linked_worktree: repo.is_linked_worktree(),
        error,
    }
}

fn cache_info(located: &Located, cfg: &FrobConfig) -> CacheInfo {
    if located.repo.is_none() {
        return CacheInfo {
            state: "skipped: not a git repository".to_owned(),
            dir: None,
            artifacts: 0,
            findings: 0,
            repo_rule: 0,
            db_bytes: 0,
            artifact_bytes: 0,
            max_artifact_bytes: 0,
            max_rows: 0,
            max_age_days: 0,
        };
    }
    let dir = located.root.join(".frob");
    let cache = Cache::open_with(
        &dir,
        CacheConfig {
            busy_timeout: Duration::from_millis(cfg.cache.busy_timeout_ms),
        },
    );
    let stats = cache.stats();
    let bounds = gob_cache::Bounds::from_env();
    CacheInfo {
        state: if stats.null { "null-fallback" } else { "ok" }.to_owned(),
        dir: Some(Shown::of(&dir).to_string()),
        artifacts: stats.artifacts,
        findings: stats.findings,
        repo_rule: stats.repo_rule,
        db_bytes: cache.db_bytes(),
        artifact_bytes: stats.artifact_bytes,
        max_artifact_bytes: bounds.artifact_bytes,
        max_rows: bounds.small_rows,
        max_age_days: bounds.small_age_days,
    }
}

/// The warning for a cache that has reached an artifact-byte or row cap (a `0` cap is off).
// frob:ticket 01MA5CGVGNNG1WDRHDFT5HJ9QA
fn cache_cap_warning(c: &CacheInfo) -> Option<String> {
    let hit = |n: u64, cap: u64| cap > 0 && n >= cap;
    let mut full: Vec<String> = Vec::new();
    if hit(c.artifact_bytes, c.max_artifact_bytes) {
        full.push(format!(
            "artifacts hold {} bytes of the {} byte cap ({})",
            c.artifact_bytes,
            c.max_artifact_bytes,
            gob_cache::ARTIFACT_CAP_ENV
        ));
    }
    for (name, rows) in [("findings", c.findings), ("repo-rule", c.repo_rule)] {
        if hit(rows, c.max_rows) {
            full.push(format!(
                "{name} hold {rows} rows of the {} row cap ({})",
                c.max_rows,
                gob_cache::ROW_CAP_ENV
            ));
        }
    }
    if full.is_empty() {
        return None;
    }
    Some(format!(
        "cache at its cap: {}; the oldest rows are evicted on the next open, raise the cap or set it to 0 to turn it off",
        full.join("; ")
    ))
}

/// The warning for a repository that predates the orphan default: `ref_mode` is not set in `frob.toml`, the ticket branch does not exist, but `tickets/` sits on the configured ref.
///
/// Such a repository kept its ledger on the code branch (the old `trunk` default); with the
/// orphan default its tickets would silently look missing, so name both ways out.
// frob:ticket 01M9TRY860TJQJKAC5XCFM7989
fn implicit_orphan_warning(located: &Located, cfg: &FrobConfig) -> Option<String> {
    if cfg.tickets.ref_mode != crate::config::RefModeKnob::Orphan {
        return None;
    }
    let repo = located.repo.as_ref()?;
    let text = std::fs::read_to_string(located.root.join("frob.toml")).unwrap_or_default();
    let explicit = text
        .parse::<toml::Table>()
        .ok()
        .and_then(|t| t.get("tickets")?.get("ref_mode").cloned())
        .is_some();
    let branch = &cfg.tickets.branch;
    let ledger_ref = &cfg.tickets.r#ref;
    if explicit
        || repo.rev_parse(&format!("refs/heads/{branch}")).is_ok()
        || repo
            .rev_parse(&format!("{ledger_ref}:{}", cfg.tickets.dir))
            .is_err()
    {
        return None;
    }
    Some(format!(
        "`{}/` exists on `{ledger_ref}` but [tickets] ref_mode is not set, so it defaults to orphan and the ticket branch `{branch}` does not exist; remedy: add `ref_mode = \"trunk\"` under [tickets] in frob.toml to keep the ledger on `{ledger_ref}`, or run `frob ticket branch init` to move to the ticket-branch layout",
        cfg.tickets.dir
    ))
}

// frob:ticket 01M963JBEE5DG72PB4B6SF4XPN
fn ledger_info(located: &Located, cfg: &FrobConfig) -> LedgerInfo {
    let name = cfg.tickets.r#ref.clone();
    let result = match &located.repo {
        Some(repo) => repo.rev_parse(&name).map_err(|e| {
            if repo.rev_parse("HEAD").is_err() {
                format!(
                    "no commits yet, so `{name}` does not exist; make the first commit (git add -A, then git commit -m \"first commit\")"
                )
            } else {
                e.to_string()
            }
        }),
        None => Err("not a git repository".to_owned()),
    };
    match result {
        Ok(oid) => LedgerInfo {
            r#ref: name,
            reachable: true,
            oid: Some(oid.to_string()),
            error: None,
            protection: "skipped".to_owned(),
            protection_detail: None,
        },
        Err(e) => LedgerInfo {
            r#ref: name,
            reachable: false,
            oid: None,
            error: Some(e),
            protection: "skipped".to_owned(),
            protection_detail: None,
        },
    }
}

/// The ledger section with its branch-protection verdict, and the `TICK011` finding when there is one.
// frob:ticket 01M3ZX81C81M8ZQWTGQZK2SR2P
fn ledger_with_protection(
    located: &Located,
    cfg: &FrobConfig,
) -> (LedgerInfo, Option<gob_rules::Finding>) {
    let mut ledger = ledger_info(located, cfg);
    let remote = located
        .repo
        .as_ref()
        .and_then(|r| r.remote_url("origin"))
        .unwrap_or_default();
    let finding = protection_check(&mut ledger, cfg, &remote, &frob_check::GithubProbe);
    (ledger, finding)
}

/// Judge the ledger branch's protection into `info` and return the `TICK011` finding, if any.
///
/// Only the orphan ticket-branch layout has a ledger branch; any other layout is `skipped`.
/// An answer that force pushes or deletion are allowed is an Error finding; no token, no
/// GitHub remote or an unreachable API is Unresolved, never clean (security.md 2.11).
// frob:ticket 01M3ZX81C81M8ZQWTGQZK2SR2P
fn protection_check(
    info: &mut LedgerInfo,
    cfg: &FrobConfig,
    remote: &str,
    probe: &dyn ProtectionProbe,
) -> Option<gob_rules::Finding> {
    if cfg.tickets.ref_mode != crate::config::RefModeKnob::Orphan {
        tracing::debug!("ledger protection skipped: not the orphan ticket-branch layout");
        return None;
    }
    let branch = &cfg.tickets.branch;
    let verdict = frob_check::branch_verdict(probe, &cfg.mirror.repo, remote, branch);
    let (state, detail) = match &verdict {
        Verdict::Protected => ("protected", None),
        Verdict::Unprotected(open) => ("unprotected", Some(open.join("; "))),
        Verdict::Unresolved(why) => ("unresolved", Some(why.clone())),
    };
    state.clone_into(&mut info.protection);
    info.protection_detail = detail;
    tick_protect::tick011(&verdict, branch)
}

/// The lease-file section: corrupt files, and with `fix` quarantine them (kept as `.toml.corrupt`, never deleted).
// frob:ticket 01M42MGP62EPY4K7C29M0388X5
pub(crate) fn lease_info(
    located: &Located,
    cfg: &FrobConfig,
    fix: bool,
    clock: &std::sync::Arc<dyn gob_time::Clock>,
) -> LeaseInfo {
    let skipped = |why: String| LeaseInfo {
        state: format!("skipped: {why}"),
        corrupt: Vec::new(),
        quarantined: None,
    };
    let Some(repo) = located.repo.as_ref().filter(|r| r.work_dir().is_some()) else {
        return skipped("not a git work tree".to_owned());
    };
    let store = match frob_lease::LeaseStore::open(repo, cfg.lease.clone(), clock.clone()) {
        Ok(s) => s,
        Err(e) => return skipped(format!("lease store: {e}")),
    };
    let corrupt = match store.corrupt_leases() {
        Ok(c) => c,
        Err(e) => return skipped(e.to_string()),
    };
    let quarantined = if fix && !corrupt.is_empty() {
        match store.quarantine_corrupt() {
            Ok(moved) => Some(moved.iter().map(|p| Shown::of(p).to_string()).collect()),
            Err(e) => {
                tracing::warn!(error = %e, "lease quarantine failed");
                None
            }
        }
    } else {
        None
    };
    tracing::info!(
        corrupt = corrupt.len(),
        fixed = quarantined.is_some(),
        "lease doctor section"
    );
    LeaseInfo {
        state: "ok".to_owned(),
        corrupt: if quarantined.is_some() {
            Vec::new()
        } else {
            corrupt
        },
        quarantined,
    }
}

/// The local-lands section from `frob_land::divergence`; report only, because the repair (`frob land --relaunch`) merges the remote base into a branch and `--fix` never rewrites history.
// frob:ticket 01M5E2MWBXD6DQSNE9AX511AFF
fn lands_info(
    located: &Located,
    cfg: &FrobConfig,
    clock: &std::sync::Arc<dyn gob_time::Clock>,
) -> LandsInfo {
    let skipped = |why: String| LandsInfo {
        state: format!("skipped: {why}"),
        lands: Vec::new(),
        evicted: 0,
    };
    let Some(repo) = located.repo.as_ref().filter(|r| r.work_dir().is_some()) else {
        return skipped("not a git work tree".to_owned());
    };
    let base = cfg
        .tickets
        .r#ref
        .strip_prefix("refs/heads/")
        .unwrap_or(&cfg.tickets.r#ref);
    let remote_base = format!("refs/remotes/{}/{base}", cfg.sync.remote);
    let ledger = frob_ledger::Ledger::open(repo.clone(), cfg.ledger(), clock.clone());
    match frob_land::divergence::diverged_lands(&ledger, &remote_base) {
        Ok(d) => {
            tracing::info!(
                lands = d.lands.len(),
                evicted = d.evicted,
                "lands doctor section"
            );
            LandsInfo {
                state: "ok".to_owned(),
                lands: d
                    .lands
                    .iter()
                    .map(|l| format!("{} at {}", l.handle, l.commit))
                    .collect(),
                evicted: d.evicted,
            }
        }
        Err(e) => {
            tracing::warn!(error = %e, "local land scan failed");
            skipped(e.to_string())
        }
    }
}

// frob:ticket 01M4M8EJGXYZ2RVRPEMAQHZPAW
/// One warning per rule whose persisted not-useful rate exceeds `[check] not_useful_ceiling`, worst first.
fn demotion_warnings(root: &std::path::Path, cfg: &FrobConfig) -> Vec<String> {
    use gob_check::Product;
    let dir = frob_check::Frob::new(frob_check::CheckOptions::default()).telemetry_dir(root);
    let history = match gob_rules::PrecisionHistory::load(&dir) {
        Ok(h) => h,
        Err(err) => {
            tracing::warn!(%err, "precision history unreadable; demotion advice skipped");
            return Vec::new();
        }
    };
    let mut ledger = gob_rules::PrecisionLedger::new();
    history.feed(&mut ledger);
    let demotions = ledger.demotions(cfg.check.not_useful_ceiling);
    tracing::debug!(
        count = demotions.len(),
        ceiling = cfg.check.not_useful_ceiling,
        "demotion advice computed"
    );
    demotions.iter().map(ToString::to_string).collect()
}

/// One warning per sibling product whose PATH copy differs from the one next to frob.
fn sibling_warnings(siblings: &[SiblingRow]) -> Vec<String> {
    siblings
        .iter()
        .filter_map(|row| {
            let other = row.other.as_ref().filter(|o| o.differs)?;
            Some(format!(
                "{} on PATH ({}) differs from the one next to frob ({}); frob uses the one next to it",
                row.product,
                other.version.as_deref().unwrap_or("version unknown"),
                row.version.as_deref().unwrap_or("version unknown"),
            ))
        })
        .collect()
}

/// The doctor warning for local lands origin lacks, with the relaunch remedy; `None` when there are none.
fn lands_warning(lands: &LandsInfo, remote: &str) -> Option<String> {
    (!lands.lands.is_empty()).then(|| {
        format!(
            "{} local lands not on {remote}: {}; remedy: `frob land --relaunch <ticket>` for each",
            lands.lands.len(),
            lands.lands.join(", ")
        )
    })
}

/// Group `report`'s actions by category.
fn by_category(report: &Report) -> Vec<GcCategory> {
    let mut map: BTreeMap<&str, (usize, u64)> = BTreeMap::new();
    for a in &report.actions {
        let e = map.entry(a.category.as_str()).or_default();
        e.0 += 1;
        e.1 += a.bytes;
    }
    map.into_iter()
        .map(|(category, (items, bytes))| GcCategory {
            category: category.to_owned(),
            items,
            bytes,
        })
        .collect()
}

/// An empty garbage-collection section carrying why nothing was measured.
fn gc_skipped(why: &str) -> GcInfo {
    GcInfo {
        state: format!("skipped: {why}"),
        last_run_unix: None,
        last_reclaimed_bytes: 0,
        total_reclaimed_bytes: 0,
        passes: 0,
        usage: Vec::new(),
        would_reclaim: Vec::new(),
        would_reclaim_bytes: 0,
        kept: Vec::new(),
        fixed: None,
    }
}

/// The garbage-collection section: stamp stats always; the costly dry-run plan only with `fix` or `plan_wanted`.
// frob:ticket 01M424QEMYGC9VZZYX9BZXZK29
pub(crate) fn gc_info(
    located: &Located,
    cfg: &FrobConfig,
    fix: bool,
    plan_wanted: bool,
    clock: &std::sync::Arc<dyn gob_time::Clock>,
) -> GcInfo {
    let Some(repo) = located.repo.as_ref().filter(|r| r.work_dir().is_some()) else {
        return gc_skipped("not a git work tree");
    };
    let leases = match frob_lease::LeaseStore::open(repo, cfg.lease.clone(), clock.clone()) {
        Ok(l) => l,
        Err(e) => return gc_skipped(&format!("lease store: {e}")),
    };
    let ledger = match gob_git::Repo::discover(&located.root) {
        Ok(r) => frob_ledger::Ledger::open(r, cfg.ledger(), clock.clone()),
        Err(e) => return gc_skipped(&e.to_string()),
    };
    let run = |mode| gc::glue::run_for(&ledger, &leases, &cfg.worktree, &cfg.gc, mode);
    let fixed = fix.then(|| {
        let r = run(Mode::Forced);
        GcFixed {
            reclaimed_bytes: r.reclaimed_bytes,
            by_category: by_category(&r),
            warnings: r.warnings,
        }
    });
    // The dry-run plan walks every worktree and ticket event log; only pay for it when asked.
    let plan = if fix || plan_wanted {
        run(Mode::DryRun)
    } else {
        tracing::debug!("gc dry-run plan skipped; pass --gc-plan to include it");
        Report::default()
    };
    let stamp = gc::stamp::load(repo.common_dir());
    tracing::info!(
        passes = stamp.passes,
        would_reclaim = plan.reclaimed_bytes,
        fixed = fixed.is_some(),
        "gc doctor section"
    );
    GcInfo {
        state: "ok".to_owned(),
        last_run_unix: (stamp.last_run_unix != 0).then_some(stamp.last_run_unix),
        last_reclaimed_bytes: stamp.last_reclaimed_bytes,
        total_reclaimed_bytes: stamp.total_reclaimed_bytes,
        passes: stamp.passes,
        usage: plan.usage.clone(),
        would_reclaim: by_category(&plan),
        would_reclaim_bytes: plan.reclaimed_bytes,
        kept: plan.kept,
        fixed,
    }
}

#[cfg(test)]
mod protection_tests {
    use super::*;
    use frob_obligations::tick_protect::Reply;
    use gob_rules::Severity;

    use frob_obligations::tick_protect::ClassicOnly as Fixed;

    fn orphan() -> FrobConfig {
        let mut cfg = FrobConfig::default();
        cfg.tickets.ref_mode = crate::config::RefModeKnob::Orphan;
        cfg
    }

    fn info() -> LedgerInfo {
        LedgerInfo {
            r#ref: "r".to_owned(),
            reachable: true,
            oid: None,
            error: None,
            protection: "skipped".to_owned(),
            protection_detail: None,
        }
    }

    const REMOTE: &str = "https://github.com/o/r.git";

    // frob:tests crates/frob/src/doctor.rs::protection_check
    // frob:ticket 01M7BP3DVBGTPRC7R3THSP1Y5P
    // frob:tests crates/frob/src/doctor.rs::committer_emails
    #[test]
    fn committer_emails_are_distinct_sorted_and_feed_the_attester_check() {
        let emails = committer_emails("b@x.io\na@x.io\n\nb@x.io\n");
        assert_eq!(emails, ["a@x.io", "b@x.io"]);
        let ok = frob_release::criteria::attester_problems(&["A@x.io".to_owned()], &emails);
        assert!(ok.is_empty());
        let bad = frob_release::criteria::attester_problems(&["z@x.io".to_owned()], &emails);
        assert_eq!(bad.len(), 1);
    }

    // frob:tests crates/frob/src/doctor.rs::layout_warnings
    #[test]
    fn an_unjudged_layout_path_is_a_doctor_warning_and_an_old_file_is_not() {
        let dir = tempfile::tempdir().unwrap();
        std::fs::write(dir.path().join("frob.toml"), "").unwrap();
        std::fs::write(dir.path().join("owners.toml"), "").unwrap();
        std::fs::write(dir.path().join("frob.lock"), "<<<<<<< ours\n").unwrap();
        let layout = gob_config::layout::detect(dir.path());
        assert_eq!(layout.old.len(), 1);
        let warnings = layout_warnings(&layout);
        assert_eq!(warnings.len(), 1);
        assert!(warnings[0].contains("`frob.lock`"), "{warnings:?}");
    }

    #[test]
    fn allowed_force_push_is_an_error() {
        let body = r#"{"allow_force_pushes":{"enabled":true},"allow_deletions":{"enabled":false}}"#;
        let probe = Fixed(Ok(Reply {
            status: 200,
            body: body.to_owned(),
        }));
        let mut i = info();
        let f = protection_check(&mut i, &orphan(), REMOTE, &probe).expect("finding");
        assert_eq!(f.severity, Severity::Error);
        assert_eq!(i.protection, "unprotected");
    }

    // frob:tests crates/frob/src/doctor.rs::protection_check
    #[test]
    fn unreachable_api_is_unresolved_not_clean() {
        let probe = Fixed(Err("no token".to_owned()));
        let mut i = info();
        let f = protection_check(&mut i, &orphan(), REMOTE, &probe).expect("finding");
        assert_eq!(f.severity, Severity::Unresolved);
        assert_eq!(i.protection, "unresolved");
    }

    // frob:ticket 01M9V92PDHT5FHQFRCFGXDBT89
    // frob:tests crates/frob/src/doctor.rs::protection_check
    #[test]
    fn non_orphan_layout_is_skipped() {
        let probe = Fixed(Err("never asked".to_owned()));
        let mut i = info();
        let mut cfg = FrobConfig::default();
        cfg.tickets.ref_mode = crate::config::RefModeKnob::Trunk;
        let no_finding = protection_check(&mut i, &cfg, REMOTE, &probe).is_none();
        assert_eq!((no_finding, i.protection.as_str()), (true, "skipped"));
    }
}

#[cfg(test)]
mod lands_tests {
    use super::*;

    // frob:tests lands_info
    #[test]
    fn outside_a_work_tree_the_lands_section_is_skipped() {
        let dir = tempfile::tempdir().unwrap();
        let located = Located {
            repo: None,
            root: dir.path().to_path_buf(),
        };
        let clock: std::sync::Arc<dyn gob_time::Clock> = std::sync::Arc::new(gob_time::SystemClock);
        let info = lands_info(&located, &FrobConfig::default(), &clock);
        assert!(info.state.starts_with("skipped"));
        assert!(info.lands.is_empty());
    }
}

#[cfg(test)]
mod demotion_tests {
    use super::*;
    use gob_check::Product;

    fn seeded(dismissals: u32) -> tempfile::TempDir {
        let dir = tempfile::tempdir().unwrap();
        let state =
            frob_check::Frob::new(frob_check::CheckOptions::default()).telemetry_dir(dir.path());
        let rule: gob_rules::RuleId = "DOC001".parse().unwrap();
        let mut h = gob_rules::PrecisionHistory::default();
        for i in 0..dismissals {
            h.dismiss(&rule, &format!("fp{i}"), "false positive in generated code")
                .unwrap();
        }
        h.save(&state).unwrap();
        dir
    }

    // frob:tests crates/frob/src/doctor.rs::demotion_warnings
    #[test]
    fn a_rule_over_the_ceiling_is_recommended_for_demotion() {
        let dir = seeded(6);
        let cfg = FrobConfig::default();
        let w = demotion_warnings(dir.path(), &cfg);
        assert_eq!(w.len(), 1, "{w:?}");
        assert!(w[0].starts_with("DOC001: demote"), "{w:?}");
    }

    // frob:tests crates/frob/src/doctor.rs::demotion_warnings
    #[test]
    fn too_few_decided_findings_or_a_high_ceiling_gives_no_advice() {
        assert!(demotion_warnings(seeded(2).path(), &FrobConfig::default()).is_empty());
        let mut cfg = FrobConfig::default();
        cfg.check.not_useful_ceiling = 100;
        assert!(demotion_warnings(seeded(6).path(), &cfg).is_empty());
    }
}

#[cfg(test)]
mod verb_tests {
    use super::*;

    fn context(cwd: &std::path::Path) -> Context {
        Context {
            cwd: cwd.to_path_buf(),
            color: gob_diagnostics::ColorChoice::Never,
            json: true,
            verbosity: 0,
            format: gob_cli::FormatChoice::Json,
            quiet: false,
            dry_run: false,
            audience: gob_rules::Audience::Human,
            clock: std::sync::Arc::new(gob_time::SystemClock),
            env: gob_cli::Env::process(),
        }
    }

    // frob:tests crates/frob/src/doctor.rs::Doctor.configure
    // frob:tests crates/frob/src/doctor.rs::Doctor.from_matches
    // frob:ticket 01MA5CGVGNNG1WDRHDFT5HJ9QA
    #[test]
    fn a_cache_at_its_cap_is_warned_and_a_zero_cap_is_off() {
        let mut c = CacheInfo {
            state: "ok".into(),
            dir: None,
            artifacts: 1,
            findings: 5,
            repo_rule: 0,
            db_bytes: 10,
            artifact_bytes: 99,
            max_artifact_bytes: 100,
            max_rows: 10,
            max_age_days: 90,
        };
        assert_eq!(cache_cap_warning(&c), None);
        c.artifact_bytes = 100;
        let w = cache_cap_warning(&c).expect("artifact cap warns");
        assert!(w.contains("FROB_CACHE_MAX_ARTIFACT_BYTES"), "{w}");
        c.findings = 10;
        let w = cache_cap_warning(&c).expect("both warn");
        assert!(w.contains("findings hold 10 rows"), "{w}");
        c.max_artifact_bytes = 0;
        c.max_rows = 0;
        assert_eq!(cache_cap_warning(&c), None);
    }

    #[test]
    fn the_flags_round_trip_through_configure_and_from_matches() {
        let cmd = Doctor::configure(gob_cli::clap::Command::new("doctor"));
        let m = cmd.get_matches_from(["doctor"]);
        let d = Doctor::from_matches(&m).unwrap();
        assert!(!d.gc_plan);
    }

    // frob:tests crates/frob/src/doctor.rs::Doctor.run
    // frob:tests crates/frob/src/text_view.rs::doctor_rows
    // frob:tests crates/gob-cli/src/error.rs::Payload.with_findings
    #[test]
    fn doctor_outside_a_repository_reports_rows_and_a_payload() {
        let dir = tempfile::tempdir().unwrap();
        let out = Doctor::default().run(&context(dir.path()));
        let payload = out.expect("doctor survey should succeed in a bare directory");
        assert!(!payload.data.git.discovered);
    }

    // frob:ticket 01M9GMGY3AKD20QGM9S3NAYZA9
    // frob:tests crates/frob/src/doctor.rs::is_store_alias
    #[test]
    fn a_windowsapps_path_is_the_store_alias() {
        let store: std::path::PathBuf = ["Microsoft", "WindowsApps", "python.exe"].iter().collect();
        assert!(is_store_alias(&store));
        let installed: std::path::PathBuf = ["Python312", "python.exe"].iter().collect();
        assert!(!is_store_alias(&installed));
    }

    // frob:ticket 01M9GMGY3AKD20QGM9S3NAYZA9
    // frob:tests crates/frob/src/doctor.rs::needs_for
    #[test]
    fn marker_files_pick_the_tools_each_language_needs_once() {
        let names: Vec<String> = ["go.mod", "pom.xml", "app.csproj", "README.md"]
            .map(str::to_owned)
            .into();
        let tools: Vec<&str> = needs_for(&names).iter().map(|n| n.tool).collect();
        assert_eq!(tools, ["go", "java", "mvn", "dotnet"]);
        assert!(needs_for(&["notes.txt".to_owned()]).is_empty());
    }

    // frob:ticket 01M9GMGY3AKD20QGM9S3NAYZA9
    // frob:tests crates/frob/src/doctor.rs::python_warning
    // frob:tests crates/frob/src/doctor.rs::root_names
    #[test]
    fn a_python_project_without_a_runnable_python_gets_an_install_remedy() {
        let dir = tempfile::tempdir().unwrap();
        let stub = PythonProbe {
            version: None,
            store_stub: true,
        };
        assert!(python_warning(dir.path(), &stub).is_none());
        std::fs::write(dir.path().join("pyproject.toml"), "").unwrap();
        let text = python_warning(dir.path(), &stub).expect("warning");
        assert!(text.contains("Microsoft Store"), "{text}");
        assert!(text.contains("remedy: install Python"), "{text}");
        let found = PythonProbe {
            version: Some("Python 3.12.0".to_owned()),
            store_stub: false,
        };
        assert!(python_warning(dir.path(), &found).is_none());
    }

    // frob:ticket 01M9GMGY3AKD20QGM9S3NAYZA9
    // frob:tests crates/frob/src/doctor.rs::detected_tools
    // frob:tests crates/frob/src/doctor.rs::probe_python
    // frob:tests crates/frob/src/doctor.rs::probe_with
    #[test]
    fn a_go_module_adds_a_go_row_to_the_toolchain() {
        let dir = tempfile::tempdir().unwrap();
        std::fs::write(dir.path().join("go.mod"), "module x\n").unwrap();
        let payload = Doctor::default()
            .run(&context(dir.path()))
            .expect("doctor survey should succeed");
        let go = payload
            .data
            .toolchain
            .detected
            .iter()
            .find(|t| t.tool == "go")
            .expect("go row");
        assert_eq!(go.version.is_none(), go.remedy.is_some());
    }

    // frob:ticket 01M9M2RG17WVCX54SN890AHWHM
    // frob:tests crates/frob/src/doctor.rs::probe_pytest
    #[test]
    fn pytest_is_probed_through_the_configured_interpreter() {
        let dir = tempfile::tempdir().unwrap();
        let runner = Runner::new(Limits { jobs: 1 });
        let found = probe_pytest(&runner, dir.path(), "frob-no-such-python", dir.path());
        assert!(found.is_none());
    }

    // frob:ticket 01M9M2RG17WVCX54SN890AHWHM
    // frob:tests crates/frob/src/text_view.rs::doctor_rows
    #[test]
    fn a_missing_pytest_row_carries_its_remedy() {
        let dir = tempfile::tempdir().unwrap();
        let mut data = Doctor::default()
            .run(&context(dir.path()))
            .expect("doctor survey should succeed in a bare directory")
            .data;
        data.toolchain.pytest = None;
        data.toolchain.pytest_remedy = Some(PYTEST_REMEDY.to_owned());
        let rows = crate::text_view::doctor_rows(&data).join("\n");
        assert!(rows.contains("not found; install it"), "{rows}");
    }

    /// Run `git args` in `dir` and require it to exit 0.
    // frob:ticket 01MA0G56B6WESXD6NHGY64FP7G
    fn git_ok(dir: &std::path::Path, args: &[&str]) {
        let spec = gob_git::git_spec(dir, args, PROBE_TIMEOUT);
        let out = Runner::new(Limits { jobs: 1 }).run(&spec).expect("git");
        assert_eq!(
            out.status,
            ExecOutcome::Exited(0),
            "git {args:?}: {}",
            out.stderr
        );
    }

    // frob:ticket 01M9PZC1D5XNS18HASX7SMYV48
    // frob:ticket 01MA0G56B6WESXD6NHGY64FP7G
    // frob:tests crates/frob/src/doctor.rs::base_warning
    #[test]
    fn a_stale_check_base_is_flagged_with_the_real_default_branch() {
        let dir = tempfile::tempdir().unwrap();
        git_ok(dir.path(), &["init", "-q", "-b", "trunk"]);
        let runner = Runner::new(Limits { jobs: 1 });
        let repo = gob_git::Repo::discover(dir.path()).expect("repo");
        // No commits yet: nothing to resolve against, so no warning.
        assert!(base_warning(&runner, &repo, dir.path(), "main").is_none());
        git_ok(
            dir.path(),
            &[
                "-c",
                "user.name=T",
                "-c",
                "user.email=t@example.com",
                "commit",
                "-q",
                "--allow-empty",
                "-m",
                "x",
            ],
        );
        let warn = base_warning(&runner, &repo, dir.path(), "main").expect("stale base");
        assert!(
            warn.contains("`main`") && warn.contains("`trunk`"),
            "{warn}"
        );
        assert!(base_warning(&runner, &repo, dir.path(), "trunk").is_none());
        assert!(base_warning(&runner, &repo, dir.path(), "HEAD").is_none());
        assert!(base_warning(&runner, &repo, dir.path(), "--oops").is_some());
        assert!(base_warning(&runner, &repo, dir.path(), "").is_none());
    }

    // frob:ticket 01M9R5HCWYJK9JJ9MT9XAARQWP
    // frob:tests crates/frob/src/doctor.rs::Doctor.run
    #[test]
    fn a_project_with_no_python_is_not_told_pytest_is_missing() {
        let dir = tempfile::tempdir().unwrap();
        let data = Doctor::default()
            .run(&context(dir.path()))
            .expect("doctor survey should succeed in a bare directory")
            .data;
        assert!(
            data.toolchain.pytest_remedy.is_none(),
            "{:?}",
            data.toolchain
        );
        let rows = crate::text_view::doctor_rows(&data).join("\n");
        assert!(!rows.contains("not found; install it"), "{rows}");
    }

    // frob:ticket 01M9R5HCWYJK9JJ9MT9XAARQWP
    // frob:tests crates/frob/src/doctor.rs::Doctor.run
    #[test]
    fn a_python_project_still_gets_the_pytest_remedy_when_it_is_missing() {
        let dir = tempfile::tempdir().unwrap();
        std::fs::write(
            dir.path().join("pyproject.toml"),
            "[project]\nname = \"x\"\n",
        )
        .unwrap();
        let data = Doctor::default()
            .run(&context(dir.path()))
            .expect("doctor survey should succeed")
            .data;
        assert_eq!(
            data.toolchain.pytest.is_none(),
            data.toolchain.pytest_remedy.is_some(),
            "{:?}",
            data.toolchain
        );
    }

    // frob:ticket 01M97H3T8QATWW5QA5WZBTSVNB
    // frob:ticket 01M9R5HCWYJK9JJ9MT9XAARQWP
    // frob:tests crates/frob/src/text_view.rs::doctor_rows
    #[test]
    fn the_toolchain_rows_name_python_and_pytest_even_when_absent() {
        let dir = tempfile::tempdir().unwrap();
        let payload = Doctor::default()
            .run(&context(dir.path()))
            .expect("doctor survey should succeed in a bare directory");
        let rows = crate::text_view::doctor_rows(&payload.data).join(
            "
",
        );
        assert!(rows.contains("python"), "{rows}");
        assert!(rows.contains("pytest"), "{rows}");
    }
}
