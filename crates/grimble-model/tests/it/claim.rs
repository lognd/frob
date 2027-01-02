//! Claim verdicts: `noflow`, `reach` and `bound` are decided or Unresolved, never silently ok.

// frob:ticket 01M4FGYHSXQXJD0JXFV2AZCED5

use grimble_model::{ModelFiles, check_model};

const NODES: &str = "grimble = \"2\";\nmodule m;\nnode a : trusted {\n  clearance Secret;\n}\nnode b : trusted {\n  clearance Secret;\n}\nnode c : trusted {\n  clearance Secret;\n}\n";
const FLOWS: &str =
    "flow f1 : a writes b {\n  sends Public;\n}\nflow f2 : b writes c {\n  sends Public;\n}\n";

/// The (rule, severity-name, message) of every CLAIM finding of a model built from `claims`.
fn claim_findings(flows: &str, claims: &str) -> Vec<(String, String, String)> {
    let text = format!("{NODES}{flows}{claims}");
    let model = ModelFiles::new().with_file("design/model.grmb", text.as_bytes());
    check_model(&model)
        .into_iter()
        .filter(|f| f.rule.to_string().starts_with("CLAIM"))
        .map(|f| (f.rule.to_string(), format!("{:?}", f.severity), f.message))
        .collect()
}

// frob:tests crates/grimble-model/src/claim.rs::flow_verdict
#[test]
fn noflow_over_a_declared_path_is_refuted_with_the_path() {
    let got = claim_findings(FLOWS, "claim k {\n  never a flows to c;\n}\n");
    assert_eq!(got.len(), 1, "{got:?}");
    assert_eq!(got[0].0, "CLAIM001");
    assert_eq!(got[0].1, "Error");
    assert!(got[0].2.contains("f1 -> f2"), "{}", got[0].2);
}

// frob:tests crates/grimble-model/src/claim.rs::flow_verdict
#[test]
fn noflow_without_a_path_is_satisfied() {
    assert!(claim_findings(FLOWS, "claim k {\n  never c flows to a;\n}\n").is_empty());
}

// frob:tests crates/grimble-model/src/claim.rs::flow_verdict
#[test]
fn reach_over_a_declared_path_is_satisfied() {
    assert!(claim_findings(FLOWS, "claim k {\n  a flows to c;\n}\n").is_empty());
}

// frob:tests crates/grimble-model/src/claim.rs::flow_verdict
#[test]
fn reach_without_a_path_is_refuted() {
    let got = claim_findings(FLOWS, "claim k {\n  c flows to a;\n}\n");
    assert_eq!(got.len(), 1, "{got:?}");
    assert_eq!(got[0].0, "CLAIM001");
}

// frob:tests crates/grimble-model/src/claim.rs::bound_verdict
#[test]
fn bound_on_an_uncomputable_quantity_is_unresolved_with_the_reason() {
    let got = claim_findings(FLOWS, "claim k {\n  bound latency f1 <= 5ms;\n}\n");
    assert_eq!(got.len(), 1, "{got:?}");
    assert_eq!(got[0].0, "CLAIM003");
    assert_eq!(got[0].1, "Unresolved");
    assert!(got[0].2.contains("declares no latency"), "{}", got[0].2);
    assert!(got[0].2.contains("attr delay = 5s"), "{}", got[0].2);
}

const STEPS: &str = "step customer.a { attr delay = 300ms; }\nstep customer.b { attr delay = 1200ms; }\nstep customer.c;\n";

fn scenario(chain: &str) -> String {
    format!("{STEPS}scenario s satisfies customer.g {{\n  {chain}\n}}\n")
}

fn bound_on(chain: &str, limit: &str) -> Vec<(String, String, String)> {
    let claims = format!("claim k {{\n  bound latency s <= {limit};\n}}\n");
    claim_findings(&scenario(chain), &claims)
}

