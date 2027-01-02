//! `cargo dev ci`: run locally exactly the checks `.github/workflows/ci.yml` runs.
//!
//! [`steps`] is the single definition of every CI check (name, argv, environment, platform).
//! `ci.yml` invokes `cargo dev ci --step <name>` for each check and holds no argv of its own;
//! `tests/it/ci_parity.rs` fails when the workflow and this list disagree, so a check added to one
//! cannot be missing from the other. Process spawning goes through `gob-exec` (PROC001).
//! The `clippy-windows` step is part of the default list and offloadable, so the one documented
//! whole-workspace command (`cargo dev ci`, through a remote host) catches Windows-only compile breaks.
//! Design: `docs/design/shared/build-test-ci.md`.
// frob:ticket 01M41T8KP0769YYXP8CAHBKXAZ
// frob:ticket 01M41XFSAMMQXYZEKVY0G8QF7V
// frob:ticket 01M41ZSW6DZMBE5QWNGB6VY10G
// frob:ticket 01M42A37XTPF2H1WXQQZWEYXGZ
// frob:ticket 01M43FB0TFBNDFH1AEC1CTNHZG
// frob:ticket 01M44M58PKEM2HMKZF2CANFHAW
// frob:ticket 01M47QV17V1KZ6K50C7H77MRSP
// frob:ticket 01M47QVDTG48F4426J019X37CZ
// frob:ticket 01M47Y1QAY9FZYADME4RRKWM9R

use std::path::Path;
use std::time::Duration;

use gob_exec::{Limits, Outcome, Program, Runner, Spec};
use serde::Deserialize;

/// Rust target whose clippy run catches Windows-only breakage from a Linux host.
pub const WINDOWS_TARGET: &str = "x86_64-pc-windows-gnu";

/// Pinned pytest requirement the `pytest` step installs with `uv tool install`, so the
/// pytest-backed tests never skip.
pub const PYTEST_REQUIREMENT: &str = "pytest==8.4.2";
/// Environment variable that turns a missing python or pytest from a named skip into a failure.
pub const REQUIRE_PYTHON_TESTS_ENV: &str = "FROB_REQUIRE_PYTHON_TESTS";
/// Environment variable that turns a missing node (the TypeScript runner tests) from a named skip into a failure.
pub const REQUIRE_NODE_TESTS_ENV: &str = "FROB_REQUIRE_NODE_TESTS";
/// Environment variable naming one nextest partition (`count:1/3`) for a sharded CI leg; unset or
/// empty runs the whole suite.
pub const NEXTEST_PARTITION_ENV: &str = "GOB_NEXTEST_PARTITION";

/// Wall-clock limit for one step (a cold nextest run is the longest).
const STEP_TIMEOUT: Duration = Duration::from_mins(60);
/// Wall-clock limit for the installed-target query.
const QUERY_TIMEOUT: Duration = Duration::from_mins(2);

/// One CI check, defined once for both `cargo dev ci` and `ci.yml`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Step {
    /// Name used by `--step` and by `ci.yml`.
    pub name: &'static str,
    /// Program to run.
    pub program: Program,
    /// Arguments, exactly as CI passes them.
    pub args: Vec<String>,
    /// Environment additions, exactly as CI sets them.
    pub env: Vec<(String, String)>,
    /// Only the Linux CI job runs it; other hosts report it as skipped.
    pub linux_only: bool,
    /// Prerequisites checked before the step runs; `ci.yml` must install each (parity test).
    pub needs: Vec<Prerequisite>,
    /// Heavy enough to run on a remote host under `--remote`; others always run locally.
    pub offload: bool,
    /// Run with uv's tool bin dir on `PATH`, so pytest installed by the `pytest` step is found.
    pub uv_tools_on_path: bool,
}

/// Something a step needs on the host, checked before it runs and installed by `ci.yml`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Prerequisite {
    /// A rustup target for the active toolchain.
    RustTarget(&'static str),
    /// An executable on `PATH`, with the command that installs it.
    SystemTool {
        /// Executable name looked up on `PATH`.
        tool: &'static str,
        /// Exact install command (Debian/Ubuntu) or `taiki-e/install-action` tool spec (`name@version`), printed on failure and required in `ci.yml`.
        install: &'static str,
    },
}

impl Prerequisite {
    /// The command that satisfies this prerequisite; `ci.yml` must contain it verbatim.
    #[must_use]
    pub fn install_command(&self) -> String {
        match self {
            Self::RustTarget(t) => format!("rustup target add {t}"),
            Self::SystemTool { install, .. } => (*install).to_owned(),
        }
    }
}

/// MinGW C compiler that `libsqlite3-sys` needs to build for [`WINDOWS_TARGET`] from Linux.
pub const MINGW_GCC: Prerequisite = Prerequisite::SystemTool {
    tool: "x86_64-w64-mingw32-gcc",
    install: "sudo apt-get install -y gcc-mingw-w64-x86-64",
};

/// Why the step list or a run could not proceed.
#[derive(Debug, thiserror::Error, PartialEq, Eq)]
pub enum CiError {
    /// `frob.toml` is unreadable or lacks a tool stage the CI steps derive their pins from.
    #[error("frob.toml: {0}")]
    Config(String),
    /// The mdtest inline-snapshot update switch is set, so snapshot checks would rewrite instead of fail.
    #[error(
        "{env} is set ({value:?}): inline snapshot update mode is on, so CI would rewrite snapshots instead of failing; unset it"
    )]
    UpdateModeOn {
        /// The environment variable that is set.
        env: &'static str,
        /// Its value.
        value: String,
    },
    /// `--step` named a check that does not exist.
    #[error("unknown step {name:?}; known steps: {known}")]
    UnknownStep {
        /// Requested name.
        name: String,
        /// Comma-separated valid names.
        known: String,
    },
    /// A required Rust target is not installed.
    #[error("rust target {target} is not installed; run: rustup target add {target}")]
    TargetMissing {
        /// The missing target triple.
        target: String,
    },
    /// A required system tool is not on `PATH`.
    #[error("{tool} is not installed (needed by the {step} step); run: {install}")]
    ToolMissing {
        /// The missing executable.
        tool: String,
        /// Step that needs it.
        step: String,
        /// Command that installs it.
        install: String,
    },
    /// A process could not be run at all.
    #[error("{0}")]
    Spawn(String),
    /// The remote host lacks declared prerequisites: a host setup problem, not a code failure.
    #[error("host {host} lacks: {}", missing.join("; "))]
    HostPrerequisite {
        /// Pool host that was probed.
        host: String,
        /// Each missing item with the command that installs it.
        missing: Vec<String>,
    },
    /// The runner itself failed (exit 125: no host, ssh, sync), not the step's command.
    #[error("goway failed: {0}")]
    Goway(String),
}

/// How one step ended.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum StepStatus {
    /// Exited 0.
    Passed,
    /// Failed, with the reason.
    Failed(String),
    /// The remote host lacks a declared prerequisite (named in the reason); the code was not run.
    HostPrerequisite(String),
    /// The runner failed before or around the step (exit 125); says nothing about the step itself.
    GowayFailed(String),
    /// Not run on this host, with the reason (never silent).
    Skipped(String),
}

