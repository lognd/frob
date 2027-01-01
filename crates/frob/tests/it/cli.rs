//! End-to-end tests of the `frob` binary and the in-process root.

use std::path::Path;
use std::process::Output;

use insta::{assert_json_snapshot, assert_snapshot};
use serde_json::Value;

use crate::common;

/// A fresh git repository with a fixed local owner identity: init writes the email as `[evidence] attesters`, so snapshots must not depend on the machine's git config.
fn repo() -> tempfile::TempDir {
    common::git_repo()
}

fn frob(cwd: &Path, args: &[&str]) -> Output {
    common::frob_command()
        .current_dir(cwd)
        .env_remove("FROB_LOG")
        .args(args)
        .output()
        .expect("run frob")
}

fn json(out: &Output) -> Value {
    serde_json::from_slice(&out.stdout).unwrap_or_else(|e| {
        panic!(
            "stdout is not JSON ({e}): {}",
            String::from_utf8_lossy(&out.stdout)
        )
    })
}

fn code(out: &Output) -> i32 {
    out.status.code().expect("exit code")
}

/// Replaces the workspace version in an adapter id (`grimble-model@0.533.13:major2`) so a release bump never breaks the snapshot.
fn redact_adapter_version(
    value: insta::internals::Content,
    _path: insta::internals::ContentPath,
) -> insta::internals::Content {
    let text = value.as_str().unwrap_or_default().to_owned();
    match text.split_once("grimble-model@") {
        Some((head, tail)) => {
            let rest = tail.split_once(':').map_or("", |(_, r)| r);
            insta::internals::Content::from(format!("{head}grimble-model@[version]:{rest}"))
        }
        None => value,
    }
}

// frob:ticket 01MB81KPFPA8547RW54AH6S87B
#[test]
fn doctor_piped_is_json_envelope_even_with_cfg001() {
    let dir = repo();
    let out = frob(dir.path(), &["doctor"]);
    assert_eq!(code(&out), 0);
    let v = json(&out);
    assert_eq!(v["ok"], true);
    assert_eq!(v["verb"], "doctor");
    let findings = v["findings"].as_array().expect("findings");
    assert_eq!(
        findings.len(),
        58,
        "one CFG001 per materialized knob plus the unresolved TICK011 for the orphan ledger branch"
    );
    assert_eq!(
        findings.iter().filter(|f| f["rule"] == "CFG001").count(),
        57
    );
    insta::with_settings!({ sort_maps => true }, {
        assert_json_snapshot!("doctor_fresh_repo", v, {
            ".data.toolchain.rustc" => "[version]",
            ".data.toolchain.cargo" => "[version]",
            ".data.toolchain.python" => "[version]",
            ".data.toolchain.pytest" => "[version]",
            ".data.toolchain.pytest_remedy" => "[remedy]",
            ".data.cache.dir" => "[path]",
            ".data.config.path" => "[path]",
            ".data.git.root" => "[path]",
            ".data.git.branch" => "[branch]",
            ".data.ledger.error" => "[error]",
            ".data.siblings" => "[environment]",
            ".data.gc.usage[].bytes" => "[bytes]",
            ".data.cache.db_bytes" => "[bytes]",
            ".data.languages.adapters[].adapter" => insta::dynamic_redaction(redact_adapter_version),
        });
    });
}

