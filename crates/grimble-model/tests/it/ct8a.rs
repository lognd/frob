//! Comptime slice 8a: `>` and `>=`, unary minus, DECL012 for a quantifier variable, and the order independence of
//! witness selection (comptime.md 2.4, 11.8).

// frob:ticket 01MBBB3WF18BFXKP3RH66E1038

use std::collections::BTreeSet;

use grimble_model::fmt::format_file;
use grimble_model::parse::parse_file;
use grimble_model::{ModelFiles, check_model};

const HEAD: &str = "grimble = \"2\";\nmodule m;\n";

const SPAN: &str = "interface spanned {\n  attr began: date;\n  attr wait: [s];\n}\n";

const NODES: &str = "node x : trusted {\n  clearance Secret;\n  implements spanned;\n  attr began = 2027-01-15;\n  attr wait = 40d;\n}\nnode y : trusted {\n  clearance Secret;\n  implements spanned;\n  attr began = 2027-01-01;\n  attr wait = 5d;\n}\nflow f1 : x writes y {\n  sends Public;\n}\nflow f2 : y writes x {\n  sends Public;\n}\n";

fn model(cond: &str) -> String {
    format!(
        "{HEAD}{SPAN}{NODES}claim c {{\n  never A: spanned depends on B: spanned where {cond};\n}}\n"
    )
}

fn findings(files: &ModelFiles, prefixes: &[&str]) -> Vec<(String, String)> {
    check_model(files)
        .into_iter()
        .filter(|f| {
            let r = f.rule.to_string();
            prefixes.iter().any(|p| r.starts_with(p))
        })
        .map(|f| (f.rule.to_string(), f.message))
        .collect()
}

fn single(text: &str, prefixes: &[&str]) -> Vec<(String, String)> {
    findings(
        &ModelFiles::new().with_file("design/model.grmb", text.as_bytes()),
        prefixes,
    )
}

/// The `(x, y)` of every `never x depends on y` member the condition holds for.
fn members(cond: &str) -> BTreeSet<(String, String)> {
    single(&model(cond), &["CLAIM"])
        .into_iter()
        .filter_map(|(_, m)| {
            let rest = m.strip_prefix("`never ")?;
            let (x, rest) = rest.split_once(" depends on ")?;
            let (y, _) = rest.split_once('`')?;
            Some((x.to_owned(), y.to_owned()))
        })
        .collect()
}

fn pairs(list: &[(&str, &str)]) -> BTreeSet<(String, String)> {
    list.iter()
        .map(|(a, b)| ((*a).to_owned(), (*b).to_owned()))
        .collect()
}

// frob:tests crates/grimble-model/src/parse.rs::Parser.where_cmp
#[test]
fn greater_and_greater_equal_decide_members_as_their_swapped_forms_do() {
    assert_eq!(members("attr wait of A > 20d"), pairs(&[("x", "y")]));
    assert_eq!(members("20d < attr wait of A"), pairs(&[("x", "y")]));
    assert_eq!(members("attr wait of A >= 40d"), pairs(&[("x", "y")]));
    assert_eq!(
        members("attr wait of A >= 5d"),
        pairs(&[("x", "y"), ("y", "x")])
    );
    assert!(members("attr wait of A > 40d").is_empty());
    assert!(
        single(
            &model("attr wait of A > attr wait of B"),
            &["PARSE", "UNIT", "DECL"]
        )
        .is_empty()
    );
    assert_eq!(
        members("attr wait of A > attr wait of B"),
        pairs(&[("x", "y")])
    );
}

// frob:tests crates/grimble-model/src/ast.rs::CmpOp.text
#[test]
fn greater_and_unary_minus_are_written_back_as_written() {
    for (given, want) in [
        ("attr wait of A > 20d", "attr wait of A > 20d"),
        ("attr wait of A >= 20d", "attr wait of A >= 20d"),
        ("-attr wait of A < -20d", "-attr wait of A < -20d"),
        ("-(attr wait of A - 1d) < 0s", "-(attr wait of A - 1d) < 0s"),
        ("attr wait of A - -1d < 99d", "attr wait of A - -1d < 99d"),
    ] {
        let text = model(given);
        let once = format_file(&parse_file("design/model.grmb", text.as_bytes())).expect("formats");
        assert!(
            once.contains(&format!("where {want};")),
            "{given} -> {once}"
        );
        let twice =
            format_file(&parse_file("design/model.grmb", once.as_bytes())).expect("formats again");
        assert_eq!(once, twice, "{given}");
    }
}

