//! Offline `RustSec` advisory snapshot: a directory of advisory TOML files (the advisory-db layout,
//! `crates/<name>/RUSTSEC-YYYY-NNNN.toml`), read without network access.

use std::path::{Path, PathBuf};

use gob_path::Shown;
use gob_version::Req;
use semver::Version;
use serde::Deserialize;

use crate::VetError;

/// One advisory against one crate.
#[derive(Debug, Clone)]
pub struct Advisory {
    /// Advisory id (`RUSTSEC-2024-0001`).
    pub id: String,
    /// Affected crate.
    pub package: String,
    /// One-line title.
    pub title: String,
    patched: Vec<Req>,
    unaffected: Vec<Req>,
}

#[derive(Deserialize)]
struct RawFile {
    advisory: RawAdvisory,
    #[serde(default)]
    versions: RawVersions,
}

#[derive(Deserialize)]
struct RawAdvisory {
    id: String,
    package: String,
    #[serde(default)]
    title: String,
}

#[derive(Deserialize, Default)]
struct RawVersions {
    #[serde(default)]
    patched: Vec<String>,
    #[serde(default)]
    unaffected: Vec<String>,
}

impl Advisory {
    /// Parse one advisory file's text.
    ///
    /// # Errors
    /// [`VetError::Parse`] on invalid TOML or an invalid version requirement.
    pub fn parse(what: &str, text: &str) -> Result<Self, VetError> {
        let err = |message: String| VetError::Parse {
            what: what.to_owned(),
            message,
        };
        let raw: RawFile = toml::from_str(text).map_err(|e| err(e.to_string()))?;
        let reqs = |v: &[String]| -> Result<Vec<Req>, VetError> {
            v.iter()
                .map(|s| Req::parse(s).map_err(|e| err(e.to_string())))
                .collect()
        };
        Ok(Self {
            id: raw.advisory.id,
            package: raw.advisory.package,
            title: raw.advisory.title,
            patched: reqs(&raw.versions.patched)?,
            unaffected: reqs(&raw.versions.unaffected)?,
        })
    }

    /// True when `version` is neither patched nor unaffected. A range the matcher cannot
    /// evaluate counts as no match, so the advisory stays affecting (fail closed).
    // frob:ticket 01M9YQ8XA6VWDQBMR89HTZBH1G
    pub fn affects(&self, version: &Version) -> bool {
        let text = version.to_string();
        !self
            .patched
            .iter()
            .chain(&self.unaffected)
            .any(|r| r.matches_text(&text).unwrap_or(false))
    }

    /// The fixed-version requirements, as written (`>=1.2.3`), empty when no fix exists.
    pub fn fixed(&self) -> Vec<String> {
        self.patched.iter().map(ToString::to_string).collect()
    }
}

/// A loaded snapshot of advisories.
#[derive(Debug, Clone, Default)]
pub struct Snapshot {
    advisories: Vec<Advisory>,
}

impl Snapshot {
    /// Build from already parsed advisories.
    pub fn new(advisories: Vec<Advisory>) -> Self {
        Self { advisories }
    }

    /// Load every `*.toml` below `dir` recursively (non-advisory files such as READMEs are ignored).
    ///
    /// # Errors
    /// [`VetError::Io`] when a directory cannot be read; [`VetError::Parse`] on a bad advisory.
    pub fn load(dir: &Path) -> Result<Self, VetError> {
        let mut files = Vec::new();
        collect_files(dir, Path::new(""), 0, &mut files)?;
        let advisories = files
            .iter()
            .map(|(_, path)| parse_advisory(path))
            .collect::<Result<Vec<_>, _>>()?;
        tracing::info!(count = advisories.len(), dir = %Shown::of(dir), "advisory snapshot loaded");
        Ok(Self { advisories })
    }

    /// Advisories for `package` that affect `version`.
    pub fn affecting<'a>(&'a self, package: &str, version: &Version) -> Vec<&'a Advisory> {
        self.advisories
            .iter()
            .filter(|a| a.package == package && a.affects(version))
            .collect()
    }

    /// Advisories for `package` that have no fixed version (they affect every release).
    pub fn unfixed<'a>(&'a self, package: &str) -> Vec<&'a Advisory> {
        self.advisories
            .iter()
            .filter(|a| a.package == package && a.patched.is_empty())
            .collect()
    }
}

/// Wrap an I/O failure on `p` as a [`VetError::Io`].
fn io(p: &Path, e: &std::io::Error) -> VetError {
    VetError::Io {
        path: Shown::of(p).to_string(),
        message: e.to_string(),
    }
}

