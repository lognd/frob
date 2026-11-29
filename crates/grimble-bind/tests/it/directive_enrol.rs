//! A code-side `grimble:binds design:node/N` never enrols a unit into a node whose own `owns`
//! selectors do not reach it (audit 16 F1, ticket ~GF4Y9D7).

// frob:ticket 01M8MA2WPCK7061N01GGF4Y9D7

use grimble_bind::{BindInput, Binding};
use grimble_model::ModelFiles;

const MODEL: &str = "grimble = \"2\";\nmodule m;\nnode a : trusted {\n  owns \"src/a/**\";\n  may process.spawn;\n}\n";

fn bind_files(files: &[(&str, &str)]) -> Binding {
    let dir = tempfile::tempdir().unwrap();
    std::fs::create_dir_all(dir.path().join("design")).unwrap();
    for (rel, text) in files {
        let p = dir.path().join(rel);
        std::fs::create_dir_all(p.parent().unwrap()).unwrap();
        std::fs::write(p, text).unwrap();
    }
    std::fs::write(dir.path().join("design/model.grmb"), MODEL).unwrap();
    let walked = gob_walk::walk(dir.path(), &gob_walk::WalkConfig::default()).unwrap();
    let model = ModelFiles::new().with_file("design/model.grmb", MODEL.as_bytes().to_vec());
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

const SCRIPT: &str =
    "# grimble:binds design:node/a\nimport os\n\n\ndef run(c):\n    os.system(c)\n";

fn summary(b: &Binding) -> Vec<(&str, String)> {
    b.findings
        .iter()
        .map(|f| (f.rule.clone(), f.message.clone()))
        .collect()
}

// frob:tests crates/grimble-bind/src/owner.rs::merge
#[test]
fn a_directive_cannot_enrol_unowned_code_into_a_node() {
    let b = bind_files(&[("scripts/x.py", SCRIPT)]);
    assert!(
        b.findings
            .iter()
            .any(|f| f.rule == "SYS003" && f.message.contains("no `owns` selector")),
        "{:?}",
        summary(&b)
    );
    assert!(
        b.findings
            .iter()
            .any(|f| f.rule == "CAP001" && f.anchor.starts_with("cap/unowned/")),
        "{:?}",
        summary(&b)
    );
}

// frob:tests crates/grimble-bind/src/owner.rs::merge
#[test]
fn a_directive_inside_the_nodes_own_selectors_is_still_honoured() {
    let b = bind_files(&[("src/a/x.py", SCRIPT)]);
    assert!(
        !b.findings
            .iter()
            .any(|f| f.rule == "SYS003" || f.rule == "CAP001"),
        "{:?}",
        summary(&b)
    );
}