// frob:ticket 01MA3FQ1JKD7NAZ1X0RSZS471A
// frob:tests crates/grimble-model/src/bound.rs::scenario_bound
#[test]
fn a_scenario_whose_declared_steps_sum_within_the_limit_is_satisfied() {
    assert!(bound_on("customer.a -> customer.b -> end ok;", "2s").is_empty());
}

// frob:ticket 01MA3FQ1JKD7NAZ1X0RSZS471A
// frob:tests crates/grimble-model/src/bound.rs::scenario_bound
#[test]
fn a_scenario_whose_declared_steps_sum_over_the_limit_is_refuted_with_the_sum() {
    let got = bound_on("customer.a -> customer.b -> end ok;", "1400ms");
    assert_eq!(got.len(), 1, "{got:?}");
    assert_eq!(got[0].0, "CLAIM001");
    assert!(got[0].2.contains("1.5s"), "{}", got[0].2);
}

// frob:ticket 01MA3FQ1JKD7NAZ1X0RSZS471A
// frob:tests crates/grimble-model/src/bound.rs::scenario_bound
#[test]
fn a_step_with_no_declared_latency_leaves_the_bound_undeclared() {
    let got = bound_on("customer.a -> customer.c -> end ok;", "2s");
    assert_eq!(got.len(), 1, "{got:?}");
    assert_eq!(got[0].0, "CLAIM003");
    assert!(
        got[0].2.contains("`customer.c` declares no"),
        "{}",
        got[0].2
    );
}

// frob:ticket 01MA3FQ1JKD7NAZ1X0RSZS471A
// frob:tests crates/grimble-model/src/bound.rs::scenario_bound
#[test]
fn a_declared_lower_bound_over_the_limit_is_refuted_despite_an_undeclared_step() {
    let got = bound_on("customer.b -> customer.c -> end ok;", "1s");
    assert_eq!(got.len(), 1, "{got:?}");
    assert_eq!(got[0].0, "CLAIM001");
}

// frob:ticket 01MA3FQ1JKD7NAZ1X0RSZS471A
// frob:tests crates/grimble-model/src/bound.rs::scenario_bound
#[test]
fn a_scenario_bound_uses_the_worst_arm() {
    let chain =
        "customer.a -> customer.b => {\n    ok => end ok;\n    bad => customer.b -> end ok;\n  }";
    let got = bound_on(chain, "2s");
    assert!(got.iter().all(|f| f.0 != "CLAIM003"), "{got:?}");
    assert!(got.iter().any(|f| f.0 == "CLAIM001"), "{got:?}");
}

// frob:ticket 01MA3FQ1JKD7NAZ1X0RSZS471A
// frob:tests crates/grimble-model/src/bound.rs::flow_bound
#[test]
fn a_flow_bound_compares_the_declared_latency_exactly() {
    let flows = "flow g : a writes b {\n  sends Public;\n  attr delay = 1500ms;\n}\n";
    assert!(claim_findings(flows, "claim k {\n  bound latency g <= 2s;\n}\n").is_empty());
    let got = claim_findings(flows, "claim k {\n  bound latency g <= 1s;\n}\n");
    assert_eq!(got.len(), 1, "{got:?}");
    assert_eq!(got[0].0, "CLAIM001");
    assert!(got[0].2.contains("1.5s"), "{}", got[0].2);
}

// frob:ticket 01MA3FQ1JKD7NAZ1X0RSZS471A
// frob:tests crates/grimble-model/src/bound.rs::scenario_bound
#[test]
fn a_non_additive_metric_on_a_scenario_stays_unresolved() {
    let claims = "claim k {\n  bound size s <= 2KiB;\n}\n";
    let got = claim_findings(&scenario("customer.a -> end ok;"), claims);
    assert_eq!(got.len(), 1, "{got:?}");
    assert_eq!(got[0].0, "CLAIM003");
    assert!(got[0].2.contains("not summed"), "{}", got[0].2);
}

