//! Rest and erasure (language-v2.md slice L15): the rest closure, FLOW013 `flow-rest-unanswered`
//! with the reasons `no-erasure`, `no-delete` and `external-unacknowledged`, and a `declassify`
//! boundary that removes a node from the closure.

// frob:ticket 01MA7EE2T7SXFP40FYB4CKTWQG

use grimble_bind::{BindInput, Binding};
use grimble_model::ModelFiles;

/// Bind a repository whose only model file is `design/m.grmb`.
fn bind(model_text: &str) -> Binding {
    let dir = tempfile::tempdir().unwrap();
    for (rel, text) in [
        ("design/m.grmb", model_text),
        ("a/lib.rs", "pub fn a() {}\n"),
    ] {
        let p = dir.path().join(rel);
        std::fs::create_dir_all(p.parent().unwrap()).unwrap();
        std::fs::write(&p, text).unwrap();
    }
    let model = ModelFiles::new().with_file("design/m.grmb", model_text.as_bytes().to_vec());
    let walked = gob_walk::walk(dir.path(), &gob_walk::WalkConfig::default()).unwrap();
    grimble_bind::bind(&BindInput {
        root: dir.path(),
        entries: &walked.files,
        model: &model,
        modeled: &[],
        strict: false,
        rename_min_tokens: 12,
        ledger_dir: "tickets",
    })
}

fn flow013(b: &Binding) -> Vec<&grimble_bind::BindFinding> {
    b.findings.iter().filter(|f| f.rule == "FLOW013").collect()
}

const SCENARIO: &str = "system s {\n  actor u : human;\n  goal u { attr dimension = action; close; }\n  step u.go;\n  scenario sc satisfies u.close {\n    erases Pii everywhere within 30 d;\n    u.go -> end ok;\n  }\n}\n";

/// A model with node `a`, the nodes in `nodes`, and the declarations in `extra`.
fn model(nodes: &str, extra: &str) -> String {
    format!(
        "grimble = \"2\";\nmodule m;\nnode a : trusted {{ kind component; owns \"a/**\"; }}\nnode d : trusted {{ owns \"design/**\"; }}\n{nodes}\n{extra}\n"
    )
}

const DB: &str = "node db : trusted { kind store; clearance Pii; }";

// frob:tests crates/grimble-bind/src/rest.rs::no_erasure
#[test]
fn pii_resting_with_no_erases_is_no_erasure() {
    let b = bind(&model(DB, "flow f : a writes db { sends Pii; }"));
    let f = flow013(&b);
    assert_eq!(f.len(), 1, "{f:?}");
    assert!(f[0].message.starts_with("no-erasure"), "{}", f[0].message);
    assert!(f[0].message.contains("grimble explain rest Pii"));
}

// frob:tests crates/grimble-bind/src/rest.rs::evaluate
#[test]
fn no_erasure_is_one_finding_per_model() {
    let nodes = format!("{DB}\nnode q : trusted {{ kind queue; clearance Pii; }}");
    let extra = "flow f : a writes db { sends Pii; }\nflow g : a writes q { sends Pii; }";
    let b = bind(&model(&nodes, extra));
    assert_eq!(flow013(&b).len(), 1, "{:?}", flow013(&b));
}

// frob:tests crates/grimble-bind/src/rest.rs::unanswered
#[test]
fn an_erasing_scenario_makes_each_resting_node_no_delete() {
    let nodes = format!("{DB}\nnode q : trusted {{ kind queue; clearance Pii; }}");
    let extra = format!(
        "flow f : a writes db {{ sends Pii; }}\nflow g : a writes q {{ sends Pii; }}\n{SCENARIO}"
    );
    let b = bind(&model(&nodes, &extra));
    let f = flow013(&b);
    assert_eq!(f.len(), 2, "{f:?}");
    assert!(
        f.iter().all(|x| x.message.starts_with("no-delete")),
        "{f:?}"
    );
}

