//! Dependency layering (charter.md 4.6.1): every workspace crate sits in one layer of the table in
//! `docs/design/shared/charter.md`, and `cargo metadata` edges may only point to a strictly lower layer
//! within the allowed products. Known violations are listed with the ticket that removes each.
// frob:ticket 01M4CTE1SS9RQ0JB8BNCJXZJ2V

use std::collections::{BTreeMap, BTreeSet};
use std::fmt::Write as _;
use std::path::PathBuf;
use std::process::Command;

/// Edges that break the table today: (from, to, ticket that removes it). A fixed edge turns its
/// row stale, and a stale row fails the test.
const ALLOWED: &[(&str, &str, &str)] = &[
    ("gob-dev", "crunk-check", "~M8WETW7"),
    ("gob-dev", "grimble-check", "~M8WETW7"),
    ("gob-dev", "crunk", "~M8WETW7"),
    ("gob-dev", "grimble", "~M8WETW7"),
    ("frob-docgen", "crunk-check", "~M8WETW7"),
    ("frob-docgen", "grimble-check", "~M8WETW7"),
    ("frob-check", "grimble-check", "~M8WETW7"),
    ("frob-cli", "crunk-check", "~5ZZ33Y0"),
    ("frob-cli", "grimble", "~5ZZ33Y0"),
    ("gob-trust", "gob-cli", "~4SGK80K"),
];

/// Crates the table lists ahead of their code (charter.md: Milestone 2 or later, D36); each
/// must leave this list the day its crate joins the workspace.
const PLANNED: &[&str] = &["frob-gh"];

/// A layer's number and name from the charter.md table.
#[derive(Clone, Debug, PartialEq, Eq)]
struct Layer {
    number: u32,
    name: String,
}

fn root() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../..")
}

/// The crate-to-layer map parsed from the `| Layer | Name | Crates |` table; errors name the row.
fn parse_table(doc: &str) -> Result<BTreeMap<String, Layer>, String> {
    let mut layers = BTreeMap::new();
    for line in doc.lines() {
        let cells: Vec<&str> = line
            .trim()
            .trim_matches('|')
            .split('|')
            .map(str::trim)
            .collect();
        let [number, name, crates] = cells[..] else {
            continue;
        };
        let Ok(number) = number.parse::<u32>() else {
            continue;
        };
        for krate in crates.split(',').map(str::trim).filter(|c| !c.is_empty()) {
            let layer = Layer {
                number,
                name: name.to_string(),
            };
            if layers.insert(krate.to_string(), layer).is_some() {
                return Err(format!("crate `{krate}` appears twice in the layer table"));
            }
        }
    }
    Ok(layers)
}

/// The product a crate belongs to: `gob`, or `frob`, `grimble` or `crunk` by name prefix.
fn product(krate: &str) -> &str {
    krate.split('-').next().unwrap_or(krate)
}

/// Why `from -> to` breaks the table, or None when it is allowed by the table.
fn broken(layers: &BTreeMap<String, Layer>, from: &str, to: &str) -> Option<String> {
    let (lf, lt) = (&layers[from], &layers[to]);
    let describe = |k: &str, l: &Layer| format!("{k} (layer {} {})", l.number, l.name);
    if lt.number >= lf.number {
        return Some(format!(
            "{} -> {}: goes up a layer",
            describe(from, lf),
            describe(to, lt)
        ));
    }
    let (pf, pt) = (product(from), product(to));
    if pf != pt && pt != "gob" {
        return Some(format!(
            "{} -> {}: crosses products ({pf} -> {pt})",
            describe(from, lf),
            describe(to, lt)
        ));
    }
    None
}

/// Every failure for `edges` against `layers` and the allow-list: unknown crates, new violations
/// and stale allow rows. Empty means the layering holds.
fn failures(
    layers: &BTreeMap<String, Layer>,
    edges: &BTreeSet<(String, String)>,
    allowed: &[(&str, &str, &str)],
) -> Vec<String> {
    let mut out = Vec::new();
    let members: BTreeSet<&String> = edges.iter().flat_map(|(a, b)| [a, b]).collect();
    for krate in members {
        if !layers.contains_key(krate) {
            out.push(format!("crate `{krate}` has no layer in charter.md 4.6.1"));
        }
    }
    if !out.is_empty() {
        return out;
    }
    let allow: BTreeSet<(&str, &str)> = allowed.iter().map(|(a, b, _)| (*a, *b)).collect();
    for (from, to) in edges {
        if let Some(why) = broken(layers, from, to)
            && !allow.contains(&(from.as_str(), to.as_str()))
        {
            out.push(why);
        }
    }
    for (from, to, ticket) in allowed {
        let live = edges.contains(&(from.to_string(), to.to_string()))
            && broken(layers, from, to).is_some();
        if !live {
            out.push(format!(
                "stale allow-list row {from} -> {to} ({ticket}): remove it"
            ));
        }
    }
    out
}