// frob:ticket 01MA0DKBJ3MGMA3NF5RFN7S63N
// frob:tests crates/grimble-model/src/parse.rs::Parser.clause_kind
#[test]
fn a_proof_clause_is_removed_and_the_error_says_to_delete_it() {
    for rung in ["L1", "L2", "L5"] {
        let text =
            format!("{NODES}{FLOWS}claim k {{\n  never c flows to a;\n  proof {rung};\n}}\n");
        let model = ModelFiles::new().with_file("design/model.grmb", text.as_bytes());
        let found: Vec<_> = check_model(&model)
            .into_iter()
            .filter(|f| f.rule.to_string() == "MDL000")
            .collect();
        assert!(
            found
                .iter()
                .any(|f| f.message.contains("`proof` was removed")),
            "{rung}: {found:?}"
        );
    }
}

// frob:ticket 01MA0DKBJ3MGMA3NF5RFN7S63N
// frob:tests crates/grimble-model/src/check.rs::Checker.claim_evidence
#[test]
fn a_claim_with_a_checker_verdict_and_no_evidence_is_satisfied() {
    assert!(claim_findings(FLOWS, "claim k {\n  never c flows to a;\n}\n").is_empty());
}

// frob:ticket 01MA0DKBJ3MGMA3NF5RFN7S63N
// frob:tests crates/grimble-model/src/parse.rs::Parser.clause_kind
#[test]
fn verified_by_manual_is_removed_and_the_error_names_the_replacement() {
    let text = format!(
        "{NODES}{FLOWS}claim k {{\n  never c flows to a;\n  verified_by manual because=\"by hand\";\n}}\n"
    );
    let model = ModelFiles::new().with_file("design/model.grmb", text.as_bytes());
    let found: Vec<_> = check_model(&model)
        .into_iter()
        .filter(|f| f.rule.to_string() == "MDL000")
        .collect();
    assert!(
        found
            .iter()
            .any(|f| f.message.contains("`verified_by manual` was removed")),
        "{found:?}"
    );
}

// frob:tests crates/grimble-model/src/claim.rs::flow_verdict
#[test]
fn noflow_with_an_operand_that_is_no_node_is_unresolved() {
    let got = claim_findings(FLOWS, "claim k {\n  never nowhere flows to a;\n}\n");
    assert!(
        got.iter().any(|g| g.0 == "CLAIM003" && g.1 == "Unresolved"),
        "{got:?}"
    );
}

// frob:ticket 01M5XNNJQN463MG3PT8NBEC70D
// frob:tests crates/grimble-model/src/check.rs::check_model
#[test]
fn never_claim_parses_and_leaves_the_verdict_to_binding() {
    assert!(claim_findings(FLOWS, "claim k {\n  never a uses net.connect;\n}\n").is_empty());
}

// frob:ticket 01M6QA50DV05MDS2GRDYHEHVFH
// frob:tests crates/grimble-model/src/check.rs::check_model
#[test]
fn never_claim_with_arguments_parses() {
    let text = "claim k {\n  never a uses net.connect(\"h:1\", \"g:2\");\n}\n";
    assert!(claim_findings(FLOWS, text).is_empty());
}

// frob:ticket 01M5XNNJQN463MG3PT8NBEC70D
// frob:tests crates/grimble-model/src/check.rs::check_model
#[test]
fn never_claim_over_an_unknown_node_is_unresolved_reference() {
    let text = format!("{NODES}claim k {{\n  never ghost uses net.connect;\n}}\n");
    let model = ModelFiles::new().with_file("design/model.grmb", text.as_bytes());
    let got: Vec<String> = check_model(&model)
        .into_iter()
        .map(|f| f.rule.to_string())
        .collect();
    assert!(got.iter().any(|r| r == "MDL006"), "{got:?}");
}

