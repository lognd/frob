//! QZ7: arithmetic in a `where` condition. `date - date` is a duration, `date + date` and `2 * date` are UNIT006, a sum
//! of unequal dimensions is UNIT002 or UNIT010, a bare number in a sum is UNIT003, each in here/wants/got/fix/see form
//! (types-quartzite.md 4.3 and 7, golden E5).

// frob:ticket 01MBB4N4VCXQ86QY72GREHKBSY

use std::collections::BTreeSet;

use grimble_model::fmt::format_file;
use grimble_model::parse::parse_file;
use grimble_model::{ModelFiles, check_model};

const HEAD: &str = "grimble = \"2\";\nmodule m;\n";

const SPAN: &str = "declare attr began: date;\ndeclare attr ended: date;\ndeclare attr wait: [s];\ndeclare attr body: [B];\ndeclare attr got_req: [req];\ndeclare attr got_msg: [msg];\ninterface spanned {\n  attr began: date;\n  attr ended: date;\n  attr wait: [s];\n  attr body: [B];\n  attr got_req: [req];\n  attr got_msg: [msg];\n}\n";

/// Two spanned nodes, `x` (45 days, wait 40d) and `y` (9 days, wait 5d), with a flow each way.
const NODES: &str = "node x : trusted {\n  clearance Secret;\n  implements spanned;\n  attr began = 2027-01-15;\n  attr ended = 2027-03-01;\n  attr wait = 40d;\n  attr body = 5MiB;\n  attr got_req = 2req;\n  attr got_msg = 3msg;\n}\nnode y : trusted {\n  clearance Secret;\n  implements spanned;\n  attr began = 2027-01-01;\n  attr ended = 2027-01-10;\n  attr wait = 5d;\n  attr body = 1MiB;\n  attr got_req = 2req;\n  attr got_msg = 3msg;\n}\nflow f1 : x writes y {\n  sends Public;\n}\nflow f2 : y writes x {\n  sends Public;\n}\n";

fn model(cond: &str) -> String {
    format!(
        "{HEAD}{SPAN}{NODES}claim c {{\n  never A: spanned depends on B: spanned where {cond};\n}}\n"
    )
}

fn findings(text: &str, prefix: &str) -> Vec<(String, String)> {
    let files = ModelFiles::new().with_file("design/model.grmb", text.as_bytes());
    check_model(&files)
        .into_iter()
        .filter(|f| f.rule.to_string().starts_with(prefix))
        .map(|f| (f.rule.to_string(), f.message))
        .collect()
}

/// The `(x, y)` of every `never x depends on y` member the condition holds for.
fn members(cond: &str) -> BTreeSet<(String, String)> {
    findings(&model(cond), "CLAIM")
        .into_iter()
        .filter_map(|(_, m)| {
            let rest = m.strip_prefix("`never ")?;
            let (x, rest) = rest.split_once(" depends on ")?;
            let (y, _) = rest.split_once('`')?;
            Some((x.to_owned(), y.to_owned()))
        })
        .collect()
}

fn units(cond: &str) -> Vec<(String, String)> {
    findings(&model(cond), "UNIT")
}

fn one(cond: &str, code: &str) -> String {
    let got = units(cond);
    assert_eq!(got.len(), 1, "{cond}: {got:?}");
    assert_eq!(got[0].0, code, "{cond}: {got:?}");
    got[0].1.clone()
}

fn pairs(list: &[(&str, &str)]) -> BTreeSet<(String, String)> {
    list.iter()
        .map(|(a, b)| ((*a).to_owned(), (*b).to_owned()))
        .collect()
}

// frob:tests crates/grimble-model/src/check/where_expr/arith.rs::Checker.arith_type
#[test]
fn qz7_date_minus_date_is_a_duration_and_decides_members_exactly() {
    let cond = "30d < attr ended of A - attr began of A";
    assert!(units(cond).is_empty(), "{:?}", units(cond));
    assert_eq!(members(cond), pairs(&[("x", "y")]));
    assert_eq!(
        members("attr ended of A - attr began of A <= 9d"),
        pairs(&[("y", "x")])
    );
}