/// `cargo metadata --no-deps` of the workspace.
fn metadata() -> serde_json::Value {
    let cargo = std::env::var("CARGO").unwrap_or_else(|_| "cargo".to_string());
    let out = Command::new(cargo)
        .args([
            "metadata",
            "--format-version",
            "1",
            "--no-deps",
            "--offline",
        ])
        .current_dir(root())
        .output()
        .expect("cargo metadata runs");
    assert!(
        out.status.success(),
        "cargo metadata failed: {}",
        String::from_utf8_lossy(&out.stderr)
    );
    serde_json::from_slice(&out.stdout).expect("metadata is json")
}

/// Workspace crate names and the (crate, dependency) pairs of `meta`; dev-dependencies only when `dev`.
fn dependency_pairs(
    meta: &serde_json::Value,
    dev: bool,
) -> (BTreeSet<String>, BTreeSet<(String, String)>) {
    let packages = meta["packages"].as_array().expect("packages");
    let names = packages
        .iter()
        .map(|p| p["name"].as_str().unwrap().to_string())
        .collect();
    let mut pairs = BTreeSet::new();
    for p in packages {
        for d in p["dependencies"].as_array().expect("dependencies") {
            if dev || d["kind"].as_str() != Some("dev") {
                pairs.insert((
                    p["name"].as_str().unwrap().to_string(),
                    d["name"].as_str().unwrap().to_string(),
                ));
            }
        }
    }
    (names, pairs)
}

/// Normal and build edges between workspace crates, from `cargo metadata --no-deps`.
fn workspace_edges() -> (BTreeSet<String>, BTreeSet<(String, String)>) {
    let (names, pairs) = dependency_pairs(&metadata(), false);
    let edges = pairs
        .into_iter()
        .filter(|(_, d)| names.contains(d))
        .collect();
    (names, edges)
}

fn table(rows: &[(u32, &str, &str)]) -> BTreeMap<String, Layer> {
    let mut doc = String::new();
    for (n, name, c) in rows {
        writeln!(doc, "| {n} | {name} | {c} |").unwrap();
    }
    parse_table(&doc).unwrap()
}

fn edge(a: &str, b: &str) -> BTreeSet<(String, String)> {
    BTreeSet::from([(a.to_string(), b.to_string())])
}

#[test]
fn workspace_layering_holds_and_every_crate_has_a_layer() {
    let doc = std::fs::read_to_string(root().join("docs/design/shared/charter.md")).unwrap();
    let layers = parse_table(&doc).unwrap();
    let (names, edges) = workspace_edges();
    let missing: Vec<&String> = names.iter().filter(|n| !layers.contains_key(*n)).collect();
    let extra: Vec<&String> = layers
        .keys()
        .filter(|k| !names.contains(*k) && !PLANNED.contains(&k.as_str()))
        .collect();
    assert!(
        missing.is_empty() && extra.is_empty(),
        "layer table out of date: missing {missing:?}, unknown {extra:?}"
    );
    let bad = failures(&layers, &edges, ALLOWED);
    assert!(bad.is_empty(), "layering violations:\n{}", bad.join("\n"));
}

#[test]
fn an_edge_up_a_layer_fails_naming_both_crates_and_layers() {
    let layers = table(&[(0, "base", "gob-text"), (1, "io", "gob-fs")]);
    let bad = failures(&layers, &edge("gob-text", "gob-fs"), &[]);
    assert_eq!(bad.len(), 1, "{bad:?}");
    for want in [
        "gob-text",
        "layer 0 base",
        "gob-fs",
        "layer 1 io",
        "goes up a layer",
    ] {
        assert!(bad[0].contains(want), "{want} missing from {}", bad[0]);
    }
    assert!(failures(&layers, &edge("gob-fs", "gob-text"), &[]).is_empty());
}

#[test]
fn an_edge_across_products_fails_even_when_it_points_down() {
    let layers = table(&[(0, "base", "frob-a"), (1, "io", "grimble-b, gob-c")]);
    let bad = failures(&layers, &edge("grimble-b", "frob-a"), &[]);
    assert!(
        bad.len() == 1 && bad[0].contains("crosses products"),
        "{bad:?}"
    );
    let bad = failures(&layers, &edge("gob-c", "frob-a"), &[]);
    assert!(
        bad.len() == 1 && bad[0].contains("crosses products"),
        "{bad:?}"
    );
    assert!(
        failures(
            &table(&[(0, "b", "gob-c"), (1, "p", "frob-a")]),
            &edge("frob-a", "gob-c"),
            &[]
        )
        .is_empty()
    );
}