/// Read and parse the advisory file at `path`.
fn parse_advisory(path: &Path) -> Result<Advisory, VetError> {
    let text = read_text(path, MAX_ADVISORY_BYTES).map_err(|e| io(path, &e))?;
    Advisory::parse(&Shown::of(path).to_string(), &text)
}

/// The text of the regular file at `path`, refusing one longer than `cap` bytes (and a FIFO,
/// device or directory, which would hang or never end).
fn read_text(path: &Path, cap: u64) -> std::io::Result<String> {
    gob_fs::read_regular_capped(path, cap)?
        .ok_or_else(|| std::io::Error::from(std::io::ErrorKind::NotFound))
}

/// The longest advisory or stamp file read; real advisories are a few KiB.
const MAX_ADVISORY_BYTES: u64 = 1024 * 1024;
/// The deepest directory nesting walked; the advisory-db layout is two levels.
const MAX_DEPTH: usize = 16;

/// File name of the stamp [`refresh`] writes beside the copied advisories.
pub const STAMP_FILE: &str = "SNAPSHOT.toml";

/// What a [`refresh`] did.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct RefreshReport {
    /// Advisories copied into the snapshot.
    pub copied: usize,
    /// Stale advisory files removed from the snapshot (no longer in the source).
    pub removed: usize,
}

/// Collect every `RUSTSEC-*.toml` below `dir` as (path relative to `dir`, path).
///
/// A symlink is never followed, so a link back up the tree cannot loop the walk, and nesting
/// deeper than [`MAX_DEPTH`] is an error rather than a stack overflow.
fn collect_files(
    dir: &Path,
    rel: &Path,
    depth: usize,
    out: &mut Vec<(PathBuf, PathBuf)>,
) -> Result<(), VetError> {
    if depth > MAX_DEPTH {
        return Err(VetError::Io {
            path: Shown::of(dir).to_string(),
            message: "advisory directory nests too deeply".to_owned(),
        });
    }
    let mut entries: Vec<_> = std::fs::read_dir(dir)
        .map_err(|e| io(dir, &e))?
        .collect::<Result<_, _>>()
        .map_err(|e| io(dir, &e))?;
    entries.sort_by_key(std::fs::DirEntry::path);
    for entry in entries {
        let path = entry.path();
        let rel = rel.join(entry.file_name());
        let kind = entry.file_type().map_err(|e| io(&path, &e))?;
        if kind.is_dir() {
            collect_files(&path, &rel, depth + 1, out)?;
        } else if kind.is_file()
            && path.extension().is_some_and(|e| e == "toml")
            && Shown::of(Path::new(&entry.file_name()))
                .as_str()
                .starts_with("RUSTSEC-")
        {
            out.push((rel, path));
        }
    }
    Ok(())
}

/// Collect the advisory files already in `dest` (none when it does not exist yet).
fn collect_existing(dest: &Path, out: &mut Vec<(PathBuf, PathBuf)>) -> Result<(), VetError> {
    if dest.is_dir() {
        collect_files(dest, Path::new(""), 0, out)
    } else {
        Ok(())
    }
}

/// The paths in `old` whose relative name is absent from `files`.
fn stale_files(files: &[(PathBuf, PathBuf)], old: &[(PathBuf, PathBuf)]) -> Vec<PathBuf> {
    let kept: std::collections::HashSet<&PathBuf> = files.iter().map(|(r, _)| r).collect();
    old.iter()
        .filter(|(rel, _)| !kept.contains(rel))
        .map(|(_, path)| path.clone())
        .collect()
}

/// Delete each of `paths`.
fn remove_all(paths: &[PathBuf]) -> Result<(), VetError> {
    paths
        .iter()
        .try_for_each(|p| std::fs::remove_file(p).map_err(|e| io(p, &e)))
}

/// Copy each (relative, source) pair under `dest`, creating directories as needed.
fn copy_all(files: &[(PathBuf, PathBuf)], dest: &Path) -> Result<(), VetError> {
    std::fs::create_dir_all(dest).map_err(|e| io(dest, &e))?;
    files.iter().try_for_each(|(rel, path)| {
        let target = dest.join(rel);
        let parent = target.parent().unwrap_or(dest);
        std::fs::create_dir_all(parent).map_err(|e| io(parent, &e))?;
        std::fs::copy(path, &target)
            .map(drop)
            .map_err(|e| io(&target, &e))
    })
}