// frob:tests crates/grimble-model/src/expr_arith.rs::negate
#[test]
fn unary_minus_negates_a_quantity_exactly() {
    assert!(single(&model("-attr wait of A < -20d"), &["DECL", "UNIT", "PARSE"]).is_empty());
    assert_eq!(members("-attr wait of A < -20d"), pairs(&[("x", "y")]));
    assert_eq!(members("attr wait of A - -5d = 45d"), pairs(&[("x", "y")]));
    assert_eq!(
        members("-(attr wait of A - 5d) = -35d"),
        pairs(&[("x", "y")])
    );
}

// frob:tests crates/grimble-model/src/check/where_expr/arith.rs::Checker.neg_type
#[test]
fn unary_minus_of_a_date_is_a_type_error() {
    let got = single(&model("-attr began of A < 30d"), &["DECL", "UNIT"]);
    assert_eq!(got.len(), 1, "{got:?}");
    assert_eq!(got[0].0, "DECL006", "{got:?}");
    assert!(got[0].1.contains("a date has no negative"), "{got:?}");
}

const CRATE: &str = "interface crate_node {\n  attr crate: str;\n  attr layer: int in 0..=8;\n}\n";

fn crate_node(name: &str, layer: u8) -> String {
    format!(
        "node {name} : trusted {{\n  clearance Secret;\n  implements crate_node;\n  attr crate = \"{name}\";\n  attr layer = {layer};\n}}\n"
    )
}

// frob:tests crates/grimble-model/src/check/where_expr.rs::Checker.shadowed_variable
#[test]
fn m10_a_quantifier_variable_named_like_a_node_is_ambiguous() {
    let body = format!(
        "{HEAD}{CRATE}{}fail \"too high\" when some io: crate_node where attr layer of io > 3;\n",
        crate_node("io", 5)
    );
    let got = single(&body, &["DECL", "MDL", "PARSE", "EVAL"]);
    let decl: Vec<_> = got.iter().filter(|(r, _)| r == "DECL012").collect();
    assert_eq!(decl.len(), 1, "{got:?}");
    let m = &decl[0].1;
    assert!(
        m.starts_with(
            "variable `io` has the same name as node `io`, so `attr layer of io` is ambiguous"
        ),
        "{m}"
    );
    assert!(
        m.contains("fix     rename the variable: `some n: crate_node where attr layer of n > 3`"),
        "{m}"
    );
    assert!(m.contains("see     frob explain DECL012"), "{m}");
}

// frob:tests crates/grimble-model/src/check/where_expr.rs::Checker.shadowed_variable
#[test]
fn a_quantifier_variable_that_is_no_node_name_is_clean() {
    let body = format!(
        "{HEAD}{CRATE}{}fail \"too high\" when some n: crate_node where attr layer of n > 9;\n",
        crate_node("io", 5)
    );
    assert!(single(&body, &["DECL", "MDL", "PARSE", "EVAL"]).is_empty());
}

// frob:tests crates/grimble-model/src/expr.rs::Eval.bind_witness
#[test]
fn the_same_model_in_shuffled_file_order_gives_identical_findings_and_witness() {
    let part = |name: &str, text: String| {
        (
            format!("parts/{name}.grmb"),
            format!("grimble = \"2\";\npart of m;\n{text}"),
        )
    };
    let parts = vec![
        part("b", crate_node("zed", 6)),
        part("c", crate_node("alpha", 5)),
        part("d", crate_node("low", 1)),
        part(
            "e",
            "fail \"{n} is too high\" when some n: crate_node where attr layer of n > 4;\n"
                .to_owned(),
        ),
    ];
    let run = |order: &[usize]| {
        let mut uses = String::new();
        for &i in order {
            uses.push_str("use \"");
            uses.push_str(&parts[i].0);
            uses.push_str("\";\n");
        }
        let mut files = ModelFiles::new().with_file("root.grmb", format!("{HEAD}{CRATE}{uses}"));
        for (path, text) in &parts {
            files = files.with_file(path, text.as_bytes());
        }
        findings(&files, &["DECL", "MDL", "PARSE", "EVAL"])
    };
    let base = run(&[0, 1, 2, 3]);
    assert_eq!(base.len(), 1, "{base:?}");
    assert!(
        base[0]
            .1
            .starts_with("fail rule says: \"alpha is too high\""),
        "{base:?}"
    );
    for order in [[3, 2, 1, 0], [1, 3, 0, 2], [2, 0, 3, 1], [3, 0, 1, 2]] {
        assert_eq!(run(&order), base, "{order:?}");
    }
}
