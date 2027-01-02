use std::cell::RefCell;

use super::*;

/// The progress callback of tests that read no output: say nothing.
// frob:ticket 01MA4J3XTHYEZYVWWA45BMM0FA
fn ignore(_: &str) {}

// frob:ticket 01M48PC0TZ7MHW4KA89V6ZFY72
// frob:tests crates/gob-dev/src/ci.rs::ensure_update_mode_off
#[test]
fn ci_fails_when_the_snapshot_update_env_is_set() {
    assert!(ensure_update_mode_off(None).is_ok());
    assert!(ensure_update_mode_off(Some("")).is_ok());
    let e = ensure_update_mode_off(Some("1")).unwrap_err();
    assert!(matches!(e, CiError::UpdateModeOn { .. }), "{e}");
    assert!(e.to_string().contains("FROB_MDTEST_UPDATE"), "{e}");
    assert!(ensure_update_mode_off(Some("0")).is_err());
}

struct Fake {
    fail: &'static str,
    seen: RefCell<Vec<&'static str>>,
}

impl StepRunner for Fake {
    fn run_step(&self, _: &Path, step: &Step) -> Result<Option<Remote>, CiError> {
        self.seen.borrow_mut().push(step.name);
        if step.name == self.fail {
            Err(CiError::Spawn("boom".to_owned()))
        } else {
            Ok(None)
        }
    }
}

fn real() -> Vec<Step> {
    let root = crate::find_workspace_root(&std::env::current_dir().unwrap()).unwrap();
    steps(&root).unwrap()
}

// frob:ticket 01MA3WD0MYGQ7GS70DPXHY6MP9
// frob:tests crates/gob-dev/src/ci.rs::run_steps
// frob:tests crates/gob-dev/src/ci.rs::StepRunner.run_step
#[test]
fn stops_at_first_failure_and_keep_going_continues() {
    let all = real();
    let n = all.len();
    let f = Fake {
        fail: "clippy",
        seen: RefCell::new(Vec::new()),
    };
    let r = run_steps(Path::new("."), &all, &f, false, true, &mut ignore);
    assert_eq!(r.last().unwrap().name, "clippy");
    assert!(!summary(&r).1);
    let f = Fake {
        fail: "clippy",
        seen: RefCell::new(Vec::new()),
    };
    let r = run_steps(Path::new("."), &all, &f, true, true, &mut ignore);
    assert_eq!(r.len(), n);
    assert_eq!(f.seen.borrow().len(), n);
}

// frob:tests crates/gob-dev/src/ci.rs::junit_report
#[test]
fn junit_report_gives_suite_time_and_slowest_tests_first() {
    let xml = concat!(
        "<testsuites name=\"nextest-run\" tests=\"3\" time=\"12.5\">\n",
        "  <testsuite name=\"a::b\">\n",
        "    <testcase name=\"fast\" classname=\"a::b\" time=\"0.1\"/>\n",
        "    <testcase name=\"slow\" classname=\"a::b\" time=\"9.0\"/>\n",
        "    <testcase name=\"mid\" classname=\"a::b\" time=\"3.0\"/>\n",
        "  </testsuite>\n</testsuites>\n"
    );
    let (suite, top) = junit_report(xml).unwrap();
    assert!((suite - 12.5).abs() < 1e-9);
    assert_eq!(top.len(), 3);
    assert_eq!(top[0].0, "a::b slow");
    assert_eq!(top[1].0, "a::b mid");
    assert!(junit_report("not xml").is_none());
}

// frob:tests crates/gob-dev/src/ci.rs::budget_warnings
#[test]
fn soft_budget_warns_on_slow_tests_and_a_slow_suite_only() {
    let tests = vec![("a slow".to_owned(), 31.0), ("b ok".to_owned(), 30.0)];
    assert!(budget_warnings(90.0, &tests[1..]).is_empty());
    let w = budget_warnings(91.0, &tests);
    assert_eq!(w.len(), 2, "{w:?}");
    assert!(w[0].contains("suite") && w[1].contains("a slow"));
}

