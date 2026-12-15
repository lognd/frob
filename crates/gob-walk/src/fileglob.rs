//! The one file-path glob front: named [`Dialect`]s over a private `globset`.
//!
//! Every crate that tests a repo-relative path against a glob goes through [`Pattern`] and
//! [`PatternSet`] so `*` means the same thing everywhere it is meant to. The dialect is an explicit
//! argument, never a default: [`Dialect::PathSegments`] keeps `*` and `?` inside one path segment
//! (`crates/*/x` is one level), [`Dialect::Plain`] lets `*` cross `/` (`crates/*/x` is any depth).
//! In both, `**` crosses segments, `{a,b}` alternates and `[..]` is a class.

// frob:ticket 01M9XB1WPE2K5XVVNG32VKXSF4

use std::fmt;
use std::path::Path;

/// How wildcards treat the `/` path separator.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Dialect {
    /// `*` and `?` never match `/`; only `**` crosses segments (gitignore and CODEOWNERS reading).
    PathSegments,
    /// `*` and `?` also match `/` (the `globset` default).
    Plain,
}

impl Dialect {
    fn literal_separator(self) -> bool {
        matches!(self, Self::PathSegments)
    }
}

/// Why a glob did not compile.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct PatternError {
    glob: String,
    message: String,
}

impl PatternError {
    /// The glob text that failed (`<set>` when a whole set failed to build).
    #[must_use]
    pub fn glob(&self) -> &str {
        &self.glob
    }

    /// The reason, without the glob text.
    #[must_use]
    pub fn message(&self) -> &str {
        &self.message
    }
}

impl fmt::Display for PatternError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(&self.message)
    }
}

impl std::error::Error for PatternError {}

fn compile(glob: &str, dialect: Dialect) -> Result<globset::Glob, PatternError> {
    globset::GlobBuilder::new(glob)
        .literal_separator(dialect.literal_separator())
        .build()
        .map_err(|e| PatternError {
            glob: glob.to_owned(),
            message: e.to_string(),
        })
}

/// One compiled glob.
#[derive(Clone, Debug)]
pub struct Pattern(globset::GlobMatcher);

impl Pattern {
    /// Compile `glob` in `dialect`.
    ///
    /// # Errors
    ///
    /// [`PatternError`] when the glob does not parse.
    pub fn new(glob: &str, dialect: Dialect) -> Result<Self, PatternError> {
        Ok(Self(compile(glob, dialect)?.compile_matcher()))
    }

    /// True when `path` (forward-slash, repo-relative) matches.
    #[must_use]
    pub fn is_match(&self, path: impl AsRef<Path>) -> bool {
        self.0.is_match(path)
    }
}

/// A set of compiled globs; matches when any member does.
#[derive(Clone, Debug)]
pub struct PatternSet(globset::GlobSet);

impl PatternSet {
    /// The set that matches nothing.
    #[must_use]
    pub fn empty() -> Self {
        Self(globset::GlobSet::empty())
    }

    /// Compile every glob in `dialect`.
    ///
    /// # Errors
    ///
    /// [`PatternError`] naming the first glob that does not parse.
    pub fn new<S: AsRef<str>>(
        globs: impl IntoIterator<Item = S>,
        dialect: Dialect,
    ) -> Result<Self, PatternError> {
        let mut b = globset::GlobSetBuilder::new();
        for g in globs {
            b.add(compile(g.as_ref(), dialect)?);
        }
        b.build().map(Self).map_err(|e| PatternError {
            glob: "<set>".to_owned(),
            message: e.to_string(),
        })
    }

    /// True when any member matches `path`.
    #[must_use]
    pub fn is_match(&self, path: impl AsRef<Path>) -> bool {
        self.0.is_match(path)
    }

    /// Indices (in input order) of every member that matches `path`.
    #[must_use]
    pub fn matches(&self, path: impl AsRef<Path>) -> Vec<usize> {
        self.0.matches(path)
    }

    /// True when the set has no members.
    #[must_use]
    pub fn is_empty(&self) -> bool {
        self.0.is_empty()
    }

