#![allow(
    clippy::disallowed_methods,
    reason = "tests read the log a fake tool wrote to a temp dir"
)]

/// Trusts exactly the digests it was given.
#[cfg(unix)]
#[derive(Debug)]
struct Digests(Vec<String>);

#[cfg(unix)]
impl ToolTrust for Digests {
    fn is_trusted(&self, _stage: &ToolStage, pack: &ProcessPack) -> bool {
        self.0.contains(&pack.digest)
    }
    fn trust_command(&self, _stage: &ToolStage, pack: &ProcessPack) -> String {
        format!("run `frob pack trust --tool {}`", pack.name)
    }
}

#[cfg(unix)]
fn script(dir: &Path, name: &str, body: &str) {
    use std::os::unix::fs::PermissionsExt;
    std::fs::create_dir_all(dir).expect("mkdir");
    let p = dir.join(name);
    std::fs::write(&p, body).expect("write");
    std::fs::set_permissions(&p, std::fs::Permissions::from_mode(0o755)).expect("chmod");
}

#[cfg(unix)]
fn named_stage(command: &str) -> ToolStage {
    let mut stage = sh_stage("t", ToolParser::None, "true", "true");
    stage.command = command.to_owned();
    stage.args = Vec::new();
    stage
}

// frob:tests crates/gob-check/src/tools.rs::vet_on
#[cfg(unix)]
#[test]
fn a_program_resolving_inside_the_work_tree_is_refused() {
    let root = tempfile::tempdir().expect("root");
    script(&root.path().join("bin"), "tool", "#!/bin/sh\n");
    let stage = named_stage("tool");
    let trust = Digests(Vec::new());
    let search = root.path().join("bin");
    let Err(StageResult::Untrusted(msg)) = vet_on(
        root.path(),
        &stage,
        &stage,
        Some(&trust),
        search.as_os_str(),
    ) else {
        panic!("expected a refusal");
    };
    assert!(msg.contains("inside the work tree"), "{msg}");
}

// frob:tests crates/gob-check/src/tools.rs::vet_on
// frob:tests crates/gob-check/src/tools.rs::stage_findings
#[cfg(unix)]
#[test]
fn an_untrusted_stage_is_unresolved_with_the_trust_command_and_a_changed_digest_drops_trust() {
    let root = tempfile::tempdir().expect("root");
    let out = tempfile::tempdir().expect("out");
    script(out.path(), "tool", "#!/bin/sh\n");
    let stage = named_stage("tool");
    let untrusted = Digests(Vec::new());
    let Err(result) = vet_on(
        root.path(),
        &stage,
        &stage,
        Some(&untrusted),
        out.path().as_os_str(),
    ) else {
        panic!("untrusted must not run");
    };
    let id: RuleId = Tool001.meta().rule_id().expect("id");
    let mut files = FileInterner::default();
    let found = stage_findings(root.path(), &id, &stage, result, &mut files);
    let f = &found.findings[0].finding;
    assert_eq!(f.severity, Severity::Unresolved);
    assert!(f.message.contains("untrusted"), "{}", f.message);
    assert!(
        f.message.contains("frob pack trust --tool tool"),
        "{}",
        f.message
    );

    // Trust the current digest, then change the binary: trust is gone.
    let pack = resolve_pack("tool", root.path(), out.path().as_os_str()).expect("pack");
    let trusted = Digests(vec![pack.digest.clone()]);
    assert!(matches!(
        vet_on(
            root.path(),
            &stage,
            &stage,
            Some(&trusted),
            out.path().as_os_str()
        ),
        Ok(Some(_))
    ));
    script(out.path(), "tool", "#!/bin/sh\necho swapped\n");
    assert!(matches!(
        vet_on(
            root.path(),
            &stage,
            &stage,
            Some(&trusted),
            out.path().as_os_str()
        ),
        Err(StageResult::Untrusted(_))
    ));
}
use super::*;

// frob:tests crates/gob-check/src/tools.rs::normalize
// frob:ticket 01M3ZX7VJE22Y68R184Y9WQC2N
#[test]
fn a_file_placeholder_renders_tracked_paths_and_refuses_others() {
    if !gob_exec::require_sh("a_file_placeholder_renders_tracked_paths_and_refuses_others") {
        return;
    }
    let mut stage = sh_stage("t", ToolParser::None, "", "");
    stage.args = vec!["--".to_owned(), FILE_TOKEN.to_owned()];
    let tracked: std::collections::BTreeSet<String> = ["a.rs".to_owned()].into();
    let ok = expand_file(&stage, "a.rs", &tracked).expect("tracked");
    assert_eq!(ok.args, ["--", "./a.rs"]);
    let err = expand_file(&stage, "../etc/passwd", &tracked).expect_err("outside");
    assert!(
        err.contains("`t`") && err.contains("not a tracked path"),
        "{err}"
    );
}

// frob:ticket 01M3ZX7VJE22Y68R184Y9WQC2N
// frob:tests crates/gob-check/src/tools.rs::expand_files
#[test]
fn a_file_stage_fans_out_to_one_stage_per_matching_scoped_file() {
    let mut stage = sh_stage("fmt", ToolParser::None, "", "");
    stage.command = "fmt".to_owned();
    stage.args = vec!["--check".to_owned(), FILE_TOKEN.to_owned()];
    stage.inputs = vec!["**/*.c".to_owned()];
    let tracked: std::collections::BTreeSet<String> =
        ["a.c", "b.c", "c.rs"].map(str::to_owned).into();
    let all = expand_files(vec![Planned::plain(stage.clone())], None, &tracked);
    let args: Vec<_> = all.iter().map(|p| p.stage.args[1].clone()).collect();
    assert_eq!(args, ["./a.c", "./b.c"]);
    let scope: std::collections::BTreeSet<String> = ["b.c", "c.rs"].map(str::to_owned).into();
    let one = expand_files(vec![Planned::plain(stage.clone())], Some(&scope), &tracked);
    assert_eq!(one.len(), 1);
    assert_eq!(one[0].stage.args[1], "./b.c");
    let none: std::collections::BTreeSet<String> = ["c.rs".to_owned()].into();
    assert!(expand_files(vec![Planned::plain(stage.clone())], Some(&none), &tracked).is_empty());
    stage.args = vec!["x".to_owned()];
    assert_eq!(
        expand_files(vec![Planned::plain(stage)], None, &tracked).len(),
        1
    );
}

