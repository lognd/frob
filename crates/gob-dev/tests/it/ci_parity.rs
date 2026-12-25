//! `.github/workflows/ci.yml` and `cargo dev ci` must run the same checks: every check in the
//! workflow is `cargo $DEV ci --step <name>` on both OSes (the matrix sets `DEV` to `dev` on Linux
//! and `dev-isolated` on Windows), or a Linux-only `cargo dev ci --step <name>` (no argv, flags or
//! environment of its own), in the
//! order of `gob_dev::ci::steps`, on the platforms the step list says, and every step is run.
// frob:ticket 01M41T8KP0769YYXP8CAHBKXAZ
// frob:ticket 01M41XFSAMMQXYZEKVY0G8QF7V
// frob:ticket 01M43FB0TFBNDFH1AEC1CTNHZG
// frob:ticket 01M4CTE2T943ATA1PKVBN7DCP3

use std::path::PathBuf;

use gob_dev::ci::{self, Step};
use serde_json::Value;

fn root() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../..")
}

/// The jobs that run `cargo dev ci` steps, in the order their steps must follow the step list:
/// `rust` (both OSes), then the Ubuntu-only `frob-self` (doctor, check, selection, scaffold) and
/// `fuzz` jobs, which run in parallel with it but hold the tail of the list.
const STEP_JOBS: [&str; 3] = ["rust", "frob-self", "fuzz"];

/// One workflow step: (job, name, run, if, `has_env`).
type WorkflowStep = (String, String, Option<String>, Option<String>, bool);

// frob:ticket 01M96BBG77AZMJ111HV5GY03MJ
/// The steps of [`STEP_JOBS`], as (job, name, run, if, `has_env`) in file order.
fn workflow_steps(text: &str) -> Vec<WorkflowStep> {
    let doc: Value = serde_saphyr::from_str(text).unwrap();
    STEP_JOBS
        .iter()
        .flat_map(|job| {
            doc["jobs"][*job]["steps"]
                .as_array()
                .unwrap_or_else(|| panic!("ci.yml has no job {job:?}"))
                .iter()
                .map(|s| {
                    let get = |k: &str| s.get(k).and_then(Value::as_str).map(str::to_owned);
                    (
                        (*job).to_owned(),
                        get("name").unwrap_or_default(),
                        get("run"),
                        get("if"),
                        s.get("env").is_some(),
                    )
                })
                .collect::<Vec<_>>()
        })
        .collect()
}

/// Check invocations: both OSes through `cargo $DEV` (matrix `dev`), or Linux alone through `cargo dev`.
const LINUX_PREFIX: &str = "cargo dev ci --step ";
const BOTH_PREFIX: &str = "cargo $DEV ci --step ";

/// Steps that run on every host under `cargo dev ci` but that `ci.yml` runs on Linux only because
/// the Windows leg would repeat them: `clippy` lints the Windows target through the Linux
/// `clippy-windows` step (same flags, `x86_64-pc-windows-gnu`, and the repo has no `target_env`
/// split), so the MSVC leg's 8 minutes added nothing.
const CI_WINDOWS_EXEMPT: &[&str] = &["clippy"];

