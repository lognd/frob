//! Stale-binary detection: warn when this binary was built from a commit other than the checkout's HEAD.
//!
//! The build script bakes the full HEAD sha and the checkout root; when `frob check` runs inside
//! that same checkout and HEAD has moved, findings may come from old code (the stale-binary false
//! findings of the audit, H4), so the check reports a loud warning first.

// frob:ticket 01M7AV6DHZ6KG77GJ74CAT8CDF

use std::path::{Path, PathBuf};

/// Full git sha this binary was built from; empty when built without git.
const BUILD_HEAD: &str = match option_env!("FROB_BUILD_HEAD") {
    Some(s) => s,
    None => "",
};
/// Checkout root this binary was built in; empty when built without git.
const BUILD_TOPLEVEL: &str = match option_env!("FROB_BUILD_TOPLEVEL") {
    Some(s) => s,
    None => "",
};

/// Warning text when `built` differs from `current` HEAD for a binary built from `top` and run in `root`.
pub(crate) fn stale_message(built: &str, top: &Path, root: &Path, current: &str) -> Option<String> {
    if built.is_empty() || top.as_os_str().is_empty() || built == current {
        return None;
    }
    let same = match (gob_fs::canonical(top), gob_fs::canonical(root)) {
        (Ok(a), Ok(b)) => a == b,
        _ => false,
    };
    same.then(|| {
        let short = |s: &str| s.chars().take(9).collect::<String>();
        format!(
            "this frob binary is STALE: built from {} but the checkout is at {}; rebuild before trusting findings",
            short(built),
            short(current)
        )
    })
}

/// HEAD sha of the repository at `root`, when git can report one.
fn head_of(root: &Path) -> Option<String> {
    let repo = gob_git::Repo::discover(root).ok()?;
    let oid = repo.head().ok()?.oid?;
    Some(oid.to_string())
}

/// The stale-binary warning for a run rooted at `root`, if this binary is out of date with its own checkout.
///
/// Two independent checks: the commit the binary was built from against HEAD, then the binary's
/// file time against the newest Rust source of the tree (which also catches uncommitted edits and
/// a `target/` binary of another checkout run here).
pub(crate) fn stale_warning(root: &Path) -> Option<String> {
    let msg = stale_head_warning(root).or_else(|| stale_mtime_warning(root));
    if let Some(m) = &msg {
        tracing::warn!(root = ?root, "{m}");
    }
    msg
}

// frob:ticket 01M9GMCYQXT2MM50G9BYKJM8ZF
/// The commit-based warning: the binary was built from another commit than the checkout's HEAD.
fn stale_head_warning(root: &Path) -> Option<String> {
    if BUILD_HEAD.is_empty() {
        return None;
    }
    stale_message(BUILD_HEAD, Path::new(BUILD_TOPLEVEL), root, &head_of(root)?)
}

// frob:ticket 01M9GMCYQXT2MM50G9BYKJM8ZF
/// The file-time warning: a cargo-built binary older than a Rust source under `root`'s `crates/`.
fn stale_mtime_warning(root: &Path) -> Option<String> {
    let exe = std::env::current_exe().ok()?;
    let built = exe_built_at(&exe)?;
    let newer = newer_source(root, built)?;
    Some(format!(
        "this frob binary is OLDER than the sources ({} changed after it was built); rebuild before trusting findings",
        gob_path::Shown::of(&newer)
    ))
}

// frob:ticket 01M9GMCYQXT2MM50G9BYKJM8ZF
/// When the cargo-built binary `exe` was written; `None` for any binary not under a `target/` directory (installed and released binaries are exempt).
fn exe_built_at(exe: &Path) -> Option<std::time::SystemTime> {
    exe.components()
        .any(|c| c.as_os_str() == "target")
        .then(|| std::fs::metadata(exe).and_then(|m| m.modified()).ok())?
}

