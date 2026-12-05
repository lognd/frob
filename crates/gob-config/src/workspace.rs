//! Nested config discovery: a nested `grimble.toml` loads only when the root
//! manifest lists its directory in `[workspace] members` (security.md 2.9).
//!
//! Discovery never walks the tree, so vendored, ignored and submodule
//! directories cannot trigger nested loading unless explicitly listed.

use std::path::{Component, Path, PathBuf};

use crate::ConfigError;

/// Parse the manifest text as TOML, reporting failures against `root`.
fn parse_manifest(root: &Path, manifest: &str) -> Result<toml::Table, ConfigError> {
    manifest
        .parse()
        .map_err(|e: toml::de::Error| ConfigError::Parse {
            path: root.to_path_buf(),
            message: e.to_string(),
        })
}

/// Expand `[workspace] members` of the manifest text into directories under `root`.
///
/// Entries are relative directories; a trailing `/*` lists the immediate child
/// directories. Absolute paths and `..` components are rejected.
///
/// # Errors
/// [`ConfigError`] when the manifest is not valid TOML, `members` is malformed,
/// an entry escapes the root, or a wildcard directory cannot be read.
// frob:ticket 01M91ZM044E5691H8X0D47QV19
// frob:ticket 01M92QZBSBJJ7KM2W2WJ8C1AXW
pub fn workspace_members(root: &Path, manifest: &str) -> Result<Vec<PathBuf>, ConfigError> {
    let table = parse_manifest(root, manifest)?;
    let invalid = |message: String| ConfigError::Invalid {
        table: "workspace".to_owned(),
        message,
    };
    let Some(ws) = table.get("workspace") else {
        return Ok(Vec::new());
    };
    let members = ws
        .get("members")
        .map(|m| {
            m.as_array()
                .ok_or_else(|| invalid("`members` must be an array".to_owned()))
        })
        .transpose()?;
    let mut out = Vec::new();
    for entry in members.into_iter().flatten() {
        let text = entry
            .as_str()
            .ok_or_else(|| invalid("`members` entries must be strings".to_owned()))?;
        out.extend(expand_member(root, text)?);
    }
    out = distinct_members(root, out);
    tracing::debug!(count = out.len(), "workspace members expanded");
    Ok(out)
}

/// `dirs` without the root itself and without repeats (a directory listed twice, with a `./` prefix, or also matched by a wildcard), first occurrence kept.
// frob:ticket 01M92QZBSBJJ7KM2W2WJ8C1AXW
fn distinct_members(root: &Path, dirs: Vec<PathBuf>) -> Vec<PathBuf> {
    let mut seen = std::collections::BTreeSet::new();
    dirs.into_iter()
        .filter(|d| d != root && seen.insert(d.clone()))
        .collect()
}

/// The directories one `members` entry names: the directory itself, or its children for `/*`.
// frob:ticket 01M91ZM044E5691H8X0D47QV19
fn expand_member(root: &Path, text: &str) -> Result<Vec<PathBuf>, ConfigError> {
    let invalid = |message: String| ConfigError::Invalid {
        table: "workspace".to_owned(),
        message,
    };
    let (dir, wildcard) = member_dir(root, text).map_err(invalid)?;
    if let Some(link) = first_symlink(root, &dir)? {
        tracing::warn!(member = text, link = ?link, "workspace member goes through a symlink; rejected");
        return Err(ConfigError::Invalid {
            table: "workspace".to_owned(),
            message: format!(
                "member `{text}` goes through a symlink, which could load a config from outside the root"
            ),
        });
    }
    if wildcard {
        child_dirs(&dir)
    } else {
        Ok(vec![dir])
    }
}

// frob:ticket 01M92QZBSBJJ7KM2W2WJ8C1AXW
/// The directory a `members` entry names under `root`, and whether it ends in `/*`; the message names a root escape.
fn member_dir(root: &Path, text: &str) -> Result<(PathBuf, bool), String> {
    let (base, wildcard) = match text.strip_suffix("/*") {
        Some(base) => (base, true),
        None => (text, false),
    };
    let rel = Path::new(base);
    if rel
        .components()
        .any(|c| !matches!(c, Component::Normal(_) | Component::CurDir))
    {
        tracing::warn!(member = text, "workspace member escapes the root; rejected");
        return Err(format!(
            "member `{text}` must be a relative path inside the root"
        ));
    }
    let plain: PathBuf = rel.components().collect();
    Ok((root.join(plain), wildcard))
}

