//! Planning items (grmb-spec 9.6, 11.1, 12, 13): parsing, contextual words, fmt fixed point.

// frob:ticket 01M4FDBAAEX7HMVM8H6VKN98M6

use grimble_model::dump::u_signature;
use grimble_model::fmt::format_file;
use grimble_model::fold::fold_file;
use grimble_model::parse::parse_file;

const H: &str = "grimble = \"2\";\nmodule m;\n";

fn parse(src: &str) -> grimble_model::ast::ParsedFile {
    parse_file("m.grmb", src.as_bytes())
}

fn diag_rules(src: &str) -> Vec<String> {
    parse(src)
        .diags
        .iter()
        .map(|d| d.rule.to_string())
        .collect()
}

fn example(path: &str) -> String {
    let p = format!("{}/tests/corpus/plan/{path}", env!("CARGO_MANIFEST_DIR"));
    std::fs::read_to_string(p).expect("corpus example")
}

#[test]
// frob:tests crates/grimble-model/src/parse.rs::parse_file
fn major_two_models_may_name_nodes_system_and_page() {
    let src = format!(
        "{H}\nnode page : trusted {{\n  owns \"b/**\";\n}}\n\nnode system : trusted {{\n  owns \"a/**\";\n}}\n\nflow step : system writes page {{\n  sends Internal;\n}}\n"
    );
    let f = parse(&src);
    assert!(f.diags.is_empty(), "{:?}", f.diags);
    assert_eq!(f.holes, 0);
    let out = format_file(&f).expect("fmt");
    assert_eq!(
        out, src,
        "a major-2 model is already canonical and unchanged"
    );
}

#[test]
// frob:tests crates/grimble-model/src/parse.rs::parse_file
fn planning_words_are_only_heads_at_item_position() {
    // `goal`, `actor`, `scenario` are ordinary names after a kind keyword.
    let src = format!(
        "{H}node goal : trusted {{\n}}\n\nnode actor : trusted {{\n}}\n\nnode scenario : trusted {{\n}}\n"
    );
    assert!(diag_rules(&src).is_empty());
}

#[test]
// frob:tests crates/grimble-model/src/parse.rs::parse_file
fn worked_examples_parse_without_diagnostics() {
    for p in [
        "web_app/model.grmb",
        "web_app/web_app/goals.grmb",
        "web_app/web_app/customer_flow.grmb",
        "thermostat/model.grmb",
        "thermostat/fw/thermostat.grmb",
    ] {
        let f = parse(&example(p));
        assert!(f.diags.is_empty(), "{p}: {:?}", f.diags);
        assert_eq!(f.holes, 0, "{p}");
    }
}

#[test]
// frob:tests crates/grimble-model/src/fmt.rs::format_file
fn worked_examples_format_to_a_fixed_point_preserving_u() {
    for p in [
        "web_app/model.grmb",
        "web_app/web_app/goals.grmb",
        "web_app/web_app/customer_flow.grmb",
        "thermostat/fw/thermostat.grmb",
    ] {
        let f = parse(&example(p));
        let once = format_file(&f).expect("fmt");
        let g = parse(&once);
        assert!(
            g.diags.is_empty(),
            "{p}: formatted output reparses: {:?}",
            g.diags
        );
        let twice = format_file(&g).expect("fmt again");
        assert_eq!(once, twice, "{p}: fmt is a fixed point");
        let a = fold_file(&f, "").expect("fold");
        let b = fold_file(&g, "").expect("fold");
        assert_eq!(
            u_signature(&a),
            u_signature(&b),
            "{p}: fmt preserves the term"
        );
    }
}

#[test]
// frob:tests crates/grimble-model/src/parse/plan.rs::Parser.chain
fn chain_errors_are_syntax_diagnostics() {
    for bad in [
        "step ;\n",
        "step a.b -> ;\n",
        "scenario s {\n  a.b -> ;\n}\n",
        "actor x;\n",
    ] {
        let src = format!("{H}{bad}");
        assert!(
            diag_rules(&src).iter().any(|r| r == "MDL000"),
            "expected a syntax diagnostic for {bad:?}"
        );
    }
}

