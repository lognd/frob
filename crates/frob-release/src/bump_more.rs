//! The non-Cargo halves of `frob release bump`, gathered: JavaScript, Maven, .NET, C and Go.
//!
//! Each kind plans its own edits from the manifests at the repository root (or below it), returns `None` when
//! the repository is not of that kind, and never touches a file another kind owns. Go has no version in
//! `go.mod`, so a Go module is a valid bump target with nothing to edit: the release is the tag.

// frob:ticket 01M9GMGPW1G2YGVV32K5Y0N6MP

use std::fs;
use std::path::Path;

use gob_version::parse_semver;

use crate::bump::{BumpError, Edit};
use crate::{bump_c, bump_dotnet, bump_js, bump_maven};

/// One kind's plan: its edits and the version it had before, when it declares one.
pub(crate) type Planned = (Vec<Edit>, Option<String>);

// frob:ticket 01M9GMGPW1G2YGVV32K5Y0N6MP
/// Every non-Cargo plan that applies to the repository at `root`, in a fixed order.
///
/// # Errors
/// [`BumpError`] from any kind: a non-semver version, a downgrade without `allow_downgrade`, an unparsable
/// manifest or an unreadable file.
pub(crate) fn plan(
    root: &Path,
    version: &str,
    allow_downgrade: bool,
) -> Result<Vec<Planned>, BumpError> {
    let js = bump_js::plan(root, version, allow_downgrade)?.map(|(e, c)| (e, Some(c)));
    let found = [
        js,
        bump_maven::plan(root, version, allow_downgrade)?,
        bump_dotnet::plan(root, version, allow_downgrade)?,
        bump_c::plan(root, version, allow_downgrade)?,
        plan_go(root),
    ];
    Ok(found.into_iter().flatten().collect())
}

// frob:ticket 01M9GMGPW1G2YGVV32K5Y0N6MP
/// A Go module (`go.mod` or `go.work` at the root) has nothing to edit: its version is the tag.
fn plan_go(root: &Path) -> Option<Planned> {
    let is_go = ["go.mod", "go.work"].iter().any(|f| root.join(f).is_file());
    is_go.then(|| {
        tracing::info!("bump: Go module, the version is the tag; no file to edit");
        (Vec::new(), None)
    })
}

// frob:ticket 01M9YQ7FZ1A627E7GX9PVS9X7B
/// Refuse a non-semver `version`, and a downgrade from `current` unless `allow_downgrade`.
///
/// A `current` that is not semver (a four-part .NET version) is not compared.
///
/// # Errors
/// [`BumpError::InvalidVersion`] or [`BumpError::Downgrade`].
pub(crate) fn check(current: &str, version: &str, allow_downgrade: bool) -> Result<(), BumpError> {
    let requested =
        parse_semver(version).map_err(|_| BumpError::InvalidVersion(version.to_owned()))?;
    if let Ok(cur) = parse_semver(current)
        && requested.cmp_precedence(&cur).is_lt()
        && !allow_downgrade
    {
        return Err(BumpError::Downgrade {
            current: cur.raw,
            requested: requested.raw,
        });
    }
    Ok(())
}

// frob:ticket 01M9GMGPW1G2YGVV32K5Y0N6MP
/// The text of `rel` under `root`.
///
/// # Errors
/// [`BumpError::Io`] when it cannot be read.
pub(crate) fn read(root: &Path, rel: &str) -> Result<String, BumpError> {
    let path = root.join(rel);
    fs::read_to_string(&path).map_err(|e| BumpError::Io {
        op: "read",
        path,
        reason: e.to_string(),
    })
}

// frob:ticket 01M9GMGPW1G2YGVV32K5Y0N6MP
/// An edit of `rel` when `new` differs from `old`.
pub(crate) fn changed(rel: &str, old: String, new: String) -> Option<Edit> {
    (old != new).then(|| Edit {
        path: rel.to_owned(),
        old,
        new,
    })
}

// frob:ticket 01M9GMGPW1G2YGVV32K5Y0N6MP
/// The root-relative paths of the files under `root` that `wanted` accepts, sorted.
///
/// # Errors
/// [`BumpError::Unresolved`] when the walk fails.
pub(crate) fn find_files(
    root: &Path,
    wanted: impl Fn(&str) -> bool,
) -> Result<Vec<String>, BumpError> {
    let walked = gob_walk::walk_paths(root, &gob_walk::WalkConfig::default())
        .map_err(|e| BumpError::Unresolved(vec![format!("cannot list files: {e}")]))?;
    Ok(walked
        .files
        .into_iter()
        .map(|f| f.path)
        .filter(|p| wanted(p))
        .collect())
}

// frob:ticket 01M9GMGPW1G2YGVV32K5Y0N6MP
/// The Shape error for XML or build text of `rel` that cannot be parsed.
pub(crate) fn shape(rel: &str, reason: &str) -> BumpError {
    BumpError::Shape {
        path: rel.to_owned(),
        reason: format!("cannot be parsed: {reason}"),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    // frob:tests crates/frob-release/src/bump_more.rs::plan_go
    #[test]
    fn a_go_module_is_a_bump_target_with_nothing_to_edit() {
        let d = tempfile::tempdir().unwrap();
        assert!(plan_go(d.path()).is_none());
        fs::write(d.path().join("go.mod"), "module example.com/m\n\ngo 1.22\n").unwrap();
        let (edits, current) = plan_go(d.path()).unwrap();
        assert!(edits.is_empty());
        assert!(current.is_none());
    }

    // frob:tests crates/frob-release/src/bump_more.rs::check
    #[test]
    fn a_downgrade_is_refused_and_a_four_part_current_is_not_compared() {
        assert!(matches!(
            check("2.0.0", "1.0.0", false),
            Err(BumpError::Downgrade { .. })
        ));
        assert!(check("2.0.0", "1.0.0", true).is_ok());
        assert!(check("1.2.3.4", "1.0.0", false).is_ok());
        assert!(matches!(
            check("1.0.0", "one", false),
            Err(BumpError::InvalidVersion(_))
        ));
    }
}
