//! A `where` claim binds member by member (claim-compaction.md 4.3, slice S3): each member is judged as the hand-written
//! `never X depends on Y` / `never X flows to Y` twin is (premise E1, the automatic `static` item).

// frob:ticket 01MB9EGFYFKQFQ49DP2RZ5JZP1

use grimble_bind::{BindInput, Binding, NoflowItem};
use grimble_model::ModelFiles;

fn bind_model(text: &str, files: &[(&str, &str)]) -> Binding {
    let dir = tempfile::tempdir().unwrap();
    std::fs::create_dir_all(dir.path().join("design")).unwrap();
    for (rel, body) in files {
        let p = dir.path().join(rel);
        std::fs::create_dir_all(p.parent().unwrap()).unwrap();
        std::fs::write(p, body).unwrap();
    }
    std::fs::write(dir.path().join("design/model.grmb"), text).unwrap();
    let walked = gob_walk::walk(dir.path(), &gob_walk::WalkConfig::default()).unwrap();
    let model = ModelFiles::new().with_file("design/model.grmb", text.as_bytes().to_vec());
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

const NODES: &str = "grimble = \"2\";\nmodule m;\nnode a : trusted {\n  owns \"src/a/**\";\n  attr layer = 1;\n}\nnode b : trusted {\n  owns \"src/b/**\";\n  attr layer = 2;\n}\n";

const GAP: &[(&str, &str)] = &[
    ("src/a/__init__.py", ""),
    ("src/a/x.py", "def route(g):\n    f = g()\n    return f()\n"),
    ("src/b/__init__.py", ""),
    (
        "src/b/y.py",
        "class S:\n    def open_session(self):\n        return 1\n",
    ),
];

/// `(message, certain)` of every finding of `rule`, with its anchor.
fn of(b: &Binding, rule: &str) -> Vec<(String, bool, String)> {
    let mut v: Vec<_> = b
        .findings
        .iter()
        .filter(|f| f.rule == rule)
        .map(|f| (f.message.clone(), f.reason.is_none(), f.anchor.clone()))
        .collect();
    v.sort();
    v
}

// frob:tests crates/grimble-bind/src/model.rs::member_entities
#[test]
fn a_member_gets_the_e1_finding_of_its_twin() {
    let compact = format!(
        "{NODES}claim fence {{\n  never A depends on B where attr layer of A <= attr layer of B;\n}}\n"
    );
    let twin = format!("{NODES}claim t {{\n  never a depends on b;\n}}\n");
    let c = of(&bind_model(&compact, GAP), "CLAIM003");
    let t = of(&bind_model(&twin, GAP), "CLAIM003");
    assert!(!c.is_empty(), "{c:?}");
    let strip = |v: &[(String, bool, String)]| -> Vec<(String, bool)> {
        v.iter().map(|(m, k, _)| (m.clone(), *k)).collect()
    };
    assert_eq!(strip(&c), strip(&t));
    assert!(
        c.iter().all(|(_, _, a)| a.starts_with("claim/fence[a, b]")),
        "{c:?}"
    );
}

// frob:tests crates/grimble-bind/src/model.rs::member_entities
#[test]
fn a_pair_the_where_does_not_select_owes_nothing() {
    // only a -> b is a member; the gap sits in b, which the member a -> b does not read
    let files = [
        ("src/b/__init__.py", ""),
        ("src/b/x.py", "def route(g):\n    f = g()\n    return f()\n"),
        ("src/a/__init__.py", ""),
        (
            "src/a/y.py",
            "class S:\n    def open_session(self):\n        return 1\n",
        ),
    ];
    let compact = format!(
        "{NODES}claim fence {{\n  never A depends on B where attr layer of A < attr layer of B;\n}}\n"
    );
    let b = bind_model(&compact, &files);
    assert!(of(&b, "CLAIM003").is_empty(), "{:?}", of(&b, "CLAIM003"));
}

// frob:tests crates/grimble-bind/src/noflow.rs::judge
#[test]
fn a_flows_to_member_has_the_static_item_of_its_twin() {
    let leaf = [
        ("src/a/x.rs", "pub fn go() -> u32 {\n    1\n}\n"),
        ("src/b/y.rs", "pub fn serve() -> u32 {\n    2\n}\n"),
    ];
    let compact = format!(
        "{NODES}claim fence {{\n  never A flows to B where attr layer of A <= attr layer of B;\n}}\n"
    );
    let b = bind_model(&compact, &leaf);
    assert_eq!(
        b.noflow_items.get("claim/fence[a, b]"),
        Some(&NoflowItem::Issued),
        "{:?}",
        b.noflow_items
    );
    assert!(!b.noflow_items.contains_key("claim/fence"));
    let joined = format!("{compact}flow fwd : a writes b {{ sends Public; }}\n");
    let b = bind_model(&joined, &leaf);
    assert!(
        matches!(
            b.noflow_items.get("claim/fence[a, b]"),
            Some(NoflowItem::Withdrawn(_))
        ),
        "{:?}",
        b.noflow_items
    );
}