// frob:ticket 01M3ZX7VJE22Y68R184Y9WQC2N
#[test]
fn shell_strings_and_missing_templates_are_cfg_errors_naming_the_stage() {
    let dir = tempfile::tempdir().expect("tmp");
    let load = |toml: &str| {
        std::fs::write(dir.path().join("frob.toml"), toml).expect("write");
        crate::config::CheckTable::load(dir.path(), "frob")
    };
    for toml in [
        "[[check.tool]]\nname = \"s1\"\ncommand = \"cargo fmt && ls\"\nargs = []\n",
        "[[check.tool]]\nname = \"s1\"\ncommand = \"cargo\"\n",
    ] {
        let e = load(toml).expect_err("refused").to_string();
        assert!(e.contains("stage `s1`"), "{e}");
    }
    assert!(load("[[check.tool]]\nname = \"ok\"\ncommand = \"cargo\"\nargs = []\n").is_ok());
}

#[test]
fn printed_paths_become_repo_relative() {
    let root = Path::new("/r/repo");
    assert_eq!(normalize(root, "./.github/a.yml"), ".github/a.yml");
    assert_eq!(normalize(root, "/r/repo/.github/a.yml"), ".github/a.yml");
    assert_eq!(normalize(root, ".github\\a.yml"), ".github/a.yml");
}

fn sh_stage(name: &str, parser: ToolParser, script: &str, probe: &str) -> ToolStage {
    ToolStage {
        name: name.to_owned(),
        def: None,
        command: "sh".to_owned(),
        args: vec!["-c".to_owned(), script.to_owned()],
        timeout_secs: 30,
        fail_on_nonzero: true,
        parser,
        labels: Vec::new(),
        id_map: std::collections::BTreeMap::new(),
        min_version: Some("1.7.0".to_owned()),
        max_version: Some("1.7.99".to_owned()),
        version_args: Some(vec!["-c".to_owned(), probe.to_owned()]),
        optional: false,
        inputs: Vec::new(),
        tier: crate::ToolTier::Ticket,
        unscoped_packages: vec!["--workspace".to_owned()],
        requires: Vec::new(),
    }
}

fn exited_with(code: i32, stdout: &str, stderr: &str) -> Output {
    Output {
        status: Outcome::Exited(code),
        stdout: stdout.to_owned(),
        stdout_raw: stdout.to_owned(),
        stderr: stderr.to_owned(),
        started: std::time::Instant::now(),
        duration: std::time::Duration::ZERO,
        stdout_truncated: false,
    }
}

// frob:ticket 01M97H3TN15TBGJPPDZH3C327C
// frob:tests crates/gob-check/src/tools.rs::abnormal
#[test]
fn a_silent_nonzero_exit_says_so_and_names_the_command_to_run() {
    let stage = sh_stage("cov", ToolParser::None, "exit 4", "true");
    let msg = abnormal(&exited_with(4, "", ""), &stage).expect("a nonzero exit is abnormal");
    assert!(msg.starts_with("exited 4: it printed nothing"), "{msg}");
    assert!(msg.contains("`sh -c exit 4`"), "{msg}");
}

// frob:ticket 01M97H3TN15TBGJPPDZH3C327C
// frob:tests crates/gob-check/src/tools.rs::abnormal
#[test]
fn a_noisy_nonzero_exit_keeps_the_output_tail() {
    let stage = sh_stage("cov", ToolParser::None, "exit 4", "true");
    let msg = abnormal(&exited_with(4, "", "boom"), &stage).expect("abnormal");
    assert_eq!(msg, "exited 4: boom");
}

fn run_one(stage: &ToolStage) -> Vec<Finding> {
    run_full(stage, Path::new("."))
        .findings
        .into_iter()
        .map(|t| t.finding)
        .collect()
}

fn run_full(stage: &ToolStage, root: &Path) -> ToolOutput {
    let mut timing = Timing::default();
    let mut files = FileInterner::default();
    start_tools(
        root,
        &[Planned::plain(stage.clone())],
        None,
        None,
        &[],
        false,
    )
    .expect("one stage")
    .finish(&mut timing, &mut files)
}

/// Asserts a tool run found nothing.
fn assert_clean(found: &ToolOutput) {
    assert!(found.findings.is_empty(), "{found:?}");
}

/// Runs the stages to completion, asserting no findings, and returns the timing and wall clock.
fn run_clean_timed(stages: &[Planned]) -> (Timing, Duration) {
    let mut timing = Timing::default();
    let mut files = FileInterner::default();
    let started = Instant::now();
    let running = start_tools(Path::new("."), stages, None, None, &[], false).expect("stages");
    assert_clean(&running.finish(&mut timing, &mut files));
    (timing, started.elapsed())
}

// frob:ticket 01M4D6NEQYAZEFFX3P0S2EJV2N
// frob:tests crates/gob-check/src/tools.rs::start_tools
#[test]
fn independent_stages_overlap_and_keep_their_order_and_timing() {
    if !gob_exec::require_sh("independent_stages_overlap_and_keep_their_order_and_timing") {
        return;
    }
    let slow = |name: &str| sh_stage(name, ToolParser::None, "sleep 1", "true");
    let stages = [slow("a"), slow("b"), slow("c")];
    let stages = stages.map(Planned::plain);
    let (timing, wall) = run_clean_timed(&stages);
    assert!(wall < Duration::from_millis(2500), "ran serially: {wall:?}");
    let names: Vec<_> = timing.stages.iter().map(|t| t.name.as_str()).collect();
    assert_eq!(names, ["tool:a", "tool:b", "tool:c"]);
    assert!(timing.tools_ms() >= 3000, "each stage reports its own time");
}

