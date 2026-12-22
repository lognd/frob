//! Parity of the native `VMOD001` and `VMOD002` (`grimble-model` kernel) with their GRL forms under
//! `packs/std/ported`, over the same grmb text, through `frob_check::parity` (GRL v2 slice S13, model family).

// frob:ticket 01MADZH4YNT7ETYXS4AQJMSRND

use frob_check::parity::{Observed, diff, grl_side_observed, observe_lines};
use gob_plan::catalog::{Column, FieldType};
use gob_plan::exec::Scalar;
use gob_plan::exec::relations::{SideData, SideTable};
use grimble_model::{ModelFiles, check_model};

use super::parity::ledger_for;

const GRL_VMOD001: &str = include_str!("../../../../packs/std/ported/VMOD001.grl");
const GRL_VMOD002: &str = include_str!("../../../../packs/std/ported/VMOD002.grl");

/// The model of `body` under a version header and module line.
// frob:ticket 01MADZH4YNT7ETYXS4AQJMSRND
fn source(body: &str) -> String {
    format!("grimble = \"2\";\nmodule m;\n{body}")
}

// frob:ticket 01MADZH4YNT7ETYXS4AQJMSRND
fn text(s: &str) -> Scalar {
    Scalar::Str(s.to_owned())
}

// frob:ticket 01MADZH4YNT7ETYXS4AQJMSRND
fn col(name: &str) -> Column {
    Column {
        name: name.to_owned(),
        ty: FieldType::Str,
    }
}

/// The names the native rule `rule` reports on `body`, as observations (a finding names its entity
/// in backticks as the first quoted word).
// frob:ticket 01MADZH4YNT7ETYXS4AQJMSRND
fn native(rule: &str, body: &str) -> Vec<Observed> {
    let model = ModelFiles::new().with_file("design/model.grmb", source(body).into_bytes());
    let found: Vec<String> = check_model(&model)
        .into_iter()
        .filter(|f| f.rule.to_string() == rule)
        .map(|f| f.message.split('`').nth(1).unwrap_or("").to_owned())
        .collect();
    let refs: Vec<(&str, u32)> = found.iter().map(|n| (n.as_str(), 0)).collect();
    observe_lines(rule, &refs)
}

/// The V-model side tables of `body`, read by the same reader the example runner uses.
// frob:ticket 01MADZH4YNT7ETYXS4AQJMSRND
fn side(body: &str) -> (SideData, Vec<String>, Vec<String>) {
    let rows = grimble_check::example_model::read_example_artifacts(&source(body)).expect("reads");
    let pairs = |keep: &dyn Fn(&str) -> bool| -> Vec<Vec<Scalar>> {
        rows.iter()
            .filter(|r| keep(&r.level))
            .map(|r| vec![text(&r.name), text(&r.level)])
            .collect()
    };
    let designs: Vec<String> = rows
        .iter()
        .filter(|r| !r.level.is_empty())
        .map(|r| r.name.clone())
        .collect();
    let reqs: Vec<String> = rows
        .iter()
        .filter(|r| r.level == "requirements")
        .map(|r| r.name.clone())
        .collect();
    let traces: Vec<Vec<Scalar>> = rows
        .iter()
        .flat_map(|r| r.satisfies.iter().map(|t| vec![text(&r.name), text(t)]))
        .collect();
    let mut side = SideData::new();
    let tables = [
        (
            "model.artifacts",
            vec![col("path"), col("kind")],
            pairs(&|l| !l.is_empty()),
        ),
        (
            "model.requirements",
            vec![col("id"), col("text")],
            pairs(&|l| l == "requirements"),
        ),
        ("model.traces", vec![col("from"), col("to")], traces),
    ];
    for (name, columns, data) in tables {
        side.insert(name, SideTable::new(columns, data))
            .expect("table fits");
    }
    (side, designs, reqs)
}

/// Assert native and GRL agree on `rule` over `body`, and that the native rule fires `fires` times.
// frob:ticket 01MADZH4YNT7ETYXS4AQJMSRND
fn agree(rule: &str, grl: &str, body: &str, fires: usize) {
    let n = native(rule, body);
    let (side, designs, reqs) = side(body);
    let (table, keys) = if rule == "VMOD001" {
        ("model.requirements", reqs)
    } else {
        ("model.artifacts", designs)
    };
    let keys: Vec<&str> = keys.iter().map(String::as_str).collect();
    let g = grl_side_observed(rule, &format!("{rule}.grl"), grl, side, (table, &keys))
        .expect("GRL runs");
    assert_eq!(n.len(), fires, "native {rule} findings: {n:?}");
    diff(&n, &g).assert_agrees(&ledger_for(rule, &[]));
}

const MIXED: &str = "artifact req_a : requirements {\n}\nartifact req_b : requirements {\n}\n\
artifact des_a : system_design {\n  satisfies req_a;\n}\nartifact des_b : component_design {\n}\n\
artifact spec_c : system_spec {\n}\nartifact t_a : system_test {\n}\n";

// frob:tests crates/frob-check/src/parity.rs::grl_side_observed
#[test]
fn vmod001_agrees_on_satisfied_and_orphan_requirements() {
    agree("VMOD001", GRL_VMOD001, MIXED, 1);
}

// frob:tests crates/frob-check/src/parity.rs::grl_side_observed
#[test]
fn vmod001_agrees_when_every_requirement_is_satisfied() {
    let body = "artifact req_a : requirements {\n}\nartifact des_a : system_design {\n  satisfies req_a;\n}\n";
    agree("VMOD001", GRL_VMOD001, body, 0);
}

// frob:tests crates/frob-check/src/parity.rs::grl_side_observed
#[test]
fn vmod002_agrees_on_designs_with_and_without_satisfies() {
    agree("VMOD002", GRL_VMOD002, MIXED, 2);
}

// frob:tests crates/frob-check/src/parity.rs::grl_side_observed
#[test]
fn vmod002_agrees_when_a_satisfies_link_does_not_resolve() {
    let body = "artifact des_a : system_design {\n  satisfies nowhere;\n}\n";
    agree("VMOD002", GRL_VMOD002, body, 1);
}

// frob:tests crates/frob-check/src/parity.rs::grl_side_observed
#[test]
fn vmod_agree_on_an_empty_model() {
    agree("VMOD001", GRL_VMOD001, "", 0);
    agree("VMOD002", GRL_VMOD002, "", 0);
}

// frob:tests crates/gob-plan/src/examples/runner.rs::run_example
#[test]
fn the_ported_vmod_rules_pass_their_own_examples() {
    gob_plan::examples::install_model_reader(grimble_check::example_model::read_example_model);
    gob_plan::examples::install_artifact_reader(
        grimble_check::example_model::read_example_artifacts,
    );
    for (name, src) in [("VMOD001.grl", GRL_VMOD001), ("VMOD002.grl", GRL_VMOD002)] {
        let parsed = gob_plan::grl::parse(gob_text::FileInterner::new().intern(name), src);
        assert!(parsed.is_ok(), "{name}: {:?}", parsed.errors);
        let rule = &parsed.file.rules[0];
        assert!(rule.examples.len() >= 2, "{name}: fire and clean examples");
        for (i, e) in rule.examples.iter().enumerate() {
            let r = gob_plan::examples::run_example(rule, e)
                .unwrap_or_else(|err| panic!("{name} example {i}: {err}"));
            assert!(r.passed, "{name} example {i}: {}", r.diff);
        }
    }
}
