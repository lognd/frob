//! `frob release changelog` and `frob release status`: compile `changelog.d/<ulid>.<type>.md` fragments into CHANGELOG.md.
//!
//! Design: `notes/research/documentation.md` section 5.5 and `pm-and-releases.md` sections 13 and 18. Fragments are
//! validated against the ledger (through a [`TicketResolver`]), rendered into one version
//! section at the top of CHANGELOG.md (below the header), and removed only after the file
//! write succeeded. Every compiled section ends with a BLAKE3 marker, so `--check` detects a
//! hand edit of an older section without needing git history.

pub mod adopt;
pub mod bump;
pub(crate) mod bump_c;
pub(crate) mod bump_dotnet;
pub(crate) mod bump_js;
pub(crate) mod bump_maven;
pub(crate) mod bump_more;
pub(crate) mod bump_uv;
pub(crate) mod bump_xml;
pub mod changelog;
pub mod ci;
pub mod config;
pub mod criteria;
pub mod culprit;
pub mod cut;
pub mod error;
pub mod fragment;
pub(crate) mod pathtext;
pub mod rel001;
pub mod rel002;
pub mod rel003;
pub mod rel004;
pub mod rules;
pub mod skeleton;
pub mod status;

use std::fs;
use std::path::{Path, PathBuf};

pub use config::{ProductTags, ReleaseConfig};
pub use error::{FragmentError, ReleaseError, SkeletonError};
pub use fragment::{Fragment, Kind, TicketResolver, parse_name};

/// What the command does with its result.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Mode {
    /// Write CHANGELOG.md and remove the compiled fragments.
    Write,
    /// Render the section and touch nothing.
    DryRun,
    /// Validate fragments and existing sections; touch nothing.
    Check,
}

/// Inputs of one run.
#[derive(Debug, Clone)]
pub struct Options {
    /// Release version, `MAJOR.MINOR.PATCH[-pre]`.
    pub version: String,
    /// Section date, `YYYY-MM-DD` (injected so output is deterministic).
    pub date: String,
    /// What to do with the result.
    pub mode: Mode,
}

/// What a run produced.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Outcome {
    /// The rendered section; `None` when there were no fragments.
    pub section: Option<String>,
    /// Names of the fragments compiled (or that would be).
    pub fragments: Vec<String>,
    /// True when CHANGELOG.md was written and fragments removed.
    pub written: bool,
}

// frob:ticket 01M9YS12QY4QH92C6B0W8AZ8C7
fn valid_version(v: &str) -> bool {
    // Semver proper (no leading zeros, no empty identifiers), without build metadata: the version names a tag.
    gob_version::parse_semver(v).is_ok_and(|p| p.build.is_none())
}

// frob:ticket 01M9PXTJ9XBY7T2TTWWCBSHRFZ
fn valid_date(d: &str) -> bool {
    let parts: Vec<&str> = d.split('-').collect();
    let [year, month, day] = parts[..] else {
        return false;
    };
    let digits = |p: &str, width: usize| p.len() == width && p.bytes().all(|c| c.is_ascii_digit());
    let in_range = |p: &str, max: u32| p.parse::<u32>().is_ok_and(|n| (1..=max).contains(&n));
    digits(year, 4)
        && digits(month, 2)
        && digits(day, 2)
        && in_range(month, 12)
        && in_range(day, 31)
        && d.parse::<gob_time::Day>().is_ok()
}

fn io(op: &'static str, path: &Path, e: &std::io::Error) -> ReleaseError {
    ReleaseError::Io {
        op,
        path: path.to_owned(),
        reason: e.to_string(),
    }
}

