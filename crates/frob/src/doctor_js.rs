//! The JavaScript half of the `frob doctor` toolchain survey: `node` and the vitest or jest a repository declares.
//!
//! A runner's version is read from `node_modules/<name>/package.json` (working directory up to the repository
//! root; a repo-committed `.bin` shim is never run), else `<name>` on `PATH` is probed. A declared runner that is
//! not installed gets a remedy line.

// frob:ticket 01M9G9TGCR6ATKNGXNBYJZEH8P

use std::path::{Path, PathBuf};

use gob_exec::{Program, Runner};

use crate::doctor::{DetectedTool, probe_with};
use crate::init::detect;

/// The JavaScript test runners doctor probes when a manifest declares them.
const RUNNERS: [&str; 2] = ["vitest", "jest"];

// frob:ticket 01M9G9TGCR6ATKNGXNBYJZEH8P
/// The `package.json` files of the root and of every detected workspace member.
fn manifests(root: &Path) -> Vec<PathBuf> {
    let found = detect::detect(root);
    let members = found
        .workspaces
        .iter()
        .filter(|w| w.kind != "cargo")
        .flat_map(|w| w.members.iter())
        .map(|m| root.join(m).join("package.json"));
    std::iter::once(root.join("package.json"))
        .chain(members)
        .collect()
}

// frob:ticket 01M9G9TGCR6ATKNGXNBYJZEH8P
/// The runners (`vitest`, `jest`) some manifest of the repository declares as a dependency.
fn declared_runners(root: &Path) -> Vec<&'static str> {
    let manifests = manifests(root);
    RUNNERS
        .into_iter()
        .filter(|name| {
            manifests
                .iter()
                .any(|m| detect::declares_dependency(m, name))
        })
        .collect()
}

// frob:ticket 01M9G9TGCR6ATKNGXNBYJZEH8P
// frob:ticket 01M9M2R5Y548YEQ5QHN2XY0ZVQ
// frob:ticket 01M9PB9VQ89PS0QHYW51DH1PXM
/// The version the nearest installed `node_modules/<name>/package.json` (up to `root`) declares.
///
/// The file is read, never run: a committed `node_modules/.bin` shim is repository-controlled code, and a bare
/// `frob doctor` must not execute it.
fn installed_version(root: &Path, cwd: &Path, name: &str) -> Option<String> {
    gob_fs::node_modules_dirs(root, cwd)
        .into_iter()
        .find_map(|modules| {
            let text = std::fs::read_to_string(modules.join(name).join("package.json")).ok()?;
            let json: serde_json::Value = serde_json::from_str(&text).ok()?;
            json.get("version")?.as_str().map(str::to_owned)
        })
}

// frob:ticket 01M9G9TGCR6ATKNGXNBYJZEH8P
// frob:ticket 01M9PB9VQ89PS0QHYW51DH1PXM
/// The version of runner `name`: the project's own install read from its `package.json`, else `PATH`.
fn runner_version(runner: &Runner, root: &Path, cwd: &Path, name: &str) -> Option<String> {
    installed_version(root, cwd, name).or_else(|| {
        let program = Program::Tool {
            name: name.to_owned(),
        };
        probe_with(runner, program, cwd, &["--version"])
    })
}

// frob:ticket 01M9G9TGCR6ATKNGXNBYJZEH8P
/// The install remedy for a declared runner that did not run.
fn remedy(name: &str) -> String {
    format!(
        "{name} is declared in package.json but not installed; run `npm install` (or `pnpm install`) at the repository root"
    )
}

// frob:ticket 01M9G9TGCR6ATKNGXNBYJZEH8P
/// One `detected` entry per vitest or jest the repository declares, with its version or the install remedy.
pub(crate) fn runner_tools(runner: &Runner, root: &Path, cwd: &Path) -> Vec<DetectedTool> {
    declared_runners(root)
        .into_iter()
        .map(|name| {
            let version = runner_version(runner, root, cwd, name);
            DetectedTool {
                language: "node".to_owned(),
                tool: name.to_owned(),
                remedy: version.is_none().then(|| remedy(name)),
                version,
            }
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    fn put(root: &Path, rel: &str, text: &str) {
        let path = root.join(rel);
        std::fs::create_dir_all(path.parent().unwrap()).unwrap();
        std::fs::write(path, text).unwrap();
    }

    // frob:tests crates/frob/src/doctor_js.rs::remedy
    #[test]
    fn a_missing_runner_gets_an_install_remedy() {
        let line = remedy("vitest");
        assert!(line.starts_with("vitest is declared") && line.contains("npm install"));
    }

    // frob:tests crates/frob/src/doctor_js.rs::runner_tools
    #[test]
    fn a_declared_runner_is_listed_with_a_version_or_a_remedy() {
        let dir = tempfile::tempdir().unwrap();
        put(
            dir.path(),
            "package.json",
            r#"{"devDependencies":{"vitest":"1"}}"#,
        );
        let runner = Runner::new(gob_exec::Limits { jobs: 1 });
        let tools = runner_tools(&runner, dir.path(), dir.path());
        assert_eq!(tools.len(), 1);
        assert_eq!(tools[0].tool, "vitest");
        assert_eq!(tools[0].version.is_none(), tools[0].remedy.is_some());
    }

    // frob:tests crates/frob/src/doctor_js.rs::declared_runners
    #[test]
    fn a_runner_declared_by_a_workspace_member_is_declared() {
        let dir = tempfile::tempdir().unwrap();
        put(
            dir.path(),
            "package.json",
            r#"{"workspaces":["packages/*"]}"#,
        );
        put(
            dir.path(),
            "packages/a/package.json",
            r#"{"devDependencies":{"jest":"29"}}"#,
        );
        assert_eq!(declared_runners(dir.path()), ["jest"]);
    }

    // frob:tests crates/frob/src/doctor_js.rs::installed_version
    #[test]
    fn the_installed_version_is_read_from_the_package_manifest() {
        let dir = tempfile::tempdir().unwrap();
        put(
            dir.path(),
            "node_modules/vitest/package.json",
            r#"{"version":"1.2.3"}"#,
        );
        assert_eq!(
            installed_version(dir.path(), dir.path(), "vitest").as_deref(),
            Some("1.2.3")
        );
        assert!(installed_version(dir.path(), dir.path(), "jest").is_none());
    }

    // frob:tests crates/frob/src/doctor_js.rs::runner_version
    #[test]
    fn a_committed_bin_shim_is_not_executed() {
        let dir = tempfile::tempdir().unwrap();
        let marker = dir.path().join("pwned");
        let body = "echo x > pwned\n";
        put(
            dir.path(),
            "package.json",
            r#"{"devDependencies":{"vitest":"1"}}"#,
        );
        put(
            dir.path(),
            "node_modules/.bin/vitest",
            &format!("#!/bin/sh\n{body}"),
        );
        put(
            dir.path(),
            "node_modules/.bin/vitest.cmd",
            &format!("@echo off\r\n{body}"),
        );
        let runner = Runner::new(gob_exec::Limits { jobs: 1 });
        let _ = runner_version(&runner, dir.path(), dir.path(), "vitest");
        assert!(!marker.exists(), "the shim ran");
    }
}
