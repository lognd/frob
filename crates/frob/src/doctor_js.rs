//! The JavaScript half of the `frob doctor` toolchain survey: `node` and the vitest or jest a repository declares.
//!
//! A runner is looked for the way a test run finds it: `node_modules/.bin/<name>` from the working directory up
//! to the repository root, else `<name>` on `PATH`. A declared runner that is not installed gets a remedy line.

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
/// The installed `node_modules/.bin/<name>` nearest `cwd` (up to `root`), when there is one.
fn local_bin(root: &Path, cwd: &Path, name: &str) -> Option<PathBuf> {
    gob_fs::node_modules_dirs(root, cwd)
        .into_iter()
        .find_map(|modules| {
            let bin = modules.join(".bin");
            [bin.join(name), bin.join(format!("{name}.cmd"))]
                .into_iter()
                .find(|c| c.is_file())
        })
}

// frob:ticket 01M9G9TGCR6ATKNGXNBYJZEH8P
/// The version line of runner `name`: the project's own install first, else `PATH`.
fn runner_version(runner: &Runner, root: &Path, cwd: &Path, name: &str) -> Option<String> {
    let program = match local_bin(root, cwd, name) {
        Some(path) => Program::Hook { path },
        None => Program::Tool {
            name: name.to_owned(),
        },
    };
    probe_with(runner, program, cwd, &["--version"])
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

    // frob:tests crates/frob/src/doctor_js.rs::local_bin
    #[test]
    fn the_projects_own_bin_directory_is_found_before_path() {
        let dir = tempfile::tempdir().unwrap();
        put(dir.path(), "node_modules/.bin/vitest.cmd", "");
        let found = local_bin(dir.path(), dir.path(), "vitest").unwrap();
        assert!(found.ends_with("vitest.cmd"));
        assert!(local_bin(dir.path(), dir.path(), "jest").is_none());
    }
}