/// A step and how it ended.
#[derive(Debug, Clone, PartialEq)]
pub struct StepResult {
    /// Step name.
    pub name: &'static str,
    /// Outcome.
    pub status: StepStatus,
    /// Wall-clock time spent.
    pub elapsed: Duration,
    /// Where the step ran when a remote host ran it; `None` for a local step.
    pub remote: Option<Remote>,
}

fn strings(parts: &[&str]) -> Vec<String> {
    parts.iter().map(|s| (*s).to_owned()).collect()
}

fn cargo(name: &'static str, args: &[&str]) -> Step {
    Step {
        name,
        program: Program::Cargo,
        args: strings(args),
        env: Vec::new(),
        linux_only: false,
        needs: Vec::new(),
        offload: false,
        uv_tools_on_path: false,
    }
}

/// Mark `step` as runnable on a remote host under `--remote`.
fn offloaded(mut step: Step) -> Step {
    step.offload = true;
    step
}

/// The string array `key` of the `[[check.tool]]` named `tool` in `frob.toml`.
fn pinned_array(frob_toml: &toml::Table, tool: &str, key: &str) -> Result<Vec<String>, CiError> {
    let bad = |what: &str| CiError::Config(format!("tool {tool}: {what}"));
    let entry = frob_toml
        .get("check")
        .and_then(|c| c.get("tool"))
        .and_then(toml::Value::as_array)
        .and_then(|a| {
            a.iter()
                .filter_map(toml::Value::as_table)
                .find(|t| t.get("name").and_then(toml::Value::as_str) == Some(tool))
        })
        .ok_or_else(|| bad("no [[check.tool]] entry"))?;
    // A `def = "<name>"` entry takes its argv and probe from the std-pack tool definition, so
    // resolve it exactly as `frob check` does before reading the arrays.
    let resolved = gob_check::ToolStage::deserialize(toml::Value::Table(entry.clone()))
        .map_err(|e| bad(&e.to_string()))?
        .resolved();
    match key {
        "args" => Ok(resolved.args),
        "version_args" => resolved.version_args.ok_or_else(|| bad("no version_args")),
        other => Err(bad(&format!("unsupported key {other}"))),
    }
}

/// `version_args` of the `[[check.tool]]` named `tool` in `frob.toml`: the pinned uvx invocation.
fn pinned_uvx(frob_toml: &toml::Table, tool: &str) -> Result<Vec<String>, CiError> {
    pinned_array(frob_toml, tool, "version_args")
}

/// The `pytest` step: `uv tool install --force` [`PYTEST_REQUIREMENT`] (idempotent, replaces a
/// stray pytest; no pip, which hosts under PEP 668 refuse). Later steps see the executable
/// through [`Step::uv_tools_on_path`].
fn pytest_install() -> Step {
    Step {
        name: "pytest",
        program: Program::Tool {
            name: "uv".to_owned(),
        },
        args: strings(&["tool", "install", "--force", PYTEST_REQUIREMENT]),
        env: Vec::new(),
        linux_only: false,
        needs: Vec::new(),
        offload: false,
        uv_tools_on_path: false,
    }
}

/// Workspace packages whose binaries `frob check` runs as siblings (D87): frob itself plus the
/// goblins it discovers next to its own executable.
pub const SIBLING_PACKAGES: [&str; 3] = ["frob-cli", "grimble", "crunk"];

/// Environment override for the pushed ref's previous tip; on GitHub the event file supplies it.
pub const CI_BEFORE_ENV: &str = "FROB_CI_BEFORE";

/// Shell fragment that sets `$base`, the ref `frob check --trust-from` reads the pack lock from.
///
/// Normally `origin/main`, the protected ref whose pack lock is the only trust the CI `check`
/// step honours (security.md 2.3). When the checked commit is already contained in `origin/main` (a push
/// that fast-forwarded or merged into main), `origin/main` IS the change and `frob` refuses it
/// (`E-TRUST-FROM-SELF`); the equivalent anchor is then the pushed ref's previous tip
/// (`$FROB_CI_BEFORE`, else `before` in the runner's `$GITHUB_EVENT_PATH` file), or `HEAD^1` when that is absent, all zeros, not a commit here, or not an ancestor of `HEAD` (a force-push can leave an unmerged tip as `before`).
/// Pull requests and branch pushes are never contained in `origin/main`, so they keep it.
// frob:ticket 01M966C39EQK3P0CTNNNRMQ2EN
// frob:ticket 01M96B986ZXAX0252SW8HFPHB0
const TRUST_BASE_SELECT: &str = r#"base=origin/main
if git merge-base --is-ancestor HEAD origin/main 2>/dev/null; then
  base=HEAD^1
  before=${FROB_CI_BEFORE:-}
  if [ -z "$before" ] && [ -f "${GITHUB_EVENT_PATH:-}" ]; then
    before=$(sed -n 's/^ *"before": *"\([0-9a-f]*\)".*/\1/p' "$GITHUB_EVENT_PATH" | head -n 1)
  fi
  case "$before" in
    ''|*[!0-9a-f]*|0000000000000000000000000000000000000000) ;;
    *) if git cat-file -e "${before}^{commit}" 2>/dev/null && git merge-base --is-ancestor "$before" HEAD 2>/dev/null; then base=$before; fi ;;
  esac
fi"#;

/// The `check` step: build this workspace's own sibling binaries, then run `frob check` from the
/// same target dir so sibling discovery (next to the frob executable, D87) finds them and never
/// falls back to whatever is on `PATH`. `--skip-tools`: each tool stage is its own CI step. One shell command so a remote host builds and runs on the
/// same machine; the step is Linux-only, so `sh` is always there.
/// frob:ticket 01M4527J4M910ZZBJZXMDZJQZQ
/// frob:ticket 01M966C39EQK3P0CTNNNRMQ2EN
fn sibling_check() -> Step {
    let build: Vec<String> = SIBLING_PACKAGES.iter().map(|p| format!("-p {p}")).collect();
    let script = format!(
        "{TRUST_BASE_SELECT}
cargo build {} && exec cargo run -p frob-cli -- check --skip-tools --trust-from \"$base\"",
        build.join(" ")
    );
    Step {
        program: Program::Tool {
            name: "sh".to_owned(),
        },
        args: vec!["-c".to_owned(), script],
        ..cargo("check", &[])
    }
}

/// Pinned `cargo-insta` version the `snapshots` step needs; `ci.yml` installs exactly this.
pub const CARGO_INSTA_VERSION: &str = "1.48.0";

/// `cargo-insta` on `PATH`, installed by `ci.yml` at [`CARGO_INSTA_VERSION`].
pub const CARGO_INSTA: Prerequisite = Prerequisite::SystemTool {
    tool: "cargo-insta",
    install: "cargo-insta@1.48.0",
};