#[test]
fn nextest_ci_profile_is_a_hang_guard_not_a_speed_budget() {
    let root = crate::find_workspace_root(&std::env::current_dir().unwrap()).unwrap();
    let text = std::fs::read_to_string(root.join(".config/nextest.toml")).unwrap();
    let cfg: toml::Table = text.parse().unwrap();
    let ci = &cfg["profile"]["ci"];
    let slow = &ci["slow-timeout"];
    let period = slow["period"].as_str().unwrap();
    let after = slow["terminate-after"].as_integer().unwrap();
    assert_eq!(period, "30s");
    assert_eq!(
        after, 4,
        "terminate at 120 s: hangs fail, slow runners do not"
    );
}

#[test]
fn linux_only_steps_are_reported_skipped_elsewhere() {
    let f = Fake {
        fail: "",
        seen: RefCell::new(Vec::new()),
    };
    let r = run_steps(Path::new("."), &real(), &f, false, false, &mut ignore);
    let skipped: Vec<_> = r
        .iter()
        .filter(|r| matches!(r.status, StepStatus::Skipped(_)))
        .collect();
    assert!(skipped.iter().any(|r| r.name == "clippy-windows"));
    assert!(!f.seen.borrow().contains(&"check"));
}

// frob:ticket 01MAMDVP4VPZHZ8W41W3YTQN6P
// frob:tests crates/gob-dev/src/ci.rs::with_partition
// frob:tests crates/gob-dev/src/ci.rs::partition_value
#[test]
fn a_valid_partition_is_appended_to_direct_nextest() {
    let plain = nextest_step_for(false, false);
    let shard = with_partition(plain.clone(), "count:2/3");
    assert_eq!(
        shard.args[shard.args.len() - 2..],
        ["--partition", "count:2/3"]
    );
}

// frob:ticket 01MAMDVP4VPZHZ8W41W3YTQN6P
// frob:tests crates/gob-dev/src/ci.rs::with_partition
// frob:tests crates/gob-dev/src/ci.rs::partition_value
#[test]
fn an_invalid_partition_leaves_the_step_unchanged() {
    let plain = nextest_step_for(false, false);
    for bad in [
        "",
        "2/3",
        "count:0/3",
        "count:4/3",
        "count:1/x",
        "rand:1/2",
        "count:1/2 --x",
    ] {
        assert_eq!(
            with_partition(plain.clone(), bad).args,
            plain.args,
            "{bad:?}"
        );
    }
}

// frob:ticket 01MAMDVP4VPZHZ8W41W3YTQN6P
// frob:tests crates/gob-dev/src/ci.rs::with_partition
// frob:tests crates/gob-dev/src/ci.rs::partition_value
#[test]
fn a_partition_never_shards_the_cargo_insta_step() {
    let insta = nextest_step_for(false, true);
    assert_eq!(with_partition(insta.clone(), "count:1/2").args, insta.args);
}

// frob:ticket 01M9GNTW4R4XCYB43BGVJ7TP32
// frob:tests crates/gob-dev/src/ci.rs::nextest_step_for
#[test]
fn a_host_without_cargo_insta_runs_nextest_directly() {
    let plain = nextest_step_for(false, false);
    assert!(plain.needs.is_empty());
    assert_eq!(plain.args[..4], ["nextest", "run", "--profile", "ci"]);
    assert!(plain.args.iter().any(|a| a == "crunk/gallery"));
    assert_eq!(nextest_step_for(false, true).needs, vec![CARGO_INSTA]);
}

#[test]
fn docs_step_sets_rustdocflags_and_nextest_uses_ci_profile() {
    let all = real();
    let docs = all.iter().find(|s| s.name == "docs").unwrap();
    assert_eq!(
        docs.env,
        vec![("RUSTDOCFLAGS".to_owned(), "-D warnings".to_owned())]
    );
    let nextest = nextest_step_for(false, true);
    assert!(
        nextest
            .args
            .windows(2)
            .any(|w| w == ["--nextest-profile", "ci"])
    );
}

// frob:tests crates/gob-dev/src/ci.rs::host_is_linux
#[test]
fn host_platform_matches_the_target_os() {
    assert_eq!(host_is_linux(), std::env::consts::OS == "linux");
}

#[test]
fn unknown_step_names_the_valid_ones() {
    let e = select(real(), &["nope".to_owned()]).unwrap_err();
    assert!(e.to_string().contains("clippy-windows"));
}

