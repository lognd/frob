//! SYS013 walks the import and call edges of the snapshot between owners (binding.md B6, 6):
//! the shared web fixture (ui imports and calls api) fires without a flow, is quiet with a
//! flow in either direction, and an Unknown edge is Unresolved.

// frob:ticket 01M48FXAG32KFM90XWVFS8AX88

use std::path::Path;

use grimble_bind::{BindInput, Binding, Reason};
use grimble_model::ModelFiles;

const FIXTURE: &str = "../gob-symbols/tests/corpus/web/repo";

const NODES: &str = "grimble = \"2\";\nmodule web;\n\nnode ui : trusted {\n  kind component;\n  owns \"src/components/**\";\n}\nnode api : trusted {\n  kind component;\n  owns \"src/api/**\";\n}\n";

fn copy_tree(from: &Path, to: &Path) {
    gob_fs::copy_tree(from, to).expect("copy tree");
}

/// Bind the web fixture under `model`, after `patch` rewrites files of the copy.
fn bind_web(model: &str, patch: &[(&str, &str)]) -> Binding {
    let dir = tempfile::tempdir().unwrap();
    copy_tree(
        &Path::new(env!("CARGO_MANIFEST_DIR")).join(FIXTURE),
        dir.path(),
    );
    std::fs::create_dir_all(dir.path().join("design")).unwrap();
    std::fs::write(dir.path().join("design/web.grmb"), model).unwrap();
    for (rel, text) in patch {
        std::fs::write(dir.path().join(rel), text).unwrap();
    }
    let walked = gob_walk::walk(dir.path(), &gob_walk::WalkConfig::default()).unwrap();
    let files = ModelFiles::new().with_file("design/web.grmb", model.as_bytes().to_vec());
    grimble_bind::bind(&BindInput {
        root: dir.path(),
        entries: &walked.files,
        model: &files,
        modeled: &[],
        strict: false,
        rename_min_tokens: 12,
        ledger_dir: "tickets",
    })
}

fn sys013(b: &Binding) -> Vec<&grimble_bind::BindFinding> {
    b.findings.iter().filter(|f| f.rule == "SYS013").collect()
}

// frob:tests crates/grimble-bind/src/edges.rs::sys013
#[test]
fn a_cross_owner_import_and_call_with_no_flow_fires() {
    let b = bind_web(NODES, &[]);
    assert!(!b.not_applicable.contains_key("SYS013"));
    assert!(b.subjects.get("SYS013").copied().unwrap_or(0) >= 1);
    let f = sys013(&b);
    let fired: Vec<_> = f.iter().filter(|f| f.reason.is_none()).collect();
    assert_eq!(fired.len(), 1, "{f:?}");
    assert_eq!(fired[0].anchor, "edge/node/ui->node/api");
    assert!(
        fired[0].message.contains("fetchUser"),
        "{}",
        fired[0].message
    );
    assert_eq!(
        fired[0].file.as_deref(),
        Some("src/components/App.tsx"),
        "the finding points at the importing file"
    );
}

// frob:ticket 01MA25AVGCQ34VDGTM7HC8K94P
// frob:tests crates/grimble-bind/src/edges.rs::sys013
#[test]
fn a_flow_from_the_caller_to_the_callee_allows_the_edges() {
    let b = bind_web(
        &format!("{NODES}flow uses : ui writes api {{ sends Public; }}\n"),
        &[],
    );
    assert!(b.subjects.get("SYS013").copied().unwrap_or(0) >= 1);
    assert!(
        sys013(&b).iter().all(|f| f.reason.is_some()),
        "{:?}",
        sys013(&b)
    );
}

// frob:ticket 01MA25AVGCQ34VDGTM7HC8K94P
// frob:tests crates/grimble-bind/src/edges.rs::sys013
#[test]
fn a_flow_the_other_way_round_is_against_direction() {
    let model = format!("{NODES}flow back : api writes ui {{ sends Public; }}\n");
    let b = bind_web(&model, &[("src/components/App.tsx", TYPE_ONLY_APP)]);
    let fired: Vec<_> = sys013(&b)
        .into_iter()
        .filter(|f| f.reason.is_none() && f.anchor == "edge/node/ui->node/api")
        .collect();
    assert_eq!(fired.len(), 1, "{:?}", sys013(&b));
    assert!(
        fired[0].message.contains("against-direction"),
        "{}",
        fired[0].message
    );
}

// frob:tests crates/grimble-bind/src/edges.rs::sys013
#[test]
fn an_unknown_edge_is_unresolved_never_clean() {
    let model = format!("{NODES}flow uses : ui writes api {{ sends Public; }}\n");
    let app = "import { Button } from \"./Button\";\nconst handlers: Record<string, () => void> = {};\nexport function App(name: string) {\n  handlers[name]();\n  return <Button label=\"x\" />;\n}\n";
    let b = bind_web(&model, &[("src/components/App.tsx", app)]);
    let soft: Vec<_> = sys013(&b)
        .into_iter()
        .filter(|f| f.reason == Some(Reason::UnresolvedEdge))
        .filter(|f| f.anchor.starts_with("edge/node/ui"))
        .collect();
    assert_eq!(soft.len(), 1, "{:?}", sys013(&b));
    assert!(
        soft[0].anchor.starts_with("edge/node/ui"),
        "{}",
        soft[0].anchor
    );
}