#[test]
// frob:tests crates/grimble-model/src/lex.rs::Lexer.number
fn retry_bound_before_else_is_a_number_not_a_quantity() {
    let src = format!(
        "{H}system s {{\n  scenario c {{\n    a.b -> retry a.b max 2 else end ok;\n  }}\n}}\n"
    );
    assert!(diag_rules(&src).is_empty(), "{:?}", diag_rules(&src));
}

#[test]
// frob:ticket 01M6BYKA5HDJT3KSKGQ2QQ6V9H
// frob:tests crates/grimble-model/src/fold.rs::fold_file
fn fold_uses_the_d186_names() {
    let src = format!(
        "{H}\nsystem s {{\n  actor gw : external {{ node payments; }}\n  goal g as action {{\n    one {{ title \"One\"; }}\n  }}\n  scenario sc satisfies g.one {{}}\n}}\n"
    );
    let f = parse(&src);
    let folded = fold_file(&f, "").expect("fold");
    let dump = grimble_model::dump::dump(&folded);
    for want in [
        "name=in_node",
        "anchor=actor/s.gw/in_node[0]",
        "name=attr:dimension",
        "name=doc",
    ] {
        assert!(dump.contains(want), "missing {want} in:\n{dump}");
    }
    for gone in [
        "name=node ",
        "name=title",
        "facet=sig\n            exp:lit kind=ident \"action\"",
    ] {
        assert!(!dump.contains(gone), "stale {gone} in:\n{dump}");
    }
}

#[test]
// frob:ticket 01M6DW3Z8G8RP3KH21YMX421RC
// frob:tests crates/grimble-model/src/plan_index.rs::PlanModel.build
fn top_level_scenario_collects_its_uncovered_pair_like_a_nested_one() {
    use grimble_model::model::{Index, ModelFiles, load_roots};
    use grimble_model::plan_index::PlanModel;

    // Items sit after `system s {}` at file top level, so the file's adopting system (D157)
    // owns them; the plan index must anchor them as `scenario/s.sc` to meet the error index.
    let src = format!(
        "{H}system s {{\n}}\nactor customer : human;\ngoal customer {{ attr dimension = action; buy; }}\nstep customer.lands;\nstep system.flaky : {{ ok, bad }};\nscenario sc satisfies customer.buy fails with {{ bad }} {{\n  customer.lands -> system.flaky -!> end ok;\n}}\n"
    );
    let mf = ModelFiles::new().with_file("m.grmb", src);
    let root = load_roots(&mf).remove(0);
    let idx = Index::build(&root);
    let plan = PlanModel::build(&idx);
    let sc = plan
        .nodes
        .iter()
        .find(|n| n.kind == "scenario")
        .expect("scenario node");
    assert_eq!(sc.anchor, "scenario/s.sc", "adopted by the file's system");
    assert!(
        !sc.collected.is_empty(),
        "the -!> hop's pair must be collected so PLAN006 can fire: {sc:?}"
    );
}

#[test]
// frob:ticket 01M6C5NQGGSKPEZBTB68NGG11B
// frob:tests crates/grimble-model/src/fold.rs::fold_file
fn title_and_doc_comment_fold_to_one_doc_attr() {
    let src = format!(
        "{H}\nsystem s {{\n  /// Doc text\n  actor gw : external {{ title \"T\"; node payments; }}\n}}\n"
    );
    let f = parse(&src);
    let folded = fold_file(&f, "").expect("fold");
    let dump = grimble_model::dump::dump(&folded);
    assert_eq!(dump.matches("decl:attr name=doc").count(), 1, "{dump}");
    assert!(dump.contains("\"Doc text\""), "{dump}");
    assert!(!dump.contains("\"T\""), "{dump}");
}

