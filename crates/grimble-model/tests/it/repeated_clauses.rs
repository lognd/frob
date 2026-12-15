//! Clause checks over entities with thousands of clauses stay exact (audit 47): duplicate, provider
//! and selector-site findings are the same ones a small model gets.

// frob:ticket 01M8ZHE7TABREK8G87Q3R90XTE

use grimble_model::{ModelFiles, check_model};

/// The messages of rule `rule` for a model whose single node `a` has body `body`.
fn messages(rule: &str, body: &str, walk: Option<Vec<String>>) -> Vec<String> {
    let text =
        format!("grimble = \"2\";\nmodule m;\nnode a : trusted {{ clearance Secret;\n{body}}}\n");
    let mut model = ModelFiles::new()
        .with_file("design/model.grmb", text.as_bytes())
        .with_root("design/model.grmb");
    if let Some(w) = walk {
        model = model.with_walk(w);
    }
    check_model(&model)
        .into_iter()
        .filter(|f| f.rule.to_string() == rule)
        .map(|f| f.message)
        .collect()
}

/// `n` distinct `owns` clauses, one per line.
fn owns(n: usize) -> String {
    let lines: Vec<String> = (0..n)
        .map(|i| format!("  owns \"src/p{i}/**\";\n"))
        .collect();
    lines.concat()
}

// frob:tests crates/grimble-model/src/check.rs::check_model
#[test]
fn one_repeated_owns_among_thousands_is_one_mdl017() {
    let body = format!("{}  owns \"src/p7/**\";\n", owns(3000));
    let got = messages("MDL017", &body, None);
    assert_eq!(got.len(), 1, "{got:?}");
    assert!(got[0].contains("src/p7"), "{got:?}");
}

// frob:tests crates/grimble-model/src/check.rs::check_model
#[test]
fn distinct_owns_clauses_repeat_nothing() {
    assert!(messages("MDL017", &owns(3000), None).is_empty());
}

// frob:tests crates/grimble-model/src/check.rs::check_model
#[test]
fn one_unowned_provider_among_many_provides_is_one_mdl008() {
    let lines: Vec<String> = (0..2000)
        .map(|i| {
            let via = if i == 1234 { "lib/x.rs" } else { "src/p1/x.rs" };
            format!("  provides fs.write(\"d{i}/**\") via \"{via}\" because=\"w\";\n")
        })
        .collect();
    let body = format!("  owns \"src/p1/**\";\n{}", lines.concat());
    let got = messages("MDL008", &body, None);
    assert_eq!(got.len(), 1, "{got:?}");
    assert!(got[0].contains("lib/x.rs"), "{got:?}");
}

// frob:tests crates/grimble-model/src/check.rs::check_model
#[test]
fn a_selector_repeated_across_lines_is_one_mdl005_listing_each_line() {
    let body = "  owns \"nowhere/**\";\n  owns \"nowhere/**\";\n";
    let got = messages("MDL005", body, Some(vec!["src/a.rs".to_owned()]));
    assert_eq!(got.len(), 1, "{got:?}");
    assert!(
        got[0].contains("design/model.grmb:4, design/model.grmb:5"),
        "{got:?}"
    );
}