/// Directories whose nested `file_name` config loads as its own root: listed members that contain it.
///
/// # Errors
/// [`ConfigError`] when the root manifest cannot be read or its members are invalid.
pub fn nested_config_dirs(root: &Path, file_name: &str) -> Result<Vec<PathBuf>, ConfigError> {
    let manifest_path = root.join(file_name);
    let text = match gob_fs::read_regular_capped(&manifest_path, gob_fs::MAX_CONFIG_BYTES) {
        Ok(Some(text)) => text,
        Ok(None) => return Ok(Vec::new()),
        Err(source) => {
            return Err(ConfigError::Io {
                path: manifest_path,
                source,
            });
        }
    };
    let dirs = workspace_members(root, &text)?
        .into_iter()
        .map(|d| has_regular_file(&d, file_name).map(|has| has.then_some(d)))
        .collect::<Result<Vec<_>, _>>()?
        .into_iter()
        .flatten()
        .collect::<Vec<_>>();
    for d in &dirs {
        tracing::debug!(dir = ?d, "nested config accepted via workspace members");
    }
    Ok(dirs)
}

/// The first symlink on the path from `root` down to `dir` (both under `root`), or `None`; a missing component ends the walk.
// frob:ticket 01M91ZM044E5691H8X0D47QV19
fn first_symlink(root: &Path, dir: &Path) -> Result<Option<PathBuf>, ConfigError> {
    let rel = dir.strip_prefix(root).unwrap_or(dir);
    let mut at = root.to_path_buf();
    for part in rel.components() {
        at.push(part);
        match std::fs::symlink_metadata(&at) {
            Ok(meta) if meta.file_type().is_symlink() => return Ok(Some(at)),
            Ok(_) => {}
            Err(e) if e.kind() == std::io::ErrorKind::NotFound => return Ok(None),
            Err(source) => return Err(ConfigError::Io { path: at, source }),
        }
    }
    Ok(None)
}

/// Whether `dir/file_name` is a regular file, not following a symlink; a missing file is `false`.
fn has_regular_file(dir: &Path, file_name: &str) -> Result<bool, ConfigError> {
    let path = dir.join(file_name);
    match std::fs::symlink_metadata(&path) {
        Ok(meta) => Ok(meta.file_type().is_file()),
        Err(e)
            if matches!(
                e.kind(),
                std::io::ErrorKind::NotFound | std::io::ErrorKind::NotADirectory
            ) =>
        {
            Ok(false)
        }
        Err(source) => Err(ConfigError::Io { path, source }),
    }
}