/// The first deviation of `ci.yml` from the `cargo dev ci` step list, naming the offending step.
///
/// Linux must run every step in order (through `cargo dev`), across the jobs in [`STEP_JOBS`];
/// Windows every non-Linux-only step in order, through the shared `cargo $DEV` step of the rust
/// job, which the matrix points at `dev-isolated`. The extra jobs run on Ubuntu only, so their
/// steps need no Linux guard. Neither may set env or run a raw check.
// frob:ticket 01M96BBG77AZMJ111HV5GY03MJ
fn parity(text: &str, steps: &[Step]) -> Result<(), String> {
    let mut linux = Vec::new();
    let mut windows = Vec::new();
    for (job, name, run, cond, has_env) in workflow_steps(text) {
        let Some(run) = run else { continue };
        let first = run.lines().next().unwrap_or_default().trim().to_owned();
        let raw_check = [
            "cargo fmt",
            "cargo clippy",
            "cargo nextest",
            "cargo doc",
            "cargo dev gen",
            "cargo run",
            "uvx",
        ]
        .iter()
        .any(|p| run.lines().any(|l| l.trim().starts_with(p)));
        if raw_check {
            return Err(format!(
                "ci.yml step {name:?} runs a check outside cargo dev ci: {first}"
            ));
        }
        let both = first.starts_with(BOTH_PREFIX);
        if both && job != "rust" {
            return Err(format!(
                "{job} job step {name:?} uses the matrix `$DEV` alias, which only the rust job has"
            ));
        }
        let prefix = if both {
            BOTH_PREFIX
        } else if first.starts_with(LINUX_PREFIX) {
            LINUX_PREFIX
        } else {
            continue;
        };
        let step = steps
            .iter()
            .find(|s| first.strip_prefix(prefix).map(str::trim) == Some(s.name))
            .ok_or_else(|| {
                format!("ci.yml step {name:?} runs `{first}`, which is not a cargo dev ci step")
            })?;
        if has_env {
            return Err(format!(
                "ci.yml step {:?} sets env; environment belongs in cargo dev ci ({})",
                name, step.name
            ));
        }
        if both {
            if step.linux_only {
                return Err(format!(
                    "step {}: `{first}` runs on Windows too, but the step is Linux-only",
                    step.name
                ));
            }
            windows.push(step.name);
        } else if job == "rust" && !cond.as_deref().is_some_and(|c| c.contains("Linux")) {
            return Err(format!(
                "step {}: `{first}` must be guarded by a Linux condition, ci.yml has if={cond:?}",
                step.name
            ));
        }
        linux.push(step.name);
    }
    let want: Vec<&str> = steps.iter().map(|s| s.name).collect();
    if linux != want {
        let missing: Vec<_> = want.iter().filter(|w| !linux.contains(w)).collect();
        return Err(format!(
            "ci.yml steps {linux:?} differ from cargo dev ci {want:?}; missing from ci.yml: {missing:?}"
        ));
    }
    let want_win: Vec<&str> = steps
        .iter()
        .filter(|s| !s.linux_only && !CI_WINDOWS_EXEMPT.contains(&s.name))
        .map(|s| s.name)
        .collect();
    if windows != want_win {
        let missing: Vec<_> = want_win.iter().filter(|w| !windows.contains(w)).collect();
        return Err(format!(
            "ci.yml windows steps {windows:?} differ from cargo dev-isolated {want_win:?}; \
             missing from ci.yml: {missing:?}"
        ));
    }
    Ok(())
}

/// First declared prerequisite of a Linux step whose install command `ci.yml` never runs.
fn missing_install(text: &str, steps: &[Step]) -> Result<(), String> {
    let code: String = text
        .lines()
        .filter(|l| !l.trim_start().starts_with('#'))
        .collect::<Vec<_>>()
        .join("\n");
    for step in steps.iter().filter(|s| s.linux_only) {
        for need in &step.needs {
            let cmd = need.install_command();
            if !code.contains(&cmd) {
                return Err(format!(
                    "ci.yml never runs `{cmd}`, a prerequisite of step {} ({need:?})",
                    step.name
                ));
            }
        }
    }
    Ok(())
}

fn real_steps() -> Vec<Step> {
    ci::steps(&root()).unwrap()
}

// frob:tests crates/gob-dev/tests/it/ci_parity.rs::ci_yml_runs_exactly_the_cargo_dev_ci_steps
#[test]
fn ci_yml_runs_exactly_the_cargo_dev_ci_steps() {
    let text = std::fs::read_to_string(root().join(".github/workflows/ci.yml")).unwrap();
    let verdict = parity(&text, &real_steps());
    assert!(verdict.is_ok(), "{verdict:?}");
}

