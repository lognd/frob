//! The `grimble-websec` pack: WEBSEC (registered inside SEC), SQL, COMPLY (with PII), ROUTE and
//! WEBPERF (server side) rules in GRL. The sources live under `packs/grimble-websec`, embedded so
//! the pack ships in the binary; every rule must compile with a firing and a clean example
//! (GRL011). The `net` capability atom comes from core-effects and is not redefined here;
//! `db.query` is declared by no pack yet (planned with the STORE family, ~3VM7F8C).
// frob:ticket 01M952AEW2F9WCHMWWMM4VNWEH

// frob:ticket 01M43AWPD2DYMS2CVTJRD56D5R

use std::path::Path;

use gob_packs::lock::LockedPack;
use gob_packs::{Digest, Manifest, PackError};
use gob_plan::plan::Plan;

/// The pack name.
pub const NAME: &str = "grimble-websec";
/// The label used for the embedded manifest in error messages.
pub const FILE: &str = "<builtin>/grimble-websec/pack.toml";

const MANIFEST_TEXT: &str = include_str!("../embedded/packs/grimble-websec/pack.toml");

/// Embedded GRL sources by pack-relative path, one rule per file.
pub const RULES: [(&str, &str); 23] = [
    (
        "rules/SEC101.grl",
        include_str!("../embedded/packs/grimble-websec/rules/SEC101.grl"),
    ),
    (
        "rules/websec/SEC102.grl",
        include_str!("../embedded/packs/grimble-websec/rules/websec/SEC102.grl"),
    ),
    (
        "rules/websec/SEC103.grl",
        include_str!("../embedded/packs/grimble-websec/rules/websec/SEC103.grl"),
    ),
    (
        "rules/websec/SEC104.grl",
        include_str!("../embedded/packs/grimble-websec/rules/websec/SEC104.grl"),
    ),
    (
        "rules/SQL101.grl",
        include_str!("../embedded/packs/grimble-websec/rules/SQL101.grl"),
    ),
    (
        "rules/sql/SQL102.grl",
        include_str!("../embedded/packs/grimble-websec/rules/sql/SQL102.grl"),
    ),
    (
        "rules/sql/SQL103.grl",
        include_str!("../embedded/packs/grimble-websec/rules/sql/SQL103.grl"),
    ),
    (
        "rules/sql/SQL104.grl",
        include_str!("../embedded/packs/grimble-websec/rules/sql/SQL104.grl"),
    ),
    (
        "rules/COMPLY101.grl",
        include_str!("../embedded/packs/grimble-websec/rules/COMPLY101.grl"),
    ),
    (
        "rules/ROUTE101.grl",
        include_str!("../embedded/packs/grimble-websec/rules/ROUTE101.grl"),
    ),
    (
        "rules/route/ROUTE102.grl",
        include_str!("../embedded/packs/grimble-websec/rules/route/ROUTE102.grl"),
    ),
    (
        "rules/route/ROUTE103.grl",
        include_str!("../embedded/packs/grimble-websec/rules/route/ROUTE103.grl"),
    ),
    (
        "rules/route/ROUTE104.grl",
        include_str!("../embedded/packs/grimble-websec/rules/route/ROUTE104.grl"),
    ),
    (
        "rules/route/ROUTE105.grl",
        include_str!("../embedded/packs/grimble-websec/rules/route/ROUTE105.grl"),
    ),
    (
        "rules/route/ROUTE106.grl",
        include_str!("../embedded/packs/grimble-websec/rules/route/ROUTE106.grl"),
    ),
    (
        "rules/route/ROUTE107.grl",
        include_str!("../embedded/packs/grimble-websec/rules/route/ROUTE107.grl"),
    ),
    (
        "rules/comply-pii/PII101.grl",
        include_str!("../embedded/packs/grimble-websec/rules/comply-pii/PII101.grl"),
    ),
    (
        "rules/comply-pii/PII102.grl",
        include_str!("../embedded/packs/grimble-websec/rules/comply-pii/PII102.grl"),
    ),
    (
        "rules/comply-pii/PII103.grl",
        include_str!("../embedded/packs/grimble-websec/rules/comply-pii/PII103.grl"),
    ),
    (
        "rules/WEBPERF201.grl",
        include_str!("../embedded/packs/grimble-websec/rules/WEBPERF201.grl"),
    ),
    (
        "rules/webperf-server/WEBPERF202.grl",
        include_str!("../embedded/packs/grimble-websec/rules/webperf-server/WEBPERF202.grl"),
    ),
    (
        "rules/webperf-server/WEBPERF203.grl",
        include_str!("../embedded/packs/grimble-websec/rules/webperf-server/WEBPERF203.grl"),
    ),
    (
        "rules/webperf-server/WEBPERF204.grl",
        include_str!("../embedded/packs/grimble-websec/rules/webperf-server/WEBPERF204.grl"),
    ),
];

pub use gob_packs::sysdesign::CatalogRow;

/// Why the pack does not build.
pub use gob_packs::embedded::PackBuildError;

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
    gob_packs::embedded::compile_embedded(NAME, file, text)
}

/// Compiles every embedded rule, in source order.
///
/// # Errors
/// The first [`PackBuildError`] of any rule.
pub fn plans() -> Result<Vec<Plan>, PackBuildError> {
    gob_packs::embedded::plans_of(NAME, &RULES)
}

/// The namespace of a rule id: the id without its trailing digits.
fn namespace_of(rule: &str) -> &str {
    rule.trim_end_matches(|c: char| c.is_ascii_digit())
}

/// The family label of a rule id; WEBSEC rules carry SEC ids, every other family is its namespace.
fn family_of(rule: &str) -> &str {
    match namespace_of(rule) {
        "SEC" => "WEBSEC",
        other => other,
    }
}

/// The pack's `grimble rule catalog` rows, one per rule.
///
/// # Errors
/// [`PackBuildError`] if the pack does not compile.
pub fn catalog() -> Result<Vec<CatalogRow>, PackBuildError> {
    Ok(gob_packs::sysdesign::catalog_rows(
        NAME,
        &plans()?,
        family_of,
    ))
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
    gob_packs::embedded::verify_embedded(NAME, (MANIFEST_TEXT, &RULES), root, read)
}

/// The lock entry for the pack tree at `root`: the tree digest covers every file under it.
///
/// # Errors
/// As [`verify_tree`], or PACK005 if the embedded manifest is malformed.
pub fn locked(
    root: &Path,
    read: impl Fn(&Path) -> Option<Vec<u8>>,
) -> Result<LockedPack, PackBuildError> {
    gob_packs::embedded::locked_embedded(verify_tree(root, read), manifest())
}
