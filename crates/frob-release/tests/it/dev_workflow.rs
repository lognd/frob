//! Invariants of the dev channel, the `dev-artifacts` and `dev-publish` jobs of
//! `.github/workflows/ci.yml`: gated on a push to a dev branch of this repository (the build starts with the tests, the publisher waits for every
//! test job; no `workflow_run` except in `macos.yml`), build and smoke through the reusable
//! `build-smoke.yml` shared with `release.yml`, sha-pinned actions, timeouts and minimal
//! permissions, no macOS job at all (`macos.yml` owns them), add-then-prune asset replacement, and no registry publishing.
// frob:ticket 01M4069YQHN3EMTKR3RNE8Z036
// frob:ticket 01M41ZJGQ1GKF6NJ1JV25QHMNX

use gob_path::Shown;
use std::collections::BTreeSet;
use std::fs;
use std::path::Path;

use serde_json::Value;

fn read(rel: &str) -> String {
    fs::read_to_string(
        Path::new(env!("CARGO_MANIFEST_DIR"))
            .join("../..")
            .join(rel),
    )
    .unwrap()
}

fn load(rel: &str) -> Value {
    serde_saphyr::from_str(&read(rel)).unwrap()
}

fn dev() -> Value {
    load(".github/workflows/ci.yml")
}

const CI: &str = ".github/workflows/ci.yml";

/// The dev jobs of ci.yml: the shared-workflow call and the publisher.
const DEV_JOBS: [&str; 2] = ["dev-artifacts", "dev-publish"];
/// Path-scoped jobs: skipped on most diffs (and a skipped need skips its dependants), so the
/// dev channel waits for `rust` alone. A crunk-only push does not refresh the channel, and a
/// docs-only push (which skips `rust` too) leaves the channel alone as well. `ci-required` is the
/// branch-protection aggregate over jobs the dev channel already awaits.
/// `pinned-checker` runs after `ci-required` and publishes nothing, so no publisher awaits it.
const SCOPED_JOBS: [&str; 6] = [
    "pinned-checker",
    "crunk",
    "crunk-node",
    "crunk-parity",
    "docs-only",
    "ci-required",
];

/// The gate every dev job carries: a push event, this repository, a configured dev branch.
fn assert_dev_gate(job: &Value, name: &str) {
    let cond = job["if"].as_str().unwrap_or_default();
    for needle in [
        "github.event_name == 'push'",
        "github.repository == 'lognd/frob'",
        "refs/heads/experimental",
        "github.ref",
    ] {
        assert!(cond.contains(needle), "job {name:?} `if` lacks {needle}");
    }
    assert!(
        !cond.contains("pull_request"),
        "job {name:?} must not admit pull requests"
    );
}

/// The text without comment-only lines, for "never appears" checks that prose may mention.
fn code_only(text: &str) -> String {
    text.lines()
        .filter(|l| !l.trim_start().starts_with('#'))
        .collect::<Vec<_>>()
        .join("\n")
}

fn jobs(wf: &Value) -> Vec<(&str, &Value)> {
    wf["jobs"]
        .as_object()
        .unwrap()
        .iter()
        .map(|(k, v)| (k.as_str(), v))
        .collect()
}

fn step_text(job: &Value) -> String {
    serde_saphyr::to_string(&job["steps"]).unwrap()
}