// frob:ticket 01M4GRW6NH23YPTSAQERDRSZC5
// frob:tests crates/gob-check/src/tools.rs::applicable_stages
#[test]
fn a_stage_is_skipped_only_when_it_declares_inputs_the_scope_misses() {
    if !gob_exec::require_sh("a_stage_is_skipped_only_when_it_declares_inputs_the_scope_misses") {
        return;
    }
    let mut stage = sh_stage("gen", ToolParser::None, "true", "true");
    let scope: std::collections::BTreeSet<String> = ["docs/a.md".to_owned()].into_iter().collect();
    assert_eq!(
        applicable_stages(std::slice::from_ref(&stage), Some(&scope), None, &[]).len(),
        1
    );
    stage.inputs = vec!["crates/**/*.rs".to_owned()];
    assert!(applicable_stages(std::slice::from_ref(&stage), Some(&scope), None, &[]).is_empty());
    assert_eq!(
        applicable_stages(std::slice::from_ref(&stage), None, None, &[]).len(),
        1
    );
    let hit: std::collections::BTreeSet<String> =
        ["crates/x/src/lib.rs".to_owned()].into_iter().collect();
    assert_eq!(
        applicable_stages(std::slice::from_ref(&stage), Some(&hit), None, &[]).len(),
        1
    );
    stage.inputs = vec!["[".to_owned()];
    assert_eq!(
        applicable_stages(std::slice::from_ref(&stage), Some(&scope), None, &[]).len(),
        1
    );
}

// frob:ticket 01M4HKDJDC1ZMQRHY83TFM9EYJ
// frob:tests crates/gob-check/src/tools.rs::untouched
#[test]
fn frob_toml_is_an_implicit_input_of_every_stage() {
    if !gob_exec::require_sh("frob_toml_is_an_implicit_input_of_every_stage") {
        return;
    }
    let mut stage = sh_stage("gen", ToolParser::None, "true", "true");
    stage.inputs = vec!["crates/**/*.rs".to_owned()];
    let scope: std::collections::BTreeSet<String> = ["frob.toml".to_owned()].into_iter().collect();
    assert_eq!(
        applicable_stages(std::slice::from_ref(&stage), Some(&scope), None, &[]).len(),
        1
    );
}

// frob:ticket 01M4HADVZ8JGBB406JJAJGEC9Q
// frob:tests crates/gob-check/src/tools.rs::expand_packages
#[test]
fn the_packages_token_expands_to_the_affected_set_or_the_unscoped_default() {
    if !gob_exec::require_sh(
        "the_packages_token_expands_to_the_affected_set_or_the_unscoped_default",
    ) {
        return;
    }
    let mut stage = sh_stage("clippy", ToolParser::None, "true", "true");
    stage.args = vec![
        "clippy".to_owned(),
        PACKAGES_TOKEN.to_owned(),
        "--all-targets".to_owned(),
    ];
    let set = Affected::Packages(vec!["a".to_owned(), "b".to_owned()]);
    let scoped = expand_packages(&stage, Some(&set)).expect("runs");
    assert_eq!(
        scoped.args,
        ["clippy", "-p", "a", "-p", "b", "--all-targets"]
    );
    let all = expand_packages(&stage, Some(&Affected::Everything)).expect("runs");
    assert_eq!(all.args, ["clippy", "--workspace", "--all-targets"]);
    assert_eq!(expand_packages(&stage, None).expect("runs").args, all.args);
    assert!(expand_packages(&stage, Some(&Affected::Packages(Vec::new()))).is_none());
    let plain = sh_stage("gen", ToolParser::None, "true", "true");
    assert_eq!(expand_packages(&plain, Some(&set)), Some(plain.clone()));
}

// frob:ticket 01M4D6NEQYAZEFFX3P0S2EJV2N
// frob:tests crates/gob-check/src/tools.rs::group_key
#[test]
fn cargo_stages_share_one_group_and_others_get_their_own() {
    if !gob_exec::require_sh("cargo_stages_share_one_group_and_others_get_their_own") {
        return;
    }
    let mut cargo = sh_stage("c", ToolParser::None, "true", "true");
    cargo.command = "cargo".to_owned();
    let other = sh_stage("o", ToolParser::None, "true", "true");
    assert_eq!(group_key(&cargo, 0), group_key(&cargo, 5));
    let mut wrapped = cargo.clone();
    wrapped.command = "env".to_owned();
    wrapped.args = vec!["RUSTDOCFLAGS=-D warnings".to_owned(), "cargo".to_owned()];
    assert_eq!(group_key(&wrapped, 3), group_key(&cargo, 0));
    assert_ne!(group_key(&other, 1), group_key(&other, 2));
    assert_ne!(group_key(&cargo, 0), group_key(&other, 0));
}

fn assert_tool_failed(found: &[Finding], needles: &[&str]) {
    assert_eq!(found.len(), 1, "{found:?}");
    let f = &found[0];
    assert_eq!(f.severity, Severity::Unresolved);
    assert_eq!(
        f.required,
        Some(RequiredReason::ToolFailed {
            stage: "lint".to_owned()
        })
    );
    for needle in needles {
        assert!(f.message.contains(needle), "{needle} not in {}", f.message);
    }
}

fn fake_output(code: i32, stdout: &str, stderr: &str) -> Output {
    Output {
        status: Outcome::Exited(code),
        stdout: stdout.to_owned(),
        stdout_raw: stdout.to_owned(),
        stderr: stderr.to_owned(),
        started: Instant::now(),
        duration: Duration::ZERO,
        stdout_truncated: false,
    }
}

const STALE_ERR: &str = "error[E0432]: unresolved import `x::failure_cause`\nerror: could not compile `gob-check` (lib) due to 1 previous error";

// frob:ticket 01M4M27EJ698NR069HHC939TGD
// frob:tests crates/gob-check/src/tools.rs::retry_stale
#[test]
fn a_stale_signature_is_cleaned_and_rerun_once_and_a_passing_rerun_is_clear() {
    let (out, verdict, cleaned, reruns) = stale_run(0, "");
    assert_eq!(verdict, Stale::Clear);
    assert_eq!(out.expect("ran").status, Outcome::Exited(0));
    assert_eq!(cleaned, vec!["gob-check".to_owned()]);
    assert_eq!(reruns, 1);
}

/// Run `retry_stale` on a stale first output whose rerun exits `code` with stderr `stderr`; returns the result, the verdict, the cleaned crates and the rerun count.
fn stale_run(code: i32, stderr: &str) -> (Result<Output, ExecError>, Stale, Vec<String>, u32) {
    let mut cleaned = Vec::new();
    let mut reruns = 0;
    let (out, verdict) = retry_stale(
        "clippy",
        fake_output(101, "", STALE_ERR),
        |c| cleaned.extend(c.iter().cloned()),
        || {
            reruns += 1;
            Ok(fake_output(code, "", stderr))
        },
    );
    (out, verdict, cleaned, reruns)
}