#[test]
fn doctor_languages_prints_fidelity_precisions_and_f0_extensions() {
    let dir = repo();
    std::fs::write(dir.path().join("a.rs"), "fn main() {}\n").expect("write");
    std::fs::write(dir.path().join("b.md"), "# B\n").expect("write");
    std::fs::write(dir.path().join("data.csv"), "1,2\n").expect("write");
    std::fs::write(dir.path().join("Makefile"), "all:\n").expect("write");
    let out = frob(dir.path(), &["doctor"]);
    assert_eq!(code(&out), 0);
    let v = json(&out);
    let langs = &v["data"]["languages"];
    assert_eq!(adapter_row(langs, "rust")["fidelity"], "F4");
    assert_eq!(adapter_row(langs, "rust")["files"], 1);
    assert_eq!(adapter_row(langs, "markdown")["fidelity"], "F3");
    assert_eq!(adapter_row(langs, "opaque")["fidelity"], "F0");
    let apply = adapter_row(langs, "rust")["capabilities"]
        .as_array()
        .expect("capabilities")
        .iter()
        .find(|c| c["capability"] == "apply_targets")
        .expect("apply_targets")
        .clone();
    assert_eq!(apply["precision"], "by-name-in-crate (May)");
    let un = langs["unadapted"].as_array().expect("unadapted");
    let exts: Vec<&str> = un
        .iter()
        .map(|r| r["extension"].as_str().expect("ext"))
        .collect();
    assert!(
        exts.contains(&".csv") && exts.contains(&"(none)"),
        "{exts:?}"
    );
    assert!(un.iter().all(|r| r["fidelity"] == "F0"));
}

/// The adapter row for `name` in a `doctor` report.
fn adapter_row(langs: &Value, name: &str) -> Value {
    langs["adapters"]
        .as_array()
        .expect("adapters")
        .iter()
        .find(|r| r["language"] == name)
        .unwrap_or_else(|| panic!("no adapter row {name}"))
        .clone()
}

#[test]
fn doctor_outside_a_repo_still_succeeds() {
    let dir = tempfile::tempdir().expect("tempdir");
    let out = frob(
        dir.path(),
        &[
            "doctor",
            "--cwd",
            gob_path::Shown::with_home(dir.path(), None).as_str(),
        ],
    );
    assert_eq!(code(&out), 0);
    let v = json(&out);
    assert_eq!(v["data"]["git"]["discovered"], false);
    assert_eq!(v["data"]["ledger"]["reachable"], false);
}

/// A repo after its first `frob init`, with the output of that run.
fn initialized() -> (tempfile::TempDir, Output) {
    let dir = repo();
    common::seed_trunk(dir.path());
    // Windows runners default to autocrlf=true, which adds the eol pin line this test does not expect.
    let status = std::process::Command::new("git")
        .args(["config", "core.autocrlf", "false"])
        .current_dir(dir.path())
        .status()
        .expect("run git config");
    assert!(status.success());
    let first = frob(dir.path(), &["init"]);
    assert_eq!(
        code(&first),
        0,
        "{}",
        String::from_utf8_lossy(&first.stdout)
    );
    (dir, first)
}

#[test]
fn init_twice_second_is_already_and_changes_nothing() {
    let (dir, first) = initialized();
    let v1 = json(&first);
    assert_eq!(v1["already"], false);
    assert_eq!(v1["data"]["merge_driver"]["changed"], true);

    let (toml1, ignore1, attrs1) = (
        read_or_empty(dir.path(), "frob.toml"),
        read_or_empty(dir.path(), ".gitignore"),
        read_or_empty(dir.path(), ".gitattributes"),
    );
    assert_snapshot!("init_frob_toml", toml1);
    assert_eq!(ignore1, ".frob/\n");
    assert_eq!(
        attrs1,
        "tickets/**/ticket.md merge=frob-ledger\n\
         tickets/_milestones/*/milestone.md merge=frob-ledger\n\
         tickets/_cycles/*/cycle.md merge=frob-ledger\n"
    );

    let second = frob(dir.path(), &["init"]);
    assert_eq!(code(&second), 0);
    let v2 = json(&second);
    assert_eq!(v2["already"], true);
    assert_eq!(v2["data"]["config"]["added"], serde_json::json!([]));
    assert_eq!(toml1, read_or_empty(dir.path(), "frob.toml"));
    assert_eq!(ignore1, read_or_empty(dir.path(), ".gitignore"));
    assert_eq!(attrs1, read_or_empty(dir.path(), ".gitattributes"));
}

/// The text of `p` under `dir`, empty when absent.
fn read_or_empty(dir: &Path, p: &str) -> String {
    std::fs::read_to_string(dir.join(p)).unwrap_or_default()
}

#[test]
fn after_init_doctor_reports_no_missing_knobs_and_no_findings() {
    let (dir, _first) = initialized();
    let doc = json(&frob(dir.path(), &["doctor"]));
    assert_eq!(doc["data"]["config"]["missing_knobs"], 0);
    assert_eq!(doc["findings"], serde_json::json!([]));
}