// frob:tests crates/gob-dev/tests/it/ci_parity.rs::ci_yml_installs_the_windows_target
#[test]
fn ci_yml_installs_the_windows_target() {
    let text = std::fs::read_to_string(root().join(".github/workflows/ci.yml")).unwrap();
    assert!(text.contains(&format!("rustup target add {}", ci::WINDOWS_TARGET)));
}

// frob:tests crates/gob-dev/tests/it/ci_parity.rs::a_check_missing_from_cargo_dev_ci_fails_naming_it
#[test]
fn a_check_missing_from_cargo_dev_ci_fails_naming_it() {
    let text = std::fs::read_to_string(root().join(".github/workflows/ci.yml")).unwrap();
    let mut steps = real_steps();
    steps.retain(|s| s.name != "docs");
    let err = parity(&text, &steps).unwrap_err();
    assert!(
        err.contains("cargo dev ci --step docs")
            || err.contains("not a cargo dev ci step")
            || err.contains("missing from ci.yml"),
        "{err}"
    );
}

// frob:tests crates/gob-dev/tests/it/ci_parity.rs::a_raw_or_dropped_check_in_ci_yml_fails_naming_it
#[test]
fn a_raw_or_dropped_check_in_ci_yml_fails_naming_it() {
    let text = std::fs::read_to_string(root().join(".github/workflows/ci.yml")).unwrap();
    let raw = text.replace("cargo dev ci --step fmt", "cargo fmt --all");
    let err = parity(&raw, &real_steps()).unwrap_err();
    assert!(
        err.contains("rustfmt") && err.contains("cargo fmt"),
        "{err}"
    );
    let dropped = text.replace("cargo $DEV ci --step docs", "echo skipped");
    let err = parity(&dropped, &real_steps()).unwrap_err();
    assert!(
        err.contains("missing from ci.yml") && err.contains("docs"),
        "{err}"
    );
    let with_env = text.replace(
        "        run: cargo $DEV ci --step docs",
        "        env:\n          RUSTDOCFLAGS: x\n        run: cargo $DEV ci --step docs",
    );
    assert!(
        parity(&with_env, &real_steps())
            .unwrap_err()
            .contains("sets env")
    );
}

// frob:tests crates/gob-dev/tests/it/ci_parity.rs::ci_yml_installs_every_linux_step_prerequisite
#[test]
fn ci_yml_installs_every_linux_step_prerequisite() {
    let text = std::fs::read_to_string(root().join(".github/workflows/ci.yml")).unwrap();
    let verdict = missing_install(&text, &real_steps());
    assert!(verdict.is_ok(), "{verdict:?}");
}

// frob:tests crates/gob-dev/tests/it/ci_parity.rs::a_missing_prerequisite_install_fails_naming_it
#[test]
fn a_missing_prerequisite_install_fails_naming_it() {
    let text = std::fs::read_to_string(root().join(".github/workflows/ci.yml")).unwrap();
    let dropped = text.replace("gcc-mingw-w64-x86-64", "nothing");
    let err = missing_install(&dropped, &real_steps()).unwrap_err();
    assert!(
        err.contains("gcc-mingw-w64-x86-64") && err.contains("clippy-windows"),
        "{err}"
    );
    let no_target = text.replace("rustup target add", "echo");
    let err = missing_install(&no_target, &real_steps()).unwrap_err();
    assert!(
        err.contains("rustup target add x86_64-pc-windows-gnu"),
        "{err}"
    );
}

// frob:ticket 01M424BWCSSMVHA9X5DJ9BCSXD
// frob:tests crates/gob-dev/tests/it/ci_parity.rs::dev_alias_shares_the_workspace_target_dir
#[test]
fn dev_alias_shares_the_workspace_target_dir() {
    let text = std::fs::read_to_string(root().join(".cargo/config.toml")).unwrap();
    let cfg: toml::Table = text.parse().unwrap();
    let alias = cfg["alias"]["dev"].as_str().unwrap();
    assert!(
        !alias.contains("target-dir") && !alias.contains("target/dev-tool"),
        "dev alias {alias:?} builds a second copy of the workspace"
    );
}