// frob:ticket 01M4M27EJ698NR069HHC939TGD
// frob:tests crates/gob-check/src/tools.rs::retry_stale
#[test]
fn a_persisting_stale_signature_reruns_exactly_once_and_names_the_clean_command() {
    let (_, verdict, _, reruns) = stale_run(101, STALE_ERR);
    assert_eq!(reruns, 1);
    let Stale::Persists(crates) = verdict else {
        panic!("expected Persists");
    };
    assert!(stale_hint(&crates).contains("cargo clean -p gob-check"));
    let hinted = hinted(StageResult::Failed("boom".to_owned()), &stale_hint(&crates));
    assert!(matches!(hinted, StageResult::Failed(m) if m.contains("shared by several worktrees")));
}

// frob:ticket 01M4M27EJ698NR069HHC939TGD
// frob:tests crates/gob-check/src/tools.rs::retry_stale
#[test]
fn unrelated_failures_and_successes_are_not_rerun() {
    for out in [
        fake_output(0, "", STALE_ERR),
        fake_output(101, "", "error[E0308]: mismatched types"),
    ] {
        let (_, verdict) =
            retry_stale("clippy", out, |_| panic!("no clean"), || panic!("no rerun"));
        assert_eq!(verdict, Stale::Clear);
    }
}

// frob:ticket 01M4M27EJ698NR069HHC939TGD
// frob:tests crates/gob-check/src/tools.rs::clean_args
#[test]
fn clean_args_keep_an_env_wrapper_and_skip_non_cargo_stages() {
    let mut stage = sh_stage("lint", ToolParser::None, "true", VERSION_OK);
    assert_eq!(clean_args(&stage, "k"), None);
    stage.command = "cargo".to_owned();
    assert_eq!(
        clean_args(&stage, "k").expect("cargo"),
        ["clean", "-p", "k"]
    );
    stage.command = "env".to_owned();
    stage.args = vec![
        "RUSTDOCFLAGS=x".to_owned(),
        "cargo".to_owned(),
        "doc".to_owned(),
    ];
    assert_eq!(
        clean_args(&stage, "k").expect("env"),
        ["RUSTDOCFLAGS=x", "cargo", "clean", "-p", "k"]
    );
}

const VERSION_OK: &str = "echo actionlint 1.7.12";

// frob:ticket 01M4M27E8E0DK7XAQ2D7T0Q8TR
// frob:tests crates/gob-check/src/tools.rs::execute
#[test]
fn a_spawn_io_failure_is_a_required_tool_failed_even_when_not_gating() {
    if !gob_exec::require_sh("a_spawn_io_failure_is_a_required_tool_failed_even_when_not_gating") {
        return;
    }
    {
        let mut stage = sh_stage("lint", ToolParser::None, "true", VERSION_OK);
        stage.fail_on_nonzero = false;
        let runner = Runner::new(Limits::default()).allow_tools(["sh".to_owned()]);
        // A working directory that does not exist makes the OS refuse the spawn.
        let result = execute(
            &runner,
            Path::new("/frob-no-such-dir/x"),
            &stage,
            None,
            &Prereqs::new(&[]),
            false,
        );
        let mut files = FileInterner::default();
        let id: RuleId = Tool001.meta().rule_id().expect("id");
        let found = stage_findings(Path::new("."), &id, &stage, result, &mut files);
        assert_tool_failed(
            &found
                .findings
                .iter()
                .map(|t| t.finding.clone())
                .collect::<Vec<_>>(),
            &["could not run", "failed to spawn"],
        );
    }
}

// frob:ticket 01M4D94J5J2TZEXTB8GH36992B
// frob:tests crates/gob-check/src/tools.rs::start_tools
#[test]
fn formatter_check_output_yields_one_fmt001_per_file() {
    if !gob_exec::require_sh("formatter_check_output_yields_one_fmt001_per_file") {
        return;
    }
    let script = "echo 'Diff in src/lib.rs:3:'; echo 'Diff in src/lib.rs:9:'; \
        echo 'Would reformat: app/main.py'; echo 'Would reformat: app/main.py'; \
        echo '[warn] web/index.ts' >&2; echo '[warn] Code style issues found in the above file.' >&2; \
        echo 'Game/Player.cs(4,1): error WHITESPACE: Fix whitespace formatting.'; exit 1";
    let stage = sh_stage("fmt", ToolParser::FormatterList, script, VERSION_OK);
    let found = run_one(&stage);
    assert!(
        found.iter().all(|f| f.rule.as_str() == "FMT001"),
        "{found:?}"
    );
    assert_eq!(found.len(), 4, "{found:?}");
}

/// Script printing a cargo-semver-checks report for one removed function; `$1` is the change kind.
const SEMVER_REPORT: &str = "echo '     Checking foo v1.2.0 -> v1.2.1 (CHANGE)' >&2; \
    echo '--- failure function_missing: pub fn removed or renamed ---' >&2; \
    echo 'Failed in:' >&2; \
    echo '  function foo::bar, previously in file src/lib.rs:12' >&2; exit 1";

// frob:ticket 01M4D94PD6M68GJ6MEDBVDP7MK
// frob:tests crates/gob-check/src/tools.rs::start_tools
#[test]
fn removed_public_function_without_a_version_bump_is_a_version001_error() {
    if !gob_exec::require_sh("removed_public_function_without_a_version_bump") {
        return;
    }
    let script = SEMVER_REPORT.replace("CHANGE", "no change");
    let stage = sh_stage("semver", ToolParser::SemverChecksText, &script, VERSION_OK);
    let found = run_one(&stage);
    assert_eq!(found.len(), 1, "{found:?}");
    assert_eq!(found[0].rule.as_str(), "VERSION001");
    assert_eq!(found[0].severity, Severity::Error);
    assert!(found[0].message.contains("foo::bar"), "{found:?}");
}

// frob:ticket 01M4D94PD6M68GJ6MEDBVDP7MK
// frob:tests crates/gob-check/src/tools.rs::start_tools
#[test]
fn a_major_version_bump_yields_no_version001_finding() {
    if !gob_exec::require_sh("a_major_version_bump_yields_no_version001_finding") {
        return;
    }
    let script = SEMVER_REPORT.replace("v1.2.1 (CHANGE)", "v2.0.0 (breaking change)");
    let stage = sh_stage("semver", ToolParser::SemverChecksText, &script, VERSION_OK);
    assert!(run_one(&stage).is_empty());
}