// frob:ticket 01M9GMCYQXT2MM50G9BYKJM8ZF
/// The first `crates/*/src/**/*.rs` under `root` modified after `built`; `None` outside a frob source tree.
fn newer_source(root: &Path, built: std::time::SystemTime) -> Option<PathBuf> {
    let crates = root.join("crates");
    if !crates.join("frob").join("Cargo.toml").is_file() {
        return None;
    }
    let mut dirs: Vec<PathBuf> = std::fs::read_dir(&crates)
        .ok()?
        .flatten()
        .map(|e| e.path().join("src"))
        .collect();
    while let Some(dir) = dirs.pop() {
        let Ok(entries) = std::fs::read_dir(&dir) else {
            continue;
        };
        for entry in entries.flatten() {
            let path = entry.path();
            let Ok(meta) = entry.metadata() else { continue };
            if meta.is_dir() {
                dirs.push(path);
            } else if path.extension().is_some_and(|x| x == "rs")
                && meta.modified().is_ok_and(|t| t > built)
            {
                return Some(path);
            }
        }
    }
    None
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn differing_head_in_own_checkout_warns() {
        let d = tempfile::tempdir().unwrap();
        let top = d.path();
        let m = stale_message("aaaaaaaaaaaa", top, d.path(), "bbbbbbbbbbbb").unwrap();
        assert!(m.contains("STALE") && m.contains("aaaaaaaaa") && m.contains("bbbbbbbbb"));
    }

    /// A tree with `crates/frob/Cargo.toml` and one source file; returns the root and the source.
    fn tree() -> (tempfile::TempDir, PathBuf) {
        let d = tempfile::tempdir().unwrap();
        let src = d.path().join("crates").join("frob").join("src");
        std::fs::create_dir_all(&src).unwrap();
        std::fs::write(d.path().join("crates").join("frob").join("Cargo.toml"), "").unwrap();
        let file = src.join("lib.rs");
        std::fs::write(&file, "").unwrap();
        (d, file)
    }

    // frob:ticket 01M9GMCYQXT2MM50G9BYKJM8ZF
    // frob:tests crates/frob/src/stale.rs::newer_source
    #[test]
    fn a_source_newer_than_the_binary_is_found() {
        let (d, file) = tree();
        let built = std::fs::metadata(&file).unwrap().modified().unwrap();
        let later = built + std::time::Duration::from_secs(60);
        std::fs::File::options()
            .write(true)
            .open(&file)
            .unwrap()
            .set_modified(later)
            .unwrap();
        assert_eq!(newer_source(d.path(), built), Some(file));
    }

    // frob:ticket 01M9GMCYQXT2MM50G9BYKJM8ZF
    // frob:tests crates/frob/src/stale.rs::newer_source
    #[test]
    fn sources_not_newer_than_the_binary_are_quiet() {
        let (d, file) = tree();
        let built = std::fs::metadata(&file).unwrap().modified().unwrap();
        assert_eq!(newer_source(d.path(), built), None);
    }

    // frob:ticket 01M9GMCYQXT2MM50G9BYKJM8ZF
    // frob:tests crates/frob/src/stale.rs::newer_source
    #[test]
    fn a_directory_outside_a_frob_tree_is_quiet() {
        let other = tempfile::tempdir().unwrap();
        assert_eq!(newer_source(other.path(), std::time::UNIX_EPOCH), None);
    }

    // frob:ticket 01M9GMCYQXT2MM50G9BYKJM8ZF
    // frob:tests crates/frob/src/stale.rs::exe_built_at
    #[test]
    fn only_a_binary_under_target_has_a_build_time() {
        let d = tempfile::tempdir().unwrap();
        let installed = d.path().join("frob");
        std::fs::write(&installed, "").unwrap();
        assert_eq!(exe_built_at(&installed), None);
        let built = d.path().join("target").join("debug");
        std::fs::create_dir_all(&built).unwrap();
        std::fs::write(built.join("frob"), "").unwrap();
        assert!(exe_built_at(&built.join("frob")).is_some());
    }

    #[test]
    fn same_head_other_checkout_or_unknown_is_quiet() {
        let d = tempfile::tempdir().unwrap();
        let o = tempfile::tempdir().unwrap();
        let top = d.path();
        assert!(stale_message("aaa", top, d.path(), "aaa").is_none());
        assert!(stale_message("aaa", top, o.path(), "bbb").is_none());
        assert!(stale_message("", top, d.path(), "bbb").is_none());
        assert!(stale_message("aaa", Path::new(""), d.path(), "bbb").is_none());
    }
}
