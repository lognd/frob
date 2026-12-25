//! The `link` item (links.md 4, slice K2): parse, format, fold, check.

// frob:ticket 01MAJ03C38V4WJJQPXNN8GG3Y7

use grimble_model::ModelFiles;
use grimble_model::check::check_model;
use grimble_model::fmt::format_file;
use grimble_model::parse::parse_file;

const HEAD: &str =
    "grimble = \"2\";\nmodule m;\n\nnode a : trusted { clearance Secret; owns \"a/**\"; }\n";
const OK: &str = "link payout : queue {\n  from \"a/p.py::debit\";\n  to \"a/q.py::send\";\n  key \"payouts\";\n  assumed because=\"infra sets the topic\" owner=lognd;\n}\n";

fn parse(src: &str) -> grimble_model::ast::ParsedFile {
    parse_file("m.grmb", src.as_bytes())
}

fn findings(body: &str) -> Vec<(String, String)> {
    let text = format!("{HEAD}{body}");
    let model = ModelFiles::new()
        .with_file("design/m.grmb", text.as_bytes())
        .with_root("design/m.grmb");
    check_model(&model)
        .into_iter()
        .filter(|f| !matches!(f.rule.to_string().as_str(), "MDL005"))
        .map(|f| (f.rule.to_string(), f.message))
        .collect()
}

// frob:tests crates/grimble-model/src/parse.rs::Parser.header_of
#[test]
fn a_link_parses_with_ends_key_and_assumed() {
    let p = parse(&format!("{HEAD}{OK}"));
    assert!(p.diags.is_empty(), "{:?}", p.diags);
    assert_eq!(p.holes, 0);
    let d = format!("{:?}", p.items);
    for want in ["Link {", "LinkFrom(", "LinkTo(", "LinkKey(", "Assumed("] {
        assert!(d.contains(want), "{want} in {d}");
    }
}

// frob:tests crates/grimble-model/src/text.rs::clause_text
#[test]
fn a_link_formats_to_a_fixed_point_in_canonical_clause_order() {
    let src = format!(
        "{HEAD}link payout : queue {{\n  assumed because=\"w\" owner=lognd;\n  key \"payouts\";\n  to \"a/q.py::send\";\n  from \"a/p.py::debit\";\n}}\n"
    );
    let once = format_file(&parse(&src)).unwrap();
    let twice = format_file(&parse(&once)).unwrap();
    assert_eq!(once, twice);
    let at = |w: &str| once.find(w).unwrap_or_else(|| panic!("{w} in {once}"));
    assert!(at("from ") < at("to ") && at("to ") < at("key ") && at("key ") < at("assumed"));
    assert!(once.contains("link payout : queue"), "{once}");
}

// frob:tests crates/grimble-model/src/parse.rs::Parser.header_of
#[test]
fn an_unknown_mechanism_is_refused_naming_the_list() {
    let p = parse(&format!("{HEAD}link x : carrier_pigeon {{ }}\n"));
    let msg = format!("{:?}", p.diags);
    assert!(
        msg.contains("not a link mechanism") && msg.contains("queue"),
        "{msg}"
    );
}

// frob:tests crates/grimble-model/src/check.rs::Checker.clauses
#[test]
fn a_complete_link_is_not_refused_as_not_built() {
    let got = findings(OK);
    assert!(
        got.iter()
            .all(|(r, m)| !(r == "MDL000" && m.contains("not-built"))),
        "{got:?}"
    );
    assert!(got.iter().all(|(r, _)| r != "MDL008"), "{got:?}");
}

// frob:tests crates/grimble-model/src/check.rs::Checker.required
#[test]
fn a_link_without_from_to_or_assumed_is_mdl008() {
    let got = findings("link l : http { key \"k\"; }\n");
    let msgs: Vec<&str> = got
        .iter()
        .filter(|(r, _)| r == "MDL008")
        .map(|(_, m)| m.as_str())
        .collect();
    for field in ["from", "to", "assumed"] {
        assert!(
            msgs.iter().any(|m| m.contains(&format!("`{field}`"))),
            "{field}: {got:?}"
        );
    }
}

// frob:tests crates/grimble-model/src/check.rs::Checker.assumed_keys
#[test]
fn a_links_assumed_needs_because_and_owner_but_not_until() {
    let got = findings(
        "link l : queue { from \"a/p.py::f\"; to \"a/q.py::g\"; assumed because=\"w\" owner=lognd; }\n",
    );
    assert!(got.iter().all(|(r, _)| r != "MDL008"), "{got:?}");
    let got =
        findings("link l : queue { from \"a/p.py::f\"; to \"a/q.py::g\"; assumed owner=lognd; }\n");
    assert!(
        got.iter()
            .any(|(r, m)| r == "MDL008" && m.contains("because")),
        "{got:?}"
    );
}

// frob:tests crates/grimble-model/src/check.rs::Checker.link_duplicates
#[test]
fn two_links_with_one_identity_are_mdl008() {
    let twin = OK
        .replace("link payout", "link payout2")
        .replace("infra sets the topic", "other words");
    let got = findings(&format!("{OK}{twin}"));
    assert!(
        got.iter()
            .any(|(r, m)| r == "MDL008" && m.contains("identity")),
        "{got:?}"
    );
    let other_key = OK
        .replace("link payout", "link payout3")
        .replace("payouts", "refunds");
    let got = findings(&format!("{OK}{other_key}"));
    assert!(
        got.iter().all(|(_, m)| !m.contains("identity")),
        "a different key is a different link: {got:?}"
    );
}

// frob:tests crates/grimble-model/src/check.rs::Checker.clauses
#[test]
fn a_link_clause_outside_a_link_is_refused() {
    let got = findings("node b : trusted { owns \"b/**\"; from \"x.py::f\"; }\n");
    assert!(
        got.iter().any(|(r, _)| r == "MDL000" || r == "MDL009"),
        "{got:?}"
    );
}

// frob:tests crates/grimble-model/src/parse.rs::Parser.clause_kind
#[test]
fn a_node_key_clause_is_built_and_round_trips() {
    let src = format!("{HEAD}node b : trusted {{ key \"x\"; }}\n");
    let p = parse(&src);
    assert!(!p.is_damaged(), "{:?}", p.diags);
    assert!(
        format!("{:?}", p.items).contains("NodeKey("),
        "{:?}",
        p.items
    );
    assert!(!format!("{:?}", p.items).contains("Unbuilt"));
    let once = format_file(&p).expect("formats");
    assert!(once.contains("key \"x\";"), "{once}");
    let twice = format_file(&parse(&once)).expect("formats");
    assert_eq!(once, twice);
    let got = findings("node b : trusted { key \"x\"; }\n");
    assert!(
        got.iter()
            .all(|(r, m)| !(r == "MDL000" && m.contains("not-built"))),
        "{got:?}"
    );
    // a flow takes no key
    let got = findings("flow f : a calls a { key \"x\"; }\n");
    assert!(!got.is_empty(), "a key on a flow must be refused");
}