// frob:ticket 01M5HYTAKXCZB6B2MAEM8X2G5Y
// frob:tests crates/gob-check/src/tools.rs::start_tools
#[test]
fn api_extractor_report_drift_is_a_version001_error() {
    if !gob_exec::require_sh("api_extractor_report_drift_is_a_version001_error") {
        return;
    }
    let script = "echo 'Error: You have changed the public API signature for this project. Please copy the file \"temp/foo.api.md\" to \"etc/foo.api.md\", or perform a local build.'; exit 1";
    let stage = sh_stage("api", ToolParser::ApiExtractorText, script, VERSION_OK);
    let found = run_one(&stage);
    assert_eq!(found.len(), 1, "{found:?}");
    assert_eq!(found[0].rule.as_str(), "VERSION001");
    assert_eq!(found[0].severity, Severity::Error);
}

// frob:ticket 01M5HYTAKXCZB6B2MAEM8X2G5Y
// frob:tests crates/gob-check/src/tools.rs::start_tools
#[test]
fn a_missing_api_extractor_is_unresolved() {
    if !gob_exec::require_sh("a_missing_api_extractor_is_unresolved") {
        return;
    }
    let mut stage = sh_stage("lint", ToolParser::ApiExtractorText, "true", VERSION_OK);
    stage.command = "frob-no-such-api-extractor".to_owned();
    assert_tool_failed(
        &run_one(&stage),
        &["`lint`", "frob-no-such-api-extractor", "not found"],
    );
}

// frob:tests crates/gob-check/src/tools.rs::start_tools
#[test]
fn a_missing_binary_is_a_required_tool_failed() {
    if !gob_exec::require_sh("a_missing_binary_is_a_required_tool_failed") {
        return;
    }
    let mut stage = sh_stage("lint", ToolParser::ActionlintJson, "true", VERSION_OK);
    stage.command = "frob-no-such-binary".to_owned();
    assert_tool_failed(
        &run_one(&stage),
        &["`lint`", "frob-no-such-binary", "not found", "remedy:"],
    );
}

// frob:ticket 01M9GMGW508PK9ZTA75PP5ST4S
// frob:tests crates/gob-check/src/tools.rs::missing_remedy
#[test]
fn a_missing_uvx_names_how_to_install_or_demote_the_stage() {
    let mut stage = sh_stage("ruff", ToolParser::ActionlintJson, "true", VERSION_OK);
    stage.command = "uvx".to_owned();
    let remedy = missing_remedy(&stage);
    assert!(remedy.contains("install uv"), "{remedy}");
    assert!(remedy.contains("optional = true"), "{remedy}");
    assert!(remedy.contains("name = \"ruff\""), "{remedy}");
    stage.command = "actionlint".to_owned();
    assert!(missing_remedy(&stage).contains("install `actionlint`"));
}

// frob:tests crates/gob-check/src/tools.rs::start_tools
#[test]
fn an_unresolvable_pin_fails_the_version_probe_loudly() {
    if !gob_exec::require_sh("an_unresolvable_pin_fails_the_version_probe_loudly") {
        return;
    }
    let stage = sh_stage(
        "lint",
        ToolParser::ActionlintJson,
        "echo '[]'",
        "echo 'No solution found: actionlint-py==1.7.12' >&2; exit 2",
    );
    assert_tool_failed(
        &run_one(&stage),
        &[
            "version probe failed",
            "exit 2",
            "No solution found: actionlint-py==1.7.12",
        ],
    );
}

// frob:tests crates/gob-check/src/tools.rs::start_tools
#[test]
fn an_undeclared_exit_with_empty_output_names_status_and_stderr() {
    if !gob_exec::require_sh("an_undeclared_exit_with_empty_output_names_status_and_stderr") {
        return;
    }
    let stage = sh_stage(
        "lint",
        ToolParser::ActionlintJson,
        "echo boom >&2; exit 2",
        VERSION_OK,
    );
    assert_tool_failed(
        &run_one(&stage),
        &[
            "exited abnormally",
            "exit 2",
            "stderr: boom",
            "command `sh -c",
        ],
    );
}

// frob:tests crates/gob-check/src/tools.rs::start_tools
#[test]
fn a_findings_exit_with_no_output_is_a_failure() {
    if !gob_exec::require_sh("a_findings_exit_with_no_output_is_a_failure") {
        return;
    }
    let stage = sh_stage("lint", ToolParser::ActionlintJson, "exit 1", VERSION_OK);
    assert_tool_failed(
        &run_one(&stage),
        &["printed no output", "exit 1", "stderr: (empty)"],
    );
}

// frob:tests crates/gob-check/src/tools.rs::start_tools
#[test]
fn unparseable_output_is_a_failure() {
    if !gob_exec::require_sh("unparseable_output_is_a_failure") {
        return;
    }
    let stage = sh_stage(
        "lint",
        ToolParser::ActionlintJson,
        "echo 'not json'",
        VERSION_OK,
    );
    assert_tool_failed(&run_one(&stage), &["parser cannot read", "exit 0"]);
}

// frob:tests crates/gob-check/src/tools.rs::start_tools
#[test]
fn a_clean_run_yields_no_finding() {
    if !gob_exec::require_sh("a_clean_run_yields_no_finding") {
        return;
    }
    for script in ["echo null", "echo '[]'", "echo '[]'; exit 1"] {
        let stage = sh_stage("lint", ToolParser::ActionlintJson, script, VERSION_OK);
        assert!(run_one(&stage).is_empty(), "{script}");
    }
}

const ESLINT_SARIF: &str = include_str!("../../../tests/fixtures/sarif-eslint-9.39.5.json");

fn sarif_stage(script: &str) -> ToolStage {
    let mut stage = sh_stage("lint", ToolParser::Sarif, script, VERSION_OK);
    stage.min_version = None;
    stage.max_version = None;
    stage.version_args = None;
    stage
        .id_map
        .insert("eqeqeq".to_owned(), "NEAT002".to_owned());
    stage
}