/// The sorted real subdirectories of `dir`; symlinked children are skipped (logged) and a read error is surfaced.
// frob:ticket 01M91ZM044E5691H8X0D47QV19
fn child_dirs(dir: &Path) -> Result<Vec<PathBuf>, ConfigError> {
    let io = |source| ConfigError::Io {
        path: dir.to_path_buf(),
        source,
    };
    let mut kids = Vec::new();
    for entry in std::fs::read_dir(dir).map_err(io)? {
        let entry = entry.map_err(io)?;
        let kind = entry.file_type().map_err(io)?;
        if kind.is_symlink() {
            tracing::warn!(entry = ?entry.path(), "workspace wildcard skips a symlinked entry");
        } else if kind.is_dir() {
            kids.push(entry.path());
        }
    }
    kids.sort();
    Ok(kids)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn tree(members: &str) -> tempfile::TempDir {
        let dir = tempfile::tempdir().unwrap();
        let root = dir.path();
        std::fs::write(
            root.join("grimble.toml"),
            format!("[workspace]\nmembers = [{members}]\n"),
        )
        .unwrap();
        std::fs::create_dir_all(root.join("vendor/dep")).unwrap();
        std::fs::write(root.join("vendor/dep/grimble.toml"), "").unwrap();
        dir
    }

    #[test]
    fn unlisted_vendored_config_is_not_loaded() {
        let dir = tree("");
        assert!(
            nested_config_dirs(dir.path(), "grimble.toml")
                .unwrap()
                .is_empty()
        );
    }

    #[test]
    fn listed_member_loads_as_its_own_root() {
        let dir = tree("\"vendor/dep\"");
        let got = nested_config_dirs(dir.path(), "grimble.toml").unwrap();
        assert_eq!(got, vec![dir.path().join("vendor/dep")]);
    }

    #[test]
    fn escaping_member_is_rejected() {
        let dir = tree("\"../x\"");
        assert!(matches!(
            nested_config_dirs(dir.path(), "grimble.toml"),
            Err(ConfigError::Invalid { .. })
        ));
    }

    #[test]
    fn an_oversized_root_manifest_is_an_io_error() {
        let dir = tempfile::tempdir().unwrap();
        let file = std::fs::File::create(dir.path().join("grimble.toml")).unwrap();
        file.set_len(gob_fs::MAX_CONFIG_BYTES + 1).unwrap();
        assert!(matches!(
            nested_config_dirs(dir.path(), "grimble.toml"),
            Err(ConfigError::Io { .. })
        ));
    }

    // frob:tests crates/gob-config/src/workspace.rs::first_symlink
    #[test]
    fn a_missing_member_has_no_symlink_and_loads_nothing() {
        let dir = tree("\"nope\"");
        assert!(
            nested_config_dirs(dir.path(), "grimble.toml")
                .unwrap()
                .is_empty()
        );
        assert_eq!(
            first_symlink(dir.path(), &dir.path().join("nope")).unwrap(),
            None
        );
    }

    // frob:tests crates/gob-config/src/workspace.rs::has_regular_file
    #[test]
    fn a_directory_named_like_the_config_is_not_a_config() {
        let dir = tree("\"vendor/dep\"");
        std::fs::remove_file(dir.path().join("vendor/dep/grimble.toml")).unwrap();
        std::fs::create_dir(dir.path().join("vendor/dep/grimble.toml")).unwrap();
        assert!(
            nested_config_dirs(dir.path(), "grimble.toml")
                .unwrap()
                .is_empty()
        );
    }

    // frob:tests crates/gob-config/src/workspace.rs::child_dirs
    #[test]
    fn a_wildcard_lists_real_subdirectories_only() {
        let dir = tree("\"vendor/*\"");
        std::fs::write(dir.path().join("vendor/file.txt"), "").unwrap();
        let got = nested_config_dirs(dir.path(), "grimble.toml").unwrap();
        assert_eq!(got, vec![dir.path().join("vendor/dep")]);
    }

    // frob:tests crates/gob-config/src/workspace.rs::distinct_members
    #[test]
    fn a_repeated_or_root_member_loads_once() {
        let list = r#""vendor/dep", "./vendor/dep", "vendor/*", ".", """#;
        let dir = tree(list);
        let got = nested_config_dirs(dir.path(), "grimble.toml").unwrap();
        assert_eq!(got, vec![dir.path().join("vendor/dep")]);
    }

    #[cfg(unix)]
    #[test]
    fn a_symlinked_member_is_rejected_and_a_symlinked_wildcard_entry_skipped() {
        let dir = tree("\"vendor/link\"");
        let outside = tempfile::tempdir().unwrap();
        std::fs::write(outside.path().join("grimble.toml"), "").unwrap();
        std::os::unix::fs::symlink(outside.path(), dir.path().join("vendor/link")).unwrap();
        assert!(matches!(
            nested_config_dirs(dir.path(), "grimble.toml"),
            Err(ConfigError::Invalid { .. })
        ));
        let wild = tree("\"vendor/*\"");
        std::os::unix::fs::symlink(outside.path(), wild.path().join("vendor/link")).unwrap();
        let got = nested_config_dirs(wild.path(), "grimble.toml").unwrap();
        assert_eq!(got, vec![wild.path().join("vendor/dep")]);
    }
}