// frob:ticket 01M6D5C4JDEMNSMNKBK62N4Y9Y
// frob:tests crates/grimble-model/src/parse.rs::parse_file
#[test]
fn assumed_statement_with_and_without_on_parses_and_resolves() {
    let text = format!(
        "{NODES}claim k {{\n  assumed \"s\" on a because=\"b\" until=2026-10-15 owner=l;\n}}\nclaim w {{\n  assumed \"t\" because=\"b\" until=2026-10-15 owner=l;\n}}\n"
    );
    let model = ModelFiles::new().with_file("design/model.grmb", text.as_bytes());
    let got: Vec<String> = check_model(&model)
        .into_iter()
        .map(|f| f.rule.to_string())
        .collect();
    assert!(
        !got.iter().any(|r| r == "MDL006" || r == "MDL008"),
        "{got:?}"
    );
}

// frob:ticket 01M6D5C4JDEMNSMNKBK62N4Y9Y
// frob:tests crates/grimble-model/src/check.rs::check_model
#[test]
fn assumed_statement_over_an_unknown_node_or_empty_statement_is_reported() {
    let text = format!(
        "{NODES}claim k {{\n  assumed \"s\" on ghost because=\"b\" until=2026-10-15 owner=l;\n}}\nclaim e {{\n  assumed \"\" because=\"b\" until=2026-10-15 owner=l;\n}}\n"
    );
    let model = ModelFiles::new().with_file("design/model.grmb", text.as_bytes());
    let got: Vec<String> = check_model(&model)
        .into_iter()
        .map(|f| f.rule.to_string())
        .collect();
    assert!(got.iter().any(|r| r == "MDL006"), "{got:?}");
    assert!(got.iter().any(|r| r == "MDL008"), "{got:?}");
}

/// Every (rule, message) finding of `claims` after the shared nodes.
fn all_findings(claims: &str) -> Vec<(String, String)> {
    let text = format!("{NODES}{claims}");
    let model = ModelFiles::new().with_file("design/model.grmb", text.as_bytes());
    check_model(&model)
        .into_iter()
        .map(|f| (f.rule.to_string(), f.message))
        .collect()
}

// frob:ticket 01M6D5C4JDEMNSMNKBK62N4Y9Y
// frob:tests crates/grimble-model/src/claim.rs::assumed_statement_verdict
#[test]
fn assumed_statement_without_evidence_is_unresolved_naming_the_owner() {
    let text = "claim k {
  assumed \"s\" on a because=\"b\" until=2026-10-15 owner=logan;
}
";
    let got: Vec<_> = all_findings(text)
        .into_iter()
        .filter(|f| f.0 == "CLAIM003")
        .collect();
    assert_eq!(got.len(), 1, "{got:?}");
    assert_eq!(got[0].1, "attested by logan, no evidence");
}

// frob:ticket 01M6D5C4JDEMNSMNKBK62N4Y9Y
// frob:tests crates/grimble-model/src/claim.rs::assumed_statement_verdict
#[test]
fn assumed_statement_with_evidence_raises_no_claim_finding() {
    let text = "claim k {
  assumed \"s\" because=\"b\" until=2026-10-15 owner=logan;
  verified_by \"docs/t.md\";
}
";
    let got = all_findings(text);
    assert!(!got.iter().any(|f| f.0.starts_with("CLAIM")), "{got:?}");
}

// frob:ticket 01M6D5C4JDEMNSMNKBK62N4Y9Y
// frob:tests crates/grimble-model/src/check.rs::check_model
#[test]
fn assumed_statement_without_until_is_mdl008_naming_it() {
    let got = all_findings(
        "claim k {
  assumed \"s\" because=\"b\" owner=logan;
  verified_by \"docs/t.md\";
}
",
    );
    assert!(
        got.iter()
            .any(|f| f.0 == "MDL008" && f.1.contains("`until=`")),
        "{got:?}"
    );
}