// frob:tests crates/gob-check/src/tools.rs::start_tools
#[test]
fn sarif_results_map_keep_source_rule_and_set_suppressed_aside() {
    let dir = tempfile::tempdir().expect("tempdir");
    std::fs::write(
        dir.path().join("a.js"),
        "debugger;\nvar s = '\u{e9}\u{e9}'; if (s == 1) {}\n",
    )
    .expect("write");
    let log = ESLINT_SARIF.replace(
        "/work/repo/a.js",
        &gob_path::forward_slashes(&dir.path().join("a.js")),
    );
    std::fs::write(dir.path().join("out.sarif"), log).expect("write");
    let run = run_full(&sarif_stage("cat out.sarif; exit 1"), dir.path());
    let got: Vec<_> = run
        .findings
        .iter()
        .map(|t| {
            (
                t.finding.rule.to_string(),
                t.source_rule.clone().unwrap_or_default(),
            )
        })
        .collect();
    assert_eq!(
        got,
        [
            ("TOOL002".to_owned(), "no-debugger".to_owned()),
            ("NEAT002".to_owned(), "eqeqeq".to_owned()),
        ],
        "unknown id falls back to TOOL002; the mapped one keeps its tool id"
    );
    assert!(run.findings[1].finding.message.starts_with("lint/eqeqeq: "));
    assert!(run.findings.iter().all(|t| t.finding.span.is_some()));
    assert_eq!(run.suppressed.len(), 1);
    let s = &run.suppressed[0];
    assert_eq!(
        (s.source_rule.as_str(), s.kind.as_str()),
        ("eqeqeq", "inSource")
    );
    assert_eq!(s.rule.as_str(), "NEAT002");
    assert_eq!(s.path, "a.js");
}

// frob:tests crates/gob-check/src/tools.rs::char_offset
#[test]
fn character_columns_become_byte_offsets() {
    let text = "ab\n\u{e9}\u{e9}x\n";
    let index = LineIndex::new(text).expect("index");
    assert_eq!(char_offset(text, &index, 2, 3), Some(TextSize::new(3 + 4)));
    assert_eq!(
        char_offset(text, &index, 2, 99),
        Some(TextSize::new(3 + 5)),
        "clamped to the line end"
    );
}

// frob:tests crates/gob-check/src/tools.rs::start_tools
#[test]
fn unreadable_sarif_is_a_required_tool_failed() {
    for script in ["echo 'not sarif'", "echo '{}'", "exit 2", "exit 1"] {
        let found = run_one(&sarif_stage(script));
        assert_tool_failed(&found, &["`lint`"]);
    }
}

// frob:tests crates/gob-check/src/tools.rs::excerpt
#[test]
fn stderr_is_escaped_and_capped() {
    if !gob_exec::require_sh("stderr_is_escaped_and_capped") {
        return;
    }
    let stage = sh_stage(
        "lint",
        ToolParser::ActionlintJson,
        "printf '\\033[31mred\\n' >&2; head -c 5000 /dev/zero | tr '\\0' x >&2; exit 2",
        VERSION_OK,
    );
    let found = run_one(&stage);
    let msg = &found[0].message;
    assert!(!msg.contains('\u{1b}') && !msg.contains('\n'), "{msg:?}");
    assert!(msg.len() < 900, "capped: {}", msg.len());
}

// frob:tests crates/gob-check/src/tools.rs::excerpt
#[test]
fn stderr_is_escaped_and_capped_part_2() {
    let esc = escape("\u{1b}[31mx\n");
    assert_eq!(esc, "\\u{1b}[31mx\\n");
}

// frob:ticket 01M4GKCBT6MW3BHED91718ANQ7
#[test]
fn the_excerpt_shows_error_lines_and_the_tail_not_leading_info_noise() {
    let mut lines: Vec<String> = (0..40)
        .map(|i| format!("INFO starting step {i} of the long running tool"))
        .collect();
    lines.push("error: could not parse config.yml line 7".to_owned());
    lines.extend((0..10).map(|i| format!("INFO cleanup {i}")));
    lines.push("tool exited with status 3".to_owned());
    let text = lines.join("\n");
    let out = excerpt(&text);
    assert!(!out.contains("starting step 0"), "{out}");
    assert!(
        out.contains("error: could not parse config.yml line 7"),
        "{out}"
    );
    assert!(out.contains("tool exited with status 3"), "{out}");
    assert!(out.contains("INFO cleanup 9"), "{out}");
    assert!(out.chars().count() <= TAIL + 8, "capped: {}", out.len());
}

// frob:ticket 01M4GKCBT6MW3BHED91718ANQ7
#[test]
fn a_failing_tool_with_info_noise_quotes_its_error_line_in_tool001() {
    if !gob_exec::require_sh("a_failing_tool_with_info_noise_quotes_its_error_line_in_tool001") {
        return;
    }
    let stage = sh_stage(
        "lint",
        ToolParser::ActionlintJson,
        "for i in $(seq 1 60); do echo \"INFO warming up $i\" >&2; done; echo 'error: bad workflow file' >&2; echo 'INFO done' >&2; exit 2",
        VERSION_OK,
    );
    let found = run_one(&stage);
    let msg = &found[0].message;
    assert!(msg.contains("error: bad workflow file"), "{msg}");
    assert!(msg.contains("INFO done"), "{msg}");
    assert!(!msg.contains("warming up 1 "), "{msg}");
}

#[derive(Debug, Default)]
struct MapMemo(std::sync::Mutex<HashMap<String, String>>);

impl ToolMemo for MapMemo {
    fn load(&self, key: &str) -> Option<String> {
        self.0.lock().expect("lock").get(key).cloned()
    }
    fn store(&self, key: &str, payload: &str) {
        self.0
            .lock()
            .expect("lock")
            .insert(key.to_owned(), payload.to_owned());
    }
}

/// Start `planned` against `memo` in `dir`, finish it, and return the first stage's timing name.
fn memo_run(dir: &Path, planned: &[Planned], memo: &std::sync::Arc<dyn ToolMemo>) -> String {
    let mut timing = Timing::default();
    let mut files = FileInterner::default();
    start_tools(dir, planned, Some(memo), None, &[], false)
        .expect("stage")
        .finish(&mut timing, &mut files);
    timing.stages[0].name.clone()
}

/// How many lines the memo test stage has appended to `spawns.log` under `dir`.
fn spawn_count(dir: &Path) -> usize {
    std::fs::read_to_string(dir.join("spawns.log"))
        .unwrap_or_default()
        .lines()
        .count()
}

/// Overwrite `path` under `dir` with `body`.
fn touch_file(dir: &Path, path: &str, body: &str) {
    std::fs::write(dir.join(path), body).expect("write");
}