#[test]
fn init_dry_run_writes_nothing() {
    let dir = repo();
    let out = frob(dir.path(), &["init", "--dry-run"]);
    assert_eq!(code(&out), 0);
    let v = json(&out);
    assert_eq!(v["already"], false);
    assert_eq!(v["data"]["config"]["dry_run"], true);
    assert!(!dir.path().join("frob.toml").exists());
    assert!(!dir.path().join(".gitignore").exists());
}

#[test]
fn init_outside_a_repo_is_a_refusal() {
    let dir = tempfile::tempdir().expect("tempdir");
    let out = frob(
        dir.path(),
        &[
            "init",
            "--cwd",
            gob_path::Shown::with_home(dir.path(), None).as_str(),
        ],
    );
    assert_eq!(code(&out), 3);
    let v = json(&out);
    assert_eq!(v["ok"], false);
    assert_eq!(v["error"]["code"], "E-NOT-A-REPO");
    assert_eq!(v["error"]["remedy"], "git init");
}

#[test]
fn schema_flag_prints_the_verb_schema() {
    let dir = repo();
    let out = frob(dir.path(), &["--schema", "doctor"]);
    assert_eq!(code(&out), 0);
    let v = json(&out);
    assert!(v["properties"]["toolchain"].is_object(), "{v}");
    insta::with_settings!({ sort_maps => true }, {
        assert_json_snapshot!("doctor_schema", v);
    });
}

#[test]
fn schema_verb_dumps_envelope_and_config() {
    let dir = repo();
    let out = frob(dir.path(), &["schema"]);
    assert_eq!(code(&out), 0);
    let v = json(&out);
    assert!(v["data"]["envelope"].is_object());
    assert!(v["data"]["config"]["properties"]["tickets"].is_object());
}

#[test]
fn unknown_verb_exits_2_with_a_suggestion() {
    let dir = repo();
    let out = frob(dir.path(), &["docter"]);
    assert_eq!(code(&out), 2);
    let v = json(&out);
    assert_eq!(v["error"]["code"], "E-USAGE");
    assert_eq!(v["error"]["remedy"], "frob doctor");
}

#[test]
fn text_format_goes_to_stdout_and_errors_to_stderr() {
    let dir = repo();
    let out = frob(
        dir.path(),
        &["--format", "text", "--color", "never", "doctor"],
    );
    assert_eq!(code(&out), 0);
    let text = String::from_utf8_lossy(&out.stdout);
    assert!(text.starts_with("frob doctor\n"), "{text}");
    assert!(!text.contains('\u{1b}'), "no ANSI with --color never");
    assert!(text.contains("CFG001"));

    let bad = frob(dir.path(), &["--text", "docter"]);
    assert_eq!(code(&bad), 2);
    assert!(bad.stdout.is_empty());
    assert!(String::from_utf8_lossy(&bad.stderr).starts_with("error[E-USAGE]"));
}

#[test]
fn json_flag_is_an_alias_and_conflicts_with_text() {
    let dir = repo();
    let out = frob(dir.path(), &["--json", "doctor"]);
    assert_eq!(code(&out), 0);
    assert_eq!(json(&out)["ok"], true);
    let both = frob(dir.path(), &["--json", "--text", "doctor"]);
    assert_eq!(code(&both), 2);
}

#[test]
fn dry_run_is_rejected_on_verbs_that_do_not_opt_in() {
    let dir = repo();
    assert_eq!(code(&frob(dir.path(), &["doctor", "--dry-run"])), 2);
}

#[test]
fn config_show_effective_reports_provenance() {
    let dir = repo();
    std::fs::write(dir.path().join("frob.toml"), "[git]\ncas_retries = 9\n").expect("write");
    let out = frob(dir.path(), &["config", "show", "--effective"]);
    assert_eq!(code(&out), 0, "{}", String::from_utf8_lossy(&out.stdout));
    let v = json(&out);
    let tables = v["data"]["tables"].as_array().expect("tables");
    let git = tables
        .iter()
        .find(|t| t["table"] == "git")
        .expect("git table");
    assert_eq!(git["keys"][0]["value"], 9);
    assert_eq!(git["keys"][0]["provenance"], "file");
    let check = tables
        .iter()
        .find(|t| t["table"] == "check")
        .expect("check table");
    assert_eq!(check["keys"][0]["value"], "error");
    assert_eq!(check["keys"][0]["provenance"], "default");
}

