//! Outage claims, the open half of slice L12: error facts read from Rust code decide a variant set
//! (`error_facts::of_waypoints`), and a weakened `survives` claim is inert until a live `flow`
//! approval (`claim_approval`).

// frob:ticket 01MA79RCS13FD7WCKEPH8YKKX2

use std::fmt::Write as _;

use grimble_bind::claim_approval;
use grimble_bind::flow_approval::{self, Judge, Kind};
use grimble_bind::model::Model;
use grimble_model::ModelFiles;

const WEB_RS: &str = "pub enum E { Declined }\n\npub fn run() -> Result<(), E> {\n    Ok(())\n}\n\npub fn erased() -> Result<(), Box<dyn std::error::Error>> {\n    Ok(())\n}\n";

fn plan_model(handler: &str) -> String {
    format!(
        "grimble = \"2\";\nmodule m;\n\
system s {{\n  actor customer : human;\n  goal customer {{ attr dimension = action; buy {{ }} }}\n  step system.pay : {{ ok, declined }};\n  scenario sc satisfies customer.buy {{\n    system.pay => {{\n      ok => end ok;\n      declined => end ok;\n    }}\n  }}\n}}\n\
impl system.pay for sc {{ handler \"{handler}\"; in node web; chain {{ call c \"{handler}\" {{ Declined => declined; }} }} }}\n\
node web : trusted {{ kind component; owns \"web/**\"; }}\n"
    )
}

fn facts_for(handler: &str) -> Vec<(String, bool)> {
    let dir = tempfile::tempdir().unwrap();
    let p = dir.path().join("web/run.rs");
    std::fs::create_dir_all(p.parent().unwrap()).unwrap();
    std::fs::write(&p, WEB_RS).unwrap();
    let mf = ModelFiles::new().with_file("design/m.grmb", plan_model(handler).into_bytes());
    let model = grimble_bind::model::load(&mf);
    let walked = gob_walk::walk(dir.path(), &gob_walk::WalkConfig::default()).unwrap();
    let code = grimble_bind::code::Code::build(dir.path(), &walked.files);
    grimble_bind::error_facts::of_waypoints(dir.path(), &walked.files, &code, &model)
        .into_iter()
        .map(|(anchor, f)| {
            let exact = matches!(&f.errors, gob_ir::Answer::Exact(s) if !s.open);
            (anchor, exact)
        })
        .collect()
}

// frob:tests crates/grimble-bind/src/error_facts.rs::of_waypoints
#[test]
fn a_rust_waypoint_with_a_closed_error_enum_has_exact_facts() {
    let got = facts_for("web/run.rs::run");
    assert_eq!(got.len(), 1, "{got:?}");
    assert!(got[0].1, "closed enum is Exact: {got:?}");
}

// frob:tests crates/grimble-bind/src/error_facts.rs::of_waypoints
#[test]
fn an_erased_error_type_is_never_exact() {
    let got = facts_for("web/run.rs::erased");
    assert!(got.iter().all(|(_, exact)| !exact), "{got:?}");
}

// frob:tests crates/grimble-bind/src/error_facts.rs::of_waypoints
#[test]
fn a_selector_that_names_no_function_has_no_facts() {
    assert!(facts_for("web/run.rs::missing").is_empty());
}

fn claim_model(claim: &str) -> String {
    format!(
        "grimble = \"2\";\nmodule m;\n\
system s {{\n  actor customer : human;\n  goal customer {{ attr dimension = action; buy {{ }} }}\n}}\n\
node web : trusted {{ kind component; owns \"web/**\"; }}\n\
node api : trusted {{ kind service; owns \"api/**\"; }}\n\
node db : trusted {{ kind store; owns \"db/**\"; }}\n\
{claim}\n"
    )
}

fn load(text: &str) -> Model {
    grimble_bind::model::load(
        &ModelFiles::new().with_file("design/m.grmb", text.as_bytes().to_vec()),
    )
}

fn claim(body: &str) -> String {
    claim_model(&format!("claim k {{ {body} }}"))
}

fn pending(base: &str, now: &str) -> Vec<flow_approval::Pending> {
    claim_approval::pending(&load(now), Some(&load(base)), &[], &Judge::default())
}

const LIST: &str = "s.customer.buy survives all but api;";
const WIDE: &str = "s.customer.buy survives all but api, db;";

