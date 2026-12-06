//! The `grimble-sysdesign` pack: STORE (code), SYSDESIGN and GRAMMAR (the `.grmb` model) rules in
//! GRL. The sources live under `packs/grimble-sysdesign`, embedded so
//! the pack ships in the binary; every rule must compile with a firing and a clean example
//! (GRL011).
// frob:ticket 01M952AEW2F9WCHMWWMM4VNWEH

// frob:ticket 01M43AYJ2RMDD8DGZ5Q060142M

use std::path::Path;

use crate::lock::{LockedPack, snapshot};
use crate::{Digest, Manifest, PackError, tree_digest};
use gob_plan::check::{Severity, compile_diagnostics};
use gob_plan::lower::lower_source;
use gob_plan::plan::Plan;

/// The pack name.
pub const NAME: &str = "grimble-sysdesign";
/// The label used for the embedded manifest in error messages.
pub const FILE: &str = "<builtin>/grimble-sysdesign/pack.toml";

const MANIFEST_TEXT: &str = include_str!("../embedded/packs/grimble-sysdesign/pack.toml");

/// Embedded GRL sources by pack-relative path, one rule per file.
pub const RULES: [(&str, &str); 13] = [
    (
        "rules/STORE101.grl",
        include_str!("../embedded/packs/grimble-sysdesign/rules/STORE101.grl"),
    ),
    (
        "rules/store/STORE102.grl",
        include_str!("../embedded/packs/grimble-sysdesign/rules/store/STORE102.grl"),
    ),
    (
        "rules/store/STORE103.grl",
        include_str!("../embedded/packs/grimble-sysdesign/rules/store/STORE103.grl"),
    ),
    (
        "rules/store/STORE104.grl",
        include_str!("../embedded/packs/grimble-sysdesign/rules/store/STORE104.grl"),
    ),
    (
        "rules/store/STORE105.grl",
        include_str!("../embedded/packs/grimble-sysdesign/rules/store/STORE105.grl"),
    ),
    (
        "rules/SYSDESIGN101.grl",
        include_str!("../embedded/packs/grimble-sysdesign/rules/SYSDESIGN101.grl"),
    ),
    (
        "rules/sysdesign/SYSDESIGN102.grl",
        include_str!("../embedded/packs/grimble-sysdesign/rules/sysdesign/SYSDESIGN102.grl"),
    ),
    (
        "rules/sysdesign/SYSDESIGN103.grl",
        include_str!("../embedded/packs/grimble-sysdesign/rules/sysdesign/SYSDESIGN103.grl"),
    ),
    (
        "rules/sysdesign/SYSDESIGN104.grl",
        include_str!("../embedded/packs/grimble-sysdesign/rules/sysdesign/SYSDESIGN104.grl"),
    ),
    (
        "rules/GRAMMAR101.grl",
        include_str!("../embedded/packs/grimble-sysdesign/rules/GRAMMAR101.grl"),
    ),
    (
        "rules/grammar/GRAMMAR102.grl",
        include_str!("../embedded/packs/grimble-sysdesign/rules/grammar/GRAMMAR102.grl"),
    ),
    (
        "rules/grammar/GRAMMAR103.grl",
        include_str!("../embedded/packs/grimble-sysdesign/rules/grammar/GRAMMAR103.grl"),
    ),
    (
        "rules/grammar/GRAMMAR104.grl",
        include_str!("../embedded/packs/grimble-sysdesign/rules/grammar/GRAMMAR104.grl"),
    ),
];

/// One `grimble rule catalog` row of the pack: a family, its namespace and its rule.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CatalogRow {
    /// The pack name.
    pub pack: String,
    /// The family label (`STORE`, `SYSDESIGN`, `GRAMMAR`).
    pub family: String,
    /// The registry namespace the rule id lives in (equal to the family).
    pub namespace: String,
    /// The rule id (`STORE101`).
    pub rule: String,
}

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

/// Parses the embedded manifest.
///
/// # Errors
/// PACK005 if the embedded manifest is malformed (a build defect).
pub fn manifest() -> Result<Manifest, PackError> {
    Manifest::parse(FILE, MANIFEST_TEXT)
}

/// Compiles one GRL source: checker errors (a missing example is GRL011) or lowering failure.
///
/// # Errors
/// [`PackBuildError::Rule`] on the first checker error, [`PackBuildError::Lower`] otherwise.
pub fn compile_rule(file: &str, text: &str) -> Result<Vec<Plan>, PackBuildError> {
    if let Some(d) = compile_diagnostics(file, text)
        .into_iter()
        .find(|d| d.severity == Severity::Error)
    {
        tracing::warn!(file, message = %d.message, "grimble-sysdesign rule does not compile");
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

/// Compiles every embedded rule, in source order.
///
/// # Errors
/// The first [`PackBuildError`] of any rule.
pub fn plans() -> Result<Vec<Plan>, PackBuildError> {
    let mut out = Vec::new();
    for (file, text) in RULES {
        out.extend(compile_rule(file, text)?);
    }
    tracing::debug!(rules = out.len(), "grimble-sysdesign pack compiled");
    Ok(out)
}

/// The namespace of a rule id: the id without its trailing digits (it is also the family).
fn namespace_of(rule: &str) -> &str {
    rule.trim_end_matches(|c: char| c.is_ascii_digit())
}

/// The pack's `grimble rule catalog` rows, one per rule.
///
/// # Errors
/// [`PackBuildError`] if the pack does not compile.
pub fn catalog() -> Result<Vec<CatalogRow>, PackBuildError> {
    Ok(catalog_rows(NAME, &plans()?, namespace_of))
}

/// Builds the catalog rows of a pack: one per plan, its family chosen by `family_of`.
///
/// Shared by every embedded pack so each one states the row shape once.
pub fn catalog_rows<'a>(
    pack: &str,
    plans: &'a [Plan],
    family_of: impl Fn(&'a str) -> &'a str,
) -> Vec<CatalogRow> {
    plans
        .iter()
        .map(|p| CatalogRow {
            pack: pack.to_owned(),
            family: family_of(p.rule()).to_owned(),
            namespace: namespace_of(p.rule()).to_owned(),
            rule: p.rule().to_owned(),
        })
        .collect()
}

/// Confirms the tree at `root` holds exactly the embedded sources and returns its digest.
///
/// `read` fetches a pack-relative file as bytes (the caller owns disk access; rule code does
/// not read the disk).
///
/// # Errors
/// [`PackBuildError::Drift`] if a file differs or is missing, PACK005 if the tree is unreadable.
pub fn verify_tree(
    root: &Path,
    read: impl Fn(&Path) -> Option<Vec<u8>>,
) -> Result<Digest, PackBuildError> {
    let embedded = [("pack.toml", MANIFEST_TEXT)].into_iter().chain(RULES);
    for (rel, text) in embedded {
        if read(&root.join(rel)).as_deref() != Some(text.as_bytes()) {
            tracing::warn!(
                file = rel,
                "grimble-sysdesign pack tree differs from the embedded copy"
            );
            return Err(PackBuildError::Drift(rel.to_owned()));
        }
    }
    Ok(tree_digest(root, &[])?)
}

/// The lock entry for the pack tree at `root`: the tree digest covers every file under it.
///
/// # Errors
/// As [`verify_tree`], or PACK005 if the embedded manifest is malformed.
pub fn locked(
    root: &Path,
    read: impl Fn(&Path) -> Option<Vec<u8>>,
) -> Result<LockedPack, PackBuildError> {
    let digest = verify_tree(root, read)?;
    Ok(snapshot(&manifest()?, None, &digest))
}
