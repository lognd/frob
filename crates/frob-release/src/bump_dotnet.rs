//! .NET half of `frob release bump`: `<Version>` in project files and `Directory.Build.props`.
//!
//! Every `*.csproj`, `*.fsproj`, `*.vbproj` and `Directory.Build.props` under the root that declares a literal
//! `<PropertyGroup><Version>` is set to the new version. The first one found is the "before" version. Property
//! references (`$(VersionPrefix)`) are not literals and are left alone.

// frob:ticket 01M9GMGPW1G2YGVV32K5Y0N6MP

use std::path::Path;

use crate::bump::BumpError;
use crate::bump_more::{Planned, changed, check, find_files, read, shape};
use crate::bump_xml;

const VERSION: [&str; 3] = ["Project", "PropertyGroup", "Version"];

// frob:ticket 01M9GMGPW1G2YGVV32K5Y0N6MP
/// True for a project file or the shared build props file.
fn is_manifest(rel: &str) -> bool {
    let name = rel.rsplit('/').next().unwrap_or(rel);
    name == "Directory.Build.props"
        || [".csproj", ".fsproj", ".vbproj"]
            .iter()
            .any(|ext| name.ends_with(ext))
}

// frob:ticket 01M9GMGPW1G2YGVV32K5Y0N6MP
/// Every .NET edit of a bump to `version`, and the first declared version before it.
///
/// `None` when no project file declares a literal `<Version>`.
///
/// # Errors
/// [`BumpError`] for a non-semver version, a downgrade without `allow_downgrade`, a project file that is not
/// well-formed XML or an unreadable file.
pub(crate) fn plan(
    root: &Path,
    version: &str,
    allow_downgrade: bool,
) -> Result<Option<Planned>, BumpError> {
    let mut declared: Vec<(String, String, String)> = Vec::new();
    for rel in find_files(root, is_manifest)? {
        let text = read(root, &rel)?;
        if let Some(v) = bump_xml::first(&text, &VERSION).map_err(|e| shape(&rel, &e))? {
            declared.push((rel, text, v));
        }
    }
    let Some(old) = declared.first().map(|d| d.2.clone()) else {
        return Ok(None);
    };
    check(&old, version, allow_downgrade)?;
    let mut edits = Vec::new();
    for (rel, text, _) in declared {
        let new =
            bump_xml::set_where(&text, &VERSION, |_| true, version).map_err(|e| shape(&rel, &e))?;
        edits.extend(changed(&rel, text, new));
    }
    Ok(Some((edits, Some(old))))
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::fs;

    const CSPROJ: &str = "<Project Sdk=\"Microsoft.NET.Sdk\">\n  <PropertyGroup>\n    <TargetFramework>net8.0</TargetFramework>\n    <Version>1.0.0</Version>\n  </PropertyGroup>\n</Project>\n";

    // frob:tests crates/frob-release/src/bump_dotnet.rs::is_manifest
    #[test]
    fn project_files_and_build_props_are_manifests() {
        assert!(is_manifest("src/App/App.csproj"));
        assert!(is_manifest("Directory.Build.props"));
        assert!(is_manifest("a/b.fsproj"));
        assert!(!is_manifest("App.csproj.user"));
        assert!(!is_manifest("Program.cs"));
    }

    // frob:tests crates/frob-release/src/bump_dotnet.rs::plan
    #[test]
    fn a_declared_version_is_set_and_a_project_without_one_is_left_alone() {
        let d = tempfile::tempdir().unwrap();
        fs::write(d.path().join("App.csproj"), CSPROJ).unwrap();
        fs::write(
            d.path().join("Lib.csproj"),
            "<Project Sdk=\"Microsoft.NET.Sdk\"><PropertyGroup><TargetFramework>net8.0</TargetFramework></PropertyGroup></Project>",
        )
        .unwrap();
        let (edits, old) = plan(d.path(), "1.2.0", false).unwrap().unwrap();
        assert_eq!(old.as_deref(), Some("1.0.0"));
        assert_eq!(edits.len(), 1);
        assert_eq!(edits[0].new, CSPROJ.replace("1.0.0", "1.2.0"));
    }

    // frob:tests crates/frob-release/src/bump_dotnet.rs::plan
    #[test]
    fn nothing_is_planned_without_a_version_and_a_downgrade_is_refused() {
        let d = tempfile::tempdir().unwrap();
        assert!(plan(d.path(), "1.0.0", false).unwrap().is_none());
        fs::write(d.path().join("App.csproj"), CSPROJ).unwrap();
        assert!(matches!(
            plan(d.path(), "0.1.0", false),
            Err(BumpError::Downgrade { .. })
        ));
    }
}