#[test]
fn a_listed_violation_passes_until_it_is_fixed_then_the_stale_row_fails() {
    let layers = table(&[(0, "base", "gob-text"), (1, "io", "gob-fs")]);
    let allow = [("gob-text", "gob-fs", "~T")];
    assert!(failures(&layers, &edge("gob-text", "gob-fs"), &allow).is_empty());
    let fixed = failures(&layers, &edge("gob-fs", "gob-text"), &allow);
    assert_eq!(fixed.len(), 1, "{fixed:?}");
    assert!(
        fixed[0].contains("stale allow-list row gob-text -> gob-fs (~T)"),
        "{fixed:?}"
    );
    let gone = failures(&layers, &BTreeSet::new(), &allow);
    assert!(gone[0].contains("stale"), "{gone:?}");
}

#[test]
fn a_crate_missing_from_the_table_fails() {
    let layers = table(&[(0, "base", "gob-text")]);
    let bad = failures(&layers, &edge("gob-text", "gob-new"), &[]);
    assert!(bad[0].contains("`gob-new` has no layer"), "{bad:?}");
}

/// Crate names `cargo tree -p <package>` lists (normal, build and dev edges, transitively).
fn tree_crates(package: &str) -> BTreeSet<String> {
    let cargo = std::env::var("CARGO").unwrap_or_else(|_| "cargo".to_string());
    let out = Command::new(cargo)
        .args([
            "tree",
            "--package",
            package,
            "--edges",
            "all",
            "--prefix",
            "none",
            "--offline",
        ])
        .current_dir(root())
        .output()
        .expect("cargo tree runs");
    assert!(
        out.status.success(),
        "cargo tree failed: {}",
        String::from_utf8_lossy(&out.stderr)
    );
    String::from_utf8(out.stdout)
        .expect("utf-8")
        .lines()
        .filter_map(|l| l.split_whitespace().next())
        .map(str::to_string)
        .collect()
}

// frob:ticket 01M5H16QQT8R5N9162DMQE4F44
#[test]
fn gob_dev_depends_on_no_frob_crate() {
    let frob: Vec<String> = tree_crates("gob-dev")
        .into_iter()
        .filter(|n| n.starts_with("frob-"))
        .collect();
    assert!(
        frob.is_empty(),
        "gob-dev must not reach a frob crate (SYS013); the generator links frob in frob-docgen: {frob:?}"
    );
}

// frob:ticket 01M5H16QQT8R5N9162DMQE4F44
#[test]
fn docs_name_the_import_example_not_a_gob_dev_importer() {
    let stale = ["docs", "migration", "v1-import.md"];
    let docs: [&[&str]; 5] = [
        &stale,
        &["docs", "migration", "upgrade-from-v1.md"],
        &["docs", "design", "frob", "migration.md"],
        &["docs", "design", "README.md"],
        &["crates", "frob-evidence", "src", "import_v1.rs"],
    ];
    let needle = ["import", "v1", "tickets"].join("-");
    let offenders: Vec<String> = docs
        .iter()
        .filter(|parts| {
            let path = parts.iter().fold(root(), |p, part| p.join(part));
            std::fs::read_to_string(&path)
                .expect("read doc")
                .contains(&needle)
        })
        .map(|parts| parts.join("_"))
        .collect();
    assert!(
        offenders.is_empty(),
        "docs must point at `cargo run -p frob-evidence --example import_v1`: {offenders:?}"
    );
}

/// One third-party crate (or `name*` family) whose workspace owner wraps it (library-reuse-audit.md
/// 7.1 rule 1; the cargo-deny `[bans] wrappers` list, kept here because cargo-deny is not run by
/// the test suite). Other crates may use it only while on `allowed`; the list can only shrink.
struct Owned {
    krate: &'static str,
    owners: &'static [&'static str],
    allowed: &'static [&'static str],
}

// frob:ticket 01M9XB2C5R40NNQAPYT8RVCACW
/// Third-party crates with a workspace owner, and today's other users (24 grandfathered edges).
/// Remove a crate from `allowed` when it moves to the owner; never add one.
const OWNED: &[Owned] = &[
    Owned {
        krate: "globset",
        owners: &["gob-walk"],
        allowed: &[
            "frob-check",
            "frob-lease",
            "frob-obligations",
            "gob-check",
            "gob-packs",
            "gob-plan",
            "grimble-ci",
        ],
    },
    Owned {
        krate: "walkdir",
        owners: &["gob-walk"],
        allowed: &["gob-exec", "gob-mdtest"],
    },
    Owned {
        krate: "ignore",
        owners: &["gob-walk"],
        allowed: &[],
    },
    Owned {
        krate: "gix",
        owners: &["gob-git"],
        allowed: &[],
    },
    Owned {
        krate: "jiff",
        owners: &["gob-time"],
        allowed: &["frob-ack", "frob-evidence", "gob-dev"],
    },
    Owned {
        krate: "ulid",
        owners: &["frob-ledger"],
        allowed: &["frob-evidence"],
    },
    Owned {
        krate: "toml_edit",
        owners: &["gob-config"],
        allowed: &["crunk", "crunk-spec", "crunk-tokens", "frob-release"],
    },
    Owned {
        krate: "tree-sitter*",
        owners: &["gob-languages", "gob-symbols"],
        allowed: &[
            "crunk-ingest",
            "gob-check",
            "gob-pattern",
            "grimble-bind",
            "grimble-check",
            "grimble-ci",
            "grimble-lints",
        ],
    },
];