// frob:ticket 01M9X5TD5K7VFWMPW7SMPGPH7X
// frob:tests crates/grimble-model/src/keywords.rs::renamed_message
#[test]
fn attests_is_mdl000_naming_the_statement_form_of_assumed() {
    let got = all_findings(
        "claim k {
  attests \"s\";
  assumed because=\"b\" until=2026-10-15 owner=logan;
}
",
    );
    assert!(
        got.iter()
            .any(|f| f.0 == "MDL000" && f.1.contains("assumed \"STATEMENT\"")),
        "{got:?}"
    );
}

// frob:ticket 01M6D5C4JDEMNSMNKBK62N4Y9Y
// frob:tests crates/grimble-model/src/check.rs::check_model
#[test]
fn extend_may_not_set_a_statement_assumed() {
    let got = all_findings(
        "claim k {
  never a flows to b;
}
extend claim k {
  assumed \"s\" because=\"b\" until=2026-10-15 owner=logan;
}
",
    );
    assert!(
        got.iter()
            .any(|f| f.0 == "MDL008" && f.1.contains("scalar")),
        "{got:?}"
    );
}

// frob:ticket 01MA3FQ1JKD7NAZ1X0RSZS471A
// frob:tests crates/grimble-model/src/check.rs::Checker.quantity
#[test]
fn a_declared_delay_is_a_duration_and_a_size_there_is_unit002() {
    let rules = |src: &str| -> Vec<String> {
        let text = format!("{NODES}{src}");
        let model = ModelFiles::new().with_file("design/model.grmb", text.as_bytes());
        check_model(&model)
            .into_iter()
            .map(|f| f.rule.to_string())
            .filter(|r| r.starts_with("UNIT") || r.starts_with("MDL"))
            .collect()
    };
    let ok = "flow g : a writes b {\n  sends Public;\n  attr delay = 5ms;\n}\n";
    assert!(rules(ok).is_empty(), "{:?}", rules(ok));
    let bad = "flow g : a writes b {\n  sends Public;\n  attr delay = 5KiB;\n}\n";
    assert_eq!(rules(bad), ["UNIT002"]);
}

const HOP_FLOW: &str = "flow hop : a writes b {\n  sends Public;\n  attr delay = 800ms;\n}\nflow bare : b writes c {\n  sends Public;\n}\n";

fn bound_via(chain: &str, limit: &str) -> Vec<(String, String, String)> {
    let claims = format!("claim k {{\n  bound latency s <= {limit};\n}}\n");
    claim_findings(&format!("{HOP_FLOW}{}", scenario(chain)), &claims)
}

// frob:ticket 01M7EXWGBSCZVX1GTJYFJDDGRC
// frob:tests crates/grimble-model/src/bound.rs::scenario_bound
#[test]
fn a_hop_via_a_flow_adds_the_flows_declared_latency_to_the_sum() {
    assert!(bound_via("customer.a -> customer.b via hop -> end ok;", "3s").is_empty());
    let got = bound_via("customer.a via hop -> customer.b -> end ok;", "2s");
    assert_eq!(got.len(), 1, "{got:?}");
    assert_eq!(got[0].0, "CLAIM001");
    assert!(got[0].2.contains("2.3s"), "{}", got[0].2);
}

// frob:ticket 01M7EXWGBSCZVX1GTJYFJDDGRC
// frob:tests crates/grimble-model/src/bound.rs::scenario_bound
#[test]
fn a_flow_with_no_declared_latency_or_an_unknown_flow_leaves_the_bound_undecided() {
    let got = bound_via("customer.a via bare -> end ok;", "2s");
    assert_eq!(got.len(), 1, "{got:?}");
    assert_eq!(got[0].0, "CLAIM003");
    assert!(got[0].2.contains("flow `bare` declares no"), "{}", got[0].2);
    let got = bound_via("customer.a via nope -> end ok;", "2s");
    assert!(
        got.iter()
            .any(|f| f.0 == "CLAIM003" && f.2.contains("`via nope` resolves to no declared flow")),
        "{got:?}"
    );
}