#[test]
fn config_show_rejects_unknown_keys_with_a_suggestion() {
    let dir = repo();
    std::fs::write(dir.path().join("frob.toml"), "[git]\ncas_retrys = 9\n").expect("write");
    let out = frob(dir.path(), &["config", "show", "--effective"]);
    assert_eq!(code(&out), 3);
    assert!(
        json(&out)["error"]["message"]
            .as_str()
            .expect("msg")
            .contains("cas_retries")
    );
}

// frob:ticket 01MA5Z1DK2PDBBW8N6V8HG2J2F
// frob:tests crates/frob/src/first_run.rs::require_config
#[test]
fn config_sync_without_frob_toml_refuses_and_names_init() {
    let dir = repo();
    let out = frob(dir.path(), &["config", "sync"]);
    assert_eq!(code(&out), 3);
    let v = json(&out);
    assert_eq!(v["error"]["code"], "E-NO-CONFIG");
    assert_eq!(v["error"]["next_command"]["product"], "frob", "{v}");
    assert_eq!(
        v["error"]["next_command"]["verb"],
        serde_json::json!(["init"]),
        "{v}"
    );
    assert!(!dir.path().join("frob.toml").exists());
}

#[test]
fn config_sync_adds_missing_knobs_once() {
    let dir = repo();
    std::fs::write(
        dir.path().join("frob.toml"),
        "# mine\n[git]\ncas_retries = 9\n",
    )
    .expect("write");
    let first = json(&frob(dir.path(), &["config", "sync"]));
    assert_eq!(first["already"], false);
    assert_eq!(
        first["data"]["added"],
        serde_json::json!([
            "check.fail_on",
            "check.fail_on_unresolved",
            "check.base",
            "check.sibling_timeout_secs",
            "check.require_siblings",
            "compute.public_signatures",
            "compute.effects",
            "compute.dynamic_calls",
            "compute.expansion_steps",
            "compute.normalization",
            "compute.notebook_order",
            "coverage.require_reports",
            "directives.namespaces",
            "evidence.attesters",
            "evidence.reviewer_agents",
            "grimble.models",
            "packs.enabled",
            "packs.lock",
            "pm.strict",
            "pm.pull",
            "pm.ready_min",
            "pm.ready_requires",
            "pm.done_requires",
            "pm.changelog_exempt_types",
            "pm.changelog_tests_only_types",
            "pm.cycle_days",
            "pm.min_history",
            "pm.capacity_k",
            "pm.sprint_gate",
            "pm.max_story_points",
            "pm.point_scale",
            "pm.classes.expedite_max",
            "pm.classes.intangible_share",
            "pm.evidence.landed_max_points",
            "pm.evidence.max_tests_per_criterion",
            "pm.evidence.summary_sources",
            "pm.evidence.regression_types",
            "pm.evidence.regression",
            "pm.evidence.regression_fallback",
            "pm.evidence.waiver_review",
            "pm.evidence.max_landed_share",
            "pm.evidence.max_waived_share",
            "pm.evidence.share_window",
            "pm.evidence.audit_sample",
            "pm.max_age_days.in_progress",
            "pm.max_age_days.ready",
            "pm.wip.in_progress_per_identity",
            "pm.wip.in_progress",
            "pm.wip.ready",
            "release.require_ci",
            "release.tag",
            "release.products",
            "release.preview",
            "tickets.ref",
            "tickets.branch",
            "tickets.ref_mode"
        ])
    );
    let text = std::fs::read_to_string(dir.path().join("frob.toml")).expect("read");
    assert!(text.starts_with("# mine\n"));
    assert!(text.contains("cas_retries = 9"));
    let second = json(&frob(dir.path(), &["config", "sync"]));
    assert_eq!(second["already"], true);
}