// frob:ticket 01M4MH624WYQHRVHT9B3K1MDJD
// frob:tests crates/gob-check/src/tools.rs::start_tools
#[test]
fn a_recorded_pass_is_reused_until_one_input_changes() {
    if !gob_exec::require_sh("a_recorded_pass_is_reused_until_one_input_changes") {
        return;
    }
    let dir = tempfile::tempdir().expect("tempdir");
    std::fs::write(dir.path().join("a.txt"), "one").expect("write");
    let mut stage = sh_stage("m", ToolParser::None, "echo x >> spawns.log", "true");
    stage.inputs = vec!["*.txt".to_owned()];
    let memo: std::sync::Arc<dyn ToolMemo> = std::sync::Arc::new(MapMemo::default());
    let planned = [Planned::plain(stage)];
    assert_eq!(memo_run(dir.path(), &planned, &memo), "tool:m");
    assert_eq!(spawn_count(dir.path()), 1);
    assert_eq!(
        memo_run(dir.path(), &planned, &memo),
        "tool:m (cached)",
        "same inputs hit"
    );
    assert_eq!(spawn_count(dir.path()), 1, "a hit spawns nothing");
    std::fs::write(dir.path().join("a.txt"), "two").expect("write");
    assert_eq!(
        memo_run(dir.path(), &planned, &memo),
        "tool:m",
        "a changed input misses"
    );
    assert_eq!(spawn_count(dir.path()), 2);
}

// frob:ticket 01M6812DDVSJ26J6SH1FGKJCXP
// frob:tests crates/gob-check/src/tools.rs::start_tools
/// A finished process with `status` and `out` on stdout.
fn finished(status: Outcome, out: &str) -> Output {
    Output {
        status,
        stdout: out.to_owned(),
        stdout_raw: out.to_owned(),
        stderr: String::new(),
        started: Instant::now(),
        duration: Duration::ZERO,
        stdout_truncated: false,
    }
}

// frob:tests crates/gob-check/src/tools.rs::goway_args
#[test]
fn the_goway_command_line_carries_the_stage_command_after_a_separator() {
    let mut stage = sh_stage("c", ToolParser::None, "true", VERSION_OK);
    stage.command = "cargo".to_owned();
    stage.args = vec!["fmt".to_owned(), "--check".to_owned()];
    assert_eq!(
        goway_args(&stage),
        ["run", "--with-git", "--", "cargo", "fmt", "--check"]
    );
}

// frob:tests crates/gob-check/src/tools.rs::offload_usable
#[test]
fn an_offloaded_run_is_kept_only_when_it_ran_and_parsed() {
    let plain = sh_stage("c", ToolParser::None, "true", VERSION_OK);
    assert!(offload_usable(&plain, &finished(Outcome::Exited(0), "")));
    assert!(offload_usable(&plain, &finished(Outcome::Exited(1), "")));
    assert!(!offload_usable(&plain, &finished(Outcome::Exited(125), "")));
    assert!(!offload_usable(&plain, &finished(Outcome::TimedOut, "")));
    assert!(!offload_usable(&plain, &finished(Outcome::Signaled, "")));
    let parsed = sh_stage("c", ToolParser::CargoJson, "true", VERSION_OK);
    assert!(!offload_usable(
        &parsed,
        &finished(Outcome::Exited(101), "not json at all {")
    ));
}

// frob:tests crates/gob-check/src/tools.rs::offloaded
#[test]
fn offload_is_off_by_default_and_for_non_cargo_stages_and_falls_back_when_goway_cannot_run() {
    let runner = Runner::new(Limits::default()).allow_tools(["goway".to_owned()]);
    let mut cargo = sh_stage("c", ToolParser::None, "true", VERSION_OK);
    cargo.command = "cargo".to_owned();
    let other = sh_stage("o", ToolParser::None, "true", VERSION_OK);
    assert!(offloaded(&runner, Path::new("."), &cargo, false).is_none());
    assert!(offloaded(&runner, Path::new("."), &other, true).is_none());
    // A runner that refuses goway stands for a host without it: the spawn fails, the caller runs locally.
    let refusing = Runner::new(Limits::default()).allow_tools(["sh".to_owned()]);
    assert!(offloaded(&refusing, Path::new("."), &cargo, true).is_none());
}

// frob:tests crates/gob-check/src/tools.rs::memo_key
#[test]
fn a_change_outside_the_cone_keeps_the_memo_but_any_cone_change_misses() {
    if !gob_exec::require_sh("a_change_outside_the_cone_keeps_the_memo_but_any_cone_change_misses")
    {
        return;
    }
    let dir = tempfile::tempdir().expect("tempdir");
    for (path, body) in [
        ("crates/app/a.rs", "1"),
        ("crates/other/b.rs", "1"),
        ("Cargo.lock", "1"),
        ("frob.toml", "1"),
    ] {
        let full = dir.path().join(path);
        std::fs::create_dir_all(full.parent().expect("parent")).expect("mkdir");
        std::fs::write(full, body).expect("write");
    }
    let mut stage = sh_stage("m", ToolParser::None, "echo x >> spawns.log", "true");
    stage.inputs = vec!["**/*.rs".to_owned(), "Cargo.lock".to_owned()];
    let planned = Planned {
        stage,
        excluded: vec!["crates/other".to_owned()],
    };
    let memo: std::sync::Arc<dyn ToolMemo> = std::sync::Arc::new(MapMemo::default());
    assert_eq!(
        memo_run(dir.path(), std::slice::from_ref(&planned), &memo),
        "tool:m"
    );
    touch_file(dir.path(), "crates/other/b.rs", "2");
    assert_eq!(
        memo_run(dir.path(), std::slice::from_ref(&planned), &memo),
        "tool:m (cached)",
        "an excluded package does not key"
    );
    for (path, why) in [
        ("crates/app/a.rs", "a cone file"),
        ("Cargo.lock", "the lockfile"),
        ("frob.toml", "the configuration"),
    ] {
        assert_eq!(
            memo_run(dir.path(), std::slice::from_ref(&planned), &memo),
            "tool:m (cached)",
            "still warm before {why}"
        );
        touch_file(dir.path(), path, "changed");
        assert_eq!(
            memo_run(dir.path(), std::slice::from_ref(&planned), &memo),
            "tool:m",
            "{why} misses"
        );
    }
}