// frob:ticket 01M42C6MJZRH5NZGARX3YYNHAC
// frob:tests crates/gob-dev/tests/it/ci_parity.rs::dev_isolated_alias_builds_the_tool_in_its_own_target_dir
#[test]
fn dev_isolated_alias_builds_the_tool_in_its_own_target_dir() {
    let text = std::fs::read_to_string(root().join(".cargo/config.toml")).unwrap();
    let cfg: toml::Table = text.parse().unwrap();
    let alias = cfg["alias"]["dev-isolated"].as_str().unwrap();
    assert!(
        alias.contains("--target-dir target/dev-tool"),
        "dev-isolated alias {alias:?} must use target/dev-tool"
    );
}

// frob:ticket 01M42C6MJZRH5NZGARX3YYNHAC
// frob:tests crates/gob-dev/tests/it/ci_parity.rs::windows_steps_use_the_isolated_alias_with_the_same_names_and_order
#[test]
fn windows_steps_use_the_isolated_alias_with_the_same_names_and_order() {
    let text = std::fs::read_to_string(root().join(".github/workflows/ci.yml")).unwrap();
    parity(&text, &real_steps()).unwrap();
    let broken = text.replace(
        "cargo $DEV ci --step nextest",
        "cargo dev ci --step nextest",
    );
    let err = parity(&broken, &real_steps()).unwrap_err();
    assert!(err.contains("nextest"), "{err}");
}

/// The `dev` alias the matrix entry for `os` selects.
fn matrix_dev(include: &[Value], os: &str) -> Option<String> {
    include
        .iter()
        .find(|e| e["os"].as_str() == Some(os))
        .and_then(|e| e["dev"].as_str())
        .map(str::to_owned)
}

/// The matrix is what makes `cargo $DEV` mean `dev` on Linux and `dev-isolated` on Windows.
// frob:ticket 01M4CTE2T943ATA1PKVBN7DCP3
// frob:tests crates/gob-dev/tests/it/ci_parity.rs::the_matrix_points_dev_at_the_right_alias_per_os
#[test]
fn the_matrix_points_dev_at_the_right_alias_per_os() {
    let text = std::fs::read_to_string(root().join(".github/workflows/ci.yml")).unwrap();
    let doc: Value = serde_saphyr::from_str(&text).unwrap();
    let include = doc["jobs"]["rust"]["strategy"]["matrix"]["include"]
        .as_array()
        .unwrap();
    assert_eq!(matrix_dev(include, "ubuntu-latest").as_deref(), Some("dev"));
    assert_eq!(
        matrix_dev(include, "windows-latest").as_deref(),
        Some("dev-isolated")
    );
    assert_eq!(
        doc["jobs"]["rust"]["env"]["DEV"].as_str(),
        Some("${{ matrix.dev }}")
    );
}

