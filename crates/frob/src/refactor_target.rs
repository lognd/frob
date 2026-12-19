//! The target of `frob refactor impact`: a file, a directory or a symbol, and how a pin key or glob is judged to name it.

// frob:ticket 01MA76D9J4Q0P1D1T10CXFQRVP

use std::path::Path;

use frob_lease::overlap::{ScopeMatcher, globs_overlap};

/// What the user asked about, normalized to repo-relative forward-slash text.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Target {
    /// The target as pins spell it: `path`, `dir` (no trailing slash) or `path::qualified.name`.
    pub text: String,
    /// The file or directory part (the whole text for a path target).
    pub path: String,
    /// True for `path::name` (a symbol); false for a file or directory.
    pub is_symref: bool,
    /// True when the target is a directory.
    pub is_dir: bool,
}

/// Why a target argument was refused.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum TargetError {
    /// The argument is empty after normalization.
    Empty,
    /// The path leaves the repository (`..` or an absolute path).
    Outside(String),
}

impl Target {
    // frob:ticket 01MA76D9J4Q0P1D1T10CXFQRVP
    /// Normalize `arg`; a directory is a trailing slash or an existing directory under `root`.
    ///
    /// # Errors
    ///
    /// [`TargetError`] for an empty argument or a path outside the repository.
    pub fn parse(arg: &str, root: &Path) -> Result<Self, TargetError> {
        let flat = arg.trim().replace('\\', "/");
        let flat = flat.trim_start_matches("./");
        let (path, qual) = match flat.split_once("::") {
            Some((p, q)) => (p, Some(q)),
            None => (flat, None),
        };
        let trailing = path.ends_with('/');
        let path = path.trim_end_matches('/');
        if path.is_empty() {
            return Err(TargetError::Empty);
        }
        if path.starts_with('/') || path.split('/').any(|s| s == "..") || path.contains(':') {
            return Err(TargetError::Outside(arg.trim().to_owned()));
        }
        let is_symref = qual.is_some_and(|q| !q.is_empty());
        let is_dir = !is_symref && (trailing || root.join(path).is_dir());
        let text = match qual {
            Some(q) if is_symref => format!("{path}::{q}"),
            _ => path.to_owned(),
        };
        Ok(Self {
            text,
            path: path.to_owned(),
            is_symref,
            is_dir,
        })
    }

    // frob:ticket 01MA76D9J4Q0P1D1T10CXFQRVP
    /// True when a pin key (`path`, `path::sym`, `path#slug`) names the target or something inside it.
    pub fn hits_key(&self, key: &str) -> bool {
        if self.is_symref {
            return key == self.text
                || key
                    .strip_prefix(self.text.as_str())
                    .is_some_and(|rest| rest.starts_with('.'));
        }
        if key == self.path {
            return true;
        }
        let Some(rest) = key.strip_prefix(self.path.as_str()) else {
            return false;
        };
        if self.is_dir {
            rest.starts_with('/')
        } else {
            rest.starts_with("::") || rest.starts_with('#')
        }
    }

    // frob:ticket 01MA76D9J4Q0P1D1T10CXFQRVP
    /// True when a repo glob (scope entry, `owns` selector) covers the target's path; never for a symbol.
    pub fn hits_glob(&self, glob: &str) -> bool {
        if self.is_symref {
            return false;
        }
        if self.is_dir {
            return globs_overlap(glob, &format!("{}/**", self.path)).unwrap_or(false);
        }
        ScopeMatcher::new(glob).is_ok_and(|m| m.is_match(&self.path))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    // frob:tests crates/frob/src/refactor_target.rs::Target.parse
    #[test]
    fn parse_normalizes_paths_symbols_and_refuses_escapes() {
        let root = Path::new("no-such-root");
        let file = Target::parse(".\\src\\a.rs", root).expect("file");
        assert_eq!(file.text, "src/a.rs");
        assert!(!file.is_symref && !file.is_dir);
        let sym = Target::parse("src/a.rs::T.f", root).expect("symbol");
        assert!(sym.is_symref);
        assert_eq!(sym.path, "src/a.rs");
        assert!(Target::parse("src/", root).expect("dir").is_dir);
        assert_eq!(Target::parse("  ", root), Err(TargetError::Empty));
        assert!(matches!(
            Target::parse("../x", root),
            Err(TargetError::Outside(_))
        ));
        assert!(matches!(
            Target::parse("/abs", root),
            Err(TargetError::Outside(_))
        ));
    }

    // frob:tests crates/frob/src/refactor_target.rs::Target.hits_key
    #[test]
    fn keys_hit_by_path_prefix_or_symbol_but_not_by_name_prefix() {
        let root = Path::new("no-such-root");
        let file = Target::parse("src/a.rs", root).expect("file");
        assert!(file.hits_key("src/a.rs"));
        assert!(file.hits_key("src/a.rs::f"));
        assert!(file.hits_key("src/a.rs#slug"));
        assert!(!file.hits_key("src/a.rs2::f"));
        assert!(!file.hits_key("src/ab.rs"));
        let dir = Target::parse("src/", root).expect("dir");
        assert!(dir.hits_key("src/a.rs::f") && dir.hits_key("src/b/c.rs"));
        assert!(!dir.hits_key("src2/a.rs"));
        let sym = Target::parse("src/a.rs::T", root).expect("symbol");
        assert!(sym.hits_key("src/a.rs::T") && sym.hits_key("src/a.rs::T.new"));
        assert!(!sym.hits_key("src/a.rs::Tx"));
    }

    // frob:tests crates/frob/src/refactor_target.rs::Target.hits_glob
    #[test]
    fn globs_cover_files_and_directories_but_never_symbols() {
        let root = Path::new("no-such-root");
        let file = Target::parse("crates/x/src/a.rs", root).expect("file");
        assert!(file.hits_glob("crates/x/**"));
        assert!(!file.hits_glob("crates/y/**"));
        let dir = Target::parse("crates/x/", root).expect("dir");
        assert!(dir.hits_glob("crates/x/src/*.rs"));
        let sym = Target::parse("crates/x/src/a.rs::f", root).expect("symbol");
        assert!(!sym.hits_glob("crates/x/**"));
    }
}