/// Shell fragment that fails (naming each file) when a `.snap.new` or `.pending-snap` file is
/// left in the tree: an unreviewed snapshot change must never reach CI. `target/` is skipped.
pub const PENDING_SNAPSHOT_GUARD: &str = "pending=$(find . -path ./target -prune -o \\( -name '*.snap.new' -o -name '*.pending-snap' \\) -print); \
if [ -n \"$pending\" ]; then echo \"pending snapshots (review with cargo insta review):\"; echo \"$pending\"; exit 1; fi";

/// The `snapshots` step (docs/design/shared/rules.md section 12.10): a cheap check that no `.snap.new` or
/// `.pending-snap` file is left in the tree. The unreferenced-snapshot check runs inside the
/// `nextest` step (one suite run, like ruff). One shell command; the step is Linux-only.
/// frob:ticket 01M47QV17V1KZ6K50C7H77MRSP
fn snapshots() -> Step {
    Step {
        program: Program::Tool {
            name: "sh".to_owned(),
        },
        args: vec!["-c".to_owned(), PENDING_SNAPSHOT_GUARD.to_owned()],
        linux_only: true,
        ..cargo("snapshots", &[])
    }
}

/// The `nextest` step: the single suite run, driven through cargo-insta, or one shard of it
/// when [`NEXTEST_PARTITION_ENV`] names a partition.
// frob:ticket 01MAMDVP4VPZHZ8W41W3YTQN6P
fn nextest_step(require_python: bool) -> Step {
    let step = nextest_step_for(require_python, host_is_linux());
    match std::env::var(NEXTEST_PARTITION_ENV) {
        Ok(raw) => with_partition(step, &raw),
        Err(_) => step,
    }
}

/// The nextest `--partition` value for `raw` (`count:2/3` or `hash:2/3`), or `None` when `raw` is
/// empty (no sharding) or not of that shape (never passed to a command line).
// frob:ticket 01MAMDVP4VPZHZ8W41W3YTQN6P
fn partition_value(raw: &str) -> Option<String> {
    let raw = raw.trim();
    let (kind, shard) = raw.split_once(':')?;
    let (index, total) = shard.split_once('/')?;
    let number = |t: &str| !t.is_empty() && t.len() < 4 && t.bytes().all(|b| b.is_ascii_digit());
    let ok = matches!(kind, "count" | "hash")
        && number(index)
        && number(total)
        && index.parse::<u32>().ok()? >= 1
        && index.parse::<u32>().ok()? <= total.parse::<u32>().ok()?;
    ok.then(|| raw.to_owned())
}

/// `step` restricted to one nextest partition. Only the direct `cargo nextest run` form takes the
/// flag (the Windows runner shards; the Linux run through cargo-insta stays whole, since insta's
/// unreferenced-snapshot check needs every test to have run).
// frob:ticket 01MAMDVP4VPZHZ8W41W3YTQN6P
fn with_partition(mut step: Step, raw: &str) -> Step {
    if step.args.first().map(String::as_str) == Some("nextest")
        && let Some(value) = partition_value(raw)
    {
        tracing::info!("nextest runs partition {value}");
        step.args.push("--partition".to_owned());
        step.args.push(value);
    }
    step
}

/// The `nextest` step for a Linux or non-Linux host. Only Linux has `cargo-insta` (the Windows
/// image has no `unzip` to install it, ~VJ7TP32), so elsewhere nextest runs directly; the snapshot
/// checks are Linux's job.
/// frob:ticket 01M9GNTW4R4XCYB43BGVJ7TP32
fn nextest_step_for(require_python: bool, insta: bool) -> Step {
    // The Linux run goes through cargo-insta, which drives nextest with the `ci` profile
    // (junit included), fails on pending (`--check`) and unreferenced snapshots, and skips the
    // doctest pass `cargo nextest run` never made.
    let shared = [
        "--workspace",
        // The crunk screen gallery tests (gallery.rs, render_browser.rs, render_solve.rs) sit
        // behind this opt-in feature; without it they never build in CI (~A758TVD).
        "--features",
        "crunk/gallery",
    ];
    let mut args: Vec<&str> = if insta {
        vec![
            "insta",
            "test",
            "--check",
            "--unreferenced",
            "reject",
            "--test-runner",
            "nextest",
            "--nextest-profile",
            "ci",
            "--disable-nextest-doctest",
        ]
    } else {
        vec!["nextest", "run", "--profile", "ci"]
    };
    args.extend(shared);
    let mut nextest = offloaded(cargo("nextest", &args));
    if insta {
        nextest.needs = vec![CARGO_INSTA];
    }
    nextest.uv_tools_on_path = true;
    nextest.env = vec![("INSTA_UPDATE".to_owned(), "no".to_owned())];
    if require_python {
        tracing::info!("nextest requires python, pytest and node (no skips)");
        nextest
            .env
            .push((REQUIRE_PYTHON_TESTS_ENV.to_owned(), "1".to_owned()));
        nextest
            .env
            .push((REQUIRE_NODE_TESTS_ENV.to_owned(), "1".to_owned()));
    }
    nextest
}

/// A Linux-only hygiene step running the binary `tool` with the `args` of its `[[check.tool]]`
/// entry in `frob.toml` (the single pinned definition `frob check` also runs), needing `need` installed.
/// frob:ticket 01M47QVDTG48F4426J019X37CZ
fn hygiene(
    name: &'static str,
    need: Prerequisite,
    frob_toml: &toml::Table,
    tool: &str,
) -> Result<Step, CiError> {
    Ok(Step {
        program: Program::Tool {
            name: tool.to_owned(),
        },
        args: pinned_array(frob_toml, tool, "args")?,
        needs: vec![need],
        linux_only: true,
        ..cargo(name, &[])
    })
}

/// Pinned `cargo-deny` version; `frob.toml` carries the accepted range (checked by a test).
pub const CARGO_DENY_VERSION: &str = "0.19.9";
/// Pinned `cargo-shear` version; `frob.toml` carries the accepted range (checked by a test).
pub const CARGO_SHEAR_VERSION: &str = "1.14.0";
/// Pinned `typos-cli` version; `frob.toml` carries the accepted range (checked by a test).
pub const TYPOS_VERSION: &str = "1.50.3";

/// `cargo-deny` on `PATH`, installed by `ci.yml` at [`CARGO_DENY_VERSION`].
pub const CARGO_DENY: Prerequisite = Prerequisite::SystemTool {
    tool: "cargo-deny",
    install: "cargo-deny@0.19.9",
};
/// `cargo-shear` on `PATH`, installed by `ci.yml` at [`CARGO_SHEAR_VERSION`].
pub const CARGO_SHEAR: Prerequisite = Prerequisite::SystemTool {
    tool: "cargo-shear",
    install: "cargo-shear@1.14.0",
};
/// Pinned `cargo-fuzz` version (the nightly fuzz job installs the same one).
pub const CARGO_FUZZ_VERSION: &str = "0.12.0";

