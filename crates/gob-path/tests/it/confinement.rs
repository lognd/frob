//! The path-to-text confinement allow list (docs/design/shared/architecture.md section 3): it can only shrink.
// frob:ticket 01M41S1KX3ZVF51H8KPJ3YXZF9

use std::collections::BTreeSet;
use std::fs;
use std::path::{Path, PathBuf};

/// Marker carried by the crate-level `#![expect(clippy::disallowed_methods, ..)]` of an allow-listed target.
const MARKER: &str = "confinement allow list:";

/// Crates that still convert paths to text. Remove an entry when its migration ticket lands; never add one.
const ALLOW: &[&str] = &[
    "crunk",
    "crunk-ingest",
    "crunk-rules",
    "crunk-spec",
    "crunk-tailwind",
    "crunk-tokens",
];

/// Every `.rs` file under `dir`, recursively.
fn rust_files(dir: &Path, out: &mut Vec<PathBuf>) {
    let Ok(entries) = fs::read_dir(dir) else {
        return;
    };
    for entry in entries.flatten() {
        let p = entry.path();
        if p.is_dir() {
            rust_files(&p, out);
        } else if p.extension().is_some_and(|e| e == "rs") {
            out.push(p);
        }
    }
}

/// Crates (other than gob-path) whose sources carry the allow-list marker.
#[expect(
    clippy::disallowed_methods,
    reason = "gob-path is the one crate that converts paths to text"
)]
fn marked_crates() -> BTreeSet<String> {
    let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("..");
    let mut found = BTreeSet::new();
    for entry in fs::read_dir(&root).unwrap().flatten() {
        let name = entry.file_name().to_string_lossy().into_owned();
        if name == "gob-path" || !entry.path().is_dir() {
            continue;
        }
        let mut files = Vec::new();
        rust_files(&entry.path(), &mut files);
        if files
            .iter()
            .any(|f| fs::read_to_string(f).is_ok_and(|s| s.contains(MARKER)))
        {
            found.insert(name);
        }
    }
    found
}

// frob:tests allow_list_matches_markers
#[test]
fn allow_list_matches_markers() {
    let marked = marked_crates();
    let listed: BTreeSet<String> = ALLOW.iter().map(|s| (*s).to_owned()).collect();
    let unlisted: Vec<_> = marked.difference(&listed).collect();
    assert!(
        unlisted.is_empty(),
        "crates carry the confinement marker but are not on ALLOW (the list may only shrink; \
         use gob_path::Shown, RelPath or Arg instead): {unlisted:?}"
    );
    let stale: Vec<_> = listed.difference(&marked).collect();
    assert!(
        stale.is_empty(),
        "crates on ALLOW no longer convert paths to text; remove them from ALLOW: {stale:?}"
    );
}

// frob:tests allow_list_is_sorted
#[test]
fn allow_list_is_sorted() {
    assert!(
        ALLOW.windows(2).all(|w| w[0] < w[1]),
        "ALLOW must be sorted and unique"
    );
}

/// A std or third-party API with a workspace owner (library-reuse-audit.md 7.1 rule 2). Text-scan
/// ratchet: a crate outside `owners` may contain at most its `allow` count of lines calling it.
struct Confined {
    api: &'static str,
    /// Substrings that mark a call line.
    patterns: &'static [&'static str],
    owners: &'static [&'static str],
    /// (crate, call lines today). Lower a count when lines move to the owner; never raise or add.
    allow: &'static [(&'static str, usize)],
}

// frob:ticket 01M9XB2CQZFXRNY18C3NYSAFT5
const CONFINED: &[Confined] = &[
    Confined {
        api: "walkdir::WalkDir::new",
        patterns: &["WalkDir::new("],
        owners: &["gob-walk"],
        allow: &[("gob-exec", 1), ("gob-mdtest", 3)],
    },
    Confined {
        api: "globset::{Glob, GlobBuilder, GlobSetBuilder}::new",
        patterns: &["Glob::new(", "GlobBuilder::new(", "GlobSetBuilder::new("],
        owners: &["gob-walk"],
        allow: &[
            ("frob-lease", 2),
            ("frob-obligations", 6),
            ("gob-check", 4),
            ("gob-packs", 3),
            ("gob-plan", 9),
            ("grimble-ci", 1),
        ],
    },
    Confined {
        api: "std::fs::read_dir",
        patterns: &["read_dir("],
        owners: &["gob-fs", "gob-walk"],
        allow: &[
            ("crunk", 16),
            ("crunk-check", 1),
            ("crunk-ingest", 4),
            ("crunk-rules", 6),
            ("crunk-spec", 5),
            ("crunk-tokens", 4),
            ("frob", 28),
            ("frob-check", 1),
            ("frob-docgen", 3),
            ("frob-evidence", 19),
            ("frob-land", 6),
            ("frob-lease", 2),
            ("frob-ledger", 8),
            ("frob-pm", 2),
            ("frob-release", 7),
            ("frob-tests", 1),
            ("frob-worktree", 10),
            ("gob-check", 2),
            ("gob-cli", 2),
            ("gob-config", 1),
            ("gob-dev", 18),
            ("gob-exec", 1),
            ("gob-frameworks", 2),
            ("gob-git", 2),
            ("gob-ir", 1),
            ("gob-mdtest", 1),
            ("gob-packs", 3),
            ("gob-pattern", 1),
            ("gob-plan", 7),
            ("gob-rules", 7),
            ("gob-symbols", 11),
            ("gob-testsupport", 1),
            ("gob-text", 1),
            ("gob-time", 1),
            ("gob-trust", 5),
            ("grimble", 6),
            ("grimble-arch", 3),
            ("grimble-bind", 3),
            ("grimble-check", 1),
            ("grimble-model", 3),
            ("grimble-vet", 1),
        ],
    },
];

