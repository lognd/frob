//! Lexical joins of repo-relative, forward-slash paths: no filesystem access, no symlink resolution.

use std::path::{Component, Path, PathBuf};

// frob:ticket 01M9GT8Z53NEEH4HFTJN81NSZS
/// The directory part of the repo-relative file path `path`; empty at the top.
pub fn dir_of(path: &str) -> &str {
    path.rsplit_once('/').map_or("", |(dir, _)| dir)
}

// frob:ticket 01M9GT8Z53NEEH4HFTJN81NSZS
/// `rel` resolved against the directory `base`, with `.` and empty segments dropped; `None` when a `..` climbs above the top.
pub fn normalize(base: &str, rel: &str) -> Option<String> {
    let mut parts: Vec<&str> = Vec::new();
    for seg in base.split('/').chain(rel.split('/')) {
        match seg {
            "" | "." => {}
            ".." => {
                parts.pop()?;
            }
            s => parts.push(s),
        }
    }
    Some(parts.join("/"))
}

// frob:ticket 01M9GT8Z53NEEH4HFTJN81NSZS
/// `rel` resolved against the directory `base` like [`normalize`], but a `..` that climbs above the top is kept in the result instead of failing.
pub fn normalize_keeping_parents(base: &str, rel: &str) -> String {
    let mut parts: Vec<&str> = base.split('/').filter(|p| !p.is_empty()).collect();
    for seg in rel.split('/') {
        match seg {
            "" | "." => {}
            ".." => {
                if parts.last().is_some_and(|p| *p != "..") {
                    parts.pop();
                } else {
                    parts.push("..");
                }
            }
            other => parts.push(other),
        }
    }
    parts.join("/")
}

// frob:ticket 01M9XB27J18XT5Z2DZDFD0M6GG
/// `rel` resolved against the directory `base` like [`normalize`], but a `..` that climbs above the top is dropped (the path stays at the top).
pub fn normalize_clamped(base: &str, rel: &str) -> String {
    let mut parts: Vec<&str> = Vec::new();
    for seg in base.split('/').chain(rel.split('/')) {
        match seg {
            "" | "." => {}
            ".." => {
                parts.pop();
            }
            s => parts.push(s),
        }
    }
    parts.join("/")
}

/// What a host-path fold does with a `..` that has nothing left to pop.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum AboveRoot {
    /// The fold fails (`None`).
    Refuse,
    /// The `..` is dropped; the path stays at its top.
    Drop,
    /// The `..` is kept in the result (never after a root or drive prefix).
    Keep,
}

// frob:ticket 01M9XB27J18XT5Z2DZDFD0M6GG
/// `path` with `.` and `..` components folded away, no filesystem access; a leading drive prefix and root are kept.
///
/// `above_root` says what a `..` with nothing to pop does; the result is `None` only under [`AboveRoot::Refuse`].
pub fn fold_path(path: &Path, above_root: AboveRoot) -> Option<PathBuf> {
    let mut out = PathBuf::new();
    for comp in path.components() {
        match comp {
            Component::CurDir => {}
            Component::ParentDir => match out.components().next_back() {
                Some(Component::Normal(_)) => {
                    out.pop();
                }
                last => match above_root {
                    AboveRoot::Refuse => return None,
                    AboveRoot::Drop => {}
                    AboveRoot::Keep => {
                        if !matches!(last, Some(Component::RootDir | Component::Prefix(_))) {
                            out.push("..");
                        }
                    }
                },
            },
            other => out.push(other.as_os_str()),
        }
    }
    Some(out)
}

// frob:ticket 01M9XB27J18XT5Z2DZDFD0M6GG
/// The link destination `rel` joined to the directory `base_dir` and folded; a leading `/` means the repository root.
///
/// Root and drive components are skipped; `None` when the result climbs above the top.
pub fn join_repo_relative(base_dir: &Path, rel: &str) -> Option<PathBuf> {
    let joined = match rel.strip_prefix('/') {
        Some(root_rel) => PathBuf::from(root_rel),
        None => base_dir.join(rel),
    };
    let mut out = PathBuf::new();
    for comp in joined.components() {
        match comp {
            Component::Normal(p) => out.push(p),
            Component::ParentDir if !out.pop() => return None,
            _ => {}
        }
    }
    Some(out)
}