/// `cargo-fuzz` on `PATH`, installed by `ci.yml` at [`CARGO_FUZZ_VERSION`].
pub const CARGO_FUZZ: Prerequisite = Prerequisite::SystemTool {
    tool: "cargo-fuzz",
    install: "cargo install --locked cargo-fuzz --version 0.12.0",
};
/// `typos` on `PATH`, installed by `ci.yml` at [`TYPOS_VERSION`].
pub const TYPOS: Prerequisite = Prerequisite::SystemTool {
    tool: "typos",
    install: "typos@1.50.3",
};

/// True when `rust-version` names the pinned toolchain's own minor series (`1.98` vs `1.98.0`),
/// so an `msrv` check would build the workspace with the compiler clippy already used.
fn msrv_is_the_toolchain(rust_version: &str, channel: &str) -> bool {
    channel == rust_version || channel.starts_with(&format!("{rust_version}."))
}

/// Read and parse the TOML file `file` under `root`, logging and mapping failures to `CiError`.
fn read_toml(root: &Path, file: &str) -> Result<toml::Table, CiError> {
    let text = std::fs::read_to_string(root.join(file)).map_err(|e| {
        tracing::error!(file, error = %e, "unreadable");
        CiError::Config(e.to_string())
    })?;
    text.parse().map_err(|e: toml::de::Error| {
        tracing::error!(file, error = %e, "unparsable");
        CiError::Config(e.to_string())
    })
}

/// The manifest's `[workspace.package] rust-version`.
fn rust_version(root: &Path) -> Result<String, CiError> {
    read_toml(root, "Cargo.toml")?
        .get("workspace")
        .and_then(|w| w.get("package"))
        .and_then(|p| p.get("rust-version"))
        .and_then(toml::Value::as_str)
        .map(str::to_owned)
        .ok_or_else(|| CiError::Config("Cargo.toml: no [workspace.package] rust-version".into()))
}

/// The pinned `rust-toolchain.toml` `[toolchain] channel`.
fn toolchain_channel(root: &Path) -> Result<String, CiError> {
    read_toml(root, "rust-toolchain.toml")?
        .get("toolchain")
        .and_then(|w| w.get("channel"))
        .and_then(toml::Value::as_str)
        .map(str::to_owned)
        .ok_or_else(|| CiError::Config("rust-toolchain.toml: no [toolchain] channel".into()))
}

/// The `msrv` step: install the toolchain named by `[workspace.package] rust-version` (minimal
/// profile) and `cargo check` the whole workspace with it, so code never needs a newer compiler
/// than the manifest promises. One shell command; the step is Linux-only. `None` while
/// `rust-version` is the pinned toolchain's own series: the check would repeat clippy's compile
/// with the same compiler (audit M18), and it returns the moment `rust-version` drops below it.
/// frob:ticket 01M47QVDTG48F4426J019X37CZ
/// frob:ticket 01M4CTE2T943ATA1PKVBN7DCP3
fn msrv(root: &Path) -> Result<Option<Step>, CiError> {
    let rv = rust_version(root)?;
    let channel = toolchain_channel(root)?;
    let (rv, channel) = (rv.as_str(), channel.as_str());
    if msrv_is_the_toolchain(rv, channel) {
        tracing::info!(
            rust_version = rv,
            channel,
            "msrv step dropped: same compiler as the pinned toolchain"
        );
        return Ok(None);
    }
    tracing::info!(rust_version = rv, channel, "msrv step toolchain");
    Ok(Some(msrv_step(rv)))
}

/// The `msrv` shell step that installs toolchain `rv` and checks the workspace with it.
fn msrv_step(rv: &str) -> Step {
    let script = format!(
        "rustup toolchain install {rv} --profile minimal && \
         exec cargo +{rv} check --workspace --all-targets --all-features"
    );
    Step {
        program: Program::Tool {
            name: "sh".to_owned(),
        },
        args: vec!["-c".to_owned(), script],
        linux_only: true,
        ..cargo("msrv", &[])
    }
}
// frob:ticket 01MB6K95SHY0WCW6DPNJ0TGBSK

/// The `test-dry-run` step: `frob test run` against the staging base without running anything.
fn test_dry_run() -> Step {
    Step {
        linux_only: true,
        ..cargo(
            "test-dry-run",
            &[
                "run",
                "-p",
                "frob-cli",
                "--",
                "test",
                "run",
                "--base",
                "origin/staging",
                "--dry-run",
            ],
        )
    }
}

/// The `new-rule` step: scaffold a universal and a language rule in a temporary copy and test it.
fn new_rule_proof() -> Step {
    Step {
        linux_only: true,
        ..cargo("new-rule", &["dev", "new-rule", "--prove"])
    }
}

/// Seconds each fuzz target runs in the `fuzz-build` step unless `FROB_FUZZ_SECONDS` says otherwise.
pub const FUZZ_DEFAULT_SECONDS: u32 = 30;

/// The `fuzz-build` step: build every `fuzz/` target with nightly cargo-fuzz and run each for
/// `FROB_FUZZ_SECONDS` (default [`FUZZ_DEFAULT_SECONDS`]). Every target runs even after a crash so
/// the nightly job reports all of them; the step fails when any target did. Linux-only.
/// frob:ticket 01M47QV3BRRZZSMJ5Q79N8G5S2
fn fuzz_build() -> Step {
    tracing::debug!(seconds = FUZZ_DEFAULT_SECONDS, "fuzz-build step");
    let script = format!(
        "rustup toolchain install nightly --profile minimal && \
         cargo +nightly fuzz build && \
         rc=0 && \
         for t in $(cargo +nightly fuzz list); do \
         cargo +nightly fuzz run \"$t\" -- -max_total_time=\"${{FROB_FUZZ_SECONDS:-{FUZZ_DEFAULT_SECONDS}}}\" || rc=1; \
         done; exit $rc"
    );
    Step {
        program: Program::Tool {
            name: "sh".to_owned(),
        },
        args: vec!["-c".to_owned(), script],
        needs: vec![CARGO_FUZZ],
        linux_only: true,
        ..cargo("fuzz-build", &[])
    }
}

/// Every CI check in the order `ci.yml` runs it; zizmor and actionlint pins come from `frob.toml`.
///
/// # Errors
/// [`CiError::Config`] when `frob.toml` cannot supply the pinned tool versions.
pub fn steps(root: &Path) -> Result<Vec<Step>, CiError> {
    ensure_update_mode_off(std::env::var(gob_mdtest::UPDATE_ENV).ok().as_deref())?;
    // GitHub (and most CI systems) set `CI`; only there is a missing pytest a failure, so a
    // developer machine without pytest still runs `cargo dev ci` with the named skips.
    // frob:ticket 01M44J072TEWFTCB1AFVTN9C8B
    let require_python = std::env::var_os("CI").is_some();
    steps_with(root, require_python)
}

