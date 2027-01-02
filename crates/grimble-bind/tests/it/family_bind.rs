//! A one-variable family binds member by member (comptime.md 11.5, slice CT5): each `C[X]` is judged as the hand-written
//! `never X uses ATOM` / `never X depends on REF` twin is.

// frob:ticket 01MBAZN5Z3QJ7WXS9GKMZGNBV8

use grimble_bind::{BindInput, Binding};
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

/// `(message, certain, anchor)` of every finding of `rule`, sorted.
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

const HEAD: &str = "grimble = \"2\";\nmodule m;\ninterface layered {\n  attr layer: int;\n}\nnode a : trusted {\n  owns \"src/a/**\";\n  may fs.write;\n  implements layered;\n  attr layer = 1;\n}\nnode b : trusted {\n  owns \"src/b/**\";\n  may fs.write;\n  implements layered;\n  attr layer = 2;\n}\n";

const WRITE: &str = "pub fn write() {\n    let _ = std::fs::write(\"x\", \"y\");\n}\n";
const IDLE: &str = "pub fn idle() -> u32 {\n    1\n}\n";

fn strip(v: &[(String, bool, String)]) -> Vec<(String, bool)> {
    v.iter().map(|(m, k, _)| (m.clone(), *k)).collect()
}

// frob:tests crates/grimble-bind/src/model.rs::family_entities
#[test]
fn a_uses_member_has_the_finding_of_its_twin() {
    let files = [("src/a/x.rs", WRITE), ("src/b/y.rs", IDLE)];
    let fam = format!(
        "{HEAD}claim k {{\n  never A: layered uses fs.write where attr layer of A <= 1;\n}}\n"
    );
    let twin = format!("{HEAD}claim t {{\n  never a uses fs.write;\n}}\n");
    let c = of(&bind_model(&fam, &files), "CLAIM004");
    let t = of(&bind_model(&twin, &files), "CLAIM004");
    assert!(!c.is_empty(), "{c:?}");
    assert_eq!(strip(&c), strip(&t));
    assert!(
        c.iter().all(|(_, _, a)| a.starts_with("claim/k[a]")),
        "{c:?}"
    );
}

// frob:tests crates/grimble-bind/src/model.rs::family_entities
#[test]
fn a_node_the_condition_leaves_out_owes_nothing() {
    let files = [("src/a/x.rs", IDLE), ("src/b/y.rs", WRITE)];
    let fam = format!(
        "{HEAD}claim k {{\n  never A: layered uses fs.write where attr layer of A <= 1;\n}}\n"
    );
    let b = bind_model(&fam, &files);
    assert!(of(&b, "CLAIM004").is_empty(), "{:?}", of(&b, "CLAIM004"));
}

// frob:tests crates/grimble-bind/src/model.rs::family_entities
#[test]
fn a_depends_member_has_the_e1_finding_of_its_twin() {
    let files = [
        ("src/a/__init__.py", ""),
        ("src/a/x.py", "def route(g):\n    f = g()\n    return f()\n"),
        ("src/b/__init__.py", ""),
        ("src/b/y.py", "def go():\n    return 1\n"),
    ];
    let fam = format!(
        "{HEAD}claim k {{\n  never A: layered depends on b where attr layer of A <= 1;\n}}\n"
    );
    let twin = format!("{HEAD}claim t {{\n  never a depends on b;\n}}\n");
    let c = of(&bind_model(&fam, &files), "CLAIM003");
    let t = of(&bind_model(&twin, &files), "CLAIM003");
    assert!(!c.is_empty(), "{c:?}");
    assert_eq!(strip(&c), strip(&t));
    assert!(
        c.iter().all(|(_, _, a)| a.starts_with("claim/k[a]")),
        "{c:?}"
    );
}
