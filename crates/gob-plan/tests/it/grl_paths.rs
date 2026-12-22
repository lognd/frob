//! GRL v2 S5: regular path closure in `reaches ... via PATH [within N] [avoiding OBJ]`.

// frob:ticket 01MADZH0DDF0C730P6CCEQCNSF

use std::collections::BTreeSet;

use gob_plan::check::{Code, PathEdge, Reach, check_file, reach};
use gob_plan::grl::ast::{PathKind, PathRe, Spanned, Word};
use gob_plan::grl::{parse, print};
use gob_plan::lower::{LowerError, lower_rule};
use gob_plan::plan::Provenance;
use gob_text::{FileInterner, Span, TextRange, TextSize};

fn rule(cond: &str) -> String {
    format!(
        "rule NOPE999 \"t\" {{\n  lang rust\n  for f: function\n  find g: function\n  where {cond}\n  report f \"m\"\n  example fire \"\"\"\n    x\n  \"\"\"\n  example clean \"\"\"\n    y\n  \"\"\"\n  explain \"\"\"\n    e\n\n    ## Remedy\n    r\n  \"\"\"\n}}\n"
    )
}

fn parsed(src: &str) -> gob_plan::grl::Parsed {
    parse(FileInterner::new().intern("t.grl"), src)
}

fn round_trip(cond: &str) -> String {
    let src = rule(cond);
    let p = parsed(&src);
    assert!(p.is_ok(), "{:?}\n{src}", p.errors);
    let printed = print(&p.file);
    let again = parsed(&printed);
    assert!(again.is_ok(), "{:?}\n{printed}", again.errors);
    assert_eq!(print(&again.file), printed, "print is stable");
    printed
}

// frob:tests crates/gob-plan/src/grl/parse/cond.rs::via_path
// frob:tests crates/gob-plan/src/grl/print.rs::path_re
#[test]
fn path_forms_round_trip() {
    for path in [
        "calls+",
        "calls*",
        "calls?",
        "(calls | imports)+",
        "calls | imports",
        "calls imports",
        "(calls imports)*",
        "calls* imports?",
    ] {
        let printed = round_trip(&format!("f reaches g via {path} within 6"));
        assert!(printed.contains(path), "{path} kept in\n{printed}");
    }
}

// frob:tests crates/gob-plan/src/grl/parse/cond.rs::via_path
#[test]
fn legacy_verb_lists_keep_their_spelling() {
    for (src, shown) in [("calls", "calls"), ("calls, imports", "(calls, imports)")] {
        let printed = round_trip(&format!("f reaches g via {src} within 4"));
        assert!(
            printed.contains(&format!("via {shown} within 4")),
            "{printed}"
        );
    }
}

// frob:tests crates/gob-plan/src/grl/parse/cond.rs::reaches
#[test]
fn avoiding_parses_and_prints() {
    let printed = round_trip("f reaches g via calls+ within 6 avoiding g");
    assert!(printed.contains("avoiding g"), "{printed}");
}

// frob:tests crates/gob-plan/src/grl/parse/cond.rs::via_path
#[test]
fn a_dangling_operator_is_a_parse_error() {
    for path in ["|", "calls |", "(calls", "+", "calls | | imports"] {
        let p = parsed(&rule(&format!("f reaches g via {path} within 4")));
        assert!(!p.is_ok(), "`{path}` should not parse");
    }
}

fn codes(cond: &str) -> Vec<Code> {
    let p = parsed(&rule(cond));
    assert!(p.is_ok(), "{:?}", p.errors);
    check_file(&p.file).iter().filter_map(|d| d.code).collect()
}

// frob:tests crates/gob-plan/src/check/path.rs::check
#[test]
fn a_repeated_repetition_is_grl027() {
    assert!(codes("f reaches g via calls+* within 6").contains(&Code::Grl034));
    assert!(codes("f reaches g via (calls*)+ within 6").contains(&Code::Grl034));
}

// frob:tests crates/gob-plan/src/check/path.rs::check
#[test]
fn a_duplicate_branch_is_grl027() {
    assert!(codes("f reaches g via calls | calls within 6").contains(&Code::Grl034));
}