// frob:ticket 01M48PC0TZ7MHW4KA89V6ZFY72
/// Fail when the mdtest update switch has any non-empty value (`value` is `None` when unset).
///
/// # Errors
/// [`CiError::UpdateModeOn`] when the switch is set, because CI must check snapshots, never rewrite them.
pub fn ensure_update_mode_off(value: Option<&str>) -> Result<(), CiError> {
    match value.filter(|v| !v.trim().is_empty()) {
        Some(v) => {
            tracing::error!(
                env = gob_mdtest::UPDATE_ENV,
                "inline snapshot update mode is on"
            );
            Err(CiError::UpdateModeOn {
                env: gob_mdtest::UPDATE_ENV,
                value: v.to_owned(),
            })
        }
        None => Ok(()),
    }
}

/// [`steps`] with the python requirement explicit (tests pass it without touching the process
/// environment).
///
/// # Errors
/// [`CiError::Config`] when `frob.toml` cannot supply the pinned tool versions.
pub fn steps_with(root: &Path, require_python: bool) -> Result<Vec<Step>, CiError> {
    let text = std::fs::read_to_string(root.join("frob.toml")).map_err(|e| {
        tracing::error!(error = %e, "frob.toml unreadable");
        CiError::Config(e.to_string())
    })?;
    let frob_toml: toml::Table = text.parse().map_err(|e: toml::de::Error| {
        tracing::error!(error = %e, "frob.toml unparsable");
        CiError::Config(e.to_string())
    })?;
    let uvx = |name: &'static str, tool: &str| -> Result<Step, CiError> {
        Ok(Step {
            name,
            program: Program::Tool {
                name: "uvx".to_owned(),
            },
            args: pinned_uvx(&frob_toml, tool)?,
            env: Vec::new(),
            linux_only: true,
            needs: Vec::new(),
            offload: false,
            uv_tools_on_path: false,
        })
    };
    let linux = |mut s: Step| {
        s.linux_only = true;
        s
    };
    let mut clippy_windows = cargo(
        "clippy-windows",
        &[
            "clippy",
            "--all-targets",
            "--all-features",
            "--target",
            WINDOWS_TARGET,
            "--",
            "-D",
            "warnings",
        ],
    );
    clippy_windows.linux_only = true;
    clippy_windows.offload = true;
    clippy_windows.needs = vec![Prerequisite::RustTarget(WINDOWS_TARGET), MINGW_GCC];
    let mut docs = cargo("docs", &["doc", "--no-deps", "--all-features"]);
    docs.env = vec![("RUSTDOCFLAGS".to_owned(), "-D warnings".to_owned())];
    docs.offload = true;
    let mut fmt = cargo("fmt", &["fmt", "--all", "--check"]);
    fmt.linux_only = true;
    let mut all = vec![
        // rustfmt output is OS-independent and `--all` overflows the Windows
        // command-line limit, so only Linux runs it.
        fmt,
        offloaded(cargo(
            "clippy",
            &[
                "clippy",
                "--all-targets",
                "--all-features",
                "--",
                "-D",
                "warnings",
            ],
        )),
        clippy_windows,
        docs,
        pytest_install(),
        snapshots(),
        nextest_step(require_python),
        cargo("gen", &["dev", "gen", "all", "--check"]),
        uvx("zizmor", "zizmor")?,
        uvx("actionlint", "actionlint")?,
        hygiene("deny", CARGO_DENY, &frob_toml, "cargo-deny")?,
        hygiene("shear", CARGO_SHEAR, &frob_toml, "cargo-shear")?,
        hygiene("typos", TYPOS, &frob_toml, "typos")?,
        offloaded(linux(cargo(
            "doctor",
            &["run", "-p", "frob-cli", "--", "doctor"],
        ))),
        // frob:ticket 01MA2P3JPFHZCPJAKQJZRKTPH7
        offloaded(linux(cargo(
            "ticket-doctor",
            &[
                "run",
                "-p",
                "frob-cli",
                "--",
                "ticket",
                "doctor",
                "--ratchet",
            ],
        ))),
        offloaded(linux(sibling_check())),
        test_dry_run(),
        new_rule_proof(),
        fuzz_build(),
    ];
    // msrv sits between the hygiene tools and doctor, where ci.yml lists it.
    if let Some(m) = msrv(root)? {
        let at = all
            .iter()
            .position(|s| s.name == "doctor")
            .unwrap_or(all.len());
        all.insert(at, m);
    }
    Ok(all)
}

/// Executes one step; a trait so tests drive the flow without spawning anything.
pub trait StepRunner {
    /// Run `step` in `root`; `Ok` when it exits 0, carrying where it ran if a remote host ran it.
    ///
    /// # Errors
    /// [`CiError::TargetMissing`] or [`CiError::ToolMissing`] when a prerequisite is absent,
    /// [`CiError::Goway`] when the runner itself failed, [`CiError::Spawn`] on any other failure to
    /// run or a non-zero exit.
    fn run_step(&self, root: &Path, step: &Step) -> Result<Option<Remote>, CiError>;
}

/// The real local [`StepRunner`], spawning through `gob-exec`; remote runs use [`GowayRunner`].
#[derive(Debug, Default)]
pub struct ExecRunner;

fn runner() -> Runner {
    Runner::new(Limits { jobs: 1 })
}

// frob:ticket 01MB6TBVENMDR5QZHAQ44T0X0C
/// uv's tool bin dir (`uv tool dir --bin`), or `None` when uv cannot say.
fn uv_tool_bin_dir(root: &Path) -> Option<std::path::PathBuf> {
    let query = Spec {
        program: Program::Tool {
            name: "uv".to_owned(),
        },
        args: strings(&["tool", "dir", "--bin"]),
        cwd: Some(root.to_path_buf()),
        env: Vec::new(),
        timeout: QUERY_TIMEOUT,
        capture: true,
    };
    match runner().run(&query) {
        Ok(out) if out.status == Outcome::Exited(0) => {
            Some(std::path::PathBuf::from(out.stdout.trim()))
        }
        other => {
            tracing::warn!(?other, "uv tool dir --bin failed; PATH left unchanged");
            None
        }
    }
}

// frob:ticket 01MB6TBVENMDR5QZHAQ44T0X0C
/// The current `PATH` with `bin` in front, as text, or `None` when it is not valid text.
fn path_with_bin_first(bin: &std::path::Path) -> Option<String> {
    let rest = std::env::var_os("PATH").unwrap_or_default();
    let joined = std::env::join_paths(
        std::iter::once(bin.to_path_buf()).chain(std::env::split_paths(&rest)),
    );
    tracing::info!(bin = ?bin, "uv tool bin dir put on PATH for the step");
    gob_path::exact_text(&joined.ok()?).map(str::to_owned)
}

// frob:ticket 01MB6TBVENMDR5QZHAQ44T0X0C
/// `PATH` with uv's tool bin dir in front, or `None` when uv cannot say.
fn path_with_uv_tools(root: &Path) -> Option<String> {
    path_with_bin_first(&uv_tool_bin_dir(root)?)
}

