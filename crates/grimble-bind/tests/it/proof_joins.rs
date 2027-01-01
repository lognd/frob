//! Slice L8 (language-v2.md 11): a requirement that a claim, a flow or a boundary `satisfies` reads
//! that proposition's verdict; an unresolved, refuted or unknown verdict reads as `missing` (VMOD004).

// frob:ticket 01MA5HBXZBJK5ZEJETHGRXQBD6

use std::collections::{BTreeMap, BTreeSet};

use grimble_bind::vmodel_status::{
    EvState, NodeStatus, PropVerdict, VInput, VReport, Verdicts, derive_verdicts, record_verdict,
    report,
};
use grimble_bind::{BindInput, bind};
use grimble_model::ModelFiles;

const SRC: &str = "grimble = \"2\";
module m;
node a : trusted { clearance Secret; }
node b : trusted { clearance Secret; }
flow f : a writes b { sends Public; satisfies req; }
boundary bd endorse f : foreign -> trusted { satisfies req; }
claim c1 { never a flows to b; satisfies req; }
artifact req : requirement_spec { ref \"docs/a.md#req\"; }
";

fn run(src: &str, verdicts: &Verdicts) -> VReport {
    let dir = tempfile::tempdir().expect("tempdir");
    let walked = gob_walk::walk(dir.path(), &gob_walk::WalkConfig::default()).expect("walk");
    let model = ModelFiles::new().with_file("model.grmb", src.as_bytes().to_vec());
    let b = bind(&BindInput {
        root: dir.path(),
        entries: &walked.files,
        model: &model,
        modeled: &[],
        strict: false,
        rename_min_tokens: 12,
        ledger_dir: "tickets",
    });
    let walk: BTreeSet<String> = walked.files.iter().map(|e| e.path.clone()).collect();
    let read = |_: &str| None;
    report(&VInput {
        model: &model,
        binding: &b,
        walk: &walk,
        read: &read,
        default_status: NodeStatus::Accepted,
        task_id_pattern: None,
        narrow_via_children: false,
        runners: None,
        verdicts,
    })
}

fn state_of(r: &VReport, id: &str) -> EvState {
    r.nodes.iter().find(|n| n.id == id).expect("node").state
}

fn all_hold() -> Verdicts {
    let mut v = BTreeMap::new();
    for a in ["claim/c1", "flow/f", "boundary/bd"] {
        record_verdict(&mut v, a, PropVerdict::Holds);
    }
    v
}

#[test]
fn a_requirement_reads_the_verdicts_of_what_satisfies_it() {
    let r = run(SRC, &all_hold());
    for id in ["proof/claim/c1", "proof/flow/f", "proof/boundary/bd"] {
        assert_eq!(state_of(&r, id), EvState::Bound, "{id}");
    }
    let req = r.nodes.iter().find(|n| n.id == "req").expect("req");
    assert_eq!(req.children.len(), 3);
    assert!(
        !r.findings
            .iter()
            .any(|f| f.rule == "VMOD004" && f.node == "req")
            || req.state < EvState::Bound
    );
}

#[test]
fn an_unresolved_claim_makes_the_requirement_vmod004() {
    let mut v = all_hold();
    record_verdict(
        &mut v,
        "claim/c1",
        PropVerdict::Unresolved("an edge cannot be placed".to_owned()),
    );
    let r = run(SRC, &v);
    assert_eq!(state_of(&r, "proof/claim/c1"), EvState::Missing);
    assert_eq!(state_of(&r, "req"), EvState::Missing);
    let f = r
        .findings
        .iter()
        .find(|f| f.rule == "VMOD004" && f.node == "req")
        .expect("VMOD004");
    assert!(f.message.contains("claim c1 unresolved"), "{}", f.message);
}

#[test]
fn a_refuted_flow_is_missing_too() {
    let mut v = all_hold();
    record_verdict(&mut v, "flow/f", PropVerdict::Refuted("w".to_owned()));
    let r = run(SRC, &v);
    assert_eq!(state_of(&r, "proof/flow/f"), EvState::Missing);
    assert!(
        r.findings
            .iter()
            .any(|f| f.rule == "VMOD004" && f.node == "req")
    );
}

#[test]
fn a_proposition_with_no_verdict_never_holds() {
    let r = run(SRC, &BTreeMap::new());
    for id in ["proof/claim/c1", "proof/flow/f", "proof/boundary/bd"] {
        assert_eq!(state_of(&r, id), EvState::Missing, "{id}");
    }
    assert!(
        r.findings
            .iter()
            .any(|f| f.rule == "VMOD004" && f.node == "req")
    );
}

#[test]
fn a_proposition_that_satisfies_nothing_adds_no_node() {
    let src = SRC.replace(" satisfies req;", "");
    let r = run(&src, &all_hold());
    assert!(!r.nodes.iter().any(|n| n.id.starts_with("proof/")));
}

#[test]
fn joining_verdicts_keeps_the_worst() {
    let mut v = BTreeMap::new();
    record_verdict(&mut v, "claim/x", PropVerdict::Holds);
    record_verdict(&mut v, "claim/x", PropVerdict::Unresolved("u".to_owned()));
    record_verdict(&mut v, "claim/x", PropVerdict::Holds);
    assert_eq!(v["claim/x"], PropVerdict::Unresolved("u".to_owned()));
    record_verdict(&mut v, "claim/x", PropVerdict::Refuted("r".to_owned()));
    assert_eq!(v["claim/x"], PropVerdict::Refuted("r".to_owned()));
}

/// Run bind and the model checker as `vmodel_report` does, deriving the verdicts from them.
fn derived(src: &str) -> (VReport, Verdicts) {
    let dir = tempfile::tempdir().expect("tempdir");
    let walked = gob_walk::walk(dir.path(), &gob_walk::WalkConfig::default()).expect("walk");
    let model = ModelFiles::new().with_file("model.grmb", src.as_bytes().to_vec());
    let b = bind(&BindInput {
        root: dir.path(),
        entries: &walked.files,
        model: &model,
        modeled: &[],
        strict: false,
        rename_min_tokens: 12,
        ledger_dir: "tickets",
    });
    let (_, facts) = grimble_model::check_model_facts(&model);
    let verdicts = derive_verdicts(&facts, &b);
    let walk: BTreeSet<String> = walked.files.iter().map(|e| e.path.clone()).collect();
    let read = |_: &str| None;
    let r = report(&VInput {
        model: &model,
        binding: &b,
        walk: &walk,
        read: &read,
        default_status: NodeStatus::Accepted,
        task_id_pattern: None,
        narrow_via_children: false,
        runners: None,
        verdicts: &verdicts,
    });
    (r, verdicts)
}

const REAL: &str = "grimble = \"2\";
module m;
node a : trusted { clearance Secret; }
node b : trusted { clearance Secret; }
node c : trusted { clearance Secret; }
flow f : a writes b { sends Public; }
claim ok { never a flows to c; satisfies req; }
artifact req : requirement_spec { ref \"docs/a.md#req\"; }
";

#[test]
fn a_clean_claim_reads_bound_from_the_real_checks() {
    let (r, v) = derived(REAL);
    assert_eq!(v.get("claim/ok"), Some(&PropVerdict::Holds));
    assert_eq!(state_of(&r, "proof/claim/ok"), EvState::Bound);
    assert!(
        !r.findings
            .iter()
            .any(|f| f.rule == "VMOD004" && f.node == "req" && f.message.contains("claim ok"))
    );
}

#[test]
fn a_refuted_claim_reads_missing_and_fires_vmod004() {
    let src = REAL.replace("never a flows to c", "never a flows to b");
    let (r, v) = derived(&src);
    assert!(
        matches!(v.get("claim/ok"), Some(PropVerdict::Refuted(_))),
        "{v:?}"
    );
    assert_eq!(state_of(&r, "proof/claim/ok"), EvState::Missing);
    let f = r
        .findings
        .iter()
        .find(|f| f.rule == "VMOD004" && f.node == "req")
        .expect("VMOD004");
    assert!(f.message.contains("claim ok refuted"), "{}", f.message);
}

// frob:ticket 01MA3WD0MYGQ7GS70DPXHY6MP9
#[test]
fn a_claim_no_check_reached_reads_unresolved() {
    // `never ... uses` is judged by CLAIM004 on code; with no code the model checker alone never holds it
    let src = REAL.replace("never a flows to c", "never a uses net");
    let (r, v) = derived(&src);
    assert_ne!(v.get("claim/ok"), Some(&PropVerdict::Holds), "{v:?}");
    assert_eq!(state_of(&r, "proof/claim/ok"), EvState::Missing);
}

// frob:ticket 01MA3WD0MYGQ7GS70DPXHY6MP9
#[test]
fn a_claim_no_check_names_has_no_verdict_and_a_missing_proof() {
    let (r2, v2) = derived(
        "grimble = \"2\";\nmodule m;\nnode a : trusted { clearance Secret; }\nclaim other { never a flows to a; }\nclaim lone { satisfies req; }\nartifact req : requirement_spec { ref \"docs/a.md#req\"; }\n",
    );
    assert!(!v2.contains_key("claim/lone"), "{v2:?}");
    assert_eq!(state_of(&r2, "proof/claim/lone"), EvState::Missing);
    assert_eq!(
        r2.nodes
            .iter()
            .find(|n| n.id == "proof/claim/lone")
            .map(|n| n.state),
        Some(EvState::Missing)
    );
}

#[test]
fn a_boundary_reads_the_verdict_of_its_flow() {
    let src = "grimble = \"2\";
module m;
node a : foreign { clearance Public; }
node b : trusted { clearance Public; }
flow f : a writes b { sends Public; }
boundary bd endorse f : foreign -> trusted { satisfies req; }
artifact req : requirement_spec { ref \"docs/a.md#req\"; }
";
    let (_, v) = derived(src);
    assert_eq!(v.get("flow/f"), v.get("boundary/bd"), "{v:?}");
    let (_, v2) = derived(&src.replace(
        "boundary bd endorse f : foreign -> trusted",
        "boundary bd endorse f : foreign -> authenticated",
    ));
    assert!(v2.contains_key("boundary/bd"));
}