// frob:tests crates/grimble-bind/src/claim_approval.rs::pending
#[test]
fn widening_an_all_but_list_needs_approval_and_narrowing_does_not() {
    let (base, wide) = (claim(LIST), claim(WIDE));
    let got = pending(&base, &wide);
    assert_eq!(got.len(), 1, "{got:?}");
    assert_eq!(got[0].subject, "claim:k");
    assert_eq!(got[0].kind, Kind::Widened);
    assert_eq!(got[0].fingerprint, "survives=;all_but=api|db");
    assert!(pending(&wide, &base).is_empty(), "narrowed");
    assert!(pending(&base, &base).is_empty(), "unchanged");
}

// frob:tests crates/grimble-bind/src/claim_approval.rs::pending
#[test]
fn a_new_claim_needs_no_approval_and_a_deleted_one_does() {
    let base = claim(LIST);
    assert!(pending(&claim_model(""), &base).is_empty(), "new claim");
    let got = pending(&base, &claim_model(""));
    assert_eq!(got.len(), 1, "{got:?}");
    assert_eq!(got[0].fingerprint, "deleted");
}

// frob:tests crates/grimble-bind/src/claim_approval.rs::pending
#[test]
fn dropping_a_node_from_a_plain_survives_list_is_a_widening() {
    let base = claim("s.customer.buy survives api, db;");
    assert_eq!(
        pending(&base, &claim("s.customer.buy survives api;")).len(),
        1
    );
    let more = claim("s.customer.buy survives api, db, web;");
    assert!(
        pending(&base, &more).is_empty(),
        "a longer plain list narrows"
    );
}

// frob:tests crates/grimble-bind/src/claim_approval.rs::pending
#[test]
fn changing_the_form_is_a_widening() {
    let base = claim("s.customer.buy survives api;");
    assert_eq!(pending(&base, &claim(LIST)).len(), 1);
}

// frob:tests crates/grimble-bind/src/claim_approval.rs::apply
#[test]
fn an_unapproved_widening_is_judged_with_the_base_list() {
    let (base, wide) = (claim(LIST), claim(WIDE));
    let mut model = load(&wide);
    let (b, got) = (load(&base), pending(&base, &wide));
    claim_approval::apply(&mut model, Some(&b), &got);
    let c = model
        .entities
        .values()
        .find_map(|e| e.survives.as_ref())
        .unwrap();
    assert_eq!(c.units.len(), 1, "the base list stands");
    assert!(c.text.contains("unapproved"), "{}", c.text);
    assert!(c.text.contains("grimble approve flows"), "{}", c.text);
}

// frob:tests crates/grimble-bind/src/claim_approval.rs::apply
#[test]
fn a_deleted_claim_stays_in_force_until_approved() {
    let base = claim(LIST);
    let mut model = load(&claim_model(""));
    let (b, got) = (load(&base), pending(&base, &claim_model("")));
    claim_approval::apply(&mut model, Some(&b), &got);
    assert!(model.entities.values().any(|e| e.survives.is_some()));
}

const DOC: &str = r#"{"packet":"p","restated":"r","decision":"approved","answers":[]}"#;

/// Write the review verdict `DOC` under `dir` so a row citing it is live.
fn write_verdict(dir: &std::path::Path) {
    let p = dir.join(gob_review::verdict_path(&gob_review::verdict_digest(DOC)));
    std::fs::create_dir_all(p.parent().unwrap()).unwrap();
    std::fs::write(p, DOC).unwrap();
}

/// An approved review row for `subject` at `fp` citing the `DOC` verdict.
fn review_row(subject: &str, fp: &str) -> gob_lock::ApprovalEntry {
    gob_lock::ApprovalEntry {
        subject: subject.to_owned(),
        class: "flow".to_owned(),
        fingerprint: fp.to_owned(),
        claim: String::new(),
        reviewed: Some(flow_approval::subject_digest(subject, fp)),
        decision: gob_lock::ApprovalVerdict::Approved,
        tier: gob_lock::Tier::Review,
        authors: Vec::new(),
        approved_by: "agent:rev".to_owned(),
        model: None,
        session: None,
        assurance: gob_lock::Assurance::Process,
        verdict: Some(gob_review::verdict_digest(DOC)),
        attempts: 1,
        at: "2026-12-18T00:00:00Z".to_owned(),
        sig: None,
        self_override: None,
        adoption: None,
    }
}

