//! Kernel flow findings: label closure, endorsement and rate (FLOW001-003).

// frob:ticket 01M4FGYG9TXDAMZ2VS2ZHGJKX1

use grimble_model::{ModelFiles, check_model};

/// The (rule, message) of every FLOW finding of `body` wrapped in a module header.
fn flow_findings(body: &str) -> Vec<(String, String)> {
    let text = format!("grimble = \"2\";\nmodule m;\n{body}");
    let model = ModelFiles::new().with_file("design/model.grmb", text.as_bytes());
    check_model(&model)
        .into_iter()
        .filter(|f| f.rule.to_string().starts_with("FLOW"))
        .map(|f| (f.rule.to_string(), f.message))
        .collect()
}

// frob:tests crates/grimble-model/src/kernel.rs::kernel_findings
#[test]
fn secret_flow_into_public_node_is_a_label_closure_finding() {
    let got = flow_findings(
        "node a : trusted {\n}\nnode b : trusted {\n  clearance Public;\n}\n\
         flow f2 : a writes b {\n  sends Secret;\n  rate 1[req/s];\n}\n",
    );
    assert!(
        got.iter().any(|(r, m)| r == "FLOW001" && m.contains("f2")),
        "{got:?}"
    );
}

// frob:tests crates/grimble-model/src/kernel.rs::kernel_findings
#[test]
fn foreign_to_trusted_without_boundary_or_rate_is_flagged() {
    let got = flow_findings(
        "node a : foreign {\n}\nnode b : trusted {\n}\nflow f1 : a writes b {\n  sends Public;\n}\n",
    );
    assert!(
        got.iter().any(|(r, m)| r == "FLOW002" && m.contains("f1")),
        "{got:?}"
    );
    assert!(
        got.iter().any(|(r, m)| r == "FLOW003" && m.contains("f1")),
        "{got:?}"
    );
}

// frob:tests crates/grimble-model/src/kernel.rs::kernel_findings
#[test]
fn boundary_and_rate_clear_the_findings() {
    let got = flow_findings(
        "node a : foreign {\n}\nnode b : trusted {\n  clearance Public;\n}\n\
         flow f1 : a writes b {\n  sends Public;\n  rate 10[req/s];\n}\n\
         /// checked\n\
         boundary b1 endorse f1 : foreign -> trusted;\n",
    );
    assert!(got.is_empty(), "{got:?}");
}

/// The messages of every `rule` finding of `body` wrapped in a module header.
fn rule_messages(rule: &str, body: &str) -> Vec<String> {
    let text = format!("grimble = \"2\";\nmodule m;\n{body}");
    let model = ModelFiles::new().with_file("design/model.grmb", text.as_bytes());
    check_model(&model)
        .into_iter()
        .filter(|f| f.rule.to_string() == rule)
        .map(|f| f.message)
        .collect()
}

// frob:ticket 01M9X5TCH4K3TSZ6JBEQM41GKK
// frob:tests crates/grimble-model/src/check.rs::required
#[test]
fn a_node_without_clearance_is_an_mdl008_error() {
    let got = rule_messages("MDL008", "node a : trusted {\n  kind component;\n}\n");
    assert!(
        got.iter()
            .any(|m| m.contains("missing required field `clearance`")),
        "{got:?}"
    );
}

// frob:ticket 01M9X5TCH4K3TSZ6JBEQM41GKK
// frob:tests crates/grimble-model/src/check.rs::required
#[test]
fn a_node_with_clearance_is_not_an_mdl008_error() {
    let got = rule_messages("MDL008", "node a : trusted {\n  clearance Internal;\n}\n");
    assert!(got.is_empty(), "{got:?}");
}

// frob:ticket 01M9X5TCH4K3TSZ6JBEQM41GKK
// frob:tests crates/grimble-model/src/kernel.rs::node_levels
#[test]
fn a_flow_into_a_node_without_clearance_fails_closed_as_flow001() {
    let got = flow_findings(
        "node a : trusted {\n  clearance Secret;\n}\nnode b : trusted {\n}\n\
         flow f3 : a writes b {\n  sends Internal;\n}\n",
    );
    assert!(
        got.iter().any(|(r, m)| r == "FLOW001" && m.contains("f3")),
        "{got:?}"
    );
}

/// The (rule, message) of every VMOD finding of `body` wrapped in a module header.
fn vmod_findings(body: &str) -> Vec<(String, String)> {
    let text = format!("grimble = \"2\";\nmodule m;\n{body}");
    let model = ModelFiles::new().with_file("design/model.grmb", text.as_bytes());
    check_model(&model)
        .into_iter()
        .filter(|f| f.rule.to_string().starts_with("VMOD"))
        .map(|f| (f.rule.to_string(), f.message))
        .collect()
}

const REQ: &str = "artifact req_a : requirements {\n}\n";

// frob:tests crates/grimble-model/src/kernel.rs::vmodel_findings
#[test]
fn a_requirement_no_design_satisfies_is_one_orphan_finding() {
    let got = vmod_findings(REQ);
    assert_eq!(got.len(), 1, "{got:?}");
    assert_eq!(got[0].0, "VMOD001");
    assert!(got[0].1.contains("req_a"), "{got:?}");
}

// frob:tests crates/grimble-model/src/kernel.rs::vmodel_findings
#[test]
fn a_design_satisfying_the_requirement_closes_both_rules() {
    let body = format!("{REQ}artifact des_a : component_design {{\n  satisfies req_a;\n}}\n");
    let got = vmod_findings(&body);
    assert!(got.is_empty(), "{got:?}");
}