/// The Windows rust leg is sharded into nextest partitions (ticket ~WTQN6P): the legs number
/// 1..=N with one common N, the partition reaches `cargo dev ci` through the job env, each leg has
/// its own concurrency group and junit artifact, and only shard 1 runs the work that does not depend
/// on the partition (clippy, docs, gen), so the shards neither repeat it nor skip it.
// frob:ticket 01MAMDVP4VPZHZ8W41W3YTQN6P
// frob:tests crates/gob-dev/tests/it/ci_parity.rs::the_windows_leg_is_sharded_into_nextest_partitions
#[test]
fn the_windows_leg_is_sharded_into_nextest_partitions() {
    let text = std::fs::read_to_string(root().join(".github/workflows/ci.yml")).unwrap();
    let doc: Value = serde_saphyr::from_str(&text).unwrap();
    let job = &doc["jobs"]["rust"];
    let include = job["strategy"]["matrix"]["include"].as_array().unwrap();
    let windows: Vec<&Value> = include
        .iter()
        .filter(|e| e["os"].as_str() == Some("windows-latest"))
        .collect();
    let total = windows.len();
    assert!(total >= 2, "the Windows leg must be sharded");
    for (i, leg) in windows.iter().enumerate() {
        assert_eq!(leg["shard"].as_str(), Some((i + 1).to_string().as_str()));
        assert_eq!(leg["shards"].as_str(), Some(total.to_string().as_str()));
    }
    assert!(
        include
            .iter()
            .filter(|e| e["os"].as_str() == Some("ubuntu-latest"))
            .all(|e| e.get("shard").is_none()),
        "Linux runs the whole suite through cargo-insta"
    );
    let env = job["env"]["GOB_NEXTEST_PARTITION"].as_str().unwrap();
    assert!(
        env.contains("count:{0}/{1}") && env.contains("matrix.shard"),
        "{env}"
    );
    assert!(
        job["concurrency"]["group"]
            .as_str()
            .unwrap()
            .contains("matrix.shard")
    );
    let steps = job["steps"].as_array().unwrap();
    for step in steps {
        let name = step["name"].as_str().unwrap_or_default();
        let run = step["run"].as_str().unwrap_or_default();
        let cond = step["if"].as_str().unwrap_or_default();
        let partition_free = ["--step clippy", "--step docs", "--step gen"]
            .iter()
            .any(|s| run.contains(s) && !run.contains("clippy-windows"));
        if partition_free {
            assert!(cond.contains("matrix.shard == '1'"), "{name}: {cond}");
        }
        if run.contains("--step nextest") || run.contains("--step pytest") {
            assert!(
                !cond.contains("matrix.shard"),
                "{name} must run on every shard (the tests need pytest): {cond}"
            );
        }
    }
    let junit = steps
        .iter()
        .find(|s| {
            s["with"]["name"]
                .as_str()
                .is_some_and(|n| n.starts_with("nextest-junit"))
        })
        .unwrap();
    assert!(
        junit["with"]["name"]
            .as_str()
            .unwrap()
            .contains("matrix.shard")
    );
}

/// Superseded runs are cancelled per job (never the publisher), every job has a timeout, and a
/// prose-only push skips the Rust jobs through the `changes` job, not a workflow `paths:` filter
/// (a workflow that never starts leaves the commit with no checks, which the land gate reads as
/// Unresolved).
// frob:ticket 01M4CTE2T943ATA1PKVBN7DCP3
// frob:tests crates/gob-dev/tests/it/ci_parity.rs::ci_cancels_superseded_runs_has_timeouts_and_filters_by_job
#[test]
fn ci_cancels_superseded_runs_has_timeouts_and_filters_by_job() {
    let text = std::fs::read_to_string(root().join(".github/workflows/ci.yml")).unwrap();
    let doc: Value = serde_saphyr::from_str(&text).unwrap();
    let jobs = doc["jobs"].as_object().unwrap();
    for (name, job) in jobs {
        if job["uses"].is_string() {
            continue; // a called workflow carries its own timeouts
        }
        assert!(
            job["timeout-minutes"].as_u64().is_some_and(|m| m > 0),
            "job {name:?} lacks timeout-minutes"
        );
    }
    assert!(
        doc["concurrency"].is_null(),
        "a workflow-level group would cancel dev-publish mid-upload"
    );
    for name in ["rust", "frob-self", "fuzz", "profile"] {
        let group = doc["jobs"][name]["concurrency"]["group"].as_str().unwrap();
        assert!(
            group.contains("github.workflow") && group.contains("github.ref"),
            "{name}: {group}"
        );
        assert_eq!(
            doc["jobs"][name]["concurrency"]["cancel-in-progress"].as_bool(),
            Some(true),
            "{name}"
        );
        let cond = doc["jobs"][name]["if"].as_str().unwrap();
        assert!(
            cond.contains("needs.changes.outputs.rust"),
            "{name}: {cond}"
        );
    }
    assert!(
        doc["jobs"]["rust"]["concurrency"]["group"]
            .as_str()
            .unwrap()
            .contains("matrix.os"),
        "matrix legs must not cancel each other"
    );
    assert_eq!(
        doc["jobs"]["dev-publish"]["concurrency"]["cancel-in-progress"].as_bool(),
        Some(false)
    );
    let on = doc["on"].as_object().unwrap();
    for trigger in ["push", "pull_request"] {
        let t = &on[trigger];
        assert!(
            t["paths"].is_null() && t["paths-ignore"].is_null(),
            "{trigger}: a trigger-level paths filter leaves ledger-only commits without checks"
        );
    }
    assert!(doc["jobs"]["docs"]["if"].is_null(), "docs must always run");
    assert!(
        text.contains(&format!("uvx typos=={}", ci::TYPOS_VERSION)),
        "the docs job must run the pinned typos"
    );
    let cond = doc["jobs"]["dev-artifacts"]["if"].as_str().unwrap();
    assert!(cond.contains("needs.dev-gate.outputs.build"), "{cond}");
}