// frob:tests crates/grimble-bind/src/rest.rs::RestRow.reason
#[test]
fn an_external_node_is_external_unacknowledged() {
    let nodes = "node vendor : foreign { kind external; clearance Pii; }";
    let extra = format!("flow f : a calls vendor {{ sends Pii; }}\n{SCENARIO}");
    let b = bind(&model(nodes, &extra));
    let f = flow013(&b);
    assert_eq!(f.len(), 1, "{f:?}");
    assert!(
        f[0].message.starts_with("external-unacknowledged"),
        "{}",
        f[0].message
    );
}

// frob:tests crates/grimble-bind/src/rest.rs::arriving
#[test]
fn a_declassify_boundary_removes_the_node_from_the_closure() {
    let extra = format!(
        "flow f : a writes db {{ sends Pii; }}\nboundary b declassify f : Pii -> Public;\n{SCENARIO}"
    );
    let b = bind(&model(DB, &extra));
    assert!(flow013(&b).is_empty(), "{:?}", flow013(&b));
}

// frob:ticket 01MA5F92GVH1B44K3XGR1RXK5R
// frob:tests crates/grimble-bind/src/rest.rs::arriving
#[test]
fn a_declassify_for_the_sent_direction_lowers_it() {
    let flow = "flow f : a writes db { sends Pii; }\n";
    let sends = format!("{flow}boundary b declassify f for sends : Pii -> Public;\n{SCENARIO}");
    let b = bind(&model(DB, &sends));
    assert!(flow013(&b).is_empty(), "{:?}", flow013(&b));
}

// frob:ticket 01MA5F92GVH1B44K3XGR1RXK5R
// frob:tests crates/grimble-bind/src/rest.rs::arriving
#[test]
fn a_declassify_for_the_other_direction_does_not_lower_it() {
    let flow = "flow f : a writes db { sends Pii; }\n";
    // The same boundary written for the direction the flow does not send does not lower it.
    let returns = format!("{flow}boundary b declassify f for returns : Pii -> Public;\n{SCENARIO}");
    let b = bind(&model(DB, &returns));
    assert!(
        !flow013(&b).is_empty(),
        "the `returns` boundary must not lower a sent label"
    );
}

// frob:tests crates/grimble-bind/src/rest.rs::closure
#[test]
fn a_node_that_keeps_nothing_is_not_a_resting_place() {
    let nodes = "node c : trusted { kind component; owns \"a/**\"; clearance Pii; }";
    let b = bind(&model(nodes, "flow f : a calls c { sends Pii; }"));
    assert!(flow013(&b).is_empty(), "{:?}", flow013(&b));
}

// frob:tests crates/grimble-bind/src/rest.rs::arrivals
#[test]
fn a_returns_direction_rests_at_the_subject() {
    let nodes = "node s : trusted { kind store; clearance Pii; }";
    let b = bind(&model(nodes, "flow f : s reads a { returns Pii; }"));
    let f = flow013(&b);
    assert_eq!(f.len(), 1, "{f:?}");
    assert!(
        f[0].message.contains("rests in s (store)"),
        "{}",
        f[0].message
    );
}

// frob:tests crates/grimble-bind/src/rest.rs::owed
#[test]
fn a_label_other_than_pii_is_not_owed_without_erases() {
    let nodes = "node db : trusted { kind store; clearance Secret; }";
    let b = bind(&model(nodes, "flow f : a writes db { sends Secret; }"));
    assert!(flow013(&b).is_empty(), "{:?}", flow013(&b));
}

// frob:tests crates/grimble-bind/src/rest.rs::erasers
#[test]
fn erases_of_another_label_owes_it() {
    let nodes = "node db : trusted { kind store; clearance Secret; }";
    let scenario = SCENARIO.replace("Pii", "Secret");
    let extra = format!("flow f : a writes db {{ sends Secret; }}\n{scenario}");
    let b = bind(&model(nodes, &extra));
    let f = flow013(&b);
    assert_eq!(f.len(), 1, "{f:?}");
    assert!(f[0].message.starts_with("no-delete"), "{}", f[0].message);
}

