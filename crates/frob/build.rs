//! Bakes the build identity into `FROB_BUILD_VERSION` (the string `frob --version` prints).
//!
//! A release build (release profile, HEAD exactly on tag `frob-v<version>` or `v<version>`) and any build without a
//! git checkout (a packaged source tree) report the bare release version; every other build
//! reports `<version>-dev+<short sha>`, so two builds from different commits never share an
//! identity (~821FN00).

#![allow(
    clippy::print_stdout,
    reason = "cargo build-script protocol: directives are printed to stdout"
)]

use std::process::Command;

/// Stdout of `git <args>` when it succeeds and is non-empty.
fn git(args: &[&str]) -> Option<String> {
    let out = Command::new("git").args(args).output().ok()?;
    if !out.status.success() {
        return None;
    }
    let text = String::from_utf8_lossy(&out.stdout).trim().to_owned();
    if text.is_empty() { None } else { Some(text) }
}

/// Whether a release tag for `version` (`frob-v<version>`, or the bare `v<version>`; lightweight or
/// annotated) names exactly HEAD. Unlike `git describe --exact-match`, this still answers when HEAD
/// carries several tags.
// frob:ticket 01M93XVQYBJCZY14EN2PVJ78G1
fn head_is_tagged(version: &str) -> bool {
    let Some(head) = git(&["rev-parse", "HEAD"]) else {
        return false;
    };
    ["frob-v", "v"].iter().any(|prefix| {
        let tag = format!("refs/tags/{prefix}{version}^{{commit}}");
        git(&["rev-parse", "-q", "--verify", &tag]).is_some_and(|t| t == head)
    })
}

/// Ask cargo to rerun when HEAD or the branch it points at moves.
fn watch_head() {
    for spec in ["HEAD", "packed-refs", "refs/tags"] {
        if let Some(p) = git(&["rev-parse", "--git-path", spec]) {
            println!("cargo:rerun-if-changed={p}");
        }
    }
    if let Some(r) = git(&["symbolic-ref", "-q", "HEAD"])
        && let Some(p) = git(&["rev-parse", "--git-path", &r])
    {
        println!("cargo:rerun-if-changed={p}");
    }
    println!("cargo:rerun-if-env-changed=FROB_BUILD_ID");
}

// frob:ticket 01M9N1GDHZEJJE83AZY2VQ4D4F
fn main() {
    let version = std::env::var("CARGO_PKG_VERSION").unwrap_or_default();
    watch_head();
    // An explicit override (packagers without .git) wins.
    let sha = std::env::var("FROB_BUILD_ID")
        .ok()
        .filter(|s| !s.is_empty())
        .or_else(|| git(&["rev-parse", "--short=9", "HEAD"]));
    let release_profile = std::env::var("PROFILE").is_ok_and(|p| p == "release");
    let on_tag = head_is_tagged(&version);
    let full = match sha {
        Some(sha) if !(release_profile && on_tag) => format!("{version}-dev+{sha}"),
        _ => version,
    };
    println!("cargo:rustc-env=FROB_BUILD_VERSION={full}");
    // Full HEAD and checkout root, for the runtime stale-binary check (~CAT8CDF); empty when unknown.
    // frob:ticket 01M7AV6DHZ6KG77GJ74CAT8CDF
    let head = git(&["rev-parse", "HEAD"]).unwrap_or_default();
    let top = git(&["rev-parse", "--show-toplevel"]).unwrap_or_default();
    println!("cargo:rustc-env=FROB_BUILD_HEAD={head}");
    println!("cargo:rustc-env=FROB_BUILD_TOPLEVEL={top}");
    // Commit time of HEAD (unix seconds), for `frob self update` to order this build against a release
    // offline; empty when unknown (no git checkout).
    let committed = git(&["show", "-s", "--format=%ct", "HEAD"]).unwrap_or_default();
    println!("cargo:rustc-env=FROB_BUILD_COMMIT_TIME={committed}");
}