/// Workspace crates are cached by content (sccache on the GitHub Actions backend), in every job
/// that compiles Rust.
// frob:ticket 01M4CTE2T943ATA1PKVBN7DCP3
// frob:tests crates/gob-dev/tests/it/ci_parity.rs::rust_jobs_cache_workspace_crates_with_sccache
#[test]
fn rust_jobs_cache_workspace_crates_with_sccache() {
    let text = std::fs::read_to_string(root().join(".github/workflows/ci.yml")).unwrap();
    let doc: Value = serde_saphyr::from_str(&text).unwrap();
    for name in ["rust", "frob-self", "fuzz", "profile"] {
        let job = &doc["jobs"][name];
        assert_eq!(
            job["env"]["RUSTC_WRAPPER"].as_str(),
            Some("sccache"),
            "{name}"
        );
        assert_eq!(
            job["env"]["SCCACHE_GHA_ENABLED"].as_str(),
            Some("true"),
            "{name}"
        );
        assert_eq!(
            job["env"]["CARGO_INCREMENTAL"].as_str(),
            Some("0"),
            "{name}"
        );
        let installs = job["steps"].as_array().unwrap().iter().any(|s| {
            s["uses"]
                .as_str()
                .is_some_and(|u| u.starts_with("mozilla-actions/sccache-action@"))
        });
        assert!(installs, "{name} never installs sccache");
    }
}

// frob:ticket 01M43FB0TFBNDFH1AEC1CTNHZG
// frob:tests crates/gob-dev/tests/it/ci_parity.rs::ci_definition_sets_require_python_tests_and_pins_pytest
#[test]
fn ci_definition_sets_require_python_tests_and_pins_pytest() {
    let steps = ci::steps_with(&root(), true).unwrap();
    let nextest = steps.iter().find(|s| s.name == "nextest").unwrap();
    assert!(
        nextest
            .env
            .contains(&("FROB_REQUIRE_PYTHON_TESTS".to_owned(), "1".to_owned())),
        "nextest env {:?}",
        nextest.env
    );
    let pytest = steps.iter().find(|s| s.name == "pytest").unwrap();
    assert!(
        pytest.args.iter().any(|a| a == ci::PYTEST_REQUIREMENT)
            && ci::PYTEST_REQUIREMENT.contains("=="),
        "pytest step must install a pinned version: {:?}",
        pytest.args
    );
}

// frob:ticket 01M43FB0TFBNDFH1AEC1CTNHZG
// frob:tests crates/gob-dev/tests/it/ci_parity.rs::ci_definition_sets_require_python_tests_and_pins_pytest
#[test]
fn ci_definition_sets_require_python_tests_and_pins_pytest_part_2() {
    let lenient = ci::steps_with(&root(), false).unwrap();
    let nextest = lenient.iter().find(|s| s.name == "nextest").unwrap();
    assert!(
        !nextest
            .env
            .iter()
            .any(|(k, _)| k == "FROB_REQUIRE_PYTHON_TESTS"),
        "a local run must keep the named skips"
    );
}