/// An App that only imports a type from the api owner: no call, no value import.
const TYPE_ONLY_APP: &str = "import type { User } from \"@api/client\";\nexport function App(u: User) {\n  return <div>{u.name}</div>;\n}\n";

// frob:ticket 01M9PFVY4S34V65561RXKSHQ55
// frob:tests crates/grimble-bind/src/edges.rs::sys013
#[test]
fn a_type_only_import_across_owners_with_no_flow_fires() {
    let b = bind_web(NODES, &[("src/components/App.tsx", TYPE_ONLY_APP)]);
    let fired: Vec<_> = sys013(&b)
        .into_iter()
        .filter(|f| f.reason.is_none() && f.anchor == "edge/node/ui->node/api")
        .collect();
    assert_eq!(fired.len(), 1, "{:?}", sys013(&b));
}

// frob:ticket 01M9PFVY4S34V65561RXKSHQ55
// frob:tests crates/grimble-bind/src/edges.rs::sys013
#[test]
fn a_type_only_import_across_owners_with_a_flow_stays_quiet() {
    let model = format!("{NODES}flow uses : ui writes api {{ sends Public; }}\n");
    let b = bind_web(&model, &[("src/components/App.tsx", TYPE_ONLY_APP)]);
    assert!(
        sys013(&b).iter().all(|f| f.reason.is_some()),
        "{:?}",
        sys013(&b)
    );
}

const RUST_NODES: &str = "grimble = \"2\";\nmodule rs;\n\nnode ui : trusted {\n  kind component;\n  owns \"src/ui/**\";\n}\nnode api : trusted {\n  kind component;\n  owns \"src/api/**\";\n}\n";

/// Bind a tiny one-crate Rust repo made of `files` under `model`.
fn bind_rust(model: &str, files: &[(&str, &str)]) -> Binding {
    let dir = tempfile::tempdir().unwrap();
    std::fs::create_dir_all(dir.path().join("design")).unwrap();
    std::fs::write(dir.path().join("design/rs.grmb"), model).unwrap();
    std::fs::write(
        dir.path().join("Cargo.toml"),
        "[package]\nname = \"app\"\nversion = \"0.1.0\"\nedition = \"2021\"\n",
    )
    .unwrap();
    for (rel, text) in files {
        let p = dir.path().join(rel);
        std::fs::create_dir_all(p.parent().unwrap()).unwrap();
        std::fs::write(p, text).unwrap();
    }
    let walked = gob_walk::walk(dir.path(), &gob_walk::WalkConfig::default()).unwrap();
    let mf = ModelFiles::new().with_file("design/rs.grmb", model.as_bytes().to_vec());
    grimble_bind::bind(&BindInput {
        root: dir.path(),
        entries: &walked.files,
        model: &mf,
        modeled: &[],
        strict: false,
        rename_min_tokens: 12,
        ledger_dir: "tickets",
    })
}

const RUST_FILES: [(&str, &str); 3] = [
    ("src/lib.rs", "pub mod api;\npub mod ui;\n"),
    (
        "src/api/mod.rs",
        "pub struct User {\n    pub name: String,\n}\n",
    ),
    (
        "src/ui/mod.rs",
        "use crate::api::User;\n\npub struct Card {\n    pub user: Option<User>,\n}\n",
    ),
];

// frob:ticket 01M9PFVY4S34V65561RXKSHQ55
// frob:tests crates/grimble-bind/src/edges.rs::sys013
#[test]
fn a_rust_use_of_a_type_only_across_owners_with_no_flow_fires() {
    let b = bind_rust(RUST_NODES, &RUST_FILES);
    let fired: Vec<_> = sys013(&b)
        .into_iter()
        .filter(|f| f.reason.is_none() && f.anchor == "edge/node/ui->node/api")
        .collect();
    assert_eq!(fired.len(), 1, "{:?} {:?}", sys013(&b), b.not_applicable);
}

// frob:ticket 01M9PFVY4S34V65561RXKSHQ55
// frob:tests crates/grimble-bind/src/edges.rs::sys013
#[test]
fn a_rust_use_of_a_type_only_across_owners_with_a_flow_stays_quiet() {
    let model = format!("{RUST_NODES}flow uses : ui writes api {{ sends Public; }}\n");
    let b = bind_rust(&model, &RUST_FILES);
    assert!(
        sys013(&b).iter().all(|f| f.reason.is_some()),
        "{:?}",
        sys013(&b)
    );
}

// frob:tests crates/grimble-bind/src/edges.rs::sys013_inapplicable
#[test]
fn one_code_owning_node_leaves_sys013_not_applicable() {
    let model = "grimble = \"2\";\nmodule web;\n\nnode ui : trusted {\n  kind component;\n  owns \"src/**\";\n}\n";
    let b = bind_web(model, &[]);
    assert!(b.not_applicable.contains_key("SYS013"));
    assert!(!b.subjects.contains_key("SYS013"));
    assert!(sys013(&b).is_empty());
}