#[test]
fn missing_target_error_carries_the_rustup_command() {
    let e = CiError::TargetMissing {
        target: WINDOWS_TARGET.to_owned(),
    };
    assert!(
        e.to_string()
            .contains("rustup target add x86_64-pc-windows-gnu")
    );
}

// frob:tests crates/gob-dev/src/ci.rs::ExecRunner
#[test]
fn missing_system_tool_fails_before_running_and_names_the_install_command() {
    // Test hook: the prerequisite points at a name that cannot exist; the program is also
    // nonexistent, so a spawn attempt would produce a different error.
    let step = Step {
        name: "needs-ghost",
        program: Program::Tool {
            name: "no-such-program-0g8qf7v".to_owned(),
        },
        args: Vec::new(),
        env: Vec::new(),
        linux_only: false,
        needs: vec![Prerequisite::SystemTool {
            tool: "no-such-tool-0g8qf7v",
            install: "sudo apt-get install -y ghost-pkg",
        }],
        offload: false,
        uv_tools_on_path: false,
    };
    let e = ExecRunner.run_step(Path::new("."), &step).unwrap_err();
    assert!(matches!(e, CiError::ToolMissing { .. }), "{e}");
    let text = e.to_string();
    assert!(text.contains("no-such-tool-0g8qf7v"), "{text}");
    assert!(text.contains("sudo apt-get install -y ghost-pkg"), "{text}");
}

// frob:tests crates/gob-dev/src/ci.rs::summary
#[test]
fn summary_marks_each_step_and_fails_the_verdict_on_a_failure() {
    let result = |name, status| StepResult {
        name,
        status,
        elapsed: Duration::from_millis(1500),
        remote: None,
    };
    let (lines, ok) = summary(&[
        result("fmt", StepStatus::Passed),
        result("slow", StepStatus::Skipped("linux only".to_owned())),
    ]);
    assert!(ok, "{lines:?}");
    assert!(lines[0].starts_with("ok "), "{lines:?}");
    assert!(lines[1].contains("skipped") && lines[1].contains("linux only"));
    assert_eq!(lines.last().unwrap(), "ci: all steps passed");
    let (lines, ok) = summary(&[result("clippy", StepStatus::Failed("boom".to_owned()))]);
    assert!(!ok);
    assert!(lines[0].starts_with("FAILED") && lines[0].contains("boom"));
    assert_eq!(lines.last().unwrap(), "ci: FAILED");
}

// frob:tests crates/gob-dev/src/ci.rs::GowayRunner.with_retry
#[test]
fn with_retry_keeps_the_given_policy() {
    let goway = Program::Tool {
        name: "goway".to_owned(),
    };
    let runner = GowayRunner::with_retry(goway, RemoteOs::Linux, 3, Duration::from_millis(7));
    assert_eq!(runner.retries, 3);
    assert_eq!(runner.backoff, Duration::from_millis(7));
}

// frob:tests crates/gob-dev/src/ci.rs::PENDING_SNAPSHOT_GUARD
#[test]
fn stray_pending_snapshot_fails_the_guard_and_a_clean_tree_passes() {
    let dir = tempfile::tempdir().unwrap();
    std::fs::write(dir.path().join("a.snap"), "ok").unwrap();
    assert_eq!(run_guard(dir.path()).status, Outcome::Exited(0));
    std::fs::write(dir.path().join("a.snap.new"), "pending").unwrap();
    let out = run_guard(dir.path());
    assert_eq!(out.status, Outcome::Exited(1));
    assert!(out.stdout.contains("a.snap.new"), "{}", out.stdout);
}

/// Run the pending-snapshot guard script in `cwd`.
fn run_guard(cwd: &Path) -> gob_exec::Output {
    let spec = Spec {
        program: Program::Tool {
            name: "sh".to_owned(),
        },
        args: vec!["-c".to_owned(), PENDING_SNAPSHOT_GUARD.to_owned()],
        cwd: Some(cwd.to_path_buf()),
        env: Vec::new(),
        timeout: QUERY_TIMEOUT,
        capture: true,
    };
    runner().run(&spec).unwrap()
}