/// Binds the gate: ci.yml carries no `workflow_run`, the dev jobs wait for the test jobs, and
/// only a push to a dev branch of this repository runs them (pull requests skip them).
// frob:ticket 01M4069YQHN3EMTKR3RNE8Z036
// frob:ticket 01M41ZJGQ1GKF6NJ1JV25QHMNX
#[test]
fn dev_jobs_run_only_on_a_push_to_a_dev_branch_after_every_test_job() {
    let wf = dev();
    // No workflow_run trigger in any workflow file but macos.yml (GitHub fires it from the default
    // branch only; macos.yml is the one best-effort consumer, kept off the commit's check suite).
    for entry in
        fs::read_dir(Path::new(env!("CARGO_MANIFEST_DIR")).join("../../.github/workflows")).unwrap()
    {
        let path = entry.unwrap().path();
        if path.file_name().is_some_and(|n| n == "macos.yml") {
            continue;
        }
        let text = code_only(&fs::read_to_string(&path).unwrap());
        assert!(
            !text.contains("workflow_run"),
            "{} must not use workflow_run",
            Shown::of(&path)
        );
    }
    let on = wf["on"].as_object().unwrap();
    assert!(on.contains_key("push") && on.contains_key("pull_request"));
    assert!(
        on["push"]["branches"]
            .as_array()
            .unwrap()
            .contains(&Value::from("experimental"))
    );
    // Both dev jobs carry the gate; a skipped dev-artifacts also skips dev-publish.
    for name in DEV_JOBS {
        assert_dev_gate(&wf["jobs"][name], name);
    }
    // Every test job (all jobs but the dev ones) is awaited by the publisher. dev-artifacts does
    // not wait for them: it builds in parallel with the tests (ticket 01MAMDVNQRWTR4EEX5KE0REMPX).
    let tests: Vec<&str> = jobs(&wf)
        .into_iter()
        .map(|(n, _)| n)
        .filter(|n| !DEV_JOBS.contains(n) && !SCOPED_JOBS.contains(n))
        .collect();
    assert!(tests.contains(&"rust"));
    let needs = |name: &str| -> Vec<String> {
        match &wf["jobs"][name]["needs"] {
            Value::String(s) => vec![s.clone()],
            Value::Array(q) => q.iter().map(|v| v.as_str().unwrap().to_owned()).collect(),
            _ => vec![],
        }
    };
    for t in &tests {
        assert!(
            needs("dev-publish").iter().any(|n| n == t),
            "dev-publish must need {t}"
        );
    }
    assert!(needs("dev-publish").iter().any(|n| n == "dev-artifacts"));
    let mut early = needs("dev-artifacts");
    early.sort();
    assert_eq!(
        early,
        ["changes", "dev-gate"],
        "dev-artifacts starts with the tests: it needs only the change plan and the throttle"
    );
    assert_eq!(
        needs("dev-gate"),
        ["changes"],
        "the throttle must not wait for tests"
    );
    // The build checks out the tested sha (the shared workflow's `ref` input), never a branch
    // name or a fork ref.
    assert_eq!(
        wf["jobs"]["dev-artifacts"]["with"]["ref"].as_str(),
        Some("${{ github.sha }}")
    );
}

/// The macOS half lives in `macos.yml`, a `workflow_run` of this workflow: ci.yml carries no macOS
/// job (a stalled Apple runner or a failed macOS build would otherwise put a red or cancelled
/// check on the tested commit, and `continue-on-error` is not honoured on a reusable-workflow
/// call), and macos.yml appends additively, only while the dev tag names the built commit.
// frob:ticket 01MAMDVP4VPZHZ8W41W3YTQN6P
fn macos() -> Value {
    load(".github/workflows/macos.yml")
}

// frob:ticket 01MAMDVMXA0BKA27CTNHWHVEGK
#[test]
fn ci_yml_carries_no_macos_job_and_the_publisher_ignores_macos_archives() {
    let wf = dev();
    let text = read(CI);
    assert!(!code_only(&text).contains("build-smoke-macos"));
    for (name, _) in jobs(&wf) {
        assert!(
            !name.contains("macos"),
            "ci.yml must carry no macOS job: {name}"
        );
    }
    // The publisher of the other targets does not take the macOS archives, by name.
    let publish = serde_saphyr::to_string(&wf["jobs"]["dev-publish"]).unwrap();
    assert!(publish.contains("pattern: archives-*") && !publish.contains("macos"));
}

// frob:ticket 01MAMDVMXA0BKA27CTNHWHVEGK
#[test]
fn macos_yml_follows_ci_and_release_and_calls_the_shared_build_without_secrets() {
    let mac = macos();
    let run = &mac["on"]["workflow_run"];
    let followed: BTreeSet<&str> = run["workflows"]
        .as_array()
        .unwrap()
        .iter()
        .map(|v| v.as_str().unwrap())
        .collect();
    assert_eq!(followed, BTreeSet::from(["ci", "release"]));
    let call = &mac["jobs"]["build"];
    assert_eq!(
        call["uses"].as_str(),
        Some("./.github/workflows/build-smoke-macos.yml")
    );
    assert!(call["secrets"].is_null());
    assert_eq!(call["permissions"].as_object().unwrap().len(), 1);
}