#[test]
// frob:ticket 01M6C5NQGGSKPEZBTB68NGG11B
// frob:tests crates/grimble-model/src/fold.rs::fold_file
fn lone_title_still_folds_to_the_doc_attr() {
    let lone = format!("{H}\nsystem s {{\n  actor gw : external {{ title \"T\"; }}\n}}\n");
    let dump = grimble_model::dump::dump(&fold_file(&parse(&lone), "").expect("fold"));
    assert_eq!(dump.matches("decl:attr name=doc").count(), 1, "{dump}");
    assert!(dump.contains("\"T\""), "{dump}");
}

/// A model whose scenarios `s0 .. s{n-1}` each include the next, the last ending ok.
fn include_chain(n: usize) -> String {
    let mut parts = vec![format!(
        "{H}system s {{\n  actor u : human;\n  step u.go;\n"
    )];
    for i in 0..n {
        let body = if i + 1 < n {
            format!("u.go -> include s{} -> end ok;", i + 1)
        } else {
            "u.go -> end ok;".to_owned()
        };
        parts.push(format!("  scenario s{i} {{\n    {body}\n  }}\n"));
    }
    parts.push("}\n".to_owned());
    parts.concat()
}

fn nested_include_findings(n: usize) -> Vec<String> {
    let model = grimble_model::ModelFiles::new()
        .with_file("design/model.grmb", include_chain(n).into_bytes())
        .with_root("design/model.grmb");
    grimble_model::check_model(&model)
        .into_iter()
        .filter(|f| f.rule.to_string() == "MDL026")
        .map(|f| f.message)
        .collect()
}

#[test]
// frob:tests crates/grimble-model/src/plan_check.rs::plan_findings
fn a_short_include_chain_is_not_reported() {
    let got = nested_include_findings(10);
    assert!(
        got.iter().all(|m| !m.contains("nested includes")),
        "{got:?}"
    );
}

#[test]
// frob:tests crates/grimble-model/src/plan_check.rs::plan_findings
fn an_include_chain_past_the_depth_bound_is_reported_not_recursed() {
    let got = nested_include_findings(200);
    assert!(got.iter().any(|m| m.contains("nested includes")), "{got:?}");
}

/// A scenario whose main chain retries `n` times, each `else` holding the next retry.
fn retry_else_chain(n: usize) -> String {
    let mut chain = String::from("u.go -> ");
    for _ in 0..n {
        chain.push_str("retry go max 2 else ");
    }
    chain.push_str("end ok;");
    format!(
        "{H}system s {{\n  actor u : human;\n  step u.go;\n  scenario sc {{\n    {chain}\n  }}\n}}\n"
    )
}

fn nesting_messages(src: &str) -> Vec<String> {
    parse(src)
        .diags
        .iter()
        .filter(|d| d.message.contains("nest at most"))
        .map(|d| d.message.clone())
        .collect()
}

#[test]
// frob:tests crates/grimble-model/src/parse.rs::parse_file
fn a_shallow_retry_else_chain_parses_without_a_nesting_diagnostic() {
    let got = nesting_messages(&retry_else_chain(5));
    assert!(got.is_empty(), "{got:?}");
}

#[test]
// frob:tests crates/grimble-model/src/parse.rs::parse_file
fn a_retry_else_chain_past_the_bound_is_a_nesting_diagnostic() {
    let got = nesting_messages(&retry_else_chain(5000));
    assert_eq!(got.len(), 1, "{got:?}");
    assert!(got[0].contains("retry"), "{got:?}");
}

// frob:ticket 01MB70B006HKQDTQ9NW9RRJ8WG
// frob:tests crates/grimble-model/src/plan.rs::Hop.text
#[test]
fn a_hop_writes_the_token_the_lexer_reads_back_as_one_arrow() {
    use grimble_model::plan::Hop;
    assert_eq!(Hop::Seq.text(), "->");
    assert_eq!(Hop::Try.text(), "-!>");
    for hop in [Hop::Seq, Hop::Try] {
        let lexed = grimble_model::lex::lex(hop.text());
        assert!(lexed.diags.is_empty(), "{:?}", lexed.diags);
        // The arrow and the end-of-file marker: one token for the hop.
        assert_eq!(lexed.tokens.len(), 2, "{:?}", lexed.tokens);
    }
}