// frob:tests crates/gob-dev/src/ci.rs::snapshots
#[test]
fn the_snapshot_guard_runs_before_nextest_on_linux_only() {
    let all = real();
    let names: Vec<_> = all.iter().map(|s| s.name).collect();
    let at = |n: &str| names.iter().position(|x| *x == n).unwrap();
    assert!(at("snapshots") < at("nextest"));
    let s = &all[at("snapshots")];
    assert!(s.linux_only && s.args[1] == PENDING_SNAPSHOT_GUARD);
}

// frob:tests crates/gob-dev/src/ci.rs::nextest_step_for
#[test]
fn nextest_runs_the_suite_once_through_insta_rejecting_unreferenced_snapshots() {
    let n = &nextest_step_for(false, true);
    let joined = n.args.join(" ");
    assert!(
        joined.starts_with("insta test --check --unreferenced reject"),
        "{joined}"
    );
    assert_eq!(n.needs, vec![CARGO_INSTA]);
    let want = ("INSTA_UPDATE".to_owned(), "no".to_owned());
    assert!(n.env.contains(&want));
}

#[test]
// frob:ticket 01M9GNTW4R4XCYB43BGVJ7TP32
fn cargo_insta_installs_at_the_pinned_version() {
    assert!(CARGO_INSTA.install_command().contains(CARGO_INSTA_VERSION));
}

#[test]
fn clippy_windows_declares_target_and_mingw() {
    let all = real();
    let s = all.iter().find(|s| s.name == "clippy-windows").unwrap();
    assert!(s.needs.contains(&Prerequisite::RustTarget(WINDOWS_TARGET)));
    assert!(s.needs.contains(&MINGW_GCC));
    assert_eq!(
        MINGW_GCC.install_command(),
        "sudo apt-get install -y gcc-mingw-w64-x86-64"
    );
}

/// A Windows-only compile break must be caught by the default `cargo dev ci` run: the step
/// is in the list, offloadable, Linux-only, and comes before the suite run.
#[test]
fn clippy_windows_is_in_the_default_run_before_nextest() {
    let all = real();
    let pos = |n: &str| all.iter().position(|s| s.name == n).unwrap();
    let s = &all[pos("clippy-windows")];
    assert!(s.offload && s.linux_only);
    assert!(s.args.iter().any(|a| a == "--all-targets"));
    assert!(pos("clippy-windows") < pos("nextest"));
}

/// Dotted-number comparison of `have` against an inclusive `[min, max]` range.
fn within(have: &str, min: &str, max: &str) -> bool {
    let v = |s: &str| -> Vec<u64> { s.split('.').map(|p| p.parse().unwrap()).collect() };
    v(min) <= v(have) && v(have) <= v(max)
}

// frob:tests crates/gob-dev/src/ci.rs::hygiene
#[test]
fn hygiene_steps_exist_pin_installs_inside_the_frob_toml_range_and_msrv_follows_manifest() {
    let all = real();
    let text = std::fs::read_to_string(repo_root().join("frob.toml")).unwrap();
    let toml: toml::Table = text.parse().unwrap();
    for (step, tool, need, version) in [
        ("deny", "cargo-deny", CARGO_DENY, CARGO_DENY_VERSION),
        ("shear", "cargo-shear", CARGO_SHEAR, CARGO_SHEAR_VERSION),
        ("typos", "typos", TYPOS, TYPOS_VERSION),
    ] {
        let s = all.iter().find(|s| s.name == step).unwrap();
        assert!(s.linux_only && s.needs == vec![need.clone()], "{step}");
        assert_eq!(s.args, pinned_array(&toml, tool, "args").unwrap());
        assert!(need.install_command().ends_with(version), "{step}");
        let entry = toml["check"]["tool"]
            .as_array()
            .unwrap()
            .iter()
            .find(|t| t["name"].as_str() == Some(tool))
            .unwrap();
        let (min, max) = (
            entry["min_version"].as_str().unwrap(),
            entry["max_version"].as_str().unwrap(),
        );
        assert!(
            within(version, min, max),
            "{step}: {version} not in {min}..{max}"
        );
    }
    // The typos stage emits JSON and names its parser, so findings become SPELL001.
    let typos = toml["check"]["tool"]
        .as_array()
        .unwrap()
        .iter()
        .find(|t| t["name"].as_str() == Some("typos"))
        .unwrap();
    assert_eq!(typos["parser"].as_str(), Some("typos-json"));
    assert_eq!(
        pinned_array(&toml, "typos", "args").unwrap(),
        ["--format", "json"]
    );
    // rust-version is the pinned toolchain's series, so the msrv step is dropped.
    assert!(all.iter().all(|s| s.name != "msrv"));
}

