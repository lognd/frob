//! Words deleted before v1 because no rule read them (ticket 01MAJ03CS6HNK6JBC1NFRGBDSB): each is
//! refused with a message naming its replacement.

// frob:ticket 01MAJ03CS6HNK6JBC1NFRGBDSB

use grimble_model::{ModelFiles, check_model};

/// The messages of every finding for a flow whose body is `body`.
fn messages(body: &str) -> Vec<String> {
    let text = format!(
        "grimble = \"2\";\nmodule m;\nnode a : trusted {{ clearance Secret; }}\nnode b : trusted {{ clearance Secret; }}\nflow f : a writes b {{\n  sends Public;\n  {body}\n}}\n"
    );
    check_model(
        &ModelFiles::new()
            .with_file("design/model.grmb", text.as_bytes())
            .with_root("design/model.grmb"),
    )
    .into_iter()
    .map(|f| f.message)
    .collect()
}

// frob:tests crates/grimble-model/src/keywords.rs::renamed_text
#[test]
fn each_deleted_flow_clause_is_refused_with_a_hint() {
    for (body, hint) in [
        ("transport http;", "`transport` was removed"),
        ("growth 5[req/s];", "`growth` was removed"),
        ("fanout 3;", "`fanout` was removed"),
        ("condition x;", "`condition` was removed"),
    ] {
        let got = messages(body);
        assert!(got.iter().any(|m| m.contains(hint)), "{body}: {got:?}");
    }
}

// frob:tests crates/grimble-model/src/keywords.rs::renamed_text
#[test]
fn a_transport_clause_is_no_longer_a_keyword() {
    assert!(!grimble_model::keywords::is_keyword("transport"));
    for w in [
        "utilization",
        "refines",
        "allocates",
        "blocked_by",
        "always",
    ] {
        assert!(grimble_model::keywords::renamed_text(w).is_some(), "{w}");
    }
}
