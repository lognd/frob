//! The commands land's lease and cleanliness refusals lead with, so no refusal names `frob land` again
//! (docs/design/shared/discoverability.md, slice DS13).
// frob:ticket 01MA5Z17XE8CJTEA2E22NTKGVJ

use std::collections::BTreeSet;
use std::path::Path;

use gob_diagnostics::{Refusal, RefusalClass, RemedyCommand};
use gob_git::{StatusEntry, StatusKind};
use gob_path::Shown;

/// Stable code of the refusal when no live lease of this actor covers the ticket.
pub const CODE_NOT_LEASED: &str = "E-LAND-NOT-LEASED";

/// The registry entry of [`CODE_NOT_LEASED`]: `frob explain E-LAND-NOT-LEASED` prints it.
pub const NOT_LEASED: gob_cli::ErrorDoc = gob_cli::ErrorDoc {
    code: CODE_NOT_LEASED,
    product: Some("frob"),
    summary: "The ticket to land holds no live lease of yours (never started, released, expired and taken, or leased by someone else); `frob work <ticket>` leases it, reusing its branch when one exists.",
    next: "work <ticket>",
    topic: "tickets",
};

gob_cli::error_docs!(NOT_LEASED);

/// How many dirty paths a refusal lists before it says "and N more".
const LIST_CAP: usize = 10;

/// Directory names whose untracked contents are build or tool output, never work to commit.
const BUILD_DIRS: &[&str] = &[
    "target",
    "node_modules",
    "dist",
    "build",
    "obj",
    "__pycache__",
    ".venv",
    ".pytest_cache",
    ".mypy_cache",
    ".tox",
    ".gradle",
    ".next",
];

/// `frob work <handle>`: lease the ticket (reusing its branch when one exists).
pub(crate) fn work_command(handle: &str) -> RemedyCommand {
    RemedyCommand::new("frob", "work").arg(handle)
}

/// An `E-LAND-NOT-LEASED` refusal saying `why`, whose next command is `frob work <handle>`.
pub(crate) fn not_leased(why: impl Into<String>, handle: &str) -> Refusal {
    Refusal::new(CODE_NOT_LEASED, RefusalClass::GuardNeedsAction, why)
        .with_command(work_command(handle))
}

/// The build directory (`target/`, `web/node_modules/`) holding the untracked `entry`, or `None`.
fn build_dir_of(entry: &StatusEntry) -> Option<String> {
    if entry.kind != StatusKind::Untracked {
        return None;
    }
    let parts: Vec<&str> = entry.path.split('/').collect();
    let dirs = if entry.path.ends_with('/') {
        &parts[..]
    } else {
        &parts[..parts.len().saturating_sub(1)]
    };
    let at = dirs.iter().position(|d| BUILD_DIRS.contains(d))?;
    Some(format!("{}/", dirs[..=at].join("/")))
}

/// The build directories among `dirty`: each holds untracked entries and no tracked change.
pub(crate) fn build_output_dirs(dirty: &[StatusEntry]) -> BTreeSet<String> {
    let candidates: BTreeSet<String> = dirty.iter().filter_map(build_dir_of).collect();
    candidates
        .into_iter()
        .filter(|dir| {
            !dirty
                .iter()
                .any(|e| e.kind != StatusKind::Untracked && e.path.starts_with(dir.as_str()))
        })
        .collect()
}

/// The dirty paths as one list: each build directory once, then the other paths up to [`LIST_CAP`].
fn listed_paths(dirty: &[StatusEntry], build: &BTreeSet<String>) -> String {
    let others: Vec<&str> = dirty
        .iter()
        .map(|e| e.path.as_str())
        .filter(|p| !build.iter().any(|d| p.starts_with(d.as_str())))
        .collect();
    let mut items: Vec<String> = build.iter().map(|d| format!("{d} (untracked)")).collect();
    items.extend(others.iter().take(LIST_CAP).map(|p| (*p).to_owned()));
    let more = others.len().saturating_sub(LIST_CAP);
    let listed = items.join(", ");
    if more > 0 {
        format!("{listed} and {more} more")
    } else {
        listed
    }
}