/// Whether dependency `name` is the row's crate (`foo*` matches `foo` and `foo-bar`).
// frob:ticket 01M9XB2C5R40NNQAPYT8RVCACW
fn row_matches(row_crate: &str, name: &str) -> bool {
    row_crate
        .strip_suffix('*')
        .map_or(row_crate == name, |prefix| name.starts_with(prefix))
}

/// Every owner-list failure of `pairs` against `rows`: a user that is neither owner nor allowed, and
/// an allowed user that no longer depends on the crate (stale).
// frob:ticket 01M9XB2C5R40NNQAPYT8RVCACW
fn owner_failures(rows: &[Owned], pairs: &BTreeSet<(String, String)>) -> Vec<String> {
    let mut out = Vec::new();
    for row in rows {
        let users: BTreeSet<&str> = pairs
            .iter()
            .filter(|(_, dep)| row_matches(row.krate, dep))
            .map(|(user, _)| user.as_str())
            .collect();
        for user in &users {
            if !row.owners.contains(user) && !row.allowed.contains(user) {
                out.push(format!(
                    "{user} depends on `{}`, which {} owns: use the owner instead of the raw crate",
                    row.krate,
                    row.owners.join(" / ")
                ));
            }
        }
        for user in row.allowed {
            if !users.contains(user) {
                out.push(format!(
                    "stale owner-list row {user} -> {}: remove it from OWNED",
                    row.krate
                ));
            }
        }
    }
    out
}

// frob:tests workspace_uses_owned_third_party_crates_only_through_their_owner
#[test]
fn workspace_uses_owned_third_party_crates_only_through_their_owner() {
    let (_, pairs) = dependency_pairs(&metadata(), true);
    let bad = owner_failures(OWNED, &pairs);
    assert!(bad.is_empty(), "owner-list violations:\n{}", bad.join("\n"));
}

fn pairs(rows: &[(&str, &str)]) -> BTreeSet<(String, String)> {
    rows.iter()
        .map(|(a, b)| (a.to_string(), b.to_string()))
        .collect()
}

#[test]
fn row_matches_is_exact_or_a_prefix_family() {
    assert!(row_matches("globset", "globset"));
    assert!(!row_matches("globset", "globset-extra"));
    assert!(row_matches("tree-sitter*", "tree-sitter"));
    assert!(row_matches("tree-sitter*", "tree-sitter-rust"));
    assert!(!row_matches("tree-sitter*", "tree-sit"));
}

#[test]
fn a_new_user_of_an_owned_crate_fails_naming_the_owner() {
    let rows = [Owned {
        krate: "walkdir",
        owners: &["gob-walk"],
        allowed: &[],
    }];
    assert!(owner_failures(&rows, &pairs(&[("gob-walk", "walkdir")])).is_empty());
    let bad = owner_failures(&rows, &pairs(&[("gob-new", "walkdir")]));
    assert_eq!(bad.len(), 1, "{bad:?}");
    assert!(
        bad[0].contains("gob-new") && bad[0].contains("gob-walk"),
        "{bad:?}"
    );
}

#[test]
fn an_allowed_user_passes_until_it_moves_then_the_stale_row_fails() {
    let rows = [Owned {
        krate: "tree-sitter*",
        owners: &["gob-languages"],
        allowed: &["gob-pattern"],
    }];
    assert!(owner_failures(&rows, &pairs(&[("gob-pattern", "tree-sitter-rust")])).is_empty());
    let stale = owner_failures(&rows, &pairs(&[("gob-pattern", "serde")]));
    assert_eq!(stale.len(), 1, "{stale:?}");
    assert!(stale[0].contains("stale owner-list row gob-pattern -> tree-sitter*"));
}

#[test]
fn the_owned_table_is_sorted_within_each_row() {
    for row in OWNED {
        assert!(
            row.allowed.windows(2).all(|w| w[0] < w[1]),
            "{}: allowed must be sorted and unique",
            row.krate
        );
    }
}