#[test]
fn in_process_root_matches_the_binary_contract() {
    let dir = repo();
    let cli = frob_cli::cli();
    let (exit, stdout, stderr) = gob_cli::run_for_test(&cli, &["init"], dir.path());
    assert_eq!(exit, 0, "{stderr}");
    let v: Value = serde_json::from_str(&stdout).expect("json");
    assert_eq!(v["verb"], "init");
    let (exit, _, stderr) = gob_cli::run_for_test(&cli, &["nope"], dir.path());
    assert_eq!(exit, 2);
    assert!(stderr.is_empty(), "json mode keeps errors off stderr");
}

#[test]
fn every_verb_is_in_the_command_inventory() {
    let verbs: Vec<_> = gob_cli::all_commands().map(|m| m.verb).collect();
    for v in [
        "doctor",
        "init",
        "config show",
        "config sync",
        "schema",
        "ticket new",
        "ticket show",
        "ticket list",
        "ticket update",
        "ticket link",
        "ticket unlink",
        "ticket comment",
        "ticket close",
        "ticket drop",
        "ticket reopen",
        "ticket brief",
        "ticket doctor",
        "ticket branch init",
        "ledger merge",
        "lease list",
        "lease widen",
        "lease release",
        "ticket contention",
        "work",
        "start",
        "ticket requeue",
        "ticket evidence add",
        "ticket evidence list",
        "ticket evidence fetch",
        "ticket evidence waive",
        "test run",
        "test record",
        "test show",
        "test prove",
        "ack",
        "graph why",
        "graph list",
    ] {
        assert!(verbs.contains(&v), "{v} missing from {verbs:?}");
    }
}

/// A foreign `crunk` on the ambient PATH must not change `doctor` output: the harness PATH is hermetic.
// frob:ticket 01M43MPMEGYAZ33JTP3GRCHKE2
// frob:tests hermetic_path_from
#[cfg(unix)]
#[test]
fn foreign_crunk_on_ambient_path_leaves_doctor_unchanged() {
    let dir = repo();
    let before = frob(dir.path(), &["doctor"]);
    assert_foreign_crunk_dropped();
    let after = frob(dir.path(), &["doctor"]);
    let strip = |out: &Output| {
        let mut v = json(out);
        v["data"]["siblings"] = Value::Null;
        v["data"]["gc"] = Value::Null;
        v["data"]["cache"] = Value::Null;
        v
    };
    assert_eq!(strip(&before), strip(&after));
}

/// Put a fake `crunk` first on the ambient PATH and assert the harness PATH drops its directory.
#[cfg(unix)]
fn assert_foreign_crunk_dropped() {
    use std::os::unix::fs::PermissionsExt;
    let foreign = tempfile::tempdir().expect("tempdir");
    let crunk = foreign.path().join("crunk");
    std::fs::write(&crunk, "#!/bin/sh\nexit 3\n").expect("write crunk");
    std::fs::set_permissions(&crunk, std::fs::Permissions::from_mode(0o755)).expect("chmod");
    let mut ambient = vec![foreign.path().to_path_buf()];
    ambient.extend(std::env::split_paths(
        &std::env::var_os("PATH").unwrap_or_default(),
    ));
    let ambient = std::env::join_paths(ambient).expect("join PATH");
    let hermetic = common::hermetic_path_from(&ambient);
    assert!(
        !std::env::split_paths(&hermetic).any(|d| d == foreign.path()),
        "the foreign crunk directory is dropped from the harness PATH"
    );
}

fn git_in(dir: &Path, args: &[&str]) {
    let status = std::process::Command::new("git")
        .args(args)
        .current_dir(dir)
        .status()
        .expect("git");
    assert!(status.success(), "git {args:?}");
}

/// A repository whose `main` already carries a committed `tickets/` tree and no ticket branch (the old trunk default).
fn legacy_trunk_repo() -> tempfile::TempDir {
    let dir = repo();
    std::fs::create_dir_all(dir.path().join("tickets")).expect("tickets dir");
    std::fs::write(dir.path().join("tickets").join("keep.txt"), "x\n").expect("write");
    git_in(dir.path(), &["add", "-A"]);
    git_in(dir.path(), &["commit", "-q", "-m", "seed"]);
    dir
}