/// Run the changelog compile for the repository at `root`.
///
/// # Errors
/// [`ReleaseError`] for a bad version or date, any invalid fragment (all listed), a version
/// already present, a hand-edited or unmarked section, or an I/O failure.
pub fn run(
    root: &Path,
    opts: &Options,
    resolver: &dyn TicketResolver,
) -> Result<Outcome, ReleaseError> {
    validate_options(opts)?;
    let dir = root.join("changelog.d");
    let log = root.join("CHANGELOG.md");
    let fragments = fragment::read_all(&dir, resolver).map_err(ReleaseError::Fragments)?;
    let existing = match fs::read_to_string(&log) {
        Ok(t) => Some(t),
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => None,
        Err(e) => return Err(io("read", &log, &e)),
    };
    if let Some(t) = &existing {
        changelog::verify(t)?;
    }
    let names: Vec<String> = fragments.iter().map(|f| f.file.clone()).collect();
    if fragments.is_empty() {
        tracing::info!("no fragments; nothing to compile");
        return Ok(Outcome {
            section: None,
            fragments: names,
            written: false,
        });
    }
    if existing
        .as_deref()
        .is_some_and(|t| changelog::has_version(t, &opts.version))
    {
        return Err(ReleaseError::VersionExists(opts.version.clone()));
    }
    let products = ProductTags::load(root)?;
    let section = changelog::render_section(
        &opts.version,
        &opts.date,
        &fragments,
        &products,
        &changelog::newly_live(gob_rules::Registry::global(), &opts.version),
        &changelog::newly_live_atoms(&opts.version),
    );
    if opts.mode != Mode::Write {
        return Ok(Outcome {
            section: Some(section),
            fragments: names,
            written: false,
        });
    }
    write_section(root, &dir, existing.as_deref(), &section, &fragments, opts)?;
    Ok(Outcome {
        section: Some(section),
        fragments: names,
        written: true,
    })
}

/// Prepend `section` to CHANGELOG.md (adopting a hand-written one) and delete the fragments.
// frob:ticket 01MB8GXFAT4CR1MKKWTZ2ABJC5
fn write_section(
    root: &Path,
    dir: &Path,
    existing: Option<&str>,
    section: &str,
    fragments: &[fragment::Fragment],
    opts: &Options,
) -> Result<(), ReleaseError> {
    let log = root.join("CHANGELOG.md");
    let has_v1_log = root.join("CHANGELOG-v1.md").is_file();
    let (header, rest) = head_and_rest(existing, has_v1_log);
    let new_text = format!("{header}{section}\n{rest}");
    write_atomic(&log, &new_text)?;
    tracing::info!(version = %opts.version, count = fragments.len(), "wrote CHANGELOG.md");
    for f in fragments {
        let p: PathBuf = dir.join(&f.file);
        fs::remove_file(&p).map_err(|e| io("remove", &p, &e))?;
    }
    Ok(())
}

/// The header kept above the new section and the older sections kept below it, from the existing CHANGELOG.md.
// frob:ticket 01MB8GXFAT4CR1MKKWTZ2ABJC5
fn head_and_rest(existing: Option<&str>, has_v1_log: bool) -> (String, String) {
    match existing {
        Some(t) if changelog::is_generated(t) => {
            let (h, s) = changelog::split(t);
            (h.to_owned(), s.concat())
        }
        Some(t) => {
            tracing::info!("adopting a hand-written CHANGELOG.md");
            let (above, rest) = changelog::split_adopted(t);
            (spaced(above), rest.to_owned())
        }
        None => (changelog::initial_header(has_v1_log), String::new()),
    }
}

/// Reject a version or date that is not well formed.
fn validate_options(opts: &Options) -> Result<(), ReleaseError> {
    if !valid_version(&opts.version) {
        return Err(ReleaseError::InvalidVersion(opts.version.clone()));
    }
    if !valid_date(&opts.date) {
        return Err(ReleaseError::InvalidDate(opts.date.clone()));
    }
    Ok(())
}

/// `above` ended so that a following section starts after one blank line (empty stays empty).
fn spaced(above: &str) -> String {
    let mut out = above.trim_end_matches('\n').to_owned();
    if !out.is_empty() {
        out.push_str("\n\n");
    }
    out
}

/// Write `text` to `path` through a sibling temp file and a rename, so a failure leaves the old file.
fn write_atomic(path: &Path, text: &str) -> Result<(), ReleaseError> {
    gob_fs::write_atomic(path, text.as_bytes()).map_err(|e| io("write", path, &e))
}

#[cfg(test)]
mod split_helper_tests {
    use super::*;

    // frob:ticket 01MB8GXFAT4CR1MKKWTZ2ABJC5
    // frob:tests crates/frob-release/src/lib.rs::head_and_rest
    #[test]
    fn a_missing_changelog_starts_with_the_initial_header_and_no_older_sections() {
        let (header, rest) = head_and_rest(None, false);
        assert_eq!(header, changelog::initial_header(false));
        assert!(rest.is_empty());
    }

    // frob:ticket 01MB8GXFAT4CR1MKKWTZ2ABJC5
    // frob:tests crates/frob-release/src/lib.rs::head_and_rest
    #[test]
    fn a_hand_written_changelog_is_adopted_below_the_new_section() {
        let (header, rest) = head_and_rest(Some("# Log\nold entry\n"), false);
        assert!(!header.is_empty());
        assert!(rest.contains("old entry") || header.contains("old entry"));
    }
}
