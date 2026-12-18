//! `explain layers` and `explain flow NAME` over the declared flows (flows-v2.md 7).

// frob:ticket 01MA59QQTQQE4TDBAMKQP3VV3M

use grimble_model::explain_view::{flow, layers};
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