// frob:ticket 01M44M58PKEM2HMKZF2CANFHAW
// frob:tests crates/gob-dev/tests/it/ci_parity.rs::pytest_step_installs_with_uv_not_pip_and_nextest_sees_it
#[test]
fn pytest_step_installs_with_uv_not_pip_and_nextest_sees_it() {
    let steps = ci::steps_with(&root(), true).unwrap();
    let pytest = steps.iter().find(|s| s.name == "pytest").unwrap();
    assert_eq!(pytest.program.label(), "uv");
    assert_eq!(
        pytest.args,
        ["tool", "install", "--force", ci::PYTEST_REQUIREMENT],
        "pytest must be installed with uv, never pip"
    );
    let nextest = steps.iter().find(|s| s.name == "nextest").unwrap();
    assert!(
        nextest.uv_tools_on_path,
        "nextest must find the uv-installed pytest"
    );
}

// frob:ticket 01M44M58PKEM2HMKZF2CANFHAW
// frob:tests crates/gob-dev/tests/it/ci_parity.rs::goway_toml_declares_uv_as_a_required_tool
#[test]
fn goway_toml_declares_uv_as_a_required_tool() {
    let text = std::fs::read_to_string(root().join("goway.toml")).unwrap();
    let table: toml::Table = text.parse().unwrap();
    let tools = table["toolchain"]["tools"].as_array().unwrap();
    assert!(tools.iter().any(|t| t.as_str() == Some("uv")), "{tools:?}");
}

// frob:ticket 01M4A48FTHZAZXNRMTZ20D00X3
// frob:tests crates/gob-dev/tests/it/ci_parity.rs::ci_definition_sets_require_node_tests
#[test]
fn ci_definition_sets_require_node_tests() {
    let steps = ci::steps_with(&root(), true).unwrap();
    let nextest = steps.iter().find(|s| s.name == "nextest").unwrap();
    assert!(
        nextest
            .env
            .contains(&(ci::REQUIRE_NODE_TESTS_ENV.to_owned(), "1".to_owned())),
        "nextest env {:?}",
        nextest.env
    );
}

// frob:ticket 01M4A48FTHZAZXNRMTZ20D00X3
// frob:tests crates/gob-dev/tests/it/ci_parity.rs::ci_definition_sets_require_node_tests
#[test]
fn ci_definition_sets_require_node_tests_part_2() {
    let lenient = ci::steps_with(&root(), false).unwrap();
    let nextest = lenient.iter().find(|s| s.name == "nextest").unwrap();
    assert!(
        !nextest
            .env
            .iter()
            .any(|(k, _)| k == ci::REQUIRE_NODE_TESTS_ENV),
        "a local run must keep the named skips"
    );
}

// frob:ticket 01M4A48FTHZAZXNRMTZ20D00X3
// frob:tests crates/gob-dev/tests/it/ci_parity.rs::ci_yml_installs_node_for_the_nextest_job
#[test]
fn ci_yml_installs_node_for_the_nextest_job() {
    let text = std::fs::read_to_string(root().join(".github/workflows/ci.yml")).unwrap();
    assert!(
        text.contains("actions/setup-node@"),
        "ci.yml must install node so the TypeScript runner tests never skip"
    );
}

// frob:ticket 01M4A48FTHZAZXNRMTZ20D00X3
// frob:tests crates/gob-dev/tests/it/ci_parity.rs::ci_node_env_is_the_one_that_fails_missing_node
#[test]
fn ci_node_env_is_the_one_that_fails_missing_node() {
    // CI sets the very variable `node_test_prerequisites` panics on, so a missing node fails.
    assert_eq!(
        ci::REQUIRE_NODE_TESTS_ENV,
        gob_testsupport::REQUIRE_NODE_TESTS
    );
}

