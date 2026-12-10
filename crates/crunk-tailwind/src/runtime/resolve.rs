//! Finding the project's own `tailwindcss` install and reading its version.
//!
//! The search walks `node_modules` from the project root upward, nearest first, like Node's own
//! `require` resolution, but stops at the repository root (the nearest ancestor with a `.git`),
//! so a hoisted monorepo install resolves while a `tailwindcss` outside the repository is never
//! executed. A global install is never used.

// frob:ticket 01M43ARYX61ESX3S9XG1WS0DQ4

use std::path::{Path, PathBuf};

use super::model::TailwindVersion;

// frob:ticket 01M9GN6JD8S8WNJ4C3E4VANGFE
/// The directories the search visits: `start` and each ancestor up to and including the first
/// one holding a `.git` entry (the repository root). Without a repository root nothing above
/// `start` is visited, so a `tailwindcss` outside the project is never executed.
fn search_dirs(start: &Path) -> Vec<&Path> {
    let mut dirs = Vec::new();
    for dir in start.ancestors() {
        dirs.push(dir);
        if dir.join(".git").exists() {
            return dirs;
        }
    }
    dirs.truncate(1);
    dirs
}

// frob:ticket 01M9GN6JD8S8WNJ4C3E4VANGFE
/// The nearest `node_modules/tailwindcss` directory (one holding a `package.json`) at or above
/// `project_root`, never above the repository root (the nearest ancestor holding `.git`), or
/// `None`.
pub fn find_tailwindcss_dir(project_root: &Path) -> Option<PathBuf> {
    let start = gob_exec::canonical(project_root).unwrap_or_else(|_| project_root.to_path_buf());
    for dir in search_dirs(&start) {
        let candidate = dir.join("node_modules").join("tailwindcss");
        if candidate.join("package.json").is_file() {
            tracing::debug!(dir = %candidate.display(), "tailwindcss resolved");
            return Some(candidate);
        }
    }
    tracing::debug!(root = %project_root.display(), "no tailwindcss found walking up");
    None
}

// frob:ticket 01M91A83MWN5NA83SQPPAXDBY6
/// The `version` string of `<tailwindcss_dir>/package.json`.
///
/// # Errors
///
/// A description when the file is missing, not JSON, or has no string `version`.
pub fn read_version(tailwindcss_dir: &Path) -> Result<String, String> {
    let path = tailwindcss_dir.join("package.json");
    let text = gob_fs::read_regular_capped(&path, gob_fs::MAX_CONFIG_BYTES)
        .map_err(|e| format!("cannot read {}: {e}", path.display()))?
        .ok_or_else(|| format!("cannot read {}: not found", path.display()))?;
    let json: serde_json::Value =
        serde_json::from_str(&text).map_err(|e| format!("{} is not JSON: {e}", path.display()))?;
    json.get("version")
        .and_then(serde_json::Value::as_str)
        .map(str::to_owned)
        .ok_or_else(|| format!("{} has no `version` field", path.display()))
}

/// The leading integer of a semver string (`4.3.3` is 4), or `None` when it is not digits.
pub fn major_of(version: &str) -> Option<u64> {
    version.split('.').next()?.parse().ok()
}

/// The supported [`TailwindVersion`] of a major number.
pub fn version_of_major(major: u64) -> Option<TailwindVersion> {
    match major {
        3 => Some(TailwindVersion::V3),
        4 => Some(TailwindVersion::V4),
        _ => None,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    // frob:tests crates/crunk-tailwind/src/runtime/resolve.rs::major_of
    // frob:tests crates/crunk-tailwind/src/runtime/resolve.rs::version_of_major
    #[test]
    fn majors_map_to_supported_versions_only() {
        assert_eq!(major_of("4.3.3"), Some(4));
        assert_eq!(major_of("next"), None);
        assert_eq!(version_of_major(3), Some(TailwindVersion::V3));
        assert_eq!(version_of_major(4), Some(TailwindVersion::V4));
        assert_eq!(version_of_major(2), None);
    }

    fn install_tailwind(at: &Path) {
        let tw = at.join("node_modules/tailwindcss");
        std::fs::create_dir_all(&tw).unwrap();
        std::fs::write(tw.join("package.json"), "{\"version\":\"4.1.0\"}").unwrap();
    }

    // frob:ticket 01M9GN6JD8S8WNJ4C3E4VANGFE
    // frob:tests crates/crunk-tailwind/src/runtime/resolve.rs::find_tailwindcss_dir
    #[test]
    fn an_install_above_the_repository_root_is_never_found() {
        let outer = tempfile::tempdir().unwrap();
        install_tailwind(outer.path());
        let repo = outer.path().join("repo");
        std::fs::create_dir_all(repo.join(".git")).unwrap();
        let nested = repo.join("packages/web");
        std::fs::create_dir_all(&nested).unwrap();
        assert_eq!(find_tailwindcss_dir(&nested), None);
    }

    // frob:ticket 01M9GN6JD8S8WNJ4C3E4VANGFE
    // frob:tests crates/crunk-tailwind/src/runtime/resolve.rs::find_tailwindcss_dir
    #[test]
    fn without_a_repository_root_only_the_project_directory_is_searched() {
        let outer = tempfile::tempdir().unwrap();
        install_tailwind(outer.path());
        let nested = outer.path().join("project");
        std::fs::create_dir_all(&nested).unwrap();
        assert_eq!(find_tailwindcss_dir(&nested), None);
        install_tailwind(&nested);
        assert!(find_tailwindcss_dir(&nested).is_some());
    }

    // frob:tests crates/crunk-tailwind/src/runtime/resolve.rs::find_tailwindcss_dir
    // frob:tests crates/crunk-tailwind/src/runtime/resolve.rs::read_version
    #[test]
    fn the_nearest_hoisted_install_is_found_walking_up() {
        let root = tempfile::tempdir().unwrap();
        std::fs::create_dir(root.path().join(".git")).unwrap();
        let nested = root.path().join("packages/web");
        std::fs::create_dir_all(&nested).unwrap();
        let tw = root.path().join("node_modules/tailwindcss");
        std::fs::create_dir_all(&tw).unwrap();
        std::fs::write(tw.join("package.json"), "{\"version\":\"4.1.0\"}").unwrap();
        let found = find_tailwindcss_dir(&nested).expect("hoisted install is found");
        assert_eq!(read_version(&found).unwrap(), "4.1.0");
        std::fs::write(tw.join("package.json"), "not json").unwrap();
        assert!(read_version(&tw).unwrap_err().contains("not JSON"));
    }

    // frob:tests crates/crunk-tailwind/src/runtime/resolve.rs::read_version
    #[test]
    fn a_directory_named_package_json_is_not_read() {
        let root = tempfile::tempdir().unwrap();
        std::fs::create_dir(root.path().join("package.json")).unwrap();
        assert!(
            read_version(root.path())
                .unwrap_err()
                .contains("cannot read")
        );
    }
}