/// What to run for a dirty worktree at `p`: ignore the build directories in `build` first, then commit.
fn dirty_remedy(p: &str, build: &BTreeSet<String>) -> String {
    let commit = format!("`git -C \"{p}\" add -A`, then `git -C \"{p}\" commit -m <message>`");
    if build.is_empty() {
        return format!("run {commit}");
    }
    let dirs: Vec<&str> = build.iter().map(String::as_str).collect();
    format!(
        "add {} to {p}/.gitignore first (untracked build output is not work to commit), then run {commit}",
        dirs.join(" and ")
    )
}

/// The `E-LAND-DIRTY` refusal for the worktree at `wt_path` with the (non-empty) changes `dirty`.
pub(crate) fn dirty_refusal(wt_path: &Path, dirty: &[StatusEntry]) -> Refusal {
    let build = build_output_dirs(dirty);
    let mut message = format!(
        "{} has uncommitted changes: {}",
        Shown::of(wt_path),
        listed_paths(dirty, &build)
    );
    if !build.is_empty() {
        message.push_str(
            "; the untracked directories are build output, so ignore them rather than commit them",
        );
    }
    Refusal::new("E-LAND-DIRTY", RefusalClass::GuardNeedsAction, message)
        .with_remedy(dirty_remedy(&gob_path::forward_slashes(wt_path), &build))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn entry(path: &str, kind: StatusKind) -> StatusEntry {
        StatusEntry {
            path: path.to_owned(),
            kind,
            staged: false,
        }
    }

    // frob:tests crates/frob-land/src/remedies.rs::build_output_dirs
    // frob:tests crates/frob-land/src/remedies.rs::build_dir_of
    #[test]
    fn untracked_files_under_a_build_directory_name_it_once() {
        let dirty = [
            entry("target/debug/a.o", StatusKind::Untracked),
            entry("target/debug/b.o", StatusKind::Untracked),
            entry("web/node_modules/x/index.js", StatusKind::Untracked),
            entry("src/bin/tool.rs", StatusKind::Untracked),
        ];
        let dirs: Vec<String> = build_output_dirs(&dirty).into_iter().collect();
        assert_eq!(dirs, ["target/", "web/node_modules/"]);
    }

    // frob:tests crates/frob-land/src/remedies.rs::build_output_dirs
    #[test]
    fn a_build_directory_with_a_tracked_change_is_source_not_output() {
        let dirty = [
            entry("build/gen.py", StatusKind::Modified),
            entry("build/new.py", StatusKind::Untracked),
        ];
        assert!(build_output_dirs(&dirty).is_empty());
    }

    // frob:tests crates/frob-land/src/remedies.rs::dirty_refusal
    // frob:tests crates/frob-land/src/remedies.rs::dirty_remedy
    // frob:tests crates/frob-land/src/remedies.rs::listed_paths
    #[test]
    fn plain_dirty_paths_are_listed_and_committed() {
        let r = dirty_refusal(Path::new("/wt"), &[entry("src/a.rs", StatusKind::Modified)]);
        assert!(
            r.message.ends_with("uncommitted changes: src/a.rs"),
            "{}",
            r.message
        );
        let remedy = r.remedy.expect("remedy");
        assert!(remedy.starts_with("run `git -C"), "{remedy}");
    }

    // frob:tests crates/frob-land/src/remedies.rs::not_leased
    // frob:tests crates/frob-land/src/remedies.rs::work_command
    #[test]
    fn not_leased_points_at_work_not_land() {
        let r = not_leased("no lease", "~ABC");
        assert_eq!(r.code, CODE_NOT_LEASED);
        assert_eq!(r.remedy.as_deref(), Some("frob work ~ABC"));
        assert_eq!(r.next_command.expect("command").verb_path(), "work");
    }
}
