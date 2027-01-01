//! Verb cohesion (docs/design/shared/verb-cohesion.md, slice V6): the verbs the three products
//! share keep one flag vocabulary, and one idea keeps one spelling, so scatter cannot return.
// frob:ticket 01MA2TPWZ5E56T41SRHCF7Q9A1

use std::collections::{BTreeMap, BTreeSet};

use gob_cli::FlagDocs;

/// Each product's own verb paths and flags.
fn products() -> BTreeMap<&'static str, FlagDocs> {
    BTreeMap::from([
        ("frob", frob_cli::cli().flag_docs()),
        ("grimble", grimble::cli().flag_docs()),
        ("crunk", crunk::cli().flag_docs()),
    ])
}

/// The own long flag names of `verb`, per product that registers it.
fn flags_by_product(
    all: &BTreeMap<&'static str, FlagDocs>,
    verb: &str,
) -> BTreeMap<&'static str, BTreeSet<String>> {
    all.iter()
        .filter_map(|(p, d)| {
            d.verbs
                .get(verb)
                .map(|f| (*p, f.iter().map(|x| x.long.clone()).collect()))
        })
        .collect()
}

/// Spellings that were retired for one idea: (flag, verb allowed to keep it, what to use).
const RETIRED: &[(&str, Option<&str>, &str)] = &[
    (
        "note",
        Some("claim touch"),
        "--reason (a justification); `claim touch` keeps --note, a status line",
    ),
    ("store", None, "--out"),
    ("all-stale", None, "--all"),
    ("print", None, "--dry-run"),
    ("no-cache", None, "--only a flag with behaviour (G7)"),
    ("mcp", None, "plain `serve` (the only transport)"),
    ("rule", None, "--only"),
];

// frob:tests crates/gob-cli/src/flag_docs.rs::flag_docs
#[test]
fn retired_flag_spellings_do_not_return() {
    let mut found = Vec::new();
    for (product, docs) in products() {
        for (verb, flags) in &docs.verbs {
            for f in flags {
                for (name, allowed, instead) in RETIRED {
                    if f.long == *name && *allowed != Some(verb.as_str()) {
                        found.push(format!("{product} {verb} --{name}: use {instead}"));
                    }
                }
            }
        }
    }
    assert!(
        found.is_empty(),
        "retired flags are back:\n{}",
        found.join("\n")
    );
}

/// Verbs that must carry the same flags in every product that registers them.
const IDENTICAL: &[&str] = &[
    "baseline adopt",
    "baseline prune",
    "rule new",
    "rule fmt",
    "rule test",
    "rule fix",
    "rule why",
    "rule word list",
    "rule word show",
    "serve",
    "schema",
    "tutorial",
];

// frob:tests crates/gob-cli/src/flag_docs.rs::flag_docs
#[test]
fn shared_verbs_have_one_flag_set_in_every_product() {
    let all = products();
    for verb in IDENTICAL {
        let by = flags_by_product(&all, verb);
        assert!(by.len() >= 2, "`{verb}` is no longer shared: {by:?}");
        let mut it = by.values();
        let first = it.next().expect("one product");
        assert!(it.all(|f| f == first), "`{verb}` flags diverge: {by:?}");
    }
}

/// Shared verbs whose flags still differ, frozen: (verb, product, flags). The table may only
/// shrink; a row that no longer matches reality fails the test so it is removed or updated.
const FROZEN: &[(&str, &str, &[&str])] = &[
    (
        "ack",
        "frob",
        &[
            "all",
            "base-ref",
            "class",
            "dry-run",
            "reason",
            "review",
            "reviewed-set",
            "reviewer",
            "revoke",
            "ticket",
            "until",
            "verdict",
        ],
    ),
    ("ack", "grimble", &["all", "dry-run", "reason", "rename"]),
    (
        "check",
        "crunk",
        &[
            "base",
            "changed",
            "contrast",
            "dry-run",
            "fail-on",
            "fix",
            "gate",
            "only",
            "report",
            "static",
            "ticket-scope",
            "tier",
            "trust-node-tailwind",
        ],
    ),
    (
        "check",
        "frob",
        &[
            "allow-concurrent",
            "base",
            "fail-on",
            "fix",
            "only",
            "profile",
            "quick",
            "skip-tools",
            "ticket",
            "timing",
            "trust-from",
            "widen",
        ],
    ),
    (
        "check",
        "grimble",
        &["base", "fail-on", "only", "summary", "ticket-scope"],
    ),
    ("doctor", "crunk", &[]),
    ("doctor", "frob", &["gc-plan", "sorries"]),
    ("doctor", "grimble", &[]),
    ("explain", "crunk", &[]),
    ("explain", "frob", &[]),
    ("explain", "grimble", &[]),
    ("init", "crunk", &["css-root", "force", "preset"]),
    (
        "init",
        "frob",
        &[
            "adoption-level",
            "agent",
            "driver-command",
            "dry-run",
            "fix",
            "fix-driver",
            "ledger-ref",
            "remove-hooks",
            "with",
        ],
    ),
    ("init", "grimble", &[]),
    ("status", "crunk", &["dry-run"]),
    ("status", "frob", &["section", "view"]),
    ("status", "grimble", &["view"]),
];

// frob:tests crates/gob-cli/src/flag_docs.rs::flag_docs
#[test]
fn diverging_shared_verbs_are_frozen_until_slices_v2_to_v5_fix_them() {
    let all = products();
    let mut actual: BTreeSet<(String, String, Vec<String>)> = BTreeSet::new();
    for verb in ["ack", "check", "doctor", "explain", "init", "status"] {
        for (p, f) in flags_by_product(&all, verb) {
            actual.insert((verb.to_owned(), p.to_owned(), f.into_iter().collect()));
        }
    }
    let frozen: BTreeSet<(String, String, Vec<String>)> = FROZEN
        .iter()
        .map(|(v, p, f)| {
            (
                (*v).to_owned(),
                (*p).to_owned(),
                f.iter().map(|s| (*s).to_owned()).collect(),
            )
        })
        .collect();
    assert_eq!(
        actual, frozen,
        "a shared verb's flags changed: update FROZEN (it may only shrink)"
    );
}
