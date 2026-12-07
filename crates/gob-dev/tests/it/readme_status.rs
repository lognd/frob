//! The README product table says "Preview" or "Released" exactly as `[release] preview` in
//! `frob.toml` does, and carries no version number that would go stale at the next release.
// frob:ticket 01M97379927Z5R4YSTJGZMCE91

use std::path::PathBuf;

fn root() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../..")
}

/// The product names under `key` of `[release]` in `frob.toml`.
fn release_list(key: &str) -> Vec<String> {
    let text = std::fs::read_to_string(root().join("frob.toml")).unwrap();
    let table: toml::Table = text.parse().unwrap();
    table["release"][key]
        .as_array()
        .unwrap()
        .iter()
        .map(|v| v.as_str().unwrap().to_owned())
        .collect()
}

/// The status cell (last column) of the README row of `product`.
fn status_cell(readme: &str, product: &str) -> String {
    let prefix = format!("| **{product}** |");
    let row = readme
        .lines()
        .find(|l| l.starts_with(&prefix))
        .unwrap_or_else(|| panic!("README.md has no table row for {product}"));
    row.trim_end_matches('|')
        .rsplit('|')
        .next()
        .unwrap()
        .trim()
        .to_owned()
}

/// True when `text` holds a `digits.digits` run such as `0.533`.
fn has_version(text: &str) -> bool {
    let b = text.as_bytes();
    (1..b.len().saturating_sub(1))
        .any(|i| b[i] == b'.' && b[i - 1].is_ascii_digit() && b[i + 1].is_ascii_digit())
}

#[test]
fn readme_status_matches_the_preview_list_and_names_no_version() {
    let readme = std::fs::read_to_string(root().join("README.md")).unwrap();
    let preview = release_list("preview");
    for product in release_list("products") {
        let cell = status_cell(&readme, &product);
        let want = if preview.contains(&product) {
            "Preview"
        } else {
            "Released"
        };
        assert!(
            cell.starts_with(want),
            "README says `{cell}` for {product}; frob.toml [release] says {want}"
        );
        assert!(
            !has_version(&cell),
            "the status of {product} names a version: `{cell}`; the products release in lockstep"
        );
    }
}