// frob:ticket 01M47QV3BRRZZSMJ5Q79N8G5S2
// frob:tests crates/gob-dev/src/ci.rs::fuzz_build
#[test]
fn fuzz_build_step_builds_then_runs_each_target_for_sixty_seconds_by_default() {
    let all = real();
    let s = all.iter().find(|s| s.name == "fuzz-build").unwrap();
    assert!(s.linux_only && s.needs == vec![CARGO_FUZZ]);
    assert!(CARGO_FUZZ.install_command().ends_with(CARGO_FUZZ_VERSION));
    let script = &s.args[1];
    assert!(script.contains("cargo +nightly fuzz build"));
    assert!(script.contains("cargo +nightly fuzz list"));
    assert!(script.contains("${FROB_FUZZ_SECONDS:-30}"));
    assert_eq!(all.last().unwrap().name, "fuzz-build");
}

// frob:ticket 01M47QV3BRRZZSMJ5Q79N8G5S2
#[test]
fn every_fuzz_target_the_ticket_names_has_a_source_and_a_bin_entry() {
    let manifest = std::fs::read_to_string(repo_root().join("fuzz/Cargo.toml")).unwrap();
    for target in ["grl", "grmb", "directives", "crunk_toml", "ledger"] {
        assert!(
            manifest.contains(&format!("name = \"{target}\"")),
            "{target}"
        );
        let src = repo_root()
            .join("fuzz/fuzz_targets")
            .join(format!("{target}.rs"));
        assert!(src.is_file(), "{target}");
    }
}

// frob:ticket 01M4CTE2T943ATA1PKVBN7DCP3
// frob:tests crates/gob-dev/src/ci.rs::msrv_is_the_toolchain
#[test]
fn msrv_is_dropped_only_when_rust_version_is_the_toolchain_series() {
    assert!(msrv_is_the_toolchain("1.98", "1.98.0"));
    assert!(msrv_is_the_toolchain("1.98.0", "1.98.0"));
    assert!(!msrv_is_the_toolchain("1.97", "1.98.0"));
    assert!(!msrv_is_the_toolchain("1.9", "1.98.0"));
}

fn repo_root() -> std::path::PathBuf {
    std::path::PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../..")
}

#[test]
fn pins_come_from_frob_toml() {
    let all = real();
    let z = all.iter().find(|s| s.name == "zizmor").unwrap();
    assert!(z.args[0].starts_with("zizmor@"));
    let a = all.iter().find(|s| s.name == "actionlint").unwrap();
    assert!(a.args.iter().any(|x| x.starts_with("actionlint-py==")));
}

/// A fake runner: logs one argv element per line to `log`, writes a report, exits `code`.
#[cfg(unix)]
fn fake_goway(dir: &Path, code: i32) -> (GowayRunner, std::path::PathBuf) {
    use std::os::unix::fs::PermissionsExt;
    let log = dir.join("argv.log");
    let bin = dir.join("goway");
    let script = format!(
        "#!/bin/sh\nrep=\nfor a in \"$@\"; do\n  [ \"$prev\" = --report ] && rep=\"$a\"\n  \
         printf '%s\\n' \"$a\" >> '{}'\n  prev=\"$a\"\ndone\n\
         printf '{{\"host\":\"fakehost\",\"os\":\"linux\",\"arch\":\"x86_64\",\
         \"exit_code\":{code},\"duration_secs\":1.5}}' > \"$rep\"\nexit {code}\n",
        gob_path::Shown::with_home(&log, None)
    );
    std::fs::write(&bin, script).unwrap();
    std::fs::set_permissions(&bin, std::fs::Permissions::from_mode(0o755)).unwrap();
    let runner = GowayRunner::with_retry(
        Program::Hook { path: bin },
        RemoteOs::Linux,
        2,
        Duration::ZERO,
    );
    (runner, log)
}

#[cfg(unix)]
fn step_named(name: &str) -> Step {
    real().into_iter().find(|s| s.name == name).unwrap()
}

