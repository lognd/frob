//! The single-pass usage index behind `find` and `unused` answers exactly what a naive
//! per-token scan of the sheets answers.

// frob:ticket 01M6H40PZZE3V5ZA9DD3T6JNG5

use std::path::{Path, PathBuf};

use crunk_ingest::{Declaration, LocatedUtility, LocatedVarRef, ProjectStyles, Stylesheet};
use crunk_query::{Model, NameKind};
use crunk_tokens::TokenSet;
use crunk_tokens::naming::bare_name;

fn tokens() -> TokenSet {
    let spec = crunk_spec::parse_spec(
        crunk_spec::presets::DEFAULT,
        Path::new("crunk.toml"),
        Path::new("/proj"),
    )
    .expect("default preset parses");
    TokenSet::from_spec(&spec).expect("tokens derive")
}

fn declaration(line: u32, refs: &[&str]) -> Declaration {
    Declaration {
        prop: "color".to_owned(),
        value: "x".to_owned(),
        line,
        span: (0, 0),
        waivers: Vec::new(),
        colors: Vec::new(),
        lengths: Vec::new(),
        var_refs: refs
            .iter()
            .map(|name| LocatedVarRef {
                name: (*name).to_owned(),
                span: (0, 0),
            })
            .collect(),
        unreadable_colors: Vec::new(),
    }
}

// frob:ticket 01M9MHQ25W3TDT3TFVTJ0580BN
fn utility(name: &str, line: u32) -> LocatedUtility {
    LocatedUtility {
        name: name.to_owned(),
        line,
        variants: Vec::new(),
        span: None,
    }
}

fn sheet(path: &str, declarations: Vec<Declaration>, utilities: Vec<LocatedUtility>) -> Stylesheet {
    Stylesheet {
        path: PathBuf::from(path),
        bucket: None,
        component: None,
        source: String::new(),
        declarations,
        class_selectors: Vec::new(),
        custom_props: Vec::new(),
        orphan_waivers: Vec::new(),
        media_queries: Vec::new(),
        keyframes: Vec::new(),
        utilities,
        dynamic_classes: Vec::new(),
    }
}

/// Uses of `name` by scanning every sheet for this one token, as the pre-index code did.
fn naive_uses(model: &Model<'_>, name: &str) -> usize {
    let bare = bare_name(name);
    let suffix = format!("-{bare}");
    let utilities = model
        .styles
        .sheets
        .iter()
        .flat_map(|s| s.utilities.iter())
        .filter(|u| {
            u.name
                .split('/')
                .next()
                .unwrap_or(&u.name)
                .ends_with(&suffix)
        })
        .count();
    model.uses(name).len() + utilities
}

/// A project that reuses tokens at several lines, twice on one line, across sheets, and in
/// utilities whose class suffix matches more than one token.
// frob:ticket 01MA0G56B6WESXD6NHGY64FP7G
fn project(set: &TokenSet) -> ProjectStyles {
    let names: Vec<String> = set.iter().take(6).map(|t| t.name.clone()).collect();
    let bare: Vec<&str> = names.iter().map(String::as_str).map(bare_name).collect();
    let (a, b, c) = (names[0].as_str(), names[1].as_str(), names[2].as_str());
    let utilities = vec![
        utility(&format!("bg-{}", bare[3]), 1),
        utility(&format!("bg-{}", bare[3]), 2),
        utility(&format!("text-{}/50", bare[4]), 3),
        utility(&format!("p-x-{}", bare[5]), 4),
        utility("no-such-token-anywhere", 5),
    ];
    ProjectStyles {
        sheets: vec![
            sheet(
                "css/a.css",
                vec![
                    declaration(1, &[a, a]),
                    declaration(2, &[a, b]),
                    declaration(2, &[b]),
                ],
                Vec::new(),
            ),
            sheet("css/b.css", vec![declaration(1, &[a, c])], Vec::new()),
            sheet("src/app.tsx", Vec::new(), utilities),
        ],
        ..ProjectStyles::default()
    }
}

// frob:tests crates/crunk-query/src/lib.rs::Model.find
// frob:tests crates/crunk-query/src/lib.rs::Model.unused
#[test]
fn the_single_pass_index_matches_a_naive_scan_per_token() {
    let set = tokens();
    let styles = project(&set);
    let model = Model::new(&styles, &set, Path::new("/proj"));
    let mut expected_unused = Vec::new();
    for token in set.iter() {
        let want = naive_uses(&model, &token.name);
        let found = model.find(bare_name(&token.name));
        let row = found
            .iter()
            .find(|r| r.kind == NameKind::Token && r.name == token.name)
            .expect("a token is found by its own name");
        assert_eq!(row.uses, want, "uses of {}", token.name);
        if want == 0 {
            expected_unused.push(token.name.clone());
        }
    }
    expected_unused.sort();
    let unused: Vec<String> = model.unused().into_iter().map(|r| r.name).collect();
    assert_eq!(unused, expected_unused);
    assert!(
        unused.len() < set.len(),
        "the fixture must use some tokens, or the test proves nothing"
    );
}

// frob:tests crates/crunk-query/src/lib.rs::Model.unused
#[test]
fn a_utility_of_a_million_dashes_still_counts_its_token_suffix_quickly() {
    let set = tokens();
    let token = set.iter().next().expect("a token").name.clone();
    let hostile = format!("{}{}", "a-".repeat(500_000), bare_name(&token));
    let styles = ProjectStyles {
        sheets: vec![sheet("src/app.tsx", Vec::new(), vec![utility(&hostile, 1)])],
        ..ProjectStyles::default()
    };
    let model = Model::new(&styles, &set, Path::new("/proj"));
    let unused: Vec<String> = model.unused().into_iter().map(|r| r.name).collect();
    assert!(!unused.contains(&token), "the suffix use is counted");
    assert_eq!(unused.len(), set.len() - 1);
}