#[cfg(test)]
mod tests {
    use super::*;

    // frob:ticket 01M9GT8Z53NEEH4HFTJN81NSZS
    // frob:tests crates/gob-path/src/lexical.rs::dir_of
    #[test]
    fn dir_of_is_the_part_before_the_last_slash() {
        assert_eq!(dir_of("a/b/c.md"), "a/b");
        assert_eq!(dir_of("c.md"), "");
    }

    // frob:ticket 01M9GT8Z53NEEH4HFTJN81NSZS
    // frob:tests crates/gob-path/src/lexical.rs::normalize
    #[test]
    fn normalize_resolves_dots_and_refuses_to_escape() {
        assert_eq!(normalize("docs/a", "../b.md").as_deref(), Some("docs/b.md"));
        assert_eq!(normalize("", "./x//y").as_deref(), Some("x/y"));
        assert_eq!(normalize("docs", "../../x"), None);
    }

    // frob:ticket 01M9GT8Z53NEEH4HFTJN81NSZS
    // frob:tests crates/gob-path/src/lexical.rs::normalize_keeping_parents
    #[test]
    fn normalize_keeping_parents_keeps_the_climb() {
        assert_eq!(
            normalize_keeping_parents("crates/a", "../b/x.rs"),
            "crates/b/x.rs"
        );
        assert_eq!(normalize_keeping_parents("a", "../../x"), "../x");
    }

    // frob:ticket 01M9XB27J18XT5Z2DZDFD0M6GG
    // frob:tests crates/gob-path/src/lexical.rs::normalize_clamped
    #[test]
    fn normalize_clamped_drops_the_climb() {
        assert_eq!(normalize_clamped("crates/a", "../b"), "crates/b");
        assert_eq!(normalize_clamped("a", "../../x"), "x");
        assert_eq!(normalize_clamped("", ""), "");
        assert_eq!(normalize_clamped("x", "/abs/./y"), "x/abs/y");
    }

    // frob:ticket 01M9XB27J18XT5Z2DZDFD0M6GG
    // frob:tests crates/gob-path/src/lexical.rs::fold_path
    #[test]
    fn fold_path_applies_the_named_policy_above_the_top() {
        let p = Path::new("a/../../b/./c");
        assert_eq!(fold_path(p, AboveRoot::Refuse), None);
        assert_eq!(fold_path(p, AboveRoot::Drop), Some(PathBuf::from("b/c")));
        assert_eq!(fold_path(p, AboveRoot::Keep), Some(PathBuf::from("../b/c")));
        assert_eq!(
            fold_path(Path::new("../../x"), AboveRoot::Keep),
            Some(PathBuf::from("../../x"))
        );
        assert_eq!(
            fold_path(Path::new(""), AboveRoot::Refuse),
            Some(PathBuf::new())
        );
    }

    // frob:ticket 01M9XB27J18XT5Z2DZDFD0M6GG
    // frob:tests crates/gob-path/src/lexical.rs::fold_path
    #[test]
    fn fold_path_never_climbs_past_an_absolute_root() {
        let root = if cfg!(windows) {
            concat!("C", ":\\")
        } else {
            "/"
        };
        let abs = Path::new(root).join("a/../../b");
        let expect = Path::new(root).join("b");
        assert_eq!(fold_path(&abs, AboveRoot::Drop), Some(expect.clone()));
        assert_eq!(fold_path(&abs, AboveRoot::Keep), Some(expect));
        assert_eq!(fold_path(&abs, AboveRoot::Refuse), None);
    }

    // frob:ticket 01M9XB27J18XT5Z2DZDFD0M6GG
    // frob:tests crates/gob-path/src/lexical.rs::join_repo_relative
    #[test]
    fn join_repo_relative_refuses_above_the_top_and_roots_a_leading_slash() {
        assert_eq!(
            join_repo_relative(Path::new("docs/a"), "../b.md"),
            Some(PathBuf::from("docs/b.md"))
        );
        assert_eq!(join_repo_relative(Path::new("docs"), "../../x"), None);
        assert_eq!(
            join_repo_relative(Path::new("docs"), "/top/x.md"),
            Some(PathBuf::from("top/x.md"))
        );
        assert_eq!(join_repo_relative(Path::new(""), ""), Some(PathBuf::new()));
    }
}