    /// The number of members.
    #[must_use]
    pub fn len(&self) -> usize {
        self.0.len()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const BOTH: [Dialect; 2] = [Dialect::PathSegments, Dialect::Plain];

    fn hit(glob: &str, d: Dialect, path: &str) -> bool {
        Pattern::new(glob, d).expect("glob").is_match(path)
    }

    #[test]
    fn star_stays_in_a_segment_only_for_path_segments() {
        assert!(hit("crates/*/x", Dialect::PathSegments, "crates/a/x"));
        assert!(!hit("crates/*/x", Dialect::PathSegments, "crates/a/b/x"));
        assert!(hit("crates/*/x", Dialect::Plain, "crates/a/x"));
        assert!(hit("crates/*/x", Dialect::Plain, "crates/a/b/x"));
    }

    #[test]
    fn question_mark_follows_the_dialect() {
        assert!(!hit("a?b", Dialect::PathSegments, "a/b"));
        assert!(hit("a?b", Dialect::Plain, "a/b"));
        for d in BOTH {
            assert!(hit("a?b", d, "axb"));
        }
    }

    #[test]
    fn double_star_crosses_segments_in_both() {
        for d in BOTH {
            assert!(hit("src/**", d, "src/a/b/c.rs"));
            assert!(hit("src/**/c.rs", d, "src/a/b/c.rs"));
            assert!(hit("src/**/c.rs", d, "src/c.rs"));
            assert!(!hit("src/**", d, "other/a.rs"));
        }
    }

    #[test]
    fn classes_and_braces_work_in_both() {
        for d in BOTH {
            assert!(hit("f[0-9].rs", d, "f3.rs"));
            assert!(!hit("f[0-9].rs", d, "fx.rs"));
            assert!(hit("*.{rs,toml}", d, "a.toml"));
            assert!(!hit("*.{rs,toml}", d, "a.md"));
        }
    }

    #[test]
    fn a_literal_matches_only_itself() {
        for d in BOTH {
            assert!(hit("Cargo.lock", d, "Cargo.lock"));
            assert!(!hit("Cargo.lock", d, "sub/Cargo.lock"));
        }
    }

    #[test]
    fn a_bad_glob_reports_its_text() {
        for d in BOTH {
            let e = Pattern::new("a{b", d).expect_err("unclosed brace");
            assert_eq!(e.glob(), "a{b");
            assert!(!e.message().is_empty());
            assert_eq!(e.to_string(), e.message());
        }
    }

    #[test]
    fn a_set_matches_any_member_and_reports_which() {
        let set = PatternSet::new(["*.rs", "docs/**"], Dialect::PathSegments).expect("set");
        assert_eq!(set.len(), 2);
        assert!(!set.is_empty());
        assert!(set.is_match("a.rs"));
        assert!(!set.is_match("src/a.rs"));
        assert!(set.is_match("docs/x/y.md"));
        assert_eq!(set.matches("a.rs"), vec![0]);
        assert_eq!(set.matches("docs/a.rs"), vec![1]);
        assert!(set.matches("nope.txt").is_empty());
    }

    #[test]
    fn the_set_dialect_applies_to_every_member() {
        let seg = PatternSet::new(["a/*/c"], Dialect::PathSegments).expect("set");
        let plain = PatternSet::new(["a/*/c"], Dialect::Plain).expect("set");
        assert!(!seg.is_match("a/b/b/c"));
        assert!(plain.is_match("a/b/b/c"));
    }

    #[test]
    fn an_empty_set_matches_nothing() {
        let e = PatternSet::empty();
        assert!(e.is_empty());
        assert!(!e.is_match("anything"));
        let none = PatternSet::new(Vec::<String>::new(), Dialect::Plain).expect("set");
        assert!(none.is_empty());
    }

    #[test]
    fn a_set_with_a_bad_member_names_it() {
        let e = PatternSet::new(["ok", "a{b"], Dialect::Plain).expect_err("bad");
        assert_eq!(e.glob(), "a{b");
    }
}