// frob:tests crates/gob-dev/src/ci.rs::GowayRunner
#[cfg(unix)]
#[test]
fn remote_step_calls_goway_with_the_exact_argv_and_env_and_names_the_host() {
    let dir = tempfile::tempdir().unwrap();
    let (g, log) = fake_goway(dir.path(), 0);
    let docs = step_named("docs");
    let r = run_steps(dir.path(), &[docs], &g, false, true, &mut ignore);
    assert_eq!(r[0].status, StepStatus::Passed);
    let argv: Vec<String> = std::fs::read_to_string(&log)
        .unwrap()
        .lines()
        .map(str::to_owned)
        .collect();
    let pos = argv.iter().position(|a| a == "--").unwrap();
    assert_eq!(
        &argv[pos + 1..],
        ["cargo", "doc", "--no-deps", "--all-features"]
    );
    assert_eq!(&argv[..2], ["run", "--with-git"]);
    assert!(argv.windows(2).any(|w| w == ["--needs", "cores>=8"]));
    assert!(argv.windows(2).any(|w| w == ["--needs", "os=linux"]));
    assert!(
        argv.windows(2)
            .any(|w| w == ["-e", "RUSTDOCFLAGS=-D warnings"])
    );
    let (lines, ok) = summary(&r);
    assert!(ok);
    assert!(
        lines[0].contains("fakehost") && lines[0].contains("x86_64"),
        "{lines:?}"
    );
}

#[cfg(unix)]
#[test]
fn goway_exit_125_is_a_goway_failure_after_retries_not_a_test_failure() {
    let dir = tempfile::tempdir().unwrap();
    let (g, log) = fake_goway(dir.path(), GOWAY_FAILURE);
    let r = run_steps(
        dir.path(),
        &[step_named("nextest")],
        &g,
        false,
        true,
        &mut ignore,
    );
    assert!(
        matches!(r[0].status, StepStatus::GowayFailed(_)),
        "{:?}",
        r[0].status
    );
    let attempts = std::fs::read_to_string(&log)
        .unwrap()
        .lines()
        .filter(|l| *l == "--with-git")
        .count();
    assert_eq!(attempts, 3, "one try plus two retries");
    let (lines, ok) = summary(&r);
    assert!(!ok);
    assert!(
        lines[0].starts_with("GOWAY") && lines[0].contains("goway failed"),
        "{lines:?}"
    );
}

#[cfg(unix)]
#[test]
fn a_remote_command_failure_is_a_step_failure_naming_the_host() {
    let dir = tempfile::tempdir().unwrap();
    let (g, _) = fake_goway(dir.path(), 1);
    // The fake runner fails every probe too; this test is about the command, not prerequisites.
    let mut nextest = step_named("nextest");
    nextest.needs.clear();
    let r = run_steps(dir.path(), &[nextest], &g, false, true, &mut ignore);
    let StepStatus::Failed(why) = &r[0].status else {
        panic!("{:?}", r[0].status)
    };
    assert!(why.contains("exit 1") && why.contains("fakehost"), "{why}");
}

#[cfg(unix)]
#[test]
fn steps_not_marked_offload_stay_local() {
    let dir = tempfile::tempdir().unwrap();
    let (g, log) = fake_goway(dir.path(), 0);
    let local = Step {
        name: "local-true",
        program: Program::Tool {
            name: "true".to_owned(),
        },
        args: Vec::new(),
        env: Vec::new(),
        linux_only: false,
        needs: Vec::new(),
        offload: false,
        uv_tools_on_path: false,
    };
    let r = run_steps(dir.path(), &[local], &g, false, true, &mut ignore);
    assert_eq!(r[0].status, StepStatus::Passed);
    assert!(r[0].remote.is_none());
    assert!(!log.exists());
}

#[cfg(unix)]
#[test]
fn remote_prerequisites_are_probed_on_the_host_and_the_step_is_pinned_to_it() {
    let dir = tempfile::tempdir().unwrap();
    let (g, log) = fake_goway(dir.path(), 0);
    // The fake prints no installed targets, so the probe reports the target missing.
    let r = run_steps(
        dir.path(),
        &[step_named("clippy-windows")],
        &g,
        false,
        true,
        &mut ignore,
    );
    assert!(
        matches!(&r[0].status, StepStatus::HostPrerequisite(w)
            if w.contains("fakehost") && w.contains("rustup target add")),
        "{:?}",
        r[0].status
    );
    let text = std::fs::read_to_string(&log).unwrap();
    assert!(text.lines().any(|l| l == "rustup"), "{text}");
}