const VIA_FLOWS: &str =
    "flow f1 : a calls b {\n  sends Public;\n}\nflow f2 : b calls c {\n  sends Public;\n}\n";

// frob:ticket 01MA59CRV9S54ATG0RP6FH3J64
// frob:tests crates/grimble-model/src/claim.rs::depends_via_verdict
#[test]
fn depends_only_via_holds_when_every_path_passes_the_mediator() {
    assert!(claim_findings(VIA_FLOWS, "claim k {\n  a depends on c only via b;\n}\n").is_empty());
}

// frob:ticket 01MA59CRV9S54ATG0RP6FH3J64
// frob:tests crates/grimble-model/src/claim.rs::depends_via_verdict
#[test]
fn depends_only_via_is_refuted_by_a_path_around_the_mediator() {
    let flows = format!("{VIA_FLOWS}flow f3 : a calls c {{\n  sends Public;\n}}\n");
    let got = claim_findings(&flows, "claim k {\n  a depends on c only via b;\n}\n");
    assert_eq!(got.len(), 1, "{got:?}");
    assert_eq!(got[0].0, "CLAIM001");
    assert!(got[0].2.contains("f3"), "{}", got[0].2);
}

// frob:ticket 01MA59CRV9S54ATG0RP6FH3J64
// frob:tests crates/grimble-model/src/claim.rs::depends_via_verdict
#[test]
fn depends_only_via_with_no_path_is_vacuous_and_says_never() {
    let got = claim_findings(VIA_FLOWS, "claim k {\n  c depends on a only via b;\n}\n");
    assert_eq!(got.len(), 1, "{got:?}");
    assert_eq!(got[0].0, "CLAIM001");
    assert!(
        got[0].2.contains("write `never c depends on a;`"),
        "{}",
        got[0].2
    );
}

// frob:ticket 01MA5DR08428SVB225X3K8SCFH
const WRITERS: &str = "flow w1 : a writes c {\n  sends Public;\n}\nflow w2 : b writes c {\n  sends Public;\n}\nflow r : a reads b {\n  returns Public;\n}\n";

// frob:tests crates/grimble-model/src/check.rs::count_bound
#[test]
fn two_writer_flows_over_a_bound_of_one_is_claim001() {
    let got = claim_findings(WRITERS, "claim k {\n  bound writers c <= 1;\n}\n");
    assert_eq!(got.len(), 1, "{got:?}");
    assert_eq!(got[0].0, "CLAIM001");
    assert!(got[0].2.contains("is 2 (a, b)"), "{}", got[0].2);
}

// frob:tests crates/grimble-model/src/check.rs::count_bound
#[test]
fn a_reader_is_not_a_writer_and_a_held_bound_is_silent() {
    assert!(claim_findings(WRITERS, "claim k {\n  bound writers b <= 0;\n}\n").is_empty());
    assert!(claim_findings(WRITERS, "claim k {\n  bound writers c <= 2;\n}\n").is_empty());
}

// frob:ticket 01MA3WD0MYGQ7GS70DPXHY6MP9
// frob:tests crates/grimble-model/src/check.rs::count_bound
#[test]
fn fan_out_counts_distinct_nodes() {
    let over = claim_findings(WRITERS, "claim k {\n  bound fan_out a <= 1;\n}\n");
    assert_eq!(over.len(), 1, "{over:?}");
    assert_eq!(over[0].0, "CLAIM001");
    assert!(claim_findings(WRITERS, "claim k {\n  bound fan_out a <= 2;\n}\n").is_empty());
}

// frob:ticket 01MA3WD0MYGQ7GS70DPXHY6MP9
// frob:tests crates/grimble-model/src/check.rs::count_bound
#[test]
fn fan_in_counts_distinct_nodes() {
    let fan_in = claim_findings(WRITERS, "claim k {\n  bound fan_in b <= 0;\n}\n");
    assert_eq!(fan_in.len(), 1, "{fan_in:?}");
}