fn spec(root: &Path, step: &Step, timeout: Duration, capture: bool) -> Spec {
    let mut env = step.env.clone();
    if step.uv_tools_on_path
        && let Some(path) = path_with_uv_tools(root)
    {
        env.push(("PATH".to_owned(), path));
    }
    Spec {
        program: step.program.clone(),
        args: step.args.clone(),
        cwd: Some(root.to_path_buf()),
        env,
        timeout,
        capture,
    }
}

/// Fail with the exact `rustup` command when `target` is not installed for the active toolchain.
fn require_target(root: &Path, target: &str) -> Result<(), CiError> {
    let query = Spec {
        program: Program::Tool {
            name: "rustup".to_owned(),
        },
        args: strings(&["target", "list", "--installed"]),
        cwd: Some(root.to_path_buf()),
        env: Vec::new(),
        timeout: QUERY_TIMEOUT,
        capture: true,
    };
    let out = runner()
        .run(&query)
        .map_err(|e| CiError::Spawn(format!("rustup target list: {e}")))?;
    if out.status == Outcome::Exited(0) && out.stdout.lines().any(|l| l.trim() == target) {
        Ok(())
    } else {
        tracing::error!(target, "required rust target missing");
        Err(CiError::TargetMissing {
            target: target.to_owned(),
        })
    }
}

/// Fail with the install command when `tool` is not an executable file on `PATH`.
fn require_tool(step: &str, tool: &str, install: &str) -> Result<(), CiError> {
    let found = std::env::var_os("PATH").is_some_and(|path| {
        std::env::split_paths(&path).any(|dir| {
            dir.join(tool).is_file()
                || dir
                    .join(format!("{tool}{}", std::env::consts::EXE_SUFFIX))
                    .is_file()
        })
    });
    if found {
        Ok(())
    } else {
        tracing::error!(tool, step, "required system tool missing");
        Err(CiError::ToolMissing {
            tool: tool.to_owned(),
            step: step.to_owned(),
            install: install.to_owned(),
        })
    }
}

/// Check every prerequisite of `step`, stopping at the first missing one.
fn require_all(root: &Path, step: &Step) -> Result<(), CiError> {
    for need in &step.needs {
        match need {
            Prerequisite::RustTarget(t) => require_target(root, t)?,
            Prerequisite::SystemTool { tool, install } => require_tool(step.name, tool, install)?,
        }
    }
    Ok(())
}

/// Environment variable that opts `cargo dev ci` into running offloadable steps through a remote host;
/// its value is the remote-runner binary (a bare name or a path). The `--remote` flag reads it too.
pub const REMOTE_ENV: &str = "CARGO_DEV_CI_REMOTE";

/// Run `step` on this host, checking its prerequisites locally first.
fn run_local(root: &Path, step: &Step) -> Result<Option<Remote>, CiError> {
    require_all(root, step)?;
    let out = runner()
        .run(&spec(root, step, STEP_TIMEOUT, false))
        .map_err(|e| CiError::Spawn(format!("{}: {e}", step.name)))?;
    match out.status {
        Outcome::Exited(0) => Ok(None),
        other => Err(CiError::Spawn(format!("ended {other:?}"))),
    }
}

impl StepRunner for ExecRunner {
    fn run_step(&self, root: &Path, step: &Step) -> Result<Option<Remote>, CiError> {
        run_local(root, step)
    }
}

/// Operating system of a remote host. Only Linux is built; Windows (`--remote-os windows`,
/// a remote run on a Windows host) adds a variant and its arms here, nowhere else.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum RemoteOs {
    /// A Linux helper.
    #[default]
    Linux,
}

impl RemoteOs {
    /// The runner `--needs` term that restricts the pool to this OS.
    #[must_use]
    pub fn needs_term(self) -> &'static str {
        match self {
            Self::Linux => "os=linux",
        }
    }

    /// The remote command that lists installed rustup targets, one per line.
    fn target_list(self) -> Vec<String> {
        match self {
            Self::Linux => strings(&["rustup", "target", "list", "--installed"]),
        }
    }

    /// The remote command that exits 0 when `tool` is on the host's `PATH`.
    fn tool_probe(self, tool: &str) -> Vec<String> {
        match self {
            Self::Linux => vec!["which".to_owned(), tool.to_owned()],
        }
    }
}

/// Hardware every offloaded step needs from its host (runner `--needs`).
pub const REMOTE_NEEDS: [&str; 2] = ["cores>=8", "mem>=2G"];
/// The runner's own failure exit code (also "no host"), as opposed to the remote command's.
pub const GOWAY_FAILURE: i32 = 125;
/// How many times a runner failure is retried before it is reported.
const GOWAY_RETRIES: u32 = 5;
/// First wait after a runner failure; doubles each retry up to [`GOWAY_BACKOFF_CAP`].
const GOWAY_BACKOFF: Duration = Duration::from_secs(15);
/// Longest wait between runner retries.
const GOWAY_BACKOFF_CAP: Duration = Duration::from_secs(120);
/// Where the runner report lands, relative to the workspace root (`target/` is untracked).
const REPORT_PATH: &str = "target/goway-ci-report.json";

/// Where a runner-run step ran, from the runner report.
#[derive(Debug, Clone, PartialEq, Deserialize)]
pub struct Remote {
    /// Pool host name.
    pub host: String,
    /// Host operating system.
    pub os: String,
    /// Host CPU architecture.
    pub arch: String,
    /// The remote command's exit code.
    pub exit_code: i32,
    /// Remote wall time in seconds.
    pub duration_secs: f64,
}

/// A [`StepRunner`] that sends offloadable steps through the remote runner and runs the rest locally.
///
/// The remote command is the step's own program, args and env (`-e K=V`), so [`steps`] stays the
/// single source. The runner ships the work tree with a minimal `.git` (`--with-git`), so the steps
/// that ask git about the repository run remotely too.
#[derive(Debug)]
pub struct GowayRunner {
    goway: Program,
    os: RemoteOs,
    retries: u32,
    backoff: Duration,
}

impl GowayRunner {
    /// Use the runner at `binary`: a bare name looked up on `PATH`, or a path to the executable.
    #[must_use]
    pub fn new(binary: &str, os: RemoteOs) -> Self {
        let goway = if binary.contains(['/', '\\']) {
            Program::Hook {
                path: binary.into(),
            }
        } else {
            Program::Tool {
                name: binary.to_owned(),
            }
        };
        Self::with_retry(goway, os, GOWAY_RETRIES, GOWAY_BACKOFF)
    }

    /// As [`Self::new`] with an explicit program and retry policy (tests use zero backoff).
    #[must_use]
    pub fn with_retry(goway: Program, os: RemoteOs, retries: u32, backoff: Duration) -> Self {
        Self {
            goway,
            os,
            retries,
            backoff,
        }
    }