// frob:ticket 01M4527J4M910ZZBJZXMDZJQZQ
#[cfg(unix)]
#[test]
fn check_step_builds_the_workspace_siblings_before_running_frob() {
    let step = step_named("check");
    let script = step.args.last().expect("script");
    for p in SIBLING_PACKAGES {
        assert!(script.contains(&format!("-p {p}")), "{script}");
    }
    assert!(
        script.find("cargo build") < script.find("cargo run"),
        "{script}"
    );
}

// frob:ticket 01M4HT2BSXCN48AG9Z18GC1GYM
#[cfg(unix)]
#[test]
fn check_step_skips_tool_stages_the_dedicated_steps_already_ran() {
    let step = step_named("check");
    let script = step.args.last().expect("script");
    assert!(script.contains("-- check --skip-tools"), "{script}");
}

// frob:ticket 01M5C2Q5V7NRJTW8Y3DX625YAT
// frob:ticket 01M966C39EQK3P0CTNNNRMQ2EN
// frob:tests crates/gob-dev/src/ci.rs::sibling_check
#[cfg(unix)]
#[test]
fn check_step_passes_trust_from_and_no_other_trust_flag() {
    let step = step_named("check");
    let script = step.args.last().expect("script");
    assert!(script.ends_with("--trust-from \"$base\""), "{script}");
    assert!(script.starts_with(TRUST_BASE_SELECT), "{script}");
    assert_eq!(script.matches("--trust").count(), 1, "{script}");
}

/// A repo with `main` at c2 (parent c1), `origin/main` at c2, and `feature` = c1 + f1.
#[cfg(unix)]
struct TrustFixture {
    dir: tempfile::TempDir,
    c1: String,
    c2: String,
}

#[cfg(unix)]
impl TrustFixture {
    /// Runs `tool args` in the fixture repo through `gob-exec`; returns trimmed stdout.
    fn run(&self, tool: &str, args: Vec<String>, env: &[(&str, &str)]) -> String {
        let mut env: Vec<(String, String)> = env
            .iter()
            .map(|(k, v)| ((*k).to_owned(), (*v).to_owned()))
            .collect();
        for (k, v) in [
            ("GIT_AUTHOR_NAME", "t"),
            ("GIT_AUTHOR_EMAIL", "t@e"),
            ("GIT_COMMITTER_NAME", "t"),
            ("GIT_COMMITTER_EMAIL", "t@e"),
        ] {
            env.push((k.to_owned(), v.to_owned()));
        }
        let spec = Spec {
            program: Program::Tool {
                name: tool.to_owned(),
            },
            args,
            cwd: Some(self.dir.path().to_path_buf()),
            env,
            timeout: QUERY_TIMEOUT,
            capture: true,
        };
        let out = runner().run(&spec).expect("spawn");
        assert_eq!(out.status, Outcome::Exited(0), "{tool}: {out:?}");
        out.stdout.trim().to_owned()
    }

    fn git(&self, args: &[&str]) -> String {
        self.run("git", strings(args), &[])
    }

    fn new() -> Self {
        let mut f = Self {
            dir: tempfile::tempdir().expect("tempdir"),
            c1: String::new(),
            c2: String::new(),
        };
        f.git(&["init", "-q", "-b", "main"]);
        f.git(&["commit", "-q", "--allow-empty", "-m", "c1"]);
        f.c1 = f.git(&["rev-parse", "HEAD"]);
        f.git(&["commit", "-q", "--allow-empty", "-m", "c2"]);
        f.c2 = f.git(&["rev-parse", "HEAD"]);
        f.git(&["checkout", "-q", "-b", "feature", &f.c1.clone()]);
        f.git(&["commit", "-q", "--allow-empty", "-m", "f1"]);
        f.git(&["update-ref", "refs/remotes/origin/main", &f.c2.clone()]);
        f
    }

