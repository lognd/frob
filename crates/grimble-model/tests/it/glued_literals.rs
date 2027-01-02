//! Glued quantity literals (types-quartzite Q2): `30s`, `100[req/s]`; a spaced unit is UNIT013
//! and a bare compound is UNIT005, each in here/wants/got/fix/see form; `fmt` prints glued.

// frob:ticket 01MBAJ4NDGAH2G26F48E8951J9

use grimble_model::{ModelFiles, check_model, format_file, parse_file};

/// The (rule, message) of every finding of a one-node model whose `attr` line is `attr_line`.
fn findings(attr_line: &str) -> Vec<(String, String)> {
    let text = format!(
        "grimble = \"2\";\nmodule m;\nnode a : trusted {{\n  clearance Secret;\n  {attr_line}\n}}\n"
    );
    let model = ModelFiles::new().with_file("design/model.grmb", text.as_bytes());
    check_model(&model)
        .into_iter()
        .filter(|f| f.rule.to_string().starts_with("UNIT"))
        .map(|f| (f.rule.to_string(), f.message))
        .collect()
}

fn assert_shape(message: &str) {
    for part in ["here:", "wants:", "got:", "fix:", "see:"] {
        assert!(message.contains(part), "missing {part} in {message}");
    }
}

// frob:tests crates/grimble-model/src/lex.rs::Lexer.number
#[test]
fn glued_and_bracketed_literals_load_without_a_unit_finding() {
    for line in [
        "attr period = 30s;",
        "attr t = 5[req/s];",
        "attr t = 3[KiB/(req*s)];",
        "attr t = 99.9%;",
    ] {
        assert!(findings(line).is_empty(), "{line}: {:?}", findings(line));
    }
}

// frob:tests crates/grimble-model/src/lex.rs::Lexer.detached
#[test]
fn a_spaced_unit_is_unit013_with_the_glued_fix() {
    let got = findings("attr period = 30 s;");
    assert_eq!(got.len(), 1, "{got:?}");
    assert_eq!(got[0].0, "UNIT013");
    assert_shape(&got[0].1);
    assert!(got[0].1.contains("write `30s`"), "{}", got[0].1);
}

// frob:tests crates/grimble-model/src/check.rs::Checker.compound_bare
#[test]
fn a_bare_compound_is_unit005_even_with_one_slash() {
    for (line, fix) in [
        ("attr t = 5req/s;", "write `5[req/s]`"),
        ("attr t = 3KiB/req/s;", "write `3[KiB/req/s]`"),
        ("attr t = 3req*s;", "write `3[req*s]`"),
    ] {
        let got = findings(line);
        let unit005: Vec<_> = got.iter().filter(|(r, _)| r == "UNIT005").collect();
        assert_eq!(unit005.len(), 1, "{line}: {got:?}");
        assert_shape(&unit005[0].1);
        assert!(unit005[0].1.contains(fix), "{}", unit005[0].1);
    }
}

// frob:tests crates/grimble-model/src/text.rs::quantity_text
#[test]
fn fmt_glues_a_spaced_quantity_and_changes_nothing_else() {
    let src = "grimble = \"2\";\nmodule m;\n\nnode a : trusted {\n  clearance Secret;\n  attr t1 = 30 s;\n  attr t2 = 5 req/s;\n  attr t3 = 30[s];\n  attr t4 = 2.50 h;\n}\n";
    let want = src
        .replace("30 s", "30s")
        .replace("5 req/s", "5[req/s]")
        .replace("30[s]", "30s")
        .replace("2.50 h", "2.50h");
    let parsed = parse_file("design/model.grmb", src.as_bytes());
    let got = format_file(&parsed).expect("formats");
    assert_eq!(got, want);
}
