//! `uv.lock` half of `frob release bump`: the project's own `[[package]]` version.
//!
//! `uv` records the project itself in its lock (`source = { editable = "." }` or `{ virtual = "." }`) with the
//! version `pyproject.toml` declares, so a bump that changes only `pyproject.toml` leaves the lock stale and
//! `uv sync --locked` fails. The entry is found by the normalised `[project] name` and its version set through
//! `toml_edit`, which keeps the rest of the lock byte for byte.

// frob:ticket 01M9GMGPW1G2YGVV32K5Y0N6MP

use std::path::Path;

use toml_edit::{DocumentMut, Item};

use crate::bump::{BumpError, Edit, set_str};
use crate::bump_more::{changed, read, shape};
use crate::pathtext::rel_text;
use crate::rel002;

// frob:ticket 01M9GMGPW1G2YGVV32K5Y0N6MP
/// A package name as `uv` compares it: lower case, every run of `-`, `_` and `.` one `-`.
fn normalize(name: &str) -> String {
    let mut out = String::new();
    for c in name.chars().map(|c| c.to_ascii_lowercase()) {
        let sep = matches!(c, '-' | '_' | '.');
        if !(sep && out.ends_with('-')) {
            out.push(if sep { '-' } else { c });
        }
    }
    out
}

// frob:ticket 01M9GMGPW1G2YGVV32K5Y0N6MP
/// True when the `[[package]]` table is a local project (`source` is `editable` or `virtual`), not a download.
fn is_local(package: &toml_edit::Table) -> bool {
    package
        .get("source")
        .and_then(Item::as_table_like)
        .is_some_and(|s| s.contains_key("editable") || s.contains_key("virtual"))
}

// frob:ticket 01M9GMGPW1G2YGVV32K5Y0N6MP
/// `lock` with the version of the local package `name` set to `version`.
///
/// # Errors
/// [`BumpError::Shape`] when the lock is not TOML.
fn edit_lock(rel: &str, lock: &str, name: &str, version: &str) -> Result<String, BumpError> {
    let mut doc: DocumentMut = lock
        .parse()
        .map_err(|e: toml_edit::TomlError| shape(rel, &e.to_string().replace('\n', " ")))?;
    let wanted = normalize(name);
    let mut touched = false;
    if let Some(packages) = doc
        .as_table_mut()
        .get_mut("package")
        .and_then(Item::as_array_of_tables_mut)
    {
        for package in packages.iter_mut() {
            let own = package
                .get("name")
                .and_then(Item::as_str)
                .is_some_and(|n| normalize(n) == wanted);
            if own
                && package.contains_key("version")
                && is_local(package)
                && let Some(item) = package.get_mut("version")
            {
                touched |= set_str(item, version);
            }
        }
    }
    Ok(if touched {
        doc.to_string()
    } else {
        lock.to_owned()
    })
}

// frob:ticket 01M9GMGPW1G2YGVV32K5Y0N6MP
/// The `uv.lock` edit of a bump to `version`, beside the `pyproject.toml` that declares a static version.
///
/// `None` when there is no such `pyproject.toml`, no lock next to it, or the lock has nothing to change.
///
/// # Errors
/// [`BumpError`] when the lock cannot be read or parsed.
pub(crate) fn plan(root: &Path, version: &str) -> Result<Option<Edit>, BumpError> {
    let Some(pyproject) = rel002::wheel_path(root) else {
        return Ok(None);
    };
    let Some(name) = rel002::wheel_name(&pyproject) else {
        return Ok(None);
    };
    let py_rel = rel_text(root, &pyproject);
    let rel = py_rel
        .rsplit_once('/')
        .map_or_else(|| "uv.lock".to_owned(), |(d, _)| format!("{d}/uv.lock"));
    if !root.join(&rel).is_file() {
        return Ok(None);
    }
    let old = read(root, &rel)?;
    let new = edit_lock(&rel, &old, &name, version)?;
    Ok(changed(&rel, old, new))
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::fs;

    const LOCK: &str = "version = 1\nrequires-python = \">=3.10\"\n\n[[package]]\nname = \"requests\"\nversion = \"1.0.0\"\nsource = { registry = \"https://pypi.org/simple\" }\n\n[[package]]\nname = \"My_App\"\nversion = \"1.0.0\" # own\nsource = { editable = \".\" }\n";

    // frob:tests crates/frob-release/src/bump_uv.rs::normalize
    #[test]
    fn names_compare_the_way_uv_compares_them() {
        assert_eq!(normalize("My_App"), "my-app");
        assert_eq!(normalize("a.-_b"), "a-b");
    }

    // frob:tests crates/frob-release/src/bump_uv.rs::edit_lock
    #[test]
    fn the_local_package_is_set_and_comments_are_kept() {
        let out = edit_lock("uv.lock", LOCK, "my-app", "2.0.0").unwrap();
        assert!(out.contains("version = \"2.0.0\" # own"));
        assert_eq!(out.matches("version = \"1.0.0\"").count(), 1);
    }

    // frob:tests crates/frob-release/src/bump_uv.rs::edit_lock
    #[test]
    fn a_registry_package_of_another_name_is_left_alone() {
        let registry = edit_lock("uv.lock", LOCK, "requests", "2.0.0").unwrap();
        assert_eq!(registry, LOCK);
    }

    // frob:tests crates/frob-release/src/bump_uv.rs::plan
    #[test]
    fn the_lock_beside_the_pyproject_is_edited_and_a_missing_lock_is_not_an_error() {
        let d = tempfile::tempdir().unwrap();
        fs::write(
            d.path().join("pyproject.toml"),
            "[project]\nname = \"my-app\"\nversion = \"1.0.0\"\n",
        )
        .unwrap();
        assert!(plan(d.path(), "2.0.0").unwrap().is_none());
        fs::write(d.path().join("uv.lock"), LOCK).unwrap();
        let edit = plan(d.path(), "2.0.0").unwrap().unwrap();
        assert_eq!(edit.path, "uv.lock");
        assert!(edit.new.contains("\"2.0.0\""));
    }
}