// frob:tests crates/grimble-model/src/kernel.rs::vmodel_findings
#[test]
fn a_design_with_no_satisfies_is_an_unjustified_design() {
    let got = vmod_findings("artifact des_a : system_design {\n}\n");
    assert_eq!(got.len(), 1, "{got:?}");
    assert_eq!(got[0].0, "VMOD002");
    assert!(got[0].1.contains("des_a"), "{got:?}");
}

// frob:ticket 01M9PFVXNJ0M0NAZ8NGK6BB3EP
// frob:tests crates/grimble-model/src/kernel.rs::vmodel_findings
#[test]
fn a_system_spec_with_no_satisfies_is_an_unjustified_design() {
    let got = vmod_findings("artifact spec_a : system_spec {\n}\n");
    assert_eq!(got.len(), 1, "{got:?}");
    assert_eq!(got[0].0, "VMOD002");
    assert!(got[0].1.contains("spec_a"), "{got:?}");
}

// frob:ticket 01M9PFVXNJ0M0NAZ8NGK6BB3EP
// frob:tests crates/grimble-model/src/kernel.rs::vmodel_findings
#[test]
fn a_system_spec_satisfying_a_requirement_is_not_flagged() {
    let body = format!("{REQ}artifact spec_a : system_spec {{\n  satisfies req_a;\n}}\n");
    let got = vmod_findings(&body);
    assert!(got.is_empty(), "{got:?}");
}

// frob:ticket 01MA5F92GVH1B44K3XGR1RXK5R
// frob:tests crates/grimble-model/src/kernel.rs::direction_findings
#[test]
fn a_boundary_for_one_direction_leaves_the_other_direction_open() {
    let nodes =
        "node a : trusted {\n  clearance Public;\n}\nnode b : trusted {\n  clearance Public;\n}\n";
    let flow = "flow f : a calls b {\n  sends Secret;\n  returns Secret;\n}\n";
    let count = |g: &[(String, String)], word: &str| {
        g.iter()
            .filter(|(r, m)| r == "FLOW001" && m.contains(word))
            .count()
    };
    let bare = flow_findings(&format!("{nodes}{flow}"));
    assert_eq!(
        (count(&bare, " sends "), count(&bare, " returns ")),
        (1, 1),
        "{bare:?}"
    );
    // A declassify for `sends` clears the sent label and leaves the returned one open.
    let one = flow_findings(&format!(
        "{nodes}{flow}/// redacted\nboundary b1 declassify f for sends : Secret -> Public;\n"
    ));
    assert_eq!(
        (count(&one, " sends "), count(&one, " returns ")),
        (0, 1),
        "{one:?}"
    );
    // Written for both directions, both are clear; written with no part it covers both too.
    let both = flow_findings(&format!(
        "{nodes}{flow}/// r\nboundary b1 declassify f for sends : Secret -> Public;\n\
         /// r\nboundary b2 declassify f for returns : Secret -> Public;\n"
    ));
    assert!(both.is_empty(), "{both:?}");
    let any = flow_findings(&format!(
        "{nodes}{flow}/// r\nboundary b1 declassify f : Secret -> Public;\n"
    ));
    assert!(any.is_empty(), "{any:?}");
}

// frob:ticket 01MA5F92GVH1B44K3XGR1RXK5R
// frob:tests crates/grimble-model/src/check.rs::boundary_pair
#[test]
fn a_boundary_part_must_name_a_direction_the_flow_carries() {
    let nodes = "node a : foreign {\n}\nnode b : trusted {\n}\n";
    let flow = "flow f : a writes b {\n  sends Public;\n}\n";
    let got = rule_messages(
        "MDL009",
        &format!("{nodes}{flow}/// x\nboundary b1 endorse f for returns : foreign -> trusted;\n"),
    );
    assert!(
        got.iter()
            .any(|m| m.contains("part-not-on-flow") && m.contains("returns")),
        "{got:?}"
    );
    let ok = rule_messages(
        "MDL009",
        &format!("{nodes}{flow}/// x\nboundary b1 endorse f for sends : foreign -> trusted;\n"),
    );
    assert!(ok.is_empty(), "{ok:?}");
    let nb = rule_messages(
        "MDL000",
        &format!("{nodes}{flow}/// x\nboundary b1 endorse f for sends : foreign -> trusted;\n"),
    );
    assert!(nb.iter().all(|m| !m.contains("for sends")), "{nb:?}");
}

// frob:ticket 01MA5F92GVH1B44K3XGR1RXK5R
// frob:tests crates/grimble-model/src/check.rs::boundary_pair
#[test]
fn two_boundaries_with_one_pair_but_different_parts_do_not_repeat() {
    let body = "node a : trusted {\n}\nnode b : trusted {\n}\n\
        flow f : a calls b {\n  sends Public;\n  returns Public;\n}\n\
        /// x\nboundary b1 endorse f for sends : foreign -> trusted;\n\
        /// y\nboundary b2 endorse f for returns : foreign -> trusted;\n";
    assert!(rule_messages("MDL001", body).is_empty());
    let dup = format!("{body}/// z\nboundary b3 endorse f for sends : foreign -> trusted;\n");
    let got = rule_messages("MDL001", &dup);
    assert!(got.iter().any(|m| m.contains("for sends")), "{got:?}");
}
