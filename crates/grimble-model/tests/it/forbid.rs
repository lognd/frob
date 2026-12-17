//! `never uses ATOM [except ...] [at SEL];` (capabilities.md 8.1): it parses, formats and round-trips.

// frob:ticket 01M9XHHH47CX34S6PP86JCHZGD

use grimble_model::ast::{ClauseKind, ForbidExcept, Item};
use grimble_model::fmt::format_file;
use grimble_model::parse::parse_file;

/// The `forbid` clauses of the first node of `body`.
fn forbids(body: &str) -> Vec<grimble_model::ast::Forbid> {
    let text = format!(
        "grimble = \"2\";\nmodule m;\n\nnode grader : trusted {{\n  owns \"src/**\";\n  {body}\n}}\n"
    );
    let parsed = parse_file("design/m.grmb", text.as_bytes());
    assert!(!parsed.is_damaged(), "{:?}", parsed.diags);
    let mut out = Vec::new();
    for item in &parsed.items {
        if let Item::Entity(e) = item {
            for c in &e.clauses {
                if let ClauseKind::Forbid(f) = &c.kind {
                    out.push((**f).clone());
                }
            }
        }
    }
    out
}

// frob:tests crates/grimble-model/src/parse.rs::parse_file
#[test]
fn bare_forbid_parses() {
    let got = forbids("never uses process.spawn;");
    assert_eq!(got.len(), 1);
    assert_eq!(got[0].atom.written(), "process.spawn");
    assert!(got[0].except.is_none() && got[0].at.is_none());
}

// frob:tests crates/grimble-model/src/parse.rs::parse_file
#[test]
fn except_via_parses_and_stops_at_at() {
    let got = forbids("never uses ffi except via \"src/parse.rs::bounded_parse\" at \"src/**\";");
    assert_eq!(got.len(), 1);
    let Some(ForbidExcept::Via(via)) = &got[0].except else {
        panic!("{:?}", got[0].except);
    };
    assert_eq!(via.text.trim(), "\"src/parse.rs::bounded_parse\"");
    assert_eq!(
        got[0].at.as_ref().map(|s| s.text.trim()),
        Some("\"src/**\"")
    );
}

// frob:tests crates/grimble-model/src/parse.rs::parse_file
#[test]
fn except_narrower_atom_parses() {
    let got = forbids("never uses fs.write except fs.write(\"tmp/**\");");
    let Some(ForbidExcept::Atom { atom, args }) = &got[0].except else {
        panic!("{:?}", got[0].except);
    };
    assert_eq!(atom.written(), "fs.write");
    assert_eq!(args.len(), 1);
    assert_eq!(args[0].value.value, "tmp/**");
    assert!(args[0].name.is_none());
}

// frob:ticket 01M9Y3MYD9R3H1GYDWVBH5Q5FE
// frob:tests crates/grimble-model/src/parse.rs::parse_file
#[test]
fn except_named_arg_parses() {
    let got = forbids("never uses fs.write except fs.write(tmp=\"**\", \"a\");");
    let Some(ForbidExcept::Atom { args, .. }) = &got[0].except else {
        panic!("{:?}", got[0].except);
    };
    assert_eq!(args.len(), 2);
    assert_eq!(args[0].name.as_ref().map(|n| n.text.as_str()), Some("tmp"));
    assert_eq!(args[0].value.value, "**");
    assert!(args[1].name.is_none());
}

// frob:tests crates/grimble-model/src/parse.rs::parse_file
#[test]
fn at_and_reason_parse() {
    let got = forbids("never uses net at \"src/core/**\" because=\"pure core\";");
    assert!(got[0].at.is_some());
    assert_eq!(got[0].attrs.len(), 1);
}

// frob:tests crates/grimble-model/src/parse.rs::parse_file
#[test]
fn missing_atom_is_a_syntax_error() {
    let text = "grimble = \"2\";\nmodule m;\nnode a : trusted {\n  never uses ;\n}\n";
    assert!(parse_file("design/m.grmb", text.as_bytes()).is_damaged());
}

// frob:tests crates/grimble-model/src/fmt.rs::format_file
#[test]
fn forbid_round_trips_through_the_formatter() {
    for body in [
        "never uses eval;",
        "never uses ffi except via \"src/parse.rs::bounded_parse\";",
        "never uses ffi except via \"src/parse.rs::bounded_parse\" at \"src/**\";",
        "never uses fs.write except fs.write(\"tmp/**\") because=\"scratch only\";",
        "never uses fs.write except fs.write(tmp=\"**\", \"a\");",
        "never uses net at \"src/core/**\";",
    ] {
        let text = format!(
            "grimble = \"2\";\nmodule m;\n\nnode grader : trusted {{\n  owns \"src/**\";\n  {body}\n}}\n"
        );
        let once = format_file(&parse_file("design/m.grmb", text.as_bytes())).expect("formats");
        assert!(once.contains(body), "{body}\n{once}");
        let twice = format_file(&parse_file("design/m.grmb", once.as_bytes())).expect("formats");
        assert_eq!(once, twice, "{body}");
    }
}