/// Lines of `src` that call one of `patterns` (comment-only lines do not count).
// frob:ticket 01M9XB2CQZFXRNY18C3NYSAFT5
fn call_lines(src: &str, patterns: &[&str]) -> usize {
    src.lines()
        .filter(|l| !l.trim_start().starts_with("//"))
        .filter(|l| patterns.iter().any(|p| l.contains(p)))
        .count()
}

/// Call-line counts per crate directory (excluding `skip` and gob-path, which scans itself).
// frob:ticket 01M9XB2CQZFXRNY18C3NYSAFT5
#[expect(
    clippy::disallowed_methods,
    reason = "gob-path is the one crate that converts paths to text"
)]
fn crate_counts(patterns: &[&str], skip: &[&str]) -> std::collections::BTreeMap<String, usize> {
    let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("..");
    let mut counts = std::collections::BTreeMap::new();
    for entry in fs::read_dir(&root).unwrap().flatten() {
        let name = entry.file_name().to_string_lossy().into_owned();
        if name == "gob-path" || skip.contains(&name.as_str()) || !entry.path().is_dir() {
            continue;
        }
        let mut files = Vec::new();
        rust_files(&entry.path(), &mut files);
        let n: usize = files
            .iter()
            .filter_map(|f| fs::read_to_string(f).ok())
            .map(|s| call_lines(&s, patterns))
            .sum();
        if n > 0 {
            counts.insert(name, n);
        }
    }
    counts
}

/// Failures of `counts` against `row`: growth or a new crate fails, and a count below its allowance is
/// stale (lower it), so the list can only shrink.
// frob:ticket 01M9XB2CQZFXRNY18C3NYSAFT5
fn confined_failures(
    row: &Confined,
    counts: &std::collections::BTreeMap<String, usize>,
) -> Vec<String> {
    let mut out = Vec::new();
    for (krate, n) in counts {
        let allowed = row
            .allow
            .iter()
            .find(|(c, _)| c == krate)
            .map_or(0, |a| a.1);
        if *n > allowed {
            out.push(format!(
                "{krate} has {n} `{}` call lines, allowed {allowed}: use {} instead",
                row.api,
                row.owners.join(" / ")
            ));
        }
    }
    for (krate, allowed) in row.allow {
        let n = counts.get(*krate).copied().unwrap_or(0);
        if n < *allowed {
            out.push(format!(
                "stale allowance for {krate} on `{}`: {n} call lines left, allowed {allowed}; lower it",
                row.api
            ));
        }
    }
    out
}

// frob:tests every_confined_api_is_called_outside_its_owner_only_within_the_allowance
#[test]
fn every_confined_api_is_called_outside_its_owner_only_within_the_allowance() {
    for row in CONFINED {
        let bad = confined_failures(row, &crate_counts(row.patterns, row.owners));
        assert!(bad.is_empty(), "{}:\n{}", row.api, bad.join("\n"));
    }
}

// frob:tests call_lines_counts_calls_and_skips_comments
#[test]
fn call_lines_counts_calls_and_skips_comments() {
    let src = "let a = fs::read_dir(p);\n// read_dir(x) is slow\n    /// read_dir(y)\nlet b = 1;\nread_dir(z)";
    assert_eq!(call_lines(src, &["read_dir("]), 2);
    assert_eq!(call_lines(src, &["nothing("]), 0);
    assert_eq!(
        call_lines(
            "Glob::new(a); GlobBuilder::new(b)\nx",
            &["Glob::new(", "GlobBuilder::new("]
        ),
        1
    );
}

// frob:tests confined_failures_reject_growth_and_stale_allowances
#[test]
fn confined_failures_reject_growth_and_stale_allowances() {
    let row = Confined {
        api: "api",
        patterns: &["api("],
        owners: &["owner"],
        allow: &[("a", 2), ("b", 1)],
    };
    let counts = |v: &[(&str, usize)]| v.iter().map(|(c, n)| (c.to_string(), *n)).collect();
    assert!(confined_failures(&row, &counts(&[("a", 2), ("b", 1)])).is_empty());
    let grown = confined_failures(&row, &counts(&[("a", 3), ("b", 1)]));
    assert!(
        grown.len() == 1 && grown[0].contains("a has 3") && grown[0].contains("owner"),
        "{grown:?}"
    );
    let new = confined_failures(&row, &counts(&[("a", 2), ("b", 1), ("c", 1)]));
    assert!(new.len() == 1 && new[0].contains("c has 1"), "{new:?}");
    let stale = confined_failures(&row, &counts(&[("a", 1), ("b", 1)]));
    assert!(
        stale.len() == 1 && stale[0].contains("stale allowance for a"),
        "{stale:?}"
    );
    let gone = confined_failures(&row, &counts(&[("a", 2)]));
    assert!(gone[0].contains("stale allowance for b"), "{gone:?}");
}

// frob:tests confined_allow_lists_are_sorted
#[test]
fn confined_allow_lists_are_sorted() {
    for row in CONFINED {
        assert!(
            row.allow.windows(2).all(|w| w[0].0 < w[1].0),
            "{}: allow must be sorted and unique",
            row.api
        );
    }
}
