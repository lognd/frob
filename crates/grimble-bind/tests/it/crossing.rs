//! FLOW006 and FLOW007 read the crossing table (language-v2.md 4, slice L4): an unearned flow, a
//! gap edge that turns it Unresolved, and a dependency cycle with a cheapest cut that does not move
//! when the flows or the files are reordered.

// frob:ticket 01MA2PM9096HBD96RX665J64MK

use grimble_bind::{BindInput, Binding};
use grimble_model::ModelFiles;

const NODES: &str = "grimble = \"2\";\nmodule m;\nnode api : trusted { kind component; owns \"api/**\"; }\nnode db : trusted { kind component; owns \"db/**\"; }\nnode d : trusted { owns \"design/**\"; }\n";

/// Bind a repository made of `files`; the model is `design/m.grmb`.
fn bind(files: &[(&str, &str)]) -> Binding {
    let dir = tempfile::tempdir().unwrap();
    let mut model = ModelFiles::new();
    for (rel, text) in files {
        let p = dir.path().join(rel);
        std::fs::create_dir_all(p.parent().unwrap()).unwrap();
        std::fs::write(&p, text).unwrap();
        if std::path::Path::new(rel)
            .extension()
            .is_some_and(|e| e.eq_ignore_ascii_case("grmb"))
        {
            model = model.with_file(rel, text.as_bytes().to_vec());
        }
    }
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

fn of<'b>(b: &'b Binding, rule: &str) -> Vec<&'b grimble_bind::BindFinding> {
    b.findings.iter().filter(|f| f.rule == rule).collect()
}

const API_CALLS_DB: &str = "from db.session import open_session, close_session\n\n\ndef route():\n    open_session()\n    return close_session()\n";
const DB_CALLS_API: &str = "from api.routes import route\n\n\ndef open_session():\n    return route\n\n\ndef close_session():\n    return 1\n";

// frob:tests crates/grimble-bind/src/crossing.rs::flow007
#[test]
fn a_flow_added_against_the_direction_closes_a_cycle_and_names_the_cheapest_cut() {
    let model = format!(
        "{NODES}flow f_api_db : api calls db {{ sends Public; }}\nflow f_db_api : db reads api {{ sends Public; }}\n"
    );
    let files = [
        ("design/m.grmb", model.as_str()),
        ("api/__init__.py", ""),
        ("api/routes.py", API_CALLS_DB),
        ("db/__init__.py", ""),
        ("db/session.py", DB_CALLS_API),
    ];
    let b = bind(&files);
    let f = of(&b, "FLOW007");
    assert_eq!(f.len(), 1, "{f:?}");
    assert!(f[0].reason.is_none(), "a cycle is never Unresolved");
    assert!(f[0].message.contains("db => api => db"), "{}", f[0].message);
    assert!(
        f[0].message.contains("remove `flow/f_db_api`"),
        "the pair with the fewest crossing edges is the cut: {}",
        f[0].message
    );
    assert!(f[0].message.contains("db/session.py"), "{}", f[0].message);
}

// frob:tests crates/grimble-bind/src/crossing.rs::flow007
#[test]
fn the_cheapest_cut_is_stable_under_reordering() {
    let flows = [
        "flow f_api_db : api calls db { sends Public; }\n",
        "flow f_db_api : db reads api { sends Public; }\n",
    ];
    let mut messages = Vec::new();
    for order in [[0, 1], [1, 0]] {
        let model = format!("{NODES}{}{}", flows[order[0]], flows[order[1]]);
        let (first, second) = if order[0] == 0 {
            (
                ("api/routes.py", API_CALLS_DB),
                ("db/session.py", DB_CALLS_API),
            )
        } else {
            (
                ("db/session.py", DB_CALLS_API),
                ("api/routes.py", API_CALLS_DB),
            )
        };
        let files = [
            ("design/m.grmb", model.as_str()),
            first,
            second,
            ("api/__init__.py", ""),
            ("db/__init__.py", ""),
        ];
        let b = bind(&files);
        let f = of(&b, "FLOW007");
        assert_eq!(f.len(), 1, "{f:?}");
        messages.push((f[0].message.clone(), f[0].anchor.clone()));
    }
    assert_eq!(messages[0], messages[1]);
}

// frob:tests crates/grimble-bind/src/crossing.rs::flow007
#[test]
fn an_acyclic_graph_is_clean_and_data_cycles_are_not_declared_ones() {
    let model = format!("{NODES}flow f_api_db : api calls db {{ sends Public; }}\n");
    let files = [
        ("design/m.grmb", model.as_str()),
        ("api/__init__.py", ""),
        ("api/routes.py", API_CALLS_DB),
        ("db/__init__.py", ""),
        (
            "db/session.py",
            "def open_session():\n    return 1\n\n\ndef close_session():\n    return 1\n",
        ),
    ];
    let b = bind(&files);
    assert!(of(&b, "FLOW007").is_empty());
    assert!(of(&b, "FLOW006").is_empty(), "{:?}", of(&b, "FLOW006"));
}

// frob:tests crates/grimble-bind/src/crossing.rs::flow006
#[test]
fn a_flow_no_edge_needs_is_unearned() {
    let model = format!("{NODES}flow f_api_db : api reads db {{ sends Public; }}\n");
    let files = [
        ("design/m.grmb", model.as_str()),
        ("api/__init__.py", ""),
        ("api/routes.py", "def route():\n    return 1\n"),
        ("db/__init__.py", ""),
        ("db/session.py", "def open_session():\n    return 1\n"),
    ];
    let b = bind(&files);
    let f = of(&b, "FLOW006");
    assert_eq!(f.len(), 1, "{f:?}");
    assert!(f[0].reason.is_none());
    assert_eq!(f[0].anchor, "flow/f_api_db");
}

// frob:tests crates/grimble-bind/src/crossing.rs::flow006
#[test]
fn a_call_the_model_cannot_place_turns_flow006_into_a_required_unresolved() {
    let model = format!("{NODES}flow f_api_db : api reads db {{ sends Public; }}\n");
    let files = [
        ("design/m.grmb", model.as_str()),
        ("api/__init__.py", ""),
        (
            "api/routes.py",
            "def route(client):\n    return client.open_session()\n",
        ),
        ("db/__init__.py", ""),
        (
            "db/session.py",
            "class Session:\n    def open_session(self):\n        return 1\n",
        ),
    ];
    let b = bind(&files);
    let f = of(&b, "FLOW006");
    assert_eq!(f.len(), 1, "{f:?}");
    assert!(
        f[0].reason.is_some(),
        "an edge that could be the crossing is not unneeded: {f:?}"
    );
    assert!(f[0].required);
}