// frob:ticket 01M69P2ZTX0MK8VEEYNFRZWR2J
// frob:tests crates/gob-dev/tests/it/ci_parity.rs::rust_job_keeps_trybuild_scratch_out_of_the_cache
#[test]
fn rust_job_keeps_trybuild_scratch_out_of_the_cache() {
    // A cached target/tests/target made the Windows rust-cache restore fail with ENOENT.
    let text = std::fs::read_to_string(root().join(".github/workflows/ci.yml")).unwrap();
    let doc: Value = serde_saphyr::from_str(&text).unwrap();
    let steps = doc["jobs"]["rust"]["steps"].as_array().unwrap();
    let cache = steps
        .iter()
        .find(|s| {
            s.get("uses")
                .and_then(Value::as_str)
                .is_some_and(|u| u.starts_with("Swatinem/rust-cache@"))
        })
        .expect("rust-cache step");
    assert!(
        cache["with"]["prefix-key"].as_str().is_some(),
        "the rust job pins a cache prefix so a poisoned cache can be dropped by bumping it"
    );
    let drop = steps
        .iter()
        .find(|s| s.get("run").and_then(Value::as_str) == Some("rm -rf target/tests"))
        .expect("a step removing target/tests");
    assert_eq!(drop["if"].as_str(), Some("${{ always() }}"));
}

/// `args` with every `-p <name>` pair removed.
fn without_packages(args: &[String]) -> Vec<&str> {
    let mut out = Vec::new();
    let mut it = args.iter();
    while let Some(a) = it.next() {
        if a == "-p" {
            it.next();
        } else {
            out.push(a.as_str());
        }
    }
    out
}

/// Whether `small` is `big` with some elements removed, the rest in order.
fn is_subsequence(small: &[&str], big: &[String]) -> bool {
    let mut big = big.iter();
    small.iter().all(|s| big.any(|b| b == s))
}

// frob:ticket 01MA66P18EYMJEN7QTANAPCWE9
/// `cargo dev ci --fast` runs only CI steps, each with CI's program, environment and
/// prerequisites, and CI's arguments with only `-p` package pairs added and whole-workspace flags
/// removed, so the fast gate cannot drift from what CI checks.
// frob:tests crates/gob-dev/src/ci_fast.rs::plan
// frob:tests crates/gob-dev/src/ci_fast.rs::narrow
#[test]
fn ci_fast_steps_are_ci_steps_narrowed_by_packages_only() {
    use gob_dev::ci_fast::{self, Scope};
    let all = real_steps();
    for scope in [
        Scope::Packages(vec!["gob-dev".to_owned(), "frob-cli".to_owned()]),
        Scope::Packages(Vec::new()),
        Scope::Workspace,
    ] {
        let plan = ci_fast::plan(&all, &scope).unwrap();
        assert!(!plan.run.is_empty(), "{scope:?}");
        for fast in &plan.run {
            let ci = all
                .iter()
                .find(|s| s.name == fast.name)
                .unwrap_or_else(|| panic!("--fast step {} is not a CI step", fast.name));
            assert_eq!(fast.program, ci.program, "{}", fast.name);
            assert_eq!(fast.env, ci.env, "{}", fast.name);
            assert_eq!(fast.needs, ci.needs, "{}", fast.name);
            assert_eq!(fast.uv_tools_on_path, ci.uv_tools_on_path, "{}", fast.name);
            let core = without_packages(&fast.args);
            assert!(
                is_subsequence(&core, &ci.args),
                "{}: {:?} adds arguments CI does not pass ({:?})",
                fast.name,
                fast.args,
                ci.args
            );
        }
    }
    let lines = ci_fast::not_run(&all, &ci_fast::plan(&all, &Scope::Workspace).unwrap());
    for named in ["workspace tests", "self-check", "ticket-doctor"] {
        assert!(
            lines.iter().any(|l| l.contains(named)),
            "{named}: {lines:?}"
        );
    }
}
