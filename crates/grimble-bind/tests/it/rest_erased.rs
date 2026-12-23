//! The erased answer (language-v2.md slice L16): a Must SQL `DELETE` of the node's table in a unit bound under
//! the erasing scenario answers FLOW013; the same delete in an unbound unit does not; an open summary is a
//! required Unresolved.

// frob:ticket 01MACRJ7C10GMSW16V2DVHQGQF

use grimble_bind::{BindInput, Binding};
use grimble_model::ModelFiles;

const MODEL: &str = "grimble = \"2\";\nmodule m;\nnode a : trusted { kind component; owns \"a/**\"; }\nnode d : trusted { owns \"design/**\"; }\nnode users : trusted { kind store; clearance Pii; }\nflow f : a writes users { sends Pii; }\nsystem s {\n  actor u : human;\n  goal u { attr dimension = action; close; }\n  step u.purge;\n  scenario sc satisfies u.close {\n    erases Pii everywhere within 30 d;\n    u.purge -> end ok;\n  }\n  impl u.purge for * {\n    handler \"a/job.py::purge\";\n  }\n}\n";

fn bind(code: &str) -> Binding {
    let dir = tempfile::tempdir().unwrap();
    for (rel, text) in [("design/m.grmb", MODEL), ("a/job.py", code)] {
        let p = dir.path().join(rel);
        std::fs::create_dir_all(p.parent().unwrap()).unwrap();
        std::fs::write(&p, text).unwrap();
    }
    let model = ModelFiles::new().with_file("design/m.grmb", MODEL.as_bytes().to_vec());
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

const DELETE: &str = "    conn = sqlite3.connect('x.db')\n    conn.execute(\"DELETE FROM users WHERE id = ?\", (1,))\n";

// frob:tests crates/grimble-bind/src/plan.rs::erase_facts
#[test]
fn a_must_delete_in_a_bound_unit_answers() {
    let b = bind(&format!("import sqlite3\n\ndef purge():\n{DELETE}"));
    assert!(flow013(&b).is_empty(), "{:?}", flow013(&b));
    assert!(b.rest[0].line().contains("erased"), "{}", b.rest[0].line());
}

// frob:tests crates/grimble-bind/src/plan.rs::deleted_in
#[test]
fn a_delete_reached_by_a_must_call_answers() {
    let b = bind(&format!(
        "import sqlite3\n\ndef wipe():\n{DELETE}\ndef purge():\n    wipe()\n"
    ));
    assert!(flow013(&b).is_empty(), "{:?}", flow013(&b));
}

// frob:tests crates/grimble-bind/src/plan.rs::deleted_in
#[test]
fn the_same_delete_in_an_unbound_unit_does_not_answer() {
    let b = bind(&format!(
        "import sqlite3\n\ndef other():\n{DELETE}\ndef purge():\n    return 1\n"
    ));
    let f = flow013(&b);
    assert_eq!(f.len(), 1, "{f:?}");
    assert!(f[0].message.starts_with("no-delete"), "{}", f[0].message);
}

// frob:tests crates/grimble-bind/src/plan.rs::deleted_in
#[test]
fn a_delete_of_another_table_does_not_answer() {
    let code = "import sqlite3\n\ndef purge():\n    conn = sqlite3.connect('x.db')\n    conn.execute(\"DELETE FROM logs\")\n";
    let f = flow013(&bind(code)).len();
    assert_eq!(f, 1);
}

// frob:tests crates/grimble-bind/src/rest.rs::unanswered
#[test]
fn an_open_summary_is_a_required_unresolved() {
    let b = bind("def purge(hook):\n    hook()\n");
    let f = flow013(&b);
    assert_eq!(f.len(), 1, "{f:?}");
    assert!(f[0].message.contains("not fully known"), "{}", f[0].message);
    assert!(b.rest[0].line().contains("open"), "{}", b.rest[0].line());
}

// frob:tests crates/grimble-bind/src/plan.rs::deleted_in
#[test]
fn a_file_removal_in_a_bound_unit_is_a_required_unresolved() {
    let b = bind("import os\n\ndef purge():\n    os.remove('/data/users.db')\n");
    let f = flow013(&b);
    assert_eq!(f.len(), 1, "{f:?}");
    assert!(f[0].message.contains("not fully known"), "{}", f[0].message);
    assert!(f[0].message.contains("file removal"), "{}", f[0].message);
}

// frob:tests crates/grimble-bind/src/plan.rs::deleted_in
#[test]
fn a_file_removal_in_an_unbound_unit_is_no_answer() {
    let b = bind(
        "import os\n\ndef other():\n    os.remove('/data/users.db')\n\ndef purge():\n    return 1\n",
    );
    let f = flow013(&b);
    assert_eq!(f.len(), 1, "{f:?}");
    assert!(f[0].message.starts_with("no-delete"), "{}", f[0].message);
}

// frob:tests crates/grimble-bind/src/plan.rs::deleted_in
#[test]
fn a_file_removal_beside_the_table_delete_still_answers() {
    let b = bind(&format!(
        "import os\nimport sqlite3\n\ndef purge():\n{DELETE}    os.remove('/tmp/cache')\n"
    ));
    assert!(flow013(&b).is_empty(), "{:?}", flow013(&b));
}