    /// The remote runner argv for `command`, pinned to `host` when given.
    fn argv(
        &self,
        root: &Path,
        host: Option<&str>,
        env: &[(String, String)],
        command: &[String],
    ) -> Vec<String> {
        let mut a = strings(&["run", "--with-git"]);
        for need in REMOTE_NEEDS.iter().copied().chain([self.os.needs_term()]) {
            a.extend(["--needs".to_owned(), need.to_owned()]);
        }
        a.extend([
            "--report".to_owned(),
            gob_path::Shown::with_home(&root.join(REPORT_PATH), None).to_string(),
        ]);
        if let Some(h) = host {
            a.extend(["--host".to_owned(), h.to_owned()]);
        }
        for (k, v) in env {
            a.extend(["-e".to_owned(), format!("{k}={v}")]);
        }
        a.push("--".to_owned());
        a.extend(command.iter().cloned());
        a
    }

    /// Run one runner command, retrying exit 125 with backoff; returns the outcome and report.
    fn invoke(
        &self,
        root: &Path,
        argv: &[String],
        capture: bool,
    ) -> Result<(Outcome, String, Option<Remote>), CiError> {
        let report = root.join(REPORT_PATH);
        let mut wait = self.backoff;
        for attempt in 0..=self.retries {
            // A stale report from an earlier run must never be taken for this one's.
            std::fs::remove_file(&report).ok();
            if let Some(dir) = report.parent() {
                std::fs::create_dir_all(dir).ok();
            }
            let out = runner()
                .run(&Spec {
                    program: self.goway.clone(),
                    args: argv.to_vec(),
                    cwd: Some(root.to_path_buf()),
                    env: Vec::new(),
                    timeout: STEP_TIMEOUT,
                    capture,
                })
                .map_err(|e| CiError::Goway(format!("cannot run goway: {e}")))?;
            if out.status != Outcome::Exited(GOWAY_FAILURE) {
                let remote = std::fs::read_to_string(&report)
                    .ok()
                    .and_then(|t| serde_json::from_str::<Remote>(&t).ok());
                if remote.is_none() {
                    tracing::warn!(report = ?report, "goway wrote no usable report");
                }
                return Ok((out.status, out.stdout, remote));
            }
            tracing::warn!(attempt, ?wait, "goway exit 125 (no host or goway failure)");
            if attempt < self.retries {
                std::thread::sleep(wait);
                wait = (wait * 2).min(GOWAY_BACKOFF_CAP);
            }
        }
        Err(CiError::Goway(format!(
            "exit {GOWAY_FAILURE} (no host, or goway itself failed) after {} attempts",
            self.retries + 1
        )))
    }

    /// Check `step`'s prerequisites on a remote host; returns that host so the step runs on it.
    fn require_remote(&self, root: &Path, step: &Step) -> Result<Option<String>, CiError> {
        let mut host: Option<String> = None;
        let mut missing = Vec::new();
        for need in &step.needs {
            let (command, probe) = match need {
                Prerequisite::RustTarget(_) => (self.os.target_list(), "rustup target list"),
                Prerequisite::SystemTool { tool, .. } => (self.os.tool_probe(tool), "which"),
            };
            let argv = self.argv(root, host.as_deref(), &[], &command);
            let (status, stdout, remote) = self.invoke(root, &argv, true)?;
            if host.is_none() {
                host = remote.map(|r| r.host);
            }
            let found = match need {
                Prerequisite::RustTarget(t) => {
                    status == Outcome::Exited(0) && stdout.lines().any(|l| l.trim() == *t)
                }
                Prerequisite::SystemTool { .. } => status == Outcome::Exited(0),
            };
            tracing::info!(step = step.name, probe, found, host = ?host, "remote prerequisite");
            if !found {
                missing.push(format!(
                    "{} (run: {})",
                    match need {
                        Prerequisite::RustTarget(t) => format!("rust target {t}"),
                        Prerequisite::SystemTool { tool, .. } => (*tool).to_owned(),
                    },
                    need.install_command()
                ));
            }
        }
        if !missing.is_empty() {
            tracing::error!(step = step.name, ?missing, "goway host lacks prerequisites");
            return Err(CiError::HostPrerequisite {
                host: host.unwrap_or_else(|| "unknown".to_owned()),
                missing,
            });
        }
        Ok(host)
    }
}

/// The program name as the remote shell sees it.
fn remote_program(program: &Program) -> String {
    match program {
        Program::Hook { path } => gob_path::Shown::with_home(path, None).to_string(),
        other => other.label(),
    }
}

impl StepRunner for GowayRunner {
    fn run_step(&self, root: &Path, step: &Step) -> Result<Option<Remote>, CiError> {
        if !step.offload {
            return run_local(root, step);
        }
        let host = self.require_remote(root, step)?;
        let mut command = vec![remote_program(&step.program)];
        command.extend(step.args.iter().cloned());
        let argv = self.argv(root, host.as_deref(), &step.env, &command);
        let (status, _, remote) = self.invoke(root, &argv, false)?;
        let at = remote
            .as_ref()
            .map_or_else(String::new, |r| format!(" on {} ({})", r.host, r.arch));
        match status {
            Outcome::Exited(0) => Ok(remote),
            Outcome::Exited(code) => Err(CiError::Spawn(format!("exit {code}{at}"))),
            other => Err(CiError::Spawn(format!("ended {other:?}{at}"))),
        }
    }
}

/// Whether this host is the Linux CI job's platform.
#[must_use]
pub fn host_is_linux() -> bool {
    cfg!(target_os = "linux")
}

/// Where nextest's `ci` profile writes its junit report, relative to the workspace root.
pub const JUNIT_PATH: &str = "target/nextest/ci/junit.xml";

/// Value of the XML attribute `name` in `tag` (a `<testcase .../>` or `<testsuites ...>` element).
fn attr<'a>(tag: &'a str, name: &str) -> Option<&'a str> {
    let needle = format!(" {name}=\"");
    let start = tag.find(&needle)? + needle.len();
    let len = tag[start..].find('"')?;
    Some(&tag[start..start + len])
}

/// Suite wall time in seconds and every test (`classname name`, seconds), slowest first.
///
/// Reads the junit XML nextest writes; `None` when it has no suite time.
#[must_use]
pub fn junit_report(junit: &str) -> Option<(f64, Vec<(String, f64)>)> {
    let suite = attr(junit.lines().find(|l| l.contains("<testsuites"))?, "time")?
        .parse()
        .ok()?;
    let mut tests: Vec<(String, f64)> = junit
        .lines()
        .filter(|l| l.trim_start().starts_with("<testcase"))
        .filter_map(|l| {
            let secs = attr(l, "time")?.parse().ok()?;
            Some((
                format!("{} {}", attr(l, "classname")?, attr(l, "name")?),
                secs,
            ))
        })
        .collect();
    tests.sort_by(|a, b| b.1.total_cmp(&a.1));
    Some((suite, tests))
}

/// Soft budget: a test slower than this many seconds is reported (never failed) by `cargo dev ci`.
pub const SOFT_TEST_BUDGET_SECS: f64 = 30.0;
/// Soft budget: a nextest suite slower than this many seconds is reported (never failed).
pub const SOFT_SUITE_BUDGET_SECS: f64 = 90.0;