// frob:ticket 01MAMDVMXA0BKA27CTNHWHVEGK
#[test]
fn macos_yml_builds_only_successful_published_experimental_pushes() {
    // Only experimental pushes whose ci succeeded and whose dev build was published are built.
    let plan = step_text(&macos()["jobs"]["plan"]);
    for needle in [
        "\"$CONCLUSION\" = \"success\"",
        "\"$HEAD_BRANCH\" = \"experimental\"",
        "git/ref/tags/dev",
        "\"$HEAD_REPO\" != \"$REPO\"",
    ] {
        assert!(plan.contains(needle), "macos.yml plan lacks {needle}");
    }
}

// frob:ticket 01MAMDVMXA0BKA27CTNHWHVEGK
#[test]
fn the_macos_append_job_is_non_blocking_additive_and_bound_to_the_tested_sha() {
    let mac = macos();
    let job = &mac["jobs"]["append-dev"];
    assert_eq!(job["continue-on-error"].as_bool(), Some(true));
    let text = step_text(job);
    assert!(text.contains("gh release upload dev") && text.contains("git/ref/tags/dev"));
    for banned in [
        "--clobber",
        "delete-asset",
        "release delete",
        "--prerelease",
    ] {
        assert!(!text.contains(banned), "the macOS append must not {banned}");
    }
    assert!(text.contains("pattern: macos-archives-*"));
    assert_eq!(
        job["concurrency"]["group"].as_str(),
        Some("dev-channel-macos"),
        "must not share dev-channel with dev-publish"
    );
}

/// Binds acceptance criterion 1: build and smoke are the shared reusable workflow that release.yml
/// also calls (one matrix, one dist pin), without wheels or secrets, and the assets name the sha.
// frob:ticket 01M4069YQHN3EMTKR3RNE8Z036
// frob:ticket 01M418CX3WCN4WPW7XTZ2QPBZ2
#[test]
fn both_workflows_call_the_shared_build_workflow_and_assets_name_the_sha() {
    let release = load(".github/workflows/release.yml");
    let wf = dev();
    let shared_uses = "./.github/workflows/build-smoke.yml";
    for (file, w, job) in [
        ("release.yml", &release, "artifacts"),
        ("ci.yml", &wf, "dev-artifacts"),
    ] {
        let call = &w["jobs"][job];
        assert_eq!(
            call["uses"].as_str(),
            Some(shared_uses),
            "{file} must call it"
        );
        // No secrets cross the call (neither a map nor `inherit`), no duplicated pins.
        assert!(
            call["secrets"].is_null(),
            "{file}: the build needs no secrets"
        );
        let text = code_only(&read(&format!(".github/workflows/{file}")));
        assert!(
            !text.contains("inherit"),
            "{file}: secrets: inherit is forbidden"
        );
        assert!(
            !text.contains("DIST_VERSION"),
            "{file} must not carry its own dist pin"
        );
        // The called workflow's permissions are capped by the caller: read-only.
        let perms = call["permissions"].as_object().unwrap();
        assert_eq!(perms.len(), 1, "{file}");
        assert_eq!(
            call["permissions"]["contents"].as_str(),
            Some("read"),
            "{file}"
        );
        // Only the shared workflow owns the release matrix: the call carries no strategy.
        assert!(
            call["strategy"].is_null() && (file == "ci.yml" || !text.contains("matrix:")),
            "{file} must not duplicate the matrix"
        );
    }
    // The dev jobs build archives only: no wheels.
    assert_eq!(
        wf["jobs"]["dev-artifacts"]["with"]["wheels"].as_bool(),
        Some(false)
    );
    let publish = step_text(&wf["jobs"]["dev-publish"]);
    assert!(
        publish.contains("${stem}-${SHORT}."),
        "assets must name the sha"
    );
    assert!(publish.contains("gh release upload dev"));
    assert!(
        wf["jobs"]["dev-publish"]["needs"]
            .as_array()
            .unwrap()
            .contains(&Value::from("dev-artifacts"))
    );
}

