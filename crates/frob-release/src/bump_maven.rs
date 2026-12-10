//! Maven half of `frob release bump`: `pom.xml` versions.
//!
//! The root `pom.xml`'s `<project><version>` (or its `<parent><version>` when it declares none) is the current
//! version. Every `pom.xml` under the root follows: its own literal `<version>` when it equals the current one,
//! and its `<parent><version>` when the parent is another pom of the repository. Property references
//! (`${revision}`) are not literals and are left alone.

// frob:ticket 01M9GMGPW1G2YGVV32K5Y0N6MP

use std::collections::BTreeSet;
use std::path::Path;

use crate::bump::{BumpError, Edit};
use crate::bump_more::{Planned, changed, check, find_files, read, shape};
use crate::bump_xml;

const OWN: [&str; 2] = ["project", "version"];
const PARENT: [&str; 3] = ["project", "parent", "version"];
const NAME: [&str; 2] = ["project", "artifactId"];
const PARENT_NAME: [&str; 3] = ["project", "parent", "artifactId"];

// frob:ticket 01M9GMGPW1G2YGVV32K5Y0N6MP
/// The artifact id a pom declares, `None` when it declares none.
fn artifact(rel: &str, text: &str) -> Result<Option<String>, BumpError> {
    bump_xml::first(text, &NAME).map_err(|e| shape(rel, &e))
}

// frob:ticket 01M9GMGPW1G2YGVV32K5Y0N6MP
/// The version of the root pom: its own, else its parent's.
fn current(rel: &str, text: &str) -> Result<Option<String>, BumpError> {
    let own = bump_xml::first(text, &OWN).map_err(|e| shape(rel, &e))?;
    match own {
        Some(v) => Ok(Some(v)),
        None => bump_xml::first(text, &PARENT).map_err(|e| shape(rel, &e)),
    }
}

// frob:ticket 01M9GMGPW1G2YGVV32K5Y0N6MP
/// One pom's text with its version and its in-repository parent pin at `version`.
fn edit_pom(
    rel: &str,
    text: &str,
    names: &BTreeSet<String>,
    old: &str,
    version: &str,
) -> Result<String, BumpError> {
    let own = bump_xml::set_where(text, &OWN, |v| v == old, version).map_err(|e| shape(rel, &e))?;
    let parent = bump_xml::first(&own, &PARENT_NAME).map_err(|e| shape(rel, &e))?;
    if parent.is_some_and(|p| names.contains(&p)) {
        return bump_xml::set_where(&own, &PARENT, |_| true, version).map_err(|e| shape(rel, &e));
    }
    Ok(own)
}

// frob:ticket 01M9GMGPW1G2YGVV32K5Y0N6MP
/// Every Maven edit of a bump to `version`, and the root version before it.
///
/// `None` when the root has no `pom.xml` or it declares no literal version.
///
/// # Errors
/// [`BumpError`] for a non-semver version, a downgrade without `allow_downgrade`, a pom that is not
/// well-formed XML or an unreadable file.
pub(crate) fn plan(
    root: &Path,
    version: &str,
    allow_downgrade: bool,
) -> Result<Option<Planned>, BumpError> {
    if !root.join("pom.xml").is_file() {
        return Ok(None);
    }
    let Some(old) = current("pom.xml", &read(root, "pom.xml")?)? else {
        return Ok(None);
    };
    check(&old, version, allow_downgrade)?;
    let poms = find_files(root, |p| p == "pom.xml" || p.ends_with("/pom.xml"))?;
    let mut texts = Vec::new();
    for rel in &poms {
        texts.push((rel, read(root, rel)?));
    }
    let mut names = BTreeSet::new();
    for (rel, text) in &texts {
        names.extend(artifact(rel, text)?);
    }
    let mut edits: Vec<Edit> = Vec::new();
    for (rel, text) in texts {
        let new = edit_pom(rel, &text, &names, &old, version)?;
        edits.extend(changed(rel, text, new));
    }
    Ok(Some((edits, Some(old))))
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::fs;

    const ROOT: &str = "<project>\n  <groupId>g</groupId>\n  <artifactId>root</artifactId>\n  <version>1.0.0</version>\n  <modules><module>app</module></modules>\n</project>\n";
    const APP: &str = "<project>\n  <parent>\n    <artifactId>root</artifactId>\n    <version>1.0.0</version>\n  </parent>\n  <artifactId>app</artifactId>\n  <dependencies><dependency><artifactId>x</artifactId><version>1.0.0</version></dependency></dependencies>\n</project>\n";

    fn put(root: &Path, rel: &str, text: &str) {
        let path = root.join(rel);
        fs::create_dir_all(path.parent().unwrap()).unwrap();
        fs::write(path, text).unwrap();
    }

    // frob:tests crates/frob-release/src/bump_maven.rs::plan
    #[test]
    fn the_root_and_a_module_parent_follow_and_a_dependency_does_not() {
        let d = tempfile::tempdir().unwrap();
        put(d.path(), "pom.xml", ROOT);
        put(d.path(), "app/pom.xml", APP);
        let (edits, old) = plan(d.path(), "1.1.0", false).unwrap().unwrap();
        assert_eq!(old.as_deref(), Some("1.0.0"));
        let paths: Vec<&str> = edits.iter().map(|e| e.path.as_str()).collect();
        assert_eq!(paths, ["app/pom.xml", "pom.xml"]);
        assert!(
            edits[0]
                .new
                .contains("<version>1.1.0</version>\n  </parent>")
        );
        assert!(
            edits[0]
                .new
                .contains("<artifactId>x</artifactId><version>1.0.0</version>")
        );
    }

    // frob:tests crates/frob-release/src/bump_maven.rs::plan
    #[test]
    fn no_pom_plans_nothing_and_a_downgrade_or_broken_pom_is_refused() {
        let d = tempfile::tempdir().unwrap();
        assert!(plan(d.path(), "1.0.0", false).unwrap().is_none());
        put(d.path(), "pom.xml", ROOT);
        assert!(matches!(
            plan(d.path(), "0.9.0", false),
            Err(BumpError::Downgrade { .. })
        ));
        put(d.path(), "pom.xml", "<project><version>1.0.0</project>");
        assert!(matches!(
            plan(d.path(), "1.1.0", false),
            Err(BumpError::Shape { .. })
        ));
    }

    // frob:tests crates/frob-release/src/bump_maven.rs::edit_pom
    #[test]
    fn a_parent_outside_the_repository_is_not_re_pinned() {
        let names: BTreeSet<String> = ["other".to_owned()].into();
        let out = edit_pom("pom.xml", APP, &names, "1.0.0", "2.0.0").unwrap();
        assert_eq!(out, APP);
    }
}