/// Warnings for the soft speed budget; empty when the suite and every test are within it.
///
/// Speed depends on the host, so these warn and never fail; the hang guard is nextest's
/// `terminate-after` (`.config/nextest.toml`).
#[must_use]
pub fn budget_warnings(suite: f64, tests: &[(String, f64)]) -> Vec<String> {
    let mut out = Vec::new();
    if suite > SOFT_SUITE_BUDGET_SECS {
        out.push(format!(
            "warning: nextest suite took {suite:.1}s, over the {SOFT_SUITE_BUDGET_SECS:.0}s soft budget"
        ));
    }
    out.extend(
        tests
            .iter()
            .filter(|(_, secs)| *secs > SOFT_TEST_BUDGET_SECS)
            .map(|(name, secs)| {
                format!(
                    "warning: {name} took {secs:.1}s, over the {SOFT_TEST_BUDGET_SECS:.0}s soft budget"
                )
            }),
    );
    out
}

/// Number of slowest tests `cargo dev ci` lists after the nextest step.
const SLOWEST: usize = 5;

/// The nextest suite wall time and the five slowest tests, from the junit report under `root`.
///
/// Empty when the report is missing or unparsable. Returned as lines so the caller alone holds
/// the output callback.
// frob:ticket 01MA4J3XTHYEZYVWWA45BMM0FA
fn nextest_report_lines(root: &Path) -> Vec<String> {
    let path = root.join(JUNIT_PATH);
    let Ok(junit) = std::fs::read_to_string(&path) else {
        tracing::warn!(path = ?path, "no nextest junit report to summarise");
        return Vec::new();
    };
    let Some((suite, slowest)) = junit_report(&junit) else {
        tracing::warn!(path = ?path, "nextest junit report is unparsable");
        return Vec::new();
    };
    let mut lines = vec![format!(
        "   nextest suite wall time {suite:.1}s; slowest tests:"
    )];
    for (name, secs) in slowest.iter().take(SLOWEST) {
        lines.push(format!("   {secs:>8.1}s  {name}"));
    }
    for w in budget_warnings(suite, &slowest) {
        tracing::warn!("{w}");
        lines.push(format!("   {w}"));
    }
    lines
}

/// Say the local nextest report's summary lines when `report` is set.
// frob:ticket 01MA3WD0MYGQ7GS70DPXHY6MP9
fn say_nextest_report(root: &Path, report: bool, say: &mut dyn FnMut(&str)) {
    if !report {
        return;
    }
    for line in nextest_report_lines(root) {
        say(&line);
    }
}

/// Run `selected` in order through `exec`, stopping at the first failure unless `keep_going`.
///
/// `linux` says whether linux-only steps run; they are reported as skipped otherwise. Steps
/// after a stop are not listed.
// frob:ticket 01MA4J3XTHYEZYVWWA45BMM0FA
// frob:ticket 01MA3WD0MYGQ7GS70DPXHY6MP9
pub fn run_steps(
    root: &Path,
    selected: &[Step],
    exec: &dyn StepRunner,
    keep_going: bool,
    linux: bool,
    say: &mut dyn FnMut(&str),
) -> Vec<StepResult> {
    let mut results = Vec::new();
    let total = selected.len();
    for (i, step) in selected.iter().enumerate() {
        let started = std::time::Instant::now();
        let mut remote = None;
        let status = if step.linux_only && !linux {
            tracing::warn!(step = step.name, "linux-only step skipped on this host");
            StepStatus::Skipped("linux-only step, this host is not Linux".to_owned())
        } else {
            say(&format!(
                "== [{}/{total}] {}: {} {}",
                i + 1,
                step.name,
                step.program.label(),
                step.args.join(" ")
            ));
            match exec.run_step(root, step) {
                Ok(at) => {
                    remote = at;
                    StepStatus::Passed
                }
                Err(e @ CiError::HostPrerequisite { .. }) => {
                    tracing::error!(step = step.name, error = %e, "host prerequisite missing");
                    StepStatus::HostPrerequisite(e.to_string())
                }
                Err(e @ CiError::Goway(_)) => {
                    tracing::error!(step = step.name, error = %e, "goway failed");
                    StepStatus::GowayFailed(e.to_string())
                }
                Err(e) => {
                    tracing::error!(step = step.name, error = %e, "ci step failed");
                    StepStatus::Failed(e.to_string())
                }
            }
        };
        let failed = matches!(
            status,
            StepStatus::Failed(_) | StepStatus::GowayFailed(_) | StepStatus::HostPrerequisite(_)
        );
        // The junit report stays on a remote host; reading the local copy would show a stale run.
        let report = step.name == "nextest" && status == StepStatus::Passed && remote.is_none();
        say_nextest_report(root, report, say);
        results.push(StepResult {
            name: step.name,
            status,
            elapsed: started.elapsed(),
            remote,
        });
        if failed && !keep_going {
            break;
        }
    }
    results
}

/// Select steps by `names` (all when empty), keeping the canonical order.
///
/// # Errors
/// [`CiError::UnknownStep`] when a name matches no step.
pub fn select(all: Vec<Step>, names: &[String]) -> Result<Vec<Step>, CiError> {
    if let Some(bad) = names
        .iter()
        .find(|n| !all.iter().any(|s| s.name == n.as_str()))
    {
        return Err(CiError::UnknownStep {
            name: bad.clone(),
            known: all.iter().map(|s| s.name).collect::<Vec<_>>().join(", "),
        });
    }
    Ok(all
        .into_iter()
        .filter(|s| names.is_empty() || names.iter().any(|n| n == s.name))
        .collect())
}

/// One summary line per result plus a verdict line; true when nothing failed.
#[must_use]
pub fn summary(results: &[StepResult]) -> (Vec<String>, bool) {
    let mut lines = Vec::new();
    for r in results {
        let (mark, note) = match &r.status {
            StepStatus::Passed => ("ok     ", String::new()),
            StepStatus::Failed(why) => ("FAILED ", format!("  {why}")),
            StepStatus::GowayFailed(why) => ("GOWAY  ", format!("  {why}")),
            StepStatus::HostPrerequisite(why) => ("HOSTREQ", format!("  {why}")),
            StepStatus::Skipped(why) => ("skipped", format!("  {why}")),
        };
        let at = r.remote.as_ref().map_or_else(String::new, |h| {
            format!("  on {} ({}/{})", h.host, h.os, h.arch)
        });
        lines.push(format!(
            "{mark} {:<15} {:>7.1}s{at}{note}",
            r.name,
            r.elapsed.as_secs_f64()
        ));
    }
    let ok = !results.iter().any(|r| {
        matches!(
            r.status,
            StepStatus::Failed(_) | StepStatus::GowayFailed(_) | StepStatus::HostPrerequisite(_)
        )
    });
    lines.push(if ok {
        "ci: all steps passed".to_owned()
    } else {
        "ci: FAILED".to_owned()
    });
    (lines, ok)
}

#[cfg(test)]
mod tests;