// frob:ticket 01M4069YQHN3EMTKR3RNE8Z036
// frob:ticket 01M418CX3WCN4WPW7XTZ2QPBZ2
#[test]
fn both_workflows_call_the_shared_build_workflow_and_assets_name_the_sha_part_2() {
    // The shared workflow offers exactly the inputs the callers use and builds the archives.
    let shared = load(".github/workflows/build-smoke.yml");
    let inputs = shared["on"]["workflow_call"]["inputs"].as_object().unwrap();
    let names: BTreeSet<&str> = inputs.keys().map(String::as_str).collect();
    assert_eq!(names, BTreeSet::from(["ref", "tag", "wheels"]));
    let smoke = step_text(&shared["jobs"]["build"]);
    assert!(smoke.contains("packaging/smoke/archive-smoke.sh"));
}

/// Binds the hardening rules: SHA pins, timeouts, minimal permissions, no persisted credentials.
// frob:ticket 01M4069YQHN3EMTKR3RNE8Z036
#[test]
fn every_action_is_sha_pinned_and_every_job_has_a_timeout_and_minimal_permissions() {
    let wf = dev();
    let mut writers = BTreeSet::new();
    for (name, job) in jobs(&wf) {
        let dev_job = DEV_JOBS.contains(&name);
        // A job-level `uses` is the shared workflow; its jobs carry their own timeouts, pins and
        // permissions (pinned in release_workflow.rs) and a called job takes no timeout key.
        let is_call = job["uses"].is_string();
        assert!(
            is_call || !dev_job || job["timeout-minutes"].as_u64().is_some_and(|m| m > 0),
            "job {name:?} lacks timeout-minutes"
        );
        if dev_job {
            assert!(
                job["permissions"].is_object(),
                "job {name:?} lacks explicit permissions"
            );
        }
        for (k, v) in job["permissions"].as_object().into_iter().flatten() {
            match v.as_str().unwrap() {
                "read" => {}
                "write" => {
                    assert_eq!(k.as_str(), "contents", "job {name:?}: only contents");
                    writers.insert(name);
                }
                other => panic!("job {name:?}: permission {k:?} is {other}"),
            }
        }
        for s in job["steps"].as_array().into_iter().flatten() {
            if let Some(u) = s["uses"].as_str() {
                if u == "./.github/actions/install-linker" {
                    continue; // the repository's own composite action: same ref, no pin
                }
                let sha = u.split('@').nth(1).unwrap_or_default();
                assert!(
                    sha.len() == 40 && sha.chars().all(|c| c.is_ascii_hexdigit()),
                    "job {name:?}: action {u} is not pinned to a commit SHA"
                );
                if u.starts_with("actions/checkout") {
                    assert_eq!(s["with"]["persist-credentials"].as_bool(), Some(false));
                }
            }
        }
    }
    assert_eq!(
        writers,
        BTreeSet::from(["dev-publish"]),
        "only the dev publisher writes"
    );
}

/// The workflow default is read-only; the dev jobs spell out their own permissions.
// frob:ticket 01M4069YQHN3EMTKR3RNE8Z036
#[test]
fn the_workflow_default_permissions_are_read_only() {
    let wf = dev();
    let default = wf["permissions"].as_object().unwrap();
    assert_eq!(
        default.len(),
        1,
        "workflow default permissions: contents only"
    );
    assert_eq!(wf["permissions"]["contents"].as_str(), Some("read"));
}

/// No secrets at all: the token is the job's own, and nothing reads `secrets.`.
// frob:ticket 01M4069YQHN3EMTKR3RNE8Z036
#[test]
fn ci_reads_no_secrets() {
    assert!(!read(CI).contains("secrets."));
}