// frob:tests crates/grimble-model/src/check.rs::count_bound
#[test]
fn a_target_the_metric_cannot_count_is_unresolved_never_ok() {
    let on_flow = claim_findings(WRITERS, "claim k {\n  bound writers w1 <= 1;\n}\n");
    assert!(on_flow.iter().any(|f| f.0 == "CLAIM003"), "{on_flow:?}");
    let on_node = claim_findings(WRITERS, "claim k {\n  bound units_used a <= 1;\n}\n");
    assert!(on_node.iter().any(|f| f.0 == "CLAIM003"), "{on_node:?}");
}

// frob:ticket 01MA5FD2PHKHJ16BG6P2KZ1ZSH
// frob:tests crates/grimble-model/src/parse.rs::parse_file
// frob:tests crates/grimble-model/src/fmt.rs::format_file
#[test]
fn never_uses_except_via_parses_prints_and_checks() {
    let text = "claim k {\n  never a uses net.connect except via \"src/a.rs::f\";\n}\n";
    assert!(claim_findings(FLOWS, text).is_empty());
    let src = format!("{NODES}{text}");
    let parsed = grimble_model::parse::parse_file("design/model.grmb", src.as_bytes());
    let printed = grimble_model::fmt::format_file(&parsed).unwrap();
    assert!(
        printed.contains("never a uses net.connect except via \"src/a.rs::f\";"),
        "{printed}"
    );
}

// frob:ticket 01MBASZ4RBR62CH1JV30BG3Z5F
// frob:tests crates/grimble-model/src/parse.rs::never_relation_ahead
#[test]
fn never_with_a_dotted_subject_parses_every_form_and_round_trips() {
    use grimble_model::fmt::format_file;
    use grimble_model::parse::parse_file;
    let claims = [
        "never a.b flows to c;",
        "never a.b depends on c.d;",
        "never a.b.c flows to d;",
        "never a.b uses net.connect;",
        "never a.b uses net.connect except via c.d;",
    ];
    for c in claims {
        let src = format!("{NODES}claim k {{\n  {c}\n}}\n");
        let parsed = parse_file("design/m.grmb", src.as_bytes());
        let once = format_file(&parsed).expect("formats");
        assert!(
            once.contains(c),
            "{c} must survive formatting, got:\n{once}"
        );
        let twice = format_file(&parse_file("design/m.grmb", once.as_bytes())).expect("formats");
        assert_eq!(once, twice, "{c} must format to a fixed point");
        let model = ModelFiles::new().with_file("design/m.grmb", src.as_bytes());
        let mdl000: Vec<_> = check_model(&model)
            .into_iter()
            .filter(|f| f.rule.to_string() == "MDL000")
            .map(|f| f.message)
            .collect();
        assert!(mdl000.is_empty(), "{c}: {mdl000:?}");
    }
}

// frob:ticket 01MBASZ4RBR62CH1JV30BG3Z5F
// frob:tests crates/grimble-model/src/parse.rs::never_relation_ahead
#[test]
fn never_with_a_dotted_subject_and_a_wrong_verb_still_names_the_valid_one() {
    let text = format!("{NODES}claim k {{\n  never a.b reaches c;\n}}\n");
    let model = ModelFiles::new().with_file("design/m.grmb", text.as_bytes());
    let msgs: Vec<_> = check_model(&model)
        .into_iter()
        .filter(|f| f.rule.to_string() == "MDL000")
        .map(|f| f.message)
        .collect();
    assert!(
        msgs.iter().any(|m| m.contains("here:")
            && m.contains("wants:")
            && m.contains("got:")
            && m.contains("fix:")
            && m.contains("flows to")
            && m.contains("depends on")
            && m.contains("uses")),
        "{msgs:?}"
    );
}
