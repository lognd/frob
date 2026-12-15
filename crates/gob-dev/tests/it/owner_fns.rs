//! A `fn` whose name matches an owner's `fn_patterns` may only be defined in an owner crate
//! (library-reuse-audit.md 7.1). Today's other definitions are grandfathered in `owners.toml`
//! (`fn_allowed`); the list can only shrink.
// frob:ticket 01M9XJCJWTVC1DACQKH7GF21NR

use std::collections::BTreeSet;
use std::path::Path;

use super::owners::{Row, glob_match, load, root};

/// Names of `fn` items in `src`, cut at the first `#[cfg(test)]` line.
// frob:ticket 01M9XJCJWTVC1DACQKH7GF21NR
fn fn_names(src: &str) -> Vec<String> {
    let mut out = Vec::new();
    for line in src.lines() {
        let line = line.trim_start();
        if line == "#[cfg(test)]" {
            break;
        }
        if line.starts_with("//") {
            continue;
        }
        let mut words = line.split(|c: char| !(c.is_alphanumeric() || c == '_'));
        while let Some(word) = words.next() {
            if word == "fn"
                && let Some(name) = words.next()
                && !name.is_empty()
            {
                out.push(name.to_string());
            }
        }
    }
    out
}

/// `.rs` files under `dir`, recursively.
fn rust_files(dir: &Path, out: &mut Vec<std::path::PathBuf>) {
    let Ok(entries) = std::fs::read_dir(dir) else {
        return;
    };
    for entry in entries.flatten() {
        let path = entry.path();
        if path.is_dir() {
            rust_files(&path, out);
        } else if path.extension().is_some_and(|e| e == "rs") {
            out.push(path);
        }
    }
}

/// Every `crate::fn` definition in non-test crate source that matches a row's pattern outside the
/// row's owners.
// frob:ticket 01M9XJCJWTVC1DACQKH7GF21NR
fn offenders(rows: &[Row], crates_dir: &Path) -> BTreeSet<(usize, String)> {
    let mut out = BTreeSet::new();
    let Ok(entries) = std::fs::read_dir(crates_dir) else {
        return out;
    };
    for entry in entries.flatten() {
        let Some(krate) = gob_path::exact_text(&entry.file_name()).map(str::to_owned) else {
            continue;
        };
        let mut files = Vec::new();
        rust_files(&entry.path().join("src"), &mut files);
        for file in files {
            let Ok(src) = std::fs::read_to_string(&file) else {
                continue;
            };
            for name in fn_names(&src) {
                for (i, row) in rows.iter().enumerate() {
                    if !row.owners.contains(&krate)
                        && row.fn_patterns.iter().any(|p| glob_match(p, &name))
                    {
                        out.insert((i, format!("{krate}::{name}")));
                    }
                }
            }
        }
    }
    out
}

/// Failures: an offender not grandfathered, and a grandfathered row that no longer exists.
// frob:ticket 01M9XJCJWTVC1DACQKH7GF21NR
fn failures(rows: &[Row], found: &BTreeSet<(usize, String)>) -> Vec<String> {
    let mut out = Vec::new();
    for (i, key) in found {
        if !rows[*i].fn_allowed.contains(key) {
            out.push(format!(
                "`{key}` re-implements {}: call {} instead of defining it",
                rows[*i].capability,
                rows[*i].owners.join(" / ")
            ));
        }
    }
    for (i, row) in rows.iter().enumerate() {
        for key in &row.fn_allowed {
            if !found.contains(&(i, key.clone())) {
                out.push(format!(
                    "stale fn_allowed row `{key}` in owners.toml: remove it"
                ));
            }
        }
    }
    out
}

#[test]
fn owner_only_fns_are_defined_only_in_their_owner() {
    let rows = load();
    let found = offenders(&rows, &root().join("crates"));
    let bad = failures(&rows, &found);
    assert!(bad.is_empty(), "owner fn violations:\n{}", bad.join("\n"));
}

fn row(owner: &str, pattern: &str, allowed: &[&str]) -> Row {
    Row {
        capability: "test capability".into(),
        owners: vec![owner.into()],
        bans: vec![],
        fn_patterns: vec![pattern.into()],
        fn_allowed: allowed.iter().map(|s| (*s).to_string()).collect(),
    }
}

#[test]
fn wildcard_patterns_match_prefix_infix_and_suffix() {
    assert!(glob_match("normalize_path", "normalize_path"));
    assert!(!glob_match("normalize_path", "normalize_paths"));
    assert!(glob_match("is_*test_attr*", "is_rust_test_attr_text"));
    assert!(glob_match("is_*test_attr*", "is_test_attr"));
    assert!(!glob_match("is_*test_attr*", "is_test_path"));
    assert!(glob_match("parse_*version", "parse_tool_version"));
    assert!(!glob_match("parse_*version", "parse_version_line"));
}

#[test]
fn fn_names_stop_at_the_test_module_and_skip_comments() {
    let src = "pub fn a() {}\n// fn b\n    async fn c() {}\n#[cfg(test)]\nfn d() {}\n";
    assert_eq!(fn_names(src), vec!["a", "c"]);
}

#[test]
fn a_new_definition_fails_and_a_fixed_one_goes_stale() {
    let rows = [row(
        "gob-path",
        "normalize_path",
        &["gob-dev::normalize_path"],
    )];
    let found = BTreeSet::from([(0, "gob-dev::normalize_path".to_string())]);
    assert!(failures(&rows, &found).is_empty());
    let more = BTreeSet::from([(0, "crunk::normalize_path".to_string())]);
    let bad = failures(&rows, &more);
    assert_eq!(bad.len(), 2, "{bad:?}");
    assert!(bad[0].contains("crunk::normalize_path") && bad[0].contains("gob-path"));
    assert!(bad[1].contains("stale"));
}
