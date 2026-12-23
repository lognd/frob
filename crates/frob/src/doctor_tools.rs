//! The "required tools" half of the `frob doctor` toolchain survey.
//!
//! Reads what the repository declares it runs: the `[[check.tool]]` stages (and their `requires` commands),
//! the `[evidence] allowed_tools` entries beyond the built-in providers, and `cargo-nextest` for a Rust root.
//! Each executable that is not on `PATH` becomes one `detected` row with an install hint. Nothing is run
//! (a repository-declared program is never executed by a bare `frob doctor`); `PATH` is only searched.

// frob:ticket 01MA2NMH5VJVNZD6QAG16QRTD6

use std::path::Path;

use crate::config::FrobConfig;
use crate::doctor::DetectedTool;

/// `[evidence] allowed_tools` names the built-in providers use; their tools are probed elsewhere in doctor.
const BUILTIN_ALLOWED: [&str; 7] = [
    "cargo", "git", "pytest", "vitest", "jest", "dotnet", "python",
];

// frob:ticket 01MA2NMH5VJVNZD6QAG16QRTD6
/// One executable a declaration needs: the program, the language label of its row, and why it is needed.
struct Declared {
    /// The program searched on `PATH`.
    tool: String,
    /// The row's `language` label (`check`, `evidence`, `rust`).
    kind: &'static str,
    /// Where it was declared, used in the install hint.
    reason: String,
}

// frob:ticket 01MA2NMH5VJVNZD6QAG16QRTD6
/// The executables the repository's declarations need, each program once.
fn declared(root: &Path, cfg: &FrobConfig) -> Vec<Declared> {
    let mut out: Vec<Declared> = Vec::new();
    let mut add = |tool: &str, kind: &'static str, reason: String| {
        if !tool.is_empty() && !out.iter().any(|d| d.tool == tool) {
            out.push(Declared {
                tool: tool.to_owned(),
                kind,
                reason,
            });
        }
    };
    if root.join("Cargo.toml").is_file() {
        add(
            "cargo-nextest",
            "rust",
            "`frob test run` and the nextest evidence provider run `cargo nextest`".to_owned(),
        );
    }
    for stage in &cfg.check.tool {
        let optional = if stage.optional {
            " (optional stage)"
        } else {
            ""
        };
        add(
            &stage.resolved().command,
            "check",
            format!("[[check.tool]] stage `{}`{optional} runs it", stage.name),
        );
        for line in &stage.requires {
            if let Some(program) = line.split_whitespace().next() {
                add(
                    program,
                    "check",
                    format!("[[check.tool]] stage `{}` requires `{line}`", stage.name),
                );
            }
        }
    }
    for name in &cfg.evidence.allowed_tools {
        if !BUILTIN_ALLOWED.contains(&name.as_str()) {
            add(
                name,
                "evidence",
                "[evidence] allowed_tools lists it for the `command` provider".to_owned(),
            );
        }
    }
    out
}

// frob:ticket 01MA2NMH5VJVNZD6QAG16QRTD6
/// The install hint for a missing `tool` declared for `reason`.
fn hint(tool: &str, reason: &str) -> String {
    let how = if tool == "cargo-nextest" {
        "`cargo install cargo-nextest --locked`".to_owned()
    } else {
        format!("install `{tool}` and put it on PATH, or remove the declaration from frob.toml")
    };
    format!("{reason}, but `{tool}` is not on PATH; remedy: {how}, then run `frob doctor` again")
}

// frob:ticket 01MA2NMH5VJVNZD6QAG16QRTD6
/// One `detected` row per declared executable that is not on `PATH`, with the install hint; none for a tool that is found.
pub(crate) fn missing_tools(root: &Path, cfg: &FrobConfig) -> Vec<DetectedTool> {
    declared(root, cfg)
        .into_iter()
        .filter(|d| which::which(&d.tool).is_err())
        .map(|d| DetectedTool {
            language: d.kind.to_owned(),
            remedy: Some(hint(&d.tool, &d.reason)),
            tool: d.tool,
            version: None,
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    fn cfg_with(toml: &str) -> FrobConfig {
        let dir = tempfile::tempdir().unwrap();
        std::fs::write(dir.path().join("frob.toml"), toml).unwrap();
        crate::workspace::load_config(dir.path()).unwrap()
    }

    // frob:tests crates/frob/src/doctor_tools.rs::missing_tools
    #[test]
    fn a_missing_check_tool_and_allowed_tool_are_listed_with_a_hint() {
        let cfg = cfg_with(
            "[[check.tool]]\nname = \"nosuchlint\"\ncommand = \"nosuchlint-xyz\"\nargs = []\n\n[evidence]\nallowed_tools = [\"cargo\", \"nosuchevid-xyz\"]\n",
        );
        let dir = tempfile::tempdir().unwrap();
        let rows = missing_tools(dir.path(), &cfg);
        let names: Vec<&str> = rows.iter().map(|r| r.tool.as_str()).collect();
        assert_eq!(names, ["nosuchlint-xyz", "nosuchevid-xyz"]);
        assert_eq!(rows[0].language, "check");
        assert_eq!(rows[1].language, "evidence");
        let remedy = rows[0].remedy.as_deref().unwrap();
        assert!(remedy.contains("nosuchlint") && remedy.contains("remedy:"));
        assert!(rows.iter().all(|r| r.version.is_none()));
    }

    // frob:tests crates/frob/src/doctor_tools.rs::declared
    #[test]
    fn builtin_providers_and_found_tools_are_not_listed() {
        let cfg = cfg_with("");
        let dir = tempfile::tempdir().unwrap();
        assert!(missing_tools(dir.path(), &cfg).is_empty());
        let names: Vec<String> = declared(dir.path(), &cfg)
            .into_iter()
            .map(|d| d.tool)
            .collect();
        assert!(names.is_empty(), "{names:?}");
    }

    // frob:tests crates/frob/src/doctor_tools.rs::declared
    #[test]
    fn a_rust_root_declares_cargo_nextest_and_requires_programs_count() {
        let cfg = cfg_with(
            "[[check.tool]]\nname = \"a\"\ncommand = \"git\"\nargs = []\nrequires = [\"nosuchbuild-xyz --all\"]\n",
        );
        let dir = tempfile::tempdir().unwrap();
        std::fs::write(dir.path().join("Cargo.toml"), "[package]\n").unwrap();
        let names: Vec<String> = declared(dir.path(), &cfg)
            .into_iter()
            .map(|d| d.tool)
            .collect();
        assert_eq!(names, ["cargo-nextest", "git", "nosuchbuild-xyz"]);
        assert!(hint("cargo-nextest", "why").contains("cargo install cargo-nextest"));
    }
}
