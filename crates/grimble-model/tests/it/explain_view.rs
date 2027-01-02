//! `explain layers` and `explain flow NAME` over the declared flows (flows-v2.md 7).

// frob:ticket 01MA59QQTQQE4TDBAMKQP3VV3M

use grimble_model::explain_view::{MemberVerdict, claim, flow, layers};
use grimble_model::model::ModelFiles;

const MODEL: &str = "grimble = \"2\";\nmodule m;\n\
node web { owns \"web/**\"; }\n\
node api { owns \"api/**\"; surface \"api/routes.py::*\"; }\n\
node db { owns \"db/**\"; }\n\
flow f_web_api : web calls api { sends Pii; returns Internal; }\n\
flow f_api_db : api reads db { only \"db/models.py::*\"; returns Pii; }\n";

fn files(body: &str) -> ModelFiles {
    ModelFiles::new().with_file("design/m.grmb", body)
}

// frob:tests crates/grimble-model/src/explain_view.rs::layers
#[test]
fn layers_rank_the_declared_dependency_graph() {
    let out = layers(&files(MODEL));
    assert_eq!(out, ["rank 0: db", "rank 1: api", "rank 2: web"], "{out:?}");
}

// frob:tests crates/grimble-model/src/explain_view.rs::layers
#[test]
fn a_cycle_has_no_rank() {
    let src = format!("{MODEL}flow f_db_api : db calls api {{ sends Pii; returns Pii; }}\n");
    let out = layers(&files(&src));
    assert_eq!(
        out,
        ["cyclic or above a cycle (no rank): api, db, web"],
        "{out:?}"
    );
}

// frob:tests crates/grimble-model/src/explain_view.rs::flow
#[test]
fn flow_prints_verb_labels_and_surface() {
    let out = flow(&files(MODEL), "f_web_api").expect("found");
    let text = out.join("\n");
    assert!(text.contains("flow f_web_api: web calls api"), "{text}");
    assert!(text.contains("sends Pii"), "{text}");
    assert!(
        text.contains("surface: \"api/routes.py::*\" (the object's own `surface`)"),
        "{text}"
    );
    let only = flow(&files(MODEL), "f_api_db").expect("found").join("\n");
    assert!(only.contains("surface: only \"db/models.py::*\""), "{only}");
    assert!(flow(&files(MODEL), "nope").is_none());
}

const LAYERED: &str = "grimble = \"2\";\nmodule m;\n\
interface layered { attr layer: int; }\n\
node db : trusted { clearance Secret; implements layered; attr layer = 1; }\n\
node api : trusted { clearance Secret; implements layered; attr layer = 5; }\n\
flow f_api_db : api reads db { sends Public; }\n\
claim crate_fence { never A: layered depends on B: layered where attr layer of A <= attr layer of B; }\n";

// frob:ticket 01MB9EGK16101RMN3WAB9R9ZVW
// frob:tests crates/grimble-model/src/explain_view.rs::claim
#[test]
fn claim_prints_the_domain_with_derived_ranks_and_room_left_on_purpose() {
    let out = claim(&files(LAYERED), "crate_fence", &[], false).expect("found");
    let text = out.join("\n");
    assert!(
        text.contains(
            "claim crate_fence: never A: layered depends on B: layered where attr layer of A <= attr layer of B"
        ),
        "{text}"
    );
    assert!(
        text.contains("db  layer = 1  (derived rank 0, pinned 1 above it (room left on purpose))"),
        "{text}"
    );
    assert!(
        text.contains("api  layer = 5  (derived rank 1, pinned 4 above it (room left on purpose))"),
        "{text}"
    );
    assert!(
        text.contains("members: 1; 1 hold, 0 refuted or undecided, 0 accepted"),
        "{text}"
    );
    assert!(text.contains("approval: none pending"), "{text}");
    assert!(text.contains("`grimble explain where`"), "{text}");
}

// frob:ticket 01MB9EGK16101RMN3WAB9R9ZVW
// frob:tests crates/grimble-model/src/explain_view.rs::claim
#[test]
fn claim_folds_refuted_members_by_root_and_undecided_by_reason() {
    let v = |name: &str, refuted: bool, root: Option<&str>, accepted: bool| MemberVerdict {
        name: name.to_owned(),
        refuted,
        root: root.map(str::to_owned),
        reason: "a has a May edge".to_owned(),
        accepted,
    };
    let verdicts = [
        v("crate_fence[a, b]", true, Some("flow/f1"), false),
        v("crate_fence[a, c]", true, Some("flow/f1"), false),
        v("crate_fence[b, c]", false, None, false),
        v("crate_fence[c, d]", true, Some("flow/f2"), true),
    ];
    let out = claim(&files(LAYERED), "crate_fence", &verdicts, true).expect("found");
    let text = out.join("\n");
    assert!(
        text.contains("refuted: 2 by flow/f1: crate_fence[a, b], crate_fence[a, c]"),
        "{text}"
    );
    assert!(
        text.contains("undecided: 1 (a has a May edge): crate_fence[b, c]"),
        "{text}"
    );
    assert!(text.contains("accepted: crate_fence[c, d]"), "{text}");
    assert!(
        text.contains("waits for a review approval of `claim:crate_fence`"),
        "{text}"
    );
}

// frob:ticket 01MB9EGK16101RMN3WAB9R9ZVW
// frob:tests crates/grimble-model/src/explain_view.rs::claim
#[test]
fn claim_of_an_unknown_or_plain_claim_is_none() {
    assert!(claim(&files(LAYERED), "nope", &[], false).is_none());
    let plain = format!("{LAYERED}claim plain {{ never db depends on api; }}\n");
    assert!(claim(&files(&plain), "plain", &[], false).is_none());
}
