//! Validated repo-relative paths: the one persisted path type.

use std::path::{Path, PathBuf};

use serde::{Deserialize, Deserializer, Serialize, Serializer};

use crate::style::PathStyle;
use crate::{PathError, validate_component};

/// Whether `c` names the git directory on a case-insensitive filesystem (`.git`, `.GIT`) or by
/// its NTFS short name (`GIT~1`).
// frob:ticket 01M91GGT20XZ215NT09DVY3ZEY
fn names_git_dir(c: &str) -> bool {
    let visible: String = c.chars().filter(|ch| !is_hfs_ignorable(*ch)).collect();
    visible.eq_ignore_ascii_case(".git") || visible.eq_ignore_ascii_case("git~1")
}

/// Whether macOS HFS+ drops `ch` when it compares names, so a `.git` with one inside still opens `.git` there.
const fn is_hfs_ignorable(ch: char) -> bool {
    matches!(
        ch,
        '\u{200c}'..='\u{200f}' | '\u{202a}'..='\u{202e}' | '\u{206a}'..='\u{206f}' | '\u{feff}'
    )
}

/// The longest repo-relative path accepted, in bytes (Linux `PATH_MAX`).
pub const MAX_REL_PATH_BYTES: usize = 4096;
/// The longest single component accepted, in bytes (the common filesystem name limit).
pub const MAX_COMPONENT_BYTES: usize = 255;

/// The head of an over-long path for an error message, so the error does not carry megabytes.
fn clip(s: &str) -> String {
    let head: String = s.chars().take(64).collect();
    format!("{head}... ({} bytes)", s.len())
}

/// A slash-separated, repo-relative path with no `.`, `..`, empty or absolute components.
#[derive(Debug, Clone, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct RelPath(String);

impl RelPath {
    /// Validate `s` as a repo-relative path.
    ///
    /// # Errors
    /// [`PathError::Invalid`] for empty, absolute, backslashed, dot-segment or over-long paths
    /// (past [`MAX_REL_PATH_BYTES`], or a component past [`MAX_COMPONENT_BYTES`]);
    /// [`PathError::BadComponent`] for a component invalid on a supported platform.
    // frob:ticket 01M91R3DAGP867NS5196P9HVSK
    pub fn new(s: impl Into<String>) -> Result<Self, PathError> {
        let s = s.into();
        if s.len() > MAX_REL_PATH_BYTES || s.split('/').any(|c| c.len() > MAX_COMPONENT_BYTES) {
            tracing::debug!(bytes = s.len(), "refused over-long repo-relative path");
            return Err(PathError::Invalid(clip(&s)));
        }
        let ok = !s.is_empty()
            && !s.starts_with('/')
            && !s.contains('\\')
            && !s.contains('\0')
            && s.split('/')
                .all(|c| !c.is_empty() && c != "." && c != ".." && !names_git_dir(c));
        if !ok {
            tracing::debug!(path = %s, "refused repo-relative path");
            return Err(PathError::Invalid(s));
        }
        s.split('/').try_for_each(validate_component)?;
        Ok(Self(s))
    }

    /// The path as a slash-separated string.
    pub fn as_str(&self) -> &str {
        &self.0
    }

    /// Bridge a host path under `root` to a `RelPath`, by components, in the host's style.
    ///
    /// # Errors
    /// See [`RelPath::from_host_style`]; also [`PathError::NotUtf8`].
    #[expect(
        clippy::disallowed_methods,
        reason = "gob-path is the one crate that bridges host paths to text"
    )]
    pub fn from_host(root: &Path, p: &Path) -> Result<Self, PathError> {
        let text = |x: &Path| {
            x.to_str()
                .map(str::to_owned)
                .ok_or_else(|| PathError::NotUtf8(x.to_string_lossy().into_owned()))
        };
        Self::from_host_style(PathStyle::host(), &text(root)?, &text(p)?)
    }

    /// Bridge `p` under `root`, both read in `style`: strip the root by components, refuse
    /// outside paths, join with `/`, refuse components invalid on any supported platform.
    ///
    /// # Errors
    /// [`PathError::Outside`] when `p` is not strictly under `root` (or holds `..`);
    /// [`PathError::BadComponent`] or [`PathError::Invalid`] for the remainder.
    pub fn from_host_style(style: PathStyle, root: &str, p: &str) -> Result<Self, PathError> {
        let outside = || PathError::Outside {
            path: p.to_owned(),
            root: root.to_owned(),
        };
        let (r, q) = style.split(root).zip(style.split(p)).ok_or_else(outside)?;
        let under = r.anchor == q.anchor
            && q.names.len() > r.names.len()
            && r.names.iter().zip(&q.names).all(|(a, b)| style.same(a, b));
        if !under {
            tracing::debug!(root, path = p, "host path outside root");
            return Err(outside());
        }
        let rel = q.names[r.names.len()..].join("/");
        tracing::trace!(%rel, "host path bridged");
        Self::new(rel)
    }

    /// Join onto a host `root` with `Path::join`, one component at a time.
    pub fn to_host(&self, root: &Path) -> PathBuf {
        self.0
            .split('/')
            .fold(root.to_path_buf(), |acc, c| acc.join(c))
    }

    /// Join onto `root` text in `style`, with that style's separator.
    pub fn to_host_style(&self, style: PathStyle, root: &str) -> String {
        let sep = style.sep();
        let mut out = root.trim_end_matches(['/', '\\']).to_owned();
        for c in self.0.split('/') {
            out.push(sep);
            out.push_str(c);
        }
        out
    }
}

impl std::fmt::Display for RelPath {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(&self.0)
    }
}

impl Serialize for RelPath {
    fn serialize<S: Serializer>(&self, s: S) -> Result<S::Ok, S::Error> {
        s.serialize_str(&self.0)
    }
}

impl<'de> Deserialize<'de> for RelPath {
    /// Validates on read, so a persisted document can never hold an unvalidated path.
    fn deserialize<D: Deserializer<'de>>(d: D) -> Result<Self, D::Error> {
        Self::new(String::deserialize(d)?).map_err(serde::de::Error::custom)
    }
}