// frob:tests crates/grimble-bind/src/claim_approval.rs::pending
#[test]
fn a_live_review_row_clears_the_widening() {
    let dir = tempfile::tempdir().unwrap();
    write_verdict(dir.path());
    let row = review_row("claim:k", "survives=;all_but=api|db");
    let j = Judge {
        attesters: Vec::new(),
        reviewers: vec!["rev".to_owned()],
        require_verdict: true,
        root: dir.path().to_path_buf(),
    };
    let (base, wide) = (load(&claim(LIST)), load(&claim(WIDE)));
    assert!(claim_approval::pending(&wide, Some(&base), &[row], &j).is_empty());
}

fn e2e(web: &str, claim: &str) -> grimble_bind::Binding {
    let dir = tempfile::tempdir().unwrap();
    let files = [
        ("api/routes.rs", "pub fn route() -> i32 {\n    1\n}\n"),
        ("web/run.rs", web),
    ];
    let mut mf = ModelFiles::new();
    for (rel, text) in files {
        let p = dir.path().join(rel);
        std::fs::create_dir_all(p.parent().unwrap()).unwrap();
        std::fs::write(&p, text).unwrap();
    }
    let model = format!(
        "grimble = \"2\";\nmodule m;\n\
system s {{\n  actor customer : human;\n  goal customer {{ attr dimension = action; buy {{ }} }}\n  step system.pay : {{ ok, declined }};\n  scenario sc satisfies customer.buy {{\n    system.pay => {{\n      ok => end ok;\n      declined => end ok;\n    }}\n  }}\n}}\n\
impl system.pay for sc {{ handler \"web/run.rs::run\"; in node web; chain {{ call c \"web/run.rs::run\" {{ Declined => declined; }} }} }}\n\
node web : trusted {{ kind component; owns \"web/**\"; }}\n\
node api : trusted {{ kind service; owns \"api/**\"; surface \"api/**\"; }}\n\
node d : trusted {{ owns \"design/**\"; }}\n\
flow f : web calls api {{ sends Public; returns Public; }}\n\
claim k {{ {claim} }}\n"
    );
    mf = mf.with_file("design/m.grmb", model.into_bytes());
    let walked = gob_walk::walk(dir.path(), &gob_walk::WalkConfig::default()).unwrap();
    grimble_bind::bind(&grimble_bind::BindInput {
        root: dir.path(),
        entries: &walked.files,
        model: &mf,
        modeled: &[],
        strict: false,
        rename_min_tokens: 12,
        ledger_dir: "tickets",
    })
}

const CALLS: &str = "pub enum E { Declined }\n\npub fn run() -> Result<(), E> {\n    crate::api::routes::route();\n    Ok(())\n}\n";
const ERASED: &str = "pub fn run() -> Result<(), Box<dyn std::error::Error>> {\n    crate::api::routes::route();\n    Ok(())\n}\n";

fn rows(b: &grimble_bind::Binding) -> String {
    format!("{:#?}\n{:#?}", b.findings, b.outage)
}

// frob:tests crates/grimble-bind/src/lib.rs::bind_with_error_facts
#[test]
fn a_closed_rust_error_enum_decides_the_set_and_the_claim_holds() {
    let b = e2e(CALLS, "s.customer.buy survives api;");
    assert!(
        b.outage.iter().any(|r| r.unit == "node/api"),
        "the crossing is read: {}",
        rows(&b)
    );
    let bad: Vec<_> = b
        .findings
        .iter()
        .filter(|f| f.rule == "CLAIM001" || f.rule == "CLAIM003")
        .collect();
    assert!(bad.is_empty(), "{}", rows(&b));
}

// frob:tests crates/grimble-bind/src/lib.rs::bind_with_error_facts
#[test]
fn an_erased_rust_error_with_ok_arms_is_claim003_never_holds() {
    let b = e2e(ERASED, "s.customer.buy survives api;");
    assert!(
        b.findings.iter().any(|f| f.rule == "CLAIM003"),
        "{}",
        rows(&b)
    );
    assert!(
        b.findings.iter().all(|f| f.rule != "CLAIM001"),
        "{}",
        rows(&b)
    );
}

const FENCE_NODES: &str = "grimble = \"2\";\nmodule m;\n";

fn fence(layers: &[(&str, u32)]) -> String {
    let mut s = String::from(FENCE_NODES);
    for (n, l) in layers {
        write!(
            s,
            "node {n} : trusted {{\n  kind component;\n  owns \"{n}/**\";\n  attr layer = {l};\n}}\n"
        )
        .unwrap();
    }
    s.push_str(
        "claim fence {\n  never A depends on B where attr layer of A <= attr layer of B;\n}\n",
    );
    s
}