// frob:ticket 01M9TRY860TJQJKAC5XCFM7989
// frob:tests crates/frob/src/init.rs::legacy_trunk_mode
#[test]
fn a_fresh_init_defaults_to_the_orphan_ticket_branch() {
    let dir = repo();
    let out = frob(dir.path(), &["init"]);
    assert_eq!(code(&out), 0, "{}", String::from_utf8_lossy(&out.stdout));
    let toml = read_or_empty(dir.path(), "frob.toml");
    assert!(toml.contains("ref_mode = \"orphan\""), "{toml}");
    git_in(
        dir.path(),
        &["rev-parse", "--verify", "refs/heads/frob-tickets"],
    );
    let attrs = read_or_empty(dir.path(), ".gitattributes");
    assert!(!attrs.contains("tickets/"), "{attrs}");
}

// frob:ticket 01M9VTVTEDKA0JAC77AY3AFCBF
// frob:tests crates/frob-ledger/src/branch.rs::bootstrap_author
#[test]
fn init_creates_the_ticket_branch_on_a_host_with_no_git_identity() {
    let dir = repo();
    git_in(dir.path(), &["config", "--unset", "user.name"]);
    git_in(dir.path(), &["config", "--unset", "user.email"]);
    let none = dir.path().join("no-such-gitconfig");
    let out = common::frob_command()
        .current_dir(dir.path())
        .env_remove("FROB_LOG")
        .env("GIT_CONFIG_GLOBAL", &none)
        .env("GIT_CONFIG_NOSYSTEM", "1")
        .env_remove("GIT_AUTHOR_NAME")
        .env_remove("GIT_AUTHOR_EMAIL")
        .env_remove("GIT_COMMITTER_NAME")
        .env_remove("GIT_COMMITTER_EMAIL")
        .env_remove("EMAIL")
        .args(["--json", "init"])
        .output()
        .expect("run frob");
    assert_eq!(code(&out), 0, "{}", String::from_utf8_lossy(&out.stdout));
    git_in(
        dir.path(),
        &["rev-parse", "--verify", "refs/heads/frob-tickets"],
    );
}

// frob:ticket 01M9TRY860TJQJKAC5XCFM7989
// frob:tests crates/frob/src/init.rs::legacy_trunk_mode
#[test]
fn init_on_a_repository_with_tickets_on_main_keeps_trunk() {
    let dir = legacy_trunk_repo();
    let out = frob(dir.path(), &["init"]);
    assert_eq!(code(&out), 0, "{}", String::from_utf8_lossy(&out.stdout));
    let toml = read_or_empty(dir.path(), "frob.toml");
    assert!(toml.contains("ref_mode = \"trunk\""), "{toml}");
}

// frob:ticket 01M9TRY860TJQJKAC5XCFM7989
// frob:tests crates/frob/src/doctor.rs::implicit_orphan_warning
#[test]
fn doctor_warns_when_tickets_are_on_main_and_ref_mode_is_implicit() {
    let dir = legacy_trunk_repo();
    std::fs::write(dir.path().join("frob.toml"), "").expect("empty frob.toml");
    let v = json(&frob(dir.path(), &["doctor"]));
    let warned = v["warnings"].to_string();
    assert!(warned.contains("ref_mode"), "{warned}");
    assert!(warned.contains("ref_mode = \\\"trunk\\\""), "{warned}");
}

// frob:ticket 01M9TRY860TJQJKAC5XCFM7989
// frob:tests crates/frob/src/doctor.rs::implicit_orphan_warning
#[test]
fn doctor_is_quiet_when_ref_mode_is_explicit() {
    let dir = legacy_trunk_repo();
    std::fs::write(
        dir.path().join("frob.toml"),
        "[tickets]\nref_mode = \"trunk\"\n",
    )
    .expect("frob.toml");
    let v = json(&frob(dir.path(), &["doctor"]));
    let warned = v["warnings"].to_string();
    assert!(!warned.contains("is not set"), "{warned}");
}