    /// The sha the selection fragment picks with `checkout` checked out, `before` in
    /// `FROB_CI_BEFORE` and `event` as `GITHUB_EVENT_PATH` (both set, possibly empty, so the
    /// ambient CI environment never leaks in).
    fn base_with(&self, checkout: &str, before: Option<&str>, event: Option<&Path>) -> String {
        self.git(&["checkout", "-q", "--detach", checkout]);
        let event = event.map_or(String::new(), |p| {
            gob_path::Shown::with_home(p, None).to_string()
        });
        let script = format!("{TRUST_BASE_SELECT}\ngit rev-parse \"$base\"");
        self.run(
            "sh",
            vec!["-c".to_owned(), script],
            &[
                (CI_BEFORE_ENV, before.unwrap_or("")),
                ("GITHUB_EVENT_PATH", &event),
            ],
        )
    }

    fn base(&self, checkout: &str, before: Option<&str>) -> String {
        self.base_with(checkout, before, None)
    }
}

// frob:ticket 01M966C39EQK3P0CTNNNRMQ2EN
// frob:tests crates/gob-dev/src/ci.rs::sibling_check
#[cfg(unix)]
#[test]
fn trust_base_stays_origin_main_for_a_pr_or_branch_push() {
    let f = TrustFixture::new();
    // The PR path is never weakened: a head outside main ignores any before sha.
    for before in [None, Some(f.c1.as_str()), Some(f.c2.as_str())] {
        assert_eq!(f.base("feature", before), f.c2, "{before:?}");
    }
}

// frob:ticket 01M966C39EQK3P0CTNNNRMQ2EN
// frob:tests crates/gob-dev/src/ci.rs::sibling_check
#[cfg(unix)]
#[test]
fn trust_base_for_a_main_push_is_the_previous_tip() {
    let f = TrustFixture::new();
    assert_eq!(f.base("main", Some(&f.c1)), f.c1);
}

// frob:ticket 01M966C39EQK3P0CTNNNRMQ2EN
// frob:tests crates/gob-dev/src/ci.rs::sibling_check
#[cfg(unix)]
#[test]
fn trust_base_for_a_main_push_reads_before_from_the_github_event_file() {
    let f = TrustFixture::new();
    let event = f.dir.path().join("event.json");
    std::fs::write(
        &event,
        format!("{{\n  \"before\": \"{}\",\n  \"after\": \"x\"\n}}\n", f.c1),
    )
    .unwrap();
    assert_eq!(f.base_with("main", None, Some(&event)), f.c1);
}

// frob:ticket 01M966C39EQK3P0CTNNNRMQ2EN
// frob:tests crates/gob-dev/src/ci.rs::sibling_check
#[cfg(unix)]
#[test]
fn trust_base_for_a_main_push_without_a_usable_before_is_the_first_parent() {
    let f = TrustFixture::new();
    let zero = "0".repeat(40);
    let missing = "a".repeat(40);
    for before in [
        None,
        Some(""),
        Some(zero.as_str()),
        Some("--bad"),
        Some(missing.as_str()),
    ] {
        assert_eq!(f.base("main", before), f.c1, "{before:?}");
    }
}

// frob:ticket 01M96B986ZXAX0252SW8HFPHB0
// frob:tests crates/gob-dev/src/ci.rs::sibling_check
#[cfg(unix)]
#[test]
fn trust_base_for_a_main_push_ignores_a_before_that_is_not_an_ancestor_of_head() {
    let f = TrustFixture::new();
    // f1 exists locally but lives on `feature`, never in main's history.
    let f1 = f.git(&["rev-parse", "feature"]);
    assert_eq!(f.base("main", Some(&f1)), f.c1);
}

#[test]
fn only_heavy_steps_are_offloadable() {
    let off: Vec<_> = real()
        .iter()
        .filter(|s| s.offload)
        .map(|s| s.name)
        .collect();
    assert_eq!(
        off,
        [
            "clippy",
            "clippy-windows",
            "docs",
            "nextest",
            "doctor",
            "ticket-doctor",
            "check"
        ]
    );
}

#[test]
fn goway_binary_path_or_bare_name() {
    let by_path = GowayRunner::new("/opt/goway", RemoteOs::Linux);
    assert!(matches!(by_path.goway, Program::Hook { .. }));
    let by_name = GowayRunner::new("goway", RemoteOs::Linux);
    assert!(matches!(by_name.goway, Program::Tool { .. }));
}