// frob:tests crates/grimble-bind/src/rest.rs::open_end
#[test]
fn an_owed_label_to_an_unresolved_end_is_a_required_unresolved() {
    let b = bind(&model("", "flow f : a writes nowhere { sends Pii; }"));
    let f = flow013(&b);
    assert_eq!(f.len(), 1, "{f:?}");
    assert!(f[0].required, "{f:?}");
}

// frob:tests crates/grimble-bind/src/rest.rs::RestRow.line
#[test]
fn the_closure_row_names_the_node_the_flow_and_the_reason() {
    let b = bind(&model(DB, "flow f : a writes db { sends Pii; }"));
    assert_eq!(b.rest.len(), 1);
    assert_eq!(
        b.rest[0].line(),
        "Pii rests in db (store) via a writes db; answer: none (no-erasure)"
    );
}

// frob:tests crates/grimble-bind/src/rest.rs::flow013_inapplicable
#[test]
fn flow013_is_not_applicable_when_nothing_carries_pii() {
    let b = bind(&model(DB, "flow f : a writes db { sends Internal; }"));
    assert!(b.not_applicable.contains_key("FLOW013"));
}

const HOLD: &str = "exempt FLOW013 owner=legal because=\"litigation hold 2026-114\";";

fn store_with(clauses: &str) -> String {
    format!("node db : trusted {{ kind store; clearance Pii; {clauses} }}")
}

// frob:tests crates/grimble-bind/src/rest.rs::closure
#[test]
fn a_legal_hold_on_the_node_answers_held() {
    let extra = format!("flow f : a writes db {{ sends Pii; }}\n{SCENARIO}");
    let b = bind(&model(&store_with(HOLD), &extra));
    assert!(flow013(&b).is_empty(), "{:?}", flow013(&b));
    assert_eq!(b.rest[0].reason(), "held");
    assert!(
        b.rest[0].line().contains("owner legal"),
        "{}",
        b.rest[0].line()
    );
}

// frob:tests crates/grimble-bind/src/rest.rs::closure
#[test]
fn a_top_level_legal_hold_on_the_node_answers_held() {
    let extra = format!(
        "flow f : a writes db {{ sends Pii; }}\nexempt FLOW013 on db owner=legal because=\"hold\";\n{SCENARIO}"
    );
    let b = bind(&model(DB, &extra));
    assert!(flow013(&b).is_empty(), "{:?}", flow013(&b));
    assert_eq!(b.rest[0].reason(), "held");
}

// frob:tests crates/grimble-bind/src/rest.rs::evaluate
#[test]
fn a_hold_on_the_only_resting_node_leaves_no_no_erasure() {
    let b = bind(&model(
        &store_with(HOLD),
        "flow f : a writes db { sends Pii; }",
    ));
    assert!(flow013(&b).is_empty(), "{:?}", flow013(&b));
}

// frob:tests crates/grimble-bind/src/rest.rs::closure
#[test]
fn a_hold_on_one_node_does_not_answer_another() {
    let nodes = format!(
        "{}\nnode q : trusted {{ kind queue; clearance Pii; }}",
        store_with(HOLD)
    );
    let extra = format!(
        "flow f : a writes db {{ sends Pii; }}\nflow g : a writes q {{ sends Pii; }}\n{SCENARIO}"
    );
    let f = bind(&model(&nodes, &extra));
    let f = flow013(&f);
    assert_eq!(f.len(), 1, "{f:?}");
    assert!(f[0].message.contains("rests in `q`"), "{}", f[0].message);
}