// frob:tests crates/grimble-model/src/check/where_expr/arith.rs::Checker.arith_type
#[test]
fn qz7_date_plus_duration_is_a_date_and_a_duration_scales_by_a_number() {
    let cond = "attr began of A + 30d = attr began of B";
    assert!(units(cond).is_empty(), "{:?}", units(cond));
    assert!(members(cond).is_empty());
    assert!(units("attr began of A + 45d = attr ended of A").is_empty());
    assert_eq!(
        members("attr began of A + 45d = attr ended of A"),
        pairs(&[("x", "y")])
    );
    assert!(units("2 * attr wait of A < 20d").is_empty());
    assert_eq!(members("2 * attr wait of A < 20d"), pairs(&[("y", "x")]));
    assert_eq!(members("attr wait of A / 1d = 40"), pairs(&[("x", "y")]));
}

// frob:tests crates/grimble-model/src/check/where_expr/arith.rs::Checker.absolute_operand
#[test]
fn qz7_e5_date_plus_date_is_unit006_in_here_wants_got_fix_see_form() {
    let m = one("attr ended of A + attr began of A < 30d", "UNIT006");
    assert!(
        m.contains("`attr ended of A + attr began of A` adds two dates; a date is a point in time, and two points do not add"),
        "{m}"
    );
    for label in ["here", "wants", "got", "fix", "see"] {
        assert!(m.contains(label), "{label} in {m}");
    }
    assert!(
        m.contains(
            "date - date is a duration; date + duration is a date; date + date has no meaning"
        ),
        "{m}"
    );
    assert!(m.contains("attr ended of A - attr began of A"), "{m}");
    assert!(m.contains("frob explain UNIT006"), "{m}");
}

// frob:tests crates/grimble-model/src/check/where_expr/arith.rs::Checker.absolute_operand
#[test]
fn qz7_a_date_in_a_product_or_quotient_is_unit006() {
    let m = one("2 * attr began of A = attr began of B", "UNIT006");
    assert!(m.contains("multiplies a date"), "{m}");
    let m = one("attr began of A / 2 = attr began of B", "UNIT006");
    assert!(m.contains("divides a date"), "{m}");
}

// frob:tests crates/grimble-model/src/check/where_expr/arith.rs::Checker.same_dimension
#[test]
fn qz7_a_sum_of_unequal_dimensions_is_unit002_and_of_unequal_counts_unit010() {
    let m = one("attr wait of A + attr body of A < 5s", "UNIT002");
    assert!(
        m.contains("wants") && m.contains("got") && m.contains("fix"),
        "{m}"
    );
    let m = one("attr got_req of A + attr got_msg of A < 9req", "UNIT010");
    assert!(m.contains("count bases"), "{m}");
}

// frob:tests crates/grimble-model/src/check/where_expr/arith.rs::Checker.bare_number
#[test]
fn qz7_a_bare_number_in_a_sum_with_a_quantity_is_unit003_and_the_fix_writes_the_unit() {
    let m = one("attr wait of A + 5 < 30d", "UNIT003");
    assert!(m.contains("write the number with a unit: `5s`"), "{m}");
}

// frob:tests crates/grimble-model/src/expr.rs::WhereExpr.written
#[test]
fn qz7_arithmetic_formats_with_the_parentheses_its_precedence_needs() {
    for (given, want) in [
        (
            "attr wait of A + 1d * 2 < 9d",
            "attr wait of A + 1d * 2 < 9d",
        ),
        (
            "(attr wait of A + 1d) * 2 < 9d",
            "(attr wait of A + 1d) * 2 < 9d",
        ),
        (
            "attr wait of A - (1d - 1d) < 9d",
            "attr wait of A - (1d - 1d) < 9d",
        ),
        (
            "((attr wait of A - 1d) - 1d) < 9d",
            "attr wait of A - 1d - 1d < 9d",
        ),
    ] {
        let text = model(given);
        let once = format_file(&parse_file("design/model.grmb", text.as_bytes())).expect("formats");
        assert!(
            once.contains(&format!("where {want};")),
            "{given} -> {once}"
        );
    }
}
