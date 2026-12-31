//! The pinned checker: a green full run on `dev-next` saves the self-check program and its cache.
// frob:ticket 01MANH33E5DDQ4264A0PW11PWV

use std::path::PathBuf;

fn root() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../..")
}

fn read(rel: &str) -> String {
    std::fs::read_to_string(root().join(rel))
        .unwrap()
        .replace("\r\n", "\n")
}

/// The text of the `pinned-checker` job (up to the next top-level job).
fn job() -> String {
    let ci = read(".github/workflows/ci.yml");
    let start = ci
        .find("\n  pinned-checker:\n")
        .expect("pinned-checker job");
    let rest = &ci[start + 1..];
    let end = rest[1..]
        .find("\n  dev-gate:")
        .or_else(|| rest[1..].find("\n  # Dev channel"))
        .map_or(rest.len(), |i| i + 1);
    rest[..end].to_owned()
}

// frob:ticket 01MANH33E5DDQ4264A0PW11PWV
#[test]
fn only_a_green_run_on_dev_next_saves_it() {
    let text = job();
    assert!(text.contains("needs: [ci-required]"), "{text}");
    assert!(
        text.contains("needs.ci-required.result == 'success'"),
        "{text}"
    );
    assert!(
        text.contains("github.ref == 'refs/heads/dev-next'"),
        "{text}"
    );
    assert!(!text.contains("pull_request"), "{text}");
}

// frob:ticket 01MANH33E5DDQ4264A0PW11PWV
#[test]
fn the_job_that_builds_it_does_not_use_the_shared_build_cache() {
    let text = job();
    for banned in [
        "sccache",
        "SCCACHE",
        "rust-cache",
        "RUSTC_WRAPPER",
        "actions/cache",
    ] {
        assert!(!text.contains(banned), "{banned} in the pinned-checker job");
    }
    assert!(text.contains("cargo build --release"), "{text}");
    assert!(text.contains("name: pinned"), "{text}");
}

// frob:ticket 01MANH33E5DDQ4264A0PW11PWV
#[test]
fn the_job_cannot_block_the_required_gate() {
    let ci = read(".github/workflows/ci.yml");
    let start = ci.find("\n  ci-required:\n").expect("ci-required");
    let block = &ci[start..];
    let needs = block
        .lines()
        .find(|l| l.trim_start().starts_with("needs:"))
        .unwrap();
    assert!(!needs.contains("pinned-checker"), "{needs}");
}

// frob:ticket 01MANH33E5DDQ4264A0PW11PWV
#[test]
fn a_missing_artifact_makes_the_caller_build_one_and_say_so() {
    let script = read(".github/scripts/fetch-pinned.sh");
    assert!(script.contains("no pinned checker found"), "{script}");
    assert!(script.contains("found=false"), "{script}");
    assert!(script.contains("--event push"), "{script}");
    assert!(script.contains("--branch dev-next"), "{script}");
}

// frob:ticket 01MANH33E5DDQ4264A0PW11PWV
#[test]
fn security_md_names_the_way_without_a_secret() {
    let text = read("docs/design/shared/security.md");
    assert!(
        text.contains("`pinned`"),
        "security.md 2.2 does not name the pinned artifact"
    );
}
