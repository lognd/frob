//! The `double` item (language-v2.md L18): parse, format, check.

// frob:ticket 01MACVB571YM1F9SA4MYJS39PD

use grimble_model::fmt::format_file;
use grimble_model::parse::parse_file;

const HEAD: &str = "grimble = \"2\";\nmodule m;\n\nnode a : trusted { owns \"a/**\"; }\nnode b : trusted { owns \"b/**\"; }\nflow f : a calls b { }\n";

fn parse(src: &str) -> grimble_model::ast::ParsedFile {
    parse_file("m.grmb", src.as_bytes())
}

// frob:tests crates/grimble-model/src/parse.rs::Parser.clause_kind
#[test]
fn a_double_parses_with_unit_stands_for_and_outage_evidence() {
    let p = parse(&format!(
        "{HEAD}double fake_b {{\n  unit \"t/fake.py::put\";\n  stands_for f;\n  verified_by \"t/test_fake.py::t\" for outage;\n}}\n"
    ));
    assert!(p.diags.is_empty(), "{:?}", p.diags);
    let d = format!("{:?}", p.items);
    assert!(d.contains("StandsFor(Flow"), "{d}");
    assert!(d.contains("Outage("), "{d}");
}

// frob:tests crates/grimble-model/src/text.rs::clause_text
#[test]
fn a_double_formats_to_a_fixed_point() {
    let src = format!(
        "{HEAD}double fake_b {{\n  verified_by \"t/test_fake.py::t\" for outage;\n  stands_for f;\n  unit \"t/fake.py::put\";\n}}\n"
    );
    let once = format_file(&parse(&src)).unwrap();
    let twice = format_file(&parse(&once)).unwrap();
    assert_eq!(once, twice);
    let unit = once.find("unit ").unwrap();
    let stands = once.find("stands_for").unwrap();
    let ver = once.find("verified_by").unwrap();
    assert!(unit < stands && stands < ver, "{once}");
}

// frob:tests crates/grimble-model/src/parse/unbuilt.rs::Parser.stands_for
#[test]
fn stands_for_a_selector_parses_as_a_unit() {
    let p = parse(&format!(
        "{HEAD}double fake_b {{ unit \"t/fake.py::put\"; stands_for \"b/svc.py::put\"; }}\n"
    ));
    assert!(p.diags.is_empty(), "{:?}", p.diags);
    assert!(format!("{:?}", p.items).contains("StandsFor(Unit"));
}

// frob:tests crates/grimble-model/src/parse/unbuilt.rs::Parser.verified_part
#[test]
fn verified_by_for_sends_is_still_refused() {
    let p = parse(&format!(
        "{HEAD}double fake_b {{ unit \"t/fake.py::put\"; stands_for f; verified_by \"t/x.py::t\" for sends; }}\n"
    ));
    let d = format!("{:?}", p.items);
    assert!(d.contains("verified_by for") && d.contains("L18"), "{d}");
}