// frob:tests crates/gob-plan/src/check/path.rs::check
#[test]
fn a_clean_path_is_not_grl027() {
    for path in ["calls+", "(calls | imports)*", "calls imports?", "calls"] {
        assert!(
            !codes(&format!("f reaches g via {path} within 6")).contains(&Code::Grl034),
            "{path}"
        );
    }
}

fn sp() -> Span {
    Span::new(
        FileInterner::new().intern("t.grl"),
        TextRange::empty(TextSize::new(0)),
    )
}

fn sn(k: PathKind) -> PathRe {
    Spanned {
        node: k,
        span: sp(),
    }
}

fn v(s: &str) -> PathRe {
    sn(PathKind::Verb(Word {
        text: s.to_owned(),
        span: sp(),
    }))
}

fn star(p: PathRe) -> PathRe {
    sn(PathKind::Star(Box::new(p)))
}
fn plus(p: PathRe) -> PathRe {
    sn(PathKind::Plus(Box::new(p)))
}
fn opt(p: PathRe) -> PathRe {
    sn(PathKind::Opt(Box::new(p)))
}
fn alt(ps: Vec<PathRe>) -> PathRe {
    sn(PathKind::Alt(ps))
}
fn seq(ps: Vec<PathRe>) -> PathRe {
    sn(PathKind::Seq(ps))
}

fn go(p: &PathRe, edges: &[PathEdge], from: u32, to: u32, within: Option<u16>) -> Reach {
    reach(p, edges, from, to, within, &BTreeSet::new())
}

// frob:tests crates/gob-plan/src/check/walk.rs::reach
#[test]
fn plus_needs_a_step_and_star_does_not() {
    let e = [PathEdge::must(1, "calls", 2)];
    assert_eq!(go(&star(v("calls")), &e, 1, 1, None), Reach::Yes);
    assert_eq!(go(&plus(v("calls")), &e, 1, 1, None), Reach::No);
    assert_eq!(go(&plus(v("calls")), &e, 1, 2, None), Reach::Yes);
}

// frob:tests crates/gob-plan/src/check/walk.rs::reach
#[test]
fn opt_takes_zero_or_one_step() {
    let e = [PathEdge::must(1, "calls", 2), PathEdge::must(2, "calls", 3)];
    assert_eq!(go(&opt(v("calls")), &e, 1, 1, None), Reach::Yes);
    assert_eq!(go(&opt(v("calls")), &e, 1, 2, None), Reach::Yes);
    assert_eq!(go(&opt(v("calls")), &e, 1, 3, None), Reach::No);
}

// frob:tests crates/gob-plan/src/check/walk.rs::reach
#[test]
fn alternatives_and_sequences_follow_the_named_verbs() {
    let e = [
        PathEdge::must(1, "calls", 2),
        PathEdge::must(2, "imports", 3),
    ];
    let a = plus(alt(vec![v("calls"), v("imports")]));
    assert_eq!(go(&a, &e, 1, 3, None), Reach::Yes);
    let s = seq(vec![v("calls"), v("imports")]);
    assert_eq!(go(&s, &e, 1, 3, None), Reach::Yes);
    let wrong = seq(vec![v("imports"), v("calls")]);
    assert_eq!(go(&wrong, &e, 1, 3, None), Reach::No);
}

// frob:tests crates/gob-plan/src/check/walk.rs::reach
#[test]
fn a_possible_edge_makes_the_answer_maybe() {
    let e = [PathEdge::must(1, "calls", 2), PathEdge::may(2, "calls", 3)];
    assert_eq!(go(&plus(v("calls")), &e, 1, 2, None), Reach::Yes);
    assert_eq!(go(&plus(v("calls")), &e, 1, 3, None), Reach::Maybe);
}

// frob:ticket 01MAEJB8BZZ2ZWC21R1RCMNEEQ
// frob:tests crates/gob-plan/src/check/walk.rs::reach
#[test]
fn a_certain_route_beats_a_possible_one() {
    let both = [
        PathEdge::may(1, "calls", 3),
        PathEdge::must(1, "calls", 2),
        PathEdge::must(2, "calls", 3),
    ];
    assert_eq!(go(&plus(v("calls")), &both, 1, 3, None), Reach::Yes);
}

