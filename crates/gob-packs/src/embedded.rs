//! What every embedded GRL pack shares: the build error, compiling the embedded rules, checking
//! the on-disk tree against them and locking it. `crunk-web`, `grimble-sysdesign` and
//! `grimble-websec` each embed their sources and call these with their own name and tables.

// frob:ticket 01M97W4HAGPCPQ62HX49WJ249H

use std::path::Path;

use gob_plan::check::{Severity, compile_diagnostics};
use gob_plan::lower::lower_source;
use gob_plan::plan::Plan;

use crate::lock::{LockedPack, snapshot};
use crate::{Digest, Manifest, PackError, tree_digest};

/// Why the pack does not build.
#[derive(Debug, thiserror::Error)]
pub enum PackBuildError {
    /// The manifest is malformed (PACK005).
    #[error("{0}")]
    Manifest(#[from] PackError),
    /// A rule file fails the GRL checker; the text is the rendered diagnostic.
    #[error("{file}: {report}")]
    Rule {
        /// The pack-relative rule path.
        file: String,
        /// The first error message.
        report: String,
    },
    /// A rule file does not lower to a plan.
    #[error("{file}: {reason}")]
    Lower {
        /// The pack-relative rule path.
        file: String,
        /// Why lowering failed.
        reason: String,
    },
    /// The on-disk tree differs from the embedded sources.
    #[error("pack tree differs from the embedded copy at {0}")]
    Drift(String),
}

/// Compiles one GRL source of pack `pack`: checker errors (a missing example is GRL011) or lowering failure.
///
/// # Errors
/// [`PackBuildError::Rule`] on the first checker error, [`PackBuildError::Lower`] otherwise.
pub fn compile_embedded(pack: &str, file: &str, text: &str) -> Result<Vec<Plan>, PackBuildError> {
    if let Some(d) = compile_diagnostics(file, text)
        .into_iter()
        .find(|d| d.severity == Severity::Error)
    {
        tracing::warn!(pack, file, message = %d.message, "pack rule does not compile");
        return Err(PackBuildError::Rule {
            file: file.to_owned(),
            report: d.message,
        });
    }
    lower_source(file, text).map_err(|e| PackBuildError::Lower {
        file: file.to_owned(),
        reason: e.to_string(),
    })
}

/// Compiles every embedded rule of pack `pack`, in source order.
///
/// # Errors
/// The first [`PackBuildError`] of any rule.
pub fn plans_of(pack: &str, rules: &[(&str, &str)]) -> Result<Vec<Plan>, PackBuildError> {
    let mut out = Vec::new();
    for (file, text) in rules {
        out.extend(compile_embedded(pack, file, text)?);
    }
    tracing::debug!(pack, rules = out.len(), "pack compiled");
    Ok(out)
}

/// Confirms the tree at `root` holds exactly the embedded `manifest` text and `rules`, and returns its digest.
///
/// `read` fetches a pack-relative file as bytes (the caller owns disk access; rule code does
/// not read the disk).
///
/// # Errors
/// [`PackBuildError::Drift`] if a file differs or is missing, PACK005 if the tree is unreadable.
pub fn verify_embedded(
    pack: &str,
    (manifest, rules): (&str, &[(&str, &str)]),
    root: &Path,
    read: impl Fn(&Path) -> Option<Vec<u8>>,
) -> Result<Digest, PackBuildError> {
    let embedded = [("pack.toml", manifest)]
        .into_iter()
        .chain(rules.iter().copied());
    for (rel, text) in embedded {
        if read(&root.join(rel)).as_deref() != Some(text.as_bytes()) {
            tracing::warn!(pack, file = rel, "pack tree differs from the embedded copy");
            return Err(PackBuildError::Drift(rel.to_owned()));
        }
    }
    Ok(tree_digest(root, &[])?)
}

/// The lock entry of a verified tree: its `digest` (or why it did not verify) over the pack's `manifest`.
///
/// # Errors
/// The verification error, or PACK005 if the embedded manifest is malformed.
pub fn locked_embedded(
    digest: Result<Digest, PackBuildError>,
    manifest: Result<Manifest, PackError>,
) -> Result<LockedPack, PackBuildError> {
    let digest = digest?;
    Ok(snapshot(&manifest?, None, &digest))
}