// frob:tests crates/grimble-bind/src/rest.rs::expiry
#[test]
fn a_retention_within_the_window_is_an_unverified_expiry_not_a_pass() {
    let extra = format!("flow f : a writes db {{ sends Pii; }}\n{SCENARIO}");
    let b = bind(&model(&store_with("offers retention = 7 d;"), &extra));
    let f = flow013(&b);
    assert_eq!(f.len(), 1, "{f:?}");
    assert!(f[0].required, "{f:?}");
    assert!(f[0].message.contains("GUAR003"), "{}", f[0].message);
    assert!(b.rest[0].line().contains("open ("), "{}", b.rest[0].line());
}

// frob:tests crates/grimble-bind/src/rest.rs::expiry
#[test]
fn a_backup_that_outlives_the_window_is_backup_outlives() {
    let extra = format!("flow f : a writes db {{ sends Pii; }}\n{SCENARIO}");
    let nodes = store_with("offers retention = 7 d; offers retention(backup) = 90 d;");
    let b = bind(&model(&nodes, &extra));
    let f = flow013(&b);
    assert_eq!(f.len(), 1, "{f:?}");
    assert!(
        f[0].message.starts_with("backup-outlives"),
        "{}",
        f[0].message
    );
}

// frob:tests crates/grimble-bind/src/rest.rs::expiry
#[test]
fn a_queue_that_keeps_past_the_window_is_queue_replays() {
    let nodes = "node q : trusted { kind queue; clearance Pii; offers retention = 90 d; }";
    let extra = format!("flow f : a writes q {{ sends Pii; }}\n{SCENARIO}");
    let b = bind(&model(nodes, &extra));
    let f = flow013(&b);
    assert_eq!(f.len(), 1, "{f:?}");
    assert!(
        f[0].message.starts_with("queue-replays"),
        "{}",
        f[0].message
    );
}

// frob:tests crates/grimble-bind/src/rest.rs::expiry
#[test]
fn a_store_that_keeps_past_the_window_stays_no_delete() {
    let extra = format!("flow f : a writes db {{ sends Pii; }}\n{SCENARIO}");
    let b = bind(&model(&store_with("offers retention = 90 d;"), &extra));
    let f = flow013(&b);
    assert_eq!(f.len(), 1, "{f:?}");
    assert!(f[0].message.starts_with("no-delete"), "{}", f[0].message);
    assert!(f[0].message.contains("longer than"), "{}", f[0].message);
}

// frob:tests crates/grimble-bind/src/rest.rs::expiry
#[test]
fn a_retention_in_another_dimension_is_a_required_unresolved() {
    let extra = format!("flow f : a writes db {{ sends Pii; }}\n{SCENARIO}");
    let b = bind(&model(&store_with("offers retention = 7 MB;"), &extra));
    let f = flow013(&b);
    assert_eq!(f.len(), 1, "{f:?}");
    assert!(f[0].required, "{f:?}");
}

// frob:tests crates/grimble-bind/src/rest.rs::sinks
#[test]
fn a_node_with_a_write_grant_and_no_modelled_sink_is_unmodelled_sink() {
    let nodes = "node w : trusted { kind component; owns \"a/**\"; may fs.write; }";
    let extra = format!("flow f : a calls w {{ sends Pii; }}\n{SCENARIO}");
    let b = bind(&model(nodes, &extra));
    let f = flow013(&b);
    assert_eq!(f.len(), 1, "{f:?}");
    assert!(
        f[0].message.starts_with("unmodelled-sink"),
        "{}",
        f[0].message
    );
}

// frob:tests crates/grimble-bind/src/rest.rs::sinks
#[test]
fn a_node_with_only_a_read_grant_keeps_nothing() {
    let nodes = "node w : trusted { kind component; owns \"a/**\"; may fs.read; }";
    let extra = format!("flow f : a calls w {{ sends Pii; }}\n{SCENARIO}");
    let b = bind(&model(nodes, &extra));
    assert!(flow013(&b).is_empty(), "{:?}", flow013(&b));
}
