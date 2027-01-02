//! Parity of the native members of a `where` claim with the GRL twin `packs/std/ported/CLAIM001.grl`
//! over the side relation `model.attr_paths` (claim-compaction S8): over random
//! models the pairs the native checker refutes equal the pairs the GRL rule fires on.

// frob:ticket 01MB9EGMQC22NJGYBDDV43T8E7

use frob_check::parity::{diff, grl_side_observed, observe_lines};
use gob_plan::catalog::{Column, FieldType};
use gob_plan::exec::Scalar;
use gob_plan::exec::relations::{SideData, SideTable};
use grimble_model::{ModelFiles, check_model};
use std::fmt::Write as _;

use super::parity::ledger_for;

const GRL: &str = include_str!("../../../../packs/std/ported/CLAIM001.grl");

fn source(body: &str) -> String {
    format!("grimble = \"2\";\nmodule m;\n{body}")
}

/// A pseudo-random step of a linear congruential generator.
// frob:ticket 01MB9EGMQC22NJGYBDDV43T8E7
fn next(state: &mut u64) -> u64 {
    *state = state
        .wrapping_mul(6_364_136_223_846_793_005)
        .wrapping_add(1_442_695_040_888_963_407);
    *state >> 33
}

/// `n` nodes with a layer 0 to 4 each (a few bare nodes with none), and flows of a seeded density.
// frob:ticket 01MB9EGMQC22NJGYBDDV43T8E7
fn random_body(seed: u64, n: usize) -> String {
    let mut state = seed.wrapping_mul(2_862_933_555_777_941_757).wrapping_add(7);
    let mut body = String::new();
    for i in 0..n {
        let layer = next(&mut state) % 6;
        if layer == 5 {
            writeln!(body, "node n{i} {{ kind component; }}").expect("string write");
        } else {
            writeln!(
                body,
                "node n{i} {{ kind component; attr layer = {layer}; }}"
            )
            .expect("string write");
        }
    }
    let mut k = 0;
    for i in 0..n {
        for j in 0..n {
            if i != j && next(&mut state) % 100 < 18 {
                write!(
                    body,
                    "flow f{k} : n{i} writes n{j} {{\n  sends Public;\n}}\n"
                )
                .expect("string write");
                k += 1;
            }
        }
    }
    body
}

/// The ordered pairs whose `where` member the native checker refutes (CLAIM001 on `C[X, Y]`).
// frob:ticket 01MB9EGMQC22NJGYBDDV43T8E7
fn native_pairs(body: &str) -> Vec<String> {
    let claim = "claim c {\n  never A depends on B where attr layer of A <= attr layer of B;\n}\n";
    let files = ModelFiles::new().with_file(
        "design/model.grmb",
        source(&format!("{body}{claim}")).into_bytes(),
    );
    let mut out: Vec<String> = check_model(&files)
        .into_iter()
        .filter(|f| f.rule.to_string() == "CLAIM001")
        .filter_map(|f| {
            let rest = f.message.strip_prefix("`never ")?;
            let (x, rest) = rest.split_once(" depends on ")?;
            let (y, _) = rest.split_once('`')?;
            Some(format!("{x}>{y}"))
        })
        .collect();
    out.sort();
    out.dedup();
    out
}

/// The `model.attr_paths` table the GRL rule reads, built from the example readers, and the key of each row.
// frob:ticket 01MB9EGMQC22NJGYBDDV43T8E7
fn side(body: &str) -> (SideData, Vec<String>) {
    let text = source(body);
    let flows = grimble_check::example_model::read_example_flows(&text).expect("flows");
    let ends: Vec<(&str, &str)> = flows
        .iter()
        .map(|r| (r.from.as_str(), r.to.as_str()))
        .collect();
    let paths = gob_plan::examples::flow_paths(&ends);
    let nodes = grimble_check::example_model::read_example_model(&text).expect("nodes");
    let attrs: Vec<(&str, &str, &str)> = nodes
        .iter()
        .flat_map(|r| {
            r.attrs
                .iter()
                .map(|(k, v)| (r.name.as_str(), k.as_str(), v.as_str()))
        })
        .collect();
    let rows = gob_plan::examples::attr_paths(&paths, &attrs);
    let keys = rows.iter().map(|r| format!("{}>{}", r.1, r.2)).collect();
    let col = |name: &str, ty| Column {
        name: name.to_owned(),
        ty,
    };
    let s = |v: &str| Scalar::Str(v.to_owned());
    let data = rows
        .iter()
        .map(|(k, f, t, x, y)| vec![s(k), s(f), s(t), Scalar::Int(*x), Scalar::Int(*y)])
        .collect();
    let mut side = SideData::new();
    let columns = vec![
        col("key", FieldType::Str),
        col("from", FieldType::Str),
        col("to", FieldType::Str),
        col("from_number", FieldType::Int),
        col("to_number", FieldType::Int),
    ];
    side.insert("model.attr_paths", SideTable::new(columns, data))
        .expect("fits");
    (side, keys)
}

// frob:tests crates/frob-check/src/parity.rs::grl_side_observed
#[test]
fn the_grl_twin_fires_on_the_pairs_the_native_where_members_refute() {
    let mut any = false;
    let mut none = false;
    for seed in 0..16 {
        let n = 3 + (seed % 5) as usize;
        let body = random_body(seed, n);
        let want = native_pairs(&body);
        let (side, keys) = side(&body);
        let keys: Vec<&str> = keys.iter().map(String::as_str).collect();
        let grl = grl_side_observed(
            "CLAIM001",
            "CLAIM001.grl",
            GRL,
            side,
            ("model.attr_paths", &keys),
        )
        .expect("GRL runs");
        let refs: Vec<(&str, u32)> = want.iter().map(|p| (p.as_str(), 0)).collect();
        let native = observe_lines("CLAIM001", &refs);
        any |= !want.is_empty();
        none |= want.is_empty();
        diff(&native, &grl).assert_agrees(&ledger_for("CLAIM001", &[]));
    }
    assert!(any, "no random model had a refuted member");
    assert!(none, "no random model was clean");
}

// frob:tests crates/gob-plan/src/examples/runner.rs::run_example
#[test]
fn the_grl_twin_passes_its_own_examples() {
    gob_plan::examples::install_model_reader(grimble_check::example_model::read_example_model);
    gob_plan::examples::install_flow_reader(grimble_check::example_model::read_example_flows);
    let parsed = gob_plan::grl::parse(gob_text::FileInterner::new().intern("CLAIM001.grl"), GRL);
    assert!(parsed.is_ok(), "{:?}", parsed.errors);
    let rule = &parsed.file.rules[0];
    for (i, e) in rule.examples.iter().enumerate() {
        let r = gob_plan::examples::run_example(rule, e).unwrap_or_else(|err| panic!("{i}: {err}"));
        assert!(r.passed, "example {i}: {}", r.diff);
    }
}