// frob:ticket 01M6812DDVSJ26J6SH1FGKJCXP
// frob:tests crates/gob-check/src/tools.rs::applicable_stages
#[test]
fn only_a_package_narrowed_stage_carries_the_cone_exclusions() {
    let mut cargo = sh_stage("c", ToolParser::None, "true", "true");
    cargo.args = vec!["clippy".to_owned(), PACKAGES_TOKEN.to_owned()];
    let plain = sh_stage("p", ToolParser::None, "true", "true");
    let outside = vec!["crates/other".to_owned()];
    let stages = [cargo, plain];
    let named = Affected::Packages(vec!["app".to_owned()]);
    let got = applicable_stages(&stages, None, Some(&named), &outside);
    assert_eq!(got[0].excluded, outside, "token stage over a named set");
    assert!(got[1].excluded.is_empty(), "a stage without the token");
    let got = applicable_stages(&stages, None, Some(&Affected::Everything), &outside);
    assert!(got[0].excluded.is_empty(), "everything is never narrowed");
}

// frob:tests crates/gob-check/src/config.rs::ToolStage.resolved
#[test]
fn a_def_stage_runs_from_data_for_zizmor_and_ruff() {
    let t: crate::config::CheckTable = toml::from_str(
        "[[tool]]\nname = \"zizmor\"\ndef = \"zizmor\"\n[[tool]]\nname = \"ruff\"\ndef = \"ruff\"\nid_map = { F401 = \"DEAD001\" }\n",
    )
    .unwrap_or_else(|e| panic!("{e}"));
    let [z, r] = &t.tool[..] else {
        panic!("two stages")
    };
    z.validate().unwrap();
    let (z, r) = (z.resolved(), r.resolved());
    assert_eq!(z.command, "uvx");
    assert_eq!(z.parser, ToolParser::ZizmorJsonV1);
    assert_eq!(z.args[0], "zizmor@1.30.1");
    assert_eq!(z.min_version.as_deref(), Some("1.30.0"));
    assert!(z.inputs.contains(&".github/workflows/**".to_owned()));
    assert_eq!(stage_normal_exits(&z), [0, 10, 11, 12, 13, 14]);
    assert_eq!(r.parser, ToolParser::RuffJson);
    assert!(r.inputs.contains(&"ruff.toml".to_owned()));
    assert_eq!(r.id_map["F401"], "DEAD001");
    assert_eq!(with_variant(&r, Some("0.14.1")).args, r.args);
}

// frob:tests crates/gob-check/src/config.rs::ToolStage.validate
#[test]
fn an_unknown_def_is_a_cfg_error() {
    let t: crate::config::CheckTable =
        toml::from_str("[[tool]]\nname = \"x\"\ndef = \"nope\"\n").unwrap();
    assert!(t.tool[0].validate().is_err());
}

fn uv_run(args: &[&str]) -> ToolStage {
    let mut stage = named_uv();
    stage.args = args.iter().map(|a| (*a).to_owned()).collect();
    stage
}

fn named_uv() -> ToolStage {
    let mut stage = sh_stage("py", ToolParser::None, "true", "true");
    stage.command = "uv".to_owned();
    stage
}

// frob:ticket 01M5MMEYZXZW5MNXSTMZ9F7SRN
// frob:tests crates/gob-check/src/tools.rs::uv_sync_line
#[test]
fn a_uv_run_stage_without_a_venv_syncs_first_and_otherwise_does_not() {
    if std::env::var_os("UV_PROJECT_ENVIRONMENT").is_some() {
        return;
    }
    let root = tempfile::tempdir().expect("root");
    let stage = uv_run(&["run", "--no-sync", "pytest"]);
    // No pyproject: nothing to sync.
    assert_eq!(uv_sync_line(root.path(), &stage), None);
    std::fs::write(root.path().join("pyproject.toml"), "[project]\n").expect("write");
    assert_eq!(
        uv_sync_line(root.path(), &stage).as_deref(),
        Some("uv sync")
    );
    // A lockfile makes the sync frozen so it never rewrites the lock.
    std::fs::write(root.path().join("uv.lock"), "").expect("write");
    assert_eq!(
        uv_sync_line(root.path(), &stage).as_deref(),
        Some("uv sync --frozen")
    );
    // Flags before the subcommand still find `run`; project-less runs and other programs never sync.
    let flagged = uv_run(&["--quiet", "run", "pytest"]);
    assert!(uv_sync_line(root.path(), &flagged).is_some());
    for args in [
        &["run", "--no-project", "x"][..],
        &["run", "--isolated", "x"],
        &["pip", "list"],
    ] {
        assert_eq!(uv_sync_line(root.path(), &uv_run(args)), None, "{args:?}");
    }
    let mut other = uv_run(&["run", "pytest"]);
    other.command = "poetry".to_owned();
    assert_eq!(uv_sync_line(root.path(), &other), None);
    // An existing environment is left alone.
    let venv = root.path().join(".venv");
    std::fs::create_dir_all(&venv).expect("mkdir");
    std::fs::write(venv.join("pyvenv.cfg"), "home = x\n").expect("write");
    assert_eq!(uv_sync_line(root.path(), &stage), None);
}

/// Whether a `uv` is on PATH and no outer project environment is pinned.
fn uv_usable() -> bool {
    let on_path = std::env::var_os("PATH")
        .is_some_and(|p| std::env::split_paths(&p).any(|d| d.join("uv").is_file()));
    on_path && std::env::var_os("UV_PROJECT_ENVIRONMENT").is_none()
}

// frob:ticket 01M5MMEYZXZW5MNXSTMZ9F7SRN
// frob:tests crates/gob-check/src/tools.rs::execute
#[test]
fn a_failed_environment_sync_is_unresolved_never_a_red_verdict() {
    if !uv_usable() {
        return;
    }
    let root = tempfile::tempdir().expect("root");
    // A malformed project makes `uv sync` fail deterministically, offline or not.
    std::fs::write(root.path().join("pyproject.toml"), "[project\n").expect("write");
    let mut stage = uv_run(&["run", "--no-sync", "pytest"]);
    stage.name = "py".to_owned();
    let found = run_full(&stage, root.path()).findings;
    assert_eq!(found.len(), 1, "{found:?}");
    let finding = &found[0].finding;
    assert_eq!(finding.severity, Severity::Unresolved, "{finding:?}");
    assert!(finding.message.contains("uv sync"), "{}", finding.message);
    assert!(
        finding.message.contains("then re-run"),
        "{}",
        finding.message
    );
}