/// Binds the atomic-replacement rule: add, move the tag, and prune the previous assets last.
// frob:ticket 01M4069YQHN3EMTKR3RNE8Z036
#[test]
fn assets_are_replaced_add_then_prune_so_a_failed_run_keeps_the_previous_ones() {
    let wf = dev();
    let steps = wf["jobs"]["dev-publish"]["steps"].as_array().unwrap();
    let pos = |needle: &str| {
        steps
            .iter()
            .position(|s| s["run"].as_str().is_some_and(|r| r.contains(needle)))
            .unwrap_or_else(|| panic!("no publish step runs {needle:?}"))
    };
    let upload = pos("gh release upload dev");
    let tag = pos("git/refs/tags/dev");
    let notes = pos("--notes-file notes.md");
    let prune = pos("gh release delete-asset");
    assert!(
        upload < tag && tag < notes && notes < prune,
        "prune must be last"
    );
    assert_eq!(steps[prune]["id"].as_str(), Some("prune"));
    // The tag move tries the in-place update first. When the job token is refused (a workflow
    // file changed since the old tag target) it deletes only the tag ref and republishes the
    // release with --target, then verifies the tag; the release and its assets are never deleted.
    let tag_run = steps[tag]["run"].as_str().unwrap();
    assert!(tag_run.contains("-X PATCH") && tag_run.contains("-F force=true"));
    assert!(tag_run.contains("-X DELETE \"repos/$REPO/git/refs/tags/dev\""));
    assert!(tag_run.contains("--draft=false") && tag_run.contains("--target \"$SHA\""));
    assert!(
        tag_run.find("-X PATCH").unwrap() < tag_run.find("-X DELETE").unwrap(),
        "the in-place move is tried before the recreate"
    );
    assert!(tag_run.contains("git/ref/tags/dev") && tag_run.contains("exit 1"));
    assert!(!tag_run.contains("release delete") && !tag_run.contains("delete-asset"));
    // Deleting is the only destructive call before the cleanup step and it spares the new sha.
    let prune_run = steps[prune]["run"].as_str().unwrap();
    assert!(
        prune_run.contains("*\"-${SHORT}.\"*) ;;"),
        "prune must spare new assets"
    );
    // The upload never deletes a whole release, and the release is never recreated.
    let text = step_text(&wf["jobs"]["dev-publish"]);
    assert!(!text.contains("gh release delete dev") && !text.contains("release delete dev "));
    // A failure before the prune removes only this run's partial uploads.
    let cleanup = steps.last().unwrap();
    let cond = cleanup["if"].as_str().unwrap();
    assert!(cond.contains("failure()") && cond.contains("steps.prune.outcome == 'skipped'"));
    // The cleanup deletes only names this run recorded, never by sha pattern, listing or clobber.
    let cleanup_run = cleanup["run"].as_str().unwrap();
    assert!(
        cleanup_run.contains("uploaded.txt"),
        "cleanup must read the recorded list"
    );
    for banned in ["${SHORT}", "--json assets", "release view", "staged/"] {
        assert!(
            !cleanup_run.contains(banned),
            "cleanup must not select assets by {banned}"
        );
    }
    // The upload records each name before uploading, skips existing names, and never clobbers.
    let upload_run = steps[upload]["run"].as_str().unwrap();
    assert!(upload_run.contains(">> \"$RUNNER_TEMP/uploaded.txt\""));
    assert!(upload_run.contains("grep -Fxq") && upload_run.contains("continue"));
    assert!(
        !upload_run.contains("--clobber"),
        "an existing asset is skipped, never overwritten"
    );
    assert!(
        upload_run.find("uploaded.txt\"\n").unwrap_or(0)
            < upload_run.find("gh release upload").unwrap(),
        "record before upload"
    );
    // Runs queue; a half-published release is never cancelled.
    assert_eq!(
        wf["jobs"]["dev-publish"]["concurrency"]["cancel-in-progress"].as_bool(),
        Some(false)
    );
}

/// Binds the registry rule: nothing in the dev jobs of ci.yml publishes to a package index.
// frob:ticket 01M4069YQHN3EMTKR3RNE8Z036
#[test]
fn nothing_is_published_to_pypi_or_crates_io() {
    let wf = dev();
    let text: String = DEV_JOBS
        .iter()
        .map(|j| serde_saphyr::to_string(&wf["jobs"][*j]).unwrap())
        .collect();
    for banned in [
        "uv publish",
        "cargo publish",
        "cargo dev publish",
        "pypi-publish",
        "twine",
        "maturin publish",
        "crates-io-auth-action",
        "id-token",
        "CARGO_REGISTRY_TOKEN",
        "environment:",
    ] {
        assert!(
            !text.contains(banned),
            "the dev jobs must not contain {banned:?}"
        );
    }
    // The dev jobs stay out of the tag-triggered release workflow's territory.
    assert!(!text.contains("frob-v*"));
}