// frob:tests crates/gob-plan/src/check/walk.rs::reach
#[test]
fn the_bound_cuts_to_budget_not_no() {
    let e = [
        PathEdge::must(1, "calls", 2),
        PathEdge::must(2, "calls", 3),
        PathEdge::must(3, "calls", 4),
    ];
    let p = plus(v("calls"));
    assert_eq!(go(&p, &e, 1, 4, Some(2)), Reach::Budget);
    assert_eq!(go(&p, &e, 1, 4, Some(3)), Reach::Yes);
    // Nothing left to try inside the bound: a plain No.
    assert_eq!(go(&p, &e, 4, 1, Some(2)), Reach::No);
}

// frob:tests crates/gob-plan/src/check/walk.rs::reach
#[test]
fn a_cycle_terminates() {
    let e = [PathEdge::must(1, "calls", 2), PathEdge::must(2, "calls", 1)];
    assert_eq!(go(&plus(v("calls")), &e, 1, 3, None), Reach::No);
    assert_eq!(go(&plus(v("calls")), &e, 1, 1, None), Reach::Yes);
}

// frob:tests crates/gob-plan/src/check/walk.rs::reach
#[test]
fn avoiding_removes_nodes_from_the_graph() {
    let e = [
        PathEdge::must(1, "calls", 2),
        PathEdge::must(2, "calls", 4),
        PathEdge::must(1, "calls", 3),
        PathEdge::must(3, "calls", 4),
    ];
    let p = plus(v("calls"));
    let one: BTreeSet<u32> = [2].into();
    assert_eq!(reach(&p, &e, 1, 4, None, &one), Reach::Yes);
    let both: BTreeSet<u32> = [2, 3].into();
    assert_eq!(reach(&p, &e, 1, 4, None, &both), Reach::No);
    let end: BTreeSet<u32> = [4].into();
    assert_eq!(reach(&p, &e, 1, 4, None, &end), Reach::No);
}

// frob:tests crates/gob-plan/src/grl/ast.rs::PathKind.of_verbs
#[test]
fn a_plain_verb_list_means_one_or_more_steps_along_any_of_them() {
    let w = |t: &str| Word {
        text: t.to_owned(),
        span: sp(),
    };
    assert!(PathKind::of_verbs(&[]).is_none());
    let one = PathKind::of_verbs(&[w("calls")]).expect("one verb");
    assert!(
        matches!(&one.node, PathKind::Plus(b) if matches!(&b.node, PathKind::Verb(x) if x.text == "calls"))
    );
    let two = PathKind::of_verbs(&[w("calls"), w("imports")]).expect("two verbs");
    assert!(
        matches!(&two.node, PathKind::Plus(b) if matches!(&b.node, PathKind::Alt(a) if a.len() == 2))
    );
}

fn lower(cond: &str) -> Result<gob_plan::plan::Plan, LowerError> {
    let p = parsed(&rule(cond));
    assert!(p.is_ok(), "{:?}", p.errors);
    lower_rule(&p.file.rules[0], Provenance::Std)
}

// frob:tests crates/gob-plan/src/lower/convert.rs::rel_cond
#[test]
fn verb_plus_lowers_like_the_single_verb_closure() {
    assert!(lower("f reaches g via calls+ within 6").is_ok());
    assert!(lower("f reaches g via calls within 6").is_ok());
}

// frob:tests crates/gob-plan/src/lower/convert.rs::rel_cond
#[test]
fn the_rest_of_the_path_language_is_refused_by_name() {
    for cond in [
        "f reaches g via calls* within 6",
        "f reaches g via calls? within 6",
        "f reaches g via calls | imports within 6",
        "f reaches g via calls imports within 6",
        "f reaches g via calls+ within 6 avoiding g",
    ] {
        assert!(
            matches!(lower(cond), Err(LowerError::Unsupported { .. })),
            "{cond}"
        );
    }
}