/// Refuse an `as_of` that is not a plain `YYYY-MM-DD` date, so it cannot break out of the stamp's
/// quoted TOML string.
fn check_stamp_date(as_of: &str) -> Result<(), VetError> {
    let shaped = as_of.len() == 10
        && as_of.bytes().enumerate().all(|(i, b)| match i {
            4 | 7 => b == b'-',
            _ => b.is_ascii_digit(),
        });
    if shaped {
        Ok(())
    } else {
        Err(VetError::Parse {
            what: "as_of".to_owned(),
            message: "the snapshot date must be YYYY-MM-DD".to_owned(),
        })
    }
}

/// Write the stamp into `dest` atomically, so a crash never leaves a torn stamp.
fn write_stamp(dest: &Path, as_of: &str, count: usize) -> Result<(), VetError> {
    let stamp = dest.join(STAMP_FILE);
    let body = format!("as_of = \"{as_of}\"\ncount = {count}\n");
    gob_fs::write_atomic(&stamp, body.as_bytes()).map_err(|e| io(&stamp, &e))
}

/// Refresh the snapshot at `dest` from an advisory-db checkout at `source`, then stamp it `as_of`.
///
/// Every advisory in `source` is parsed first (a bad one aborts before `dest` is touched), then
/// `dest`'s advisory files are replaced by the source's and `SNAPSHOT.toml` records the date and
/// count. Pure file I/O: fetching the checkout (git, a tarball) is the caller's job.
///
/// # Errors
/// [`VetError::Io`] when a directory or file cannot be read or written; [`VetError::Parse`] when a
/// source advisory is invalid or `as_of` is not a `YYYY-MM-DD` date.
pub fn refresh(source: &Path, dest: &Path, as_of: &str) -> Result<RefreshReport, VetError> {
    check_stamp_date(as_of)?;
    let mut files = Vec::new();
    collect_files(source, Path::new(""), 0, &mut files)?;
    for (_, path) in &files {
        parse_advisory(path)?;
    }
    let mut old = Vec::new();
    collect_existing(dest, &mut old)?;
    let stale = stale_files(&files, &old);
    let removed = stale.len();
    copy_all(&files, dest)?;
    remove_all(&stale)?;
    write_stamp(dest, as_of, files.len())?;
    tracing::info!(copied = files.len(), removed, as_of, dest = %Shown::of(dest), "advisory snapshot refreshed");
    Ok(RefreshReport {
        copied: files.len(),
        removed,
    })
}

/// The `as_of` date recorded by the last [`refresh`] of the snapshot at `dir`, if stamped.
pub fn stamp_as_of(dir: &Path) -> Option<String> {
    #[derive(Deserialize)]
    struct Stamp {
        as_of: String,
    }
    let text = read_text(&dir.join(STAMP_FILE), MAX_ADVISORY_BYTES).ok()?;
    toml::from_str::<Stamp>(&text).ok().map(|s| s.as_of)
}

#[cfg(test)]
mod tests {
    use super::*;

    // frob:tests crates/grimble-vet/src/advisory.rs::read_text
    #[test]
    fn a_file_over_the_cap_is_refused_and_one_at_it_is_read() {
        let tmp = tempfile::tempdir().unwrap();
        let p = tmp.path().join("a.toml");
        std::fs::write(&p, "12345").unwrap();
        assert_eq!(read_text(&p, 5).unwrap(), "12345");
        assert_eq!(
            read_text(&p, 4).unwrap_err().kind(),
            std::io::ErrorKind::InvalidInput
        );
        assert_eq!(
            read_text(tmp.path(), 5).unwrap_err().kind(),
            std::io::ErrorKind::InvalidInput,
            "a directory is not a file"
        );
        assert_eq!(
            read_text(&tmp.path().join("none"), 5).unwrap_err().kind(),
            std::io::ErrorKind::NotFound
        );
    }

    // frob:tests crates/grimble-vet/src/advisory.rs::collect_files
    #[test]
    fn a_directory_nested_past_the_depth_cap_is_an_error_not_a_stack_overflow() {
        let tmp = tempfile::tempdir().unwrap();
        let mut deep = tmp.path().to_owned();
        for _ in 0..=MAX_DEPTH + 1 {
            deep.push("d");
        }
        std::fs::create_dir_all(&deep).unwrap();
        let err = collect_files(tmp.path(), Path::new(""), 0, &mut Vec::new()).unwrap_err();
        assert!(err.to_string().contains("nests too deeply"), "{err}");
    }

    // frob:tests crates/grimble-vet/src/advisory.rs::stale_files
    #[test]
    fn only_files_absent_from_the_source_are_stale() {
        let pair = |n: &str| (PathBuf::from(n), PathBuf::from(format!("old/{n}")));
        let stale = stale_files(&[pair("keep")], &[pair("keep"), pair("gone")]);
        assert_eq!(stale, vec![PathBuf::from("old/gone")]);
    }
}
