//! Small public entry points of the binder: the evidence-count word, the callback function name
//! and the refusal of an exception that may never park a site.

use grimble_bind::evidence::Counts;
use grimble_bind::model::{CallbackBound, CapException};
use grimble_model::span::Span;

// frob:ticket 01MB6JWQ8VYGH9D5TRV7PAX27Q
// frob:tests crates/grimble-bind/src/evidence.rs::Counts.word
#[test]
fn each_evidence_count_has_its_graph_word() {
    assert_eq!(Counts::Yes.word(), "yes");
    assert_eq!(Counts::No("no assertion".to_owned()).word(), "no");
    assert_eq!(
        Counts::Unknown("helper out of sight".to_owned()).word(),
        "unknown"
    );
}

// frob:ticket 01MB6JWQ8VYGH9D5TRV7PAX27Q
// frob:tests crates/grimble-bind/src/model.rs::CallbackBound.function
#[test]
fn a_callback_bound_names_the_last_segment_of_its_qualname() {
    let bound = |qual: &str| CallbackBound {
        param: "f".to_owned(),
        path: "src/a.py".to_owned(),
        qual: qual.to_owned(),
        atoms: Vec::new(),
        because: None,
        file: "m.grmb".to_owned(),
        span: Span::default(),
    };
    assert_eq!(bound("run").function(), "run");
    assert_eq!(bound("Type.run").function(), "run");
    assert_eq!(bound("mod::Type.run").function(), "run");
}

fn exception(atom: &str) -> CapException {
    CapException {
        kind: "accept",
        rule: "CAP001".to_owned(),
        written: atom.to_owned(),
        atom: atom.to_owned(),
        until: None,
        ticket: None,
        standing: None,
        because: None,
        at: None,
        at_text: None,
        file: "m.grmb".to_owned(),
        span: Span::default(),
        owner: None,
        reason: None,
        hits: std::sync::Arc::default(),
    }
}

// frob:ticket 01MB6JWQ8VYGH9D5TRV7PAX27Q
// frob:tests crates/grimble-bind/src/model.rs::CapException.refusal
#[test]
fn an_exception_over_arbitrary_execution_is_refused_and_an_ordinary_one_is_not() {
    let refused = exception("code.eval")
        .refusal()
        .expect("code.eval is never acceptable");
    assert!(refused.contains("never acceptable"), "{refused}");
    assert!(exception("net.connect").refusal().is_none());
}