// frob:ticket 01MB9EGJ5QRTKTMDTMV0WG9WKN
// frob:tests crates/grimble-bind/src/claim_approval.rs::pending
#[test]
fn a_where_claim_losing_members_needs_approval_and_gaining_members_does_not() {
    let base = fence(&[("a", 1), ("b", 2), ("c", 3)]);
    // b moves above c: members (b, c) and (c, b)... the set changes; a drop of the layer removes members
    let dropped = fence(&[("a", 1), ("b", 2)]);
    let got = pending(&base, &dropped);
    assert_eq!(got.len(), 1, "{got:?}");
    assert_eq!(got[0].subject, "claim:fence");
    assert_eq!(got[0].kind, Kind::Widened);
    assert!(got[0].fingerprint.starts_with("members="), "{got:?}");
    assert!(
        got[0].flows.iter().any(|a| a == "claim/fence[a, c]"),
        "{:?}",
        got[0].flows
    );
    assert!(pending(&dropped, &base).is_empty(), "adding members");
    assert!(pending(&base, &base).is_empty(), "unchanged");
    assert_eq!(pending(&base, &claim_model("")).len(), 1, "claim deleted");
}

// frob:ticket 01MB9EGJ5QRTKTMDTMV0WG9WKN
// frob:tests crates/grimble-bind/src/claim_approval.rs::apply
#[test]
fn an_unapproved_member_removal_puts_the_base_members_back() {
    let (base, dropped) = (
        fence(&[("a", 1), ("b", 2), ("c", 3)]),
        fence(&[("a", 1), ("b", 2)]),
    );
    let (b, mut now) = (load(&base), load(&dropped));
    assert!(!now.entities.contains_key("claim/fence[a, c]"));
    let got = claim_approval::pending(&now, Some(&b), &[], &Judge::default());
    claim_approval::apply(&mut now, Some(&b), &got);
    assert!(now.entities.contains_key("claim/fence[a, c]"));
    assert!(now.entities.contains_key("claim/fence[b, c]"));
}

const C_UNRANKED: &str = "node c : trusted {\n  kind component;\n  owns \"c/**\";\n}\n";
const A_TO_C: &str = "flow f0 : a writes c {\n  sends Public;\n}\n";

// frob:ticket 01MB9N5JXSFWQY6R0W4C93J93F
// frob:tests crates/grimble-bind/src/claim_approval.rs::removed_verdicts
#[test]
fn a_removed_member_is_judged_against_the_base_member_set() {
    let base = format!("{}{A_TO_C}", fence(&[("a", 1), ("b", 2), ("c", 3)]));
    // c loses its layer: (a, c) and (b, c) leave the claim, and a depends on c
    let head = format!("{}{C_UNRANKED}{A_TO_C}", fence(&[("a", 1), ("b", 2)]));
    let (b, mut now) = (load(&base), load(&head));
    let files = ModelFiles::new().with_file("design/m.grmb", head.as_bytes().to_vec());
    let got = claim_approval::pending(&now, Some(&b), &[], &Judge::default());
    claim_approval::apply(&mut now, Some(&b), &got);
    let judged = claim_approval::removed_verdicts(&files, &now, &got);
    let refuted: Vec<_> = judged
        .iter()
        .filter(|r| matches!(r.verdict, grimble_model::claim::Verdict::Refuted(_)))
        .map(|r| r.anchor.as_str())
        .collect();
    assert_eq!(refuted, ["claim/fence[a, c]"], "{judged:?}");
    assert_eq!(judged.len(), 2, "{judged:?}");
}

// frob:ticket 01MB9N5JXSFWQY6R0W4C93J93F
// frob:tests crates/grimble-bind/src/claim_approval.rs::removed_verdicts
#[test]
fn an_approved_or_unchanged_member_set_judges_nothing() {
    let base = format!("{}{A_TO_C}", fence(&[("a", 1), ("b", 2), ("c", 3)]));
    let files = ModelFiles::new().with_file("design/m.grmb", base.as_bytes().to_vec());
    let now = load(&base);
    let got = claim_approval::pending(&now, Some(&load(&base)), &[], &Judge::default());
    assert!(claim_approval::removed_verdicts(&files, &now, &got).is_empty());
}
