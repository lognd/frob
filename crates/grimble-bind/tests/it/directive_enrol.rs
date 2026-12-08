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
        .map(|f| (f.rule, f.message.clone()))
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

// frob:ticket 01M99N5NVV4SH15E2BJT6YKWE3
// frob:tests crates/grimble-bind/src/directives.rs::report_unscanned
#[test]
fn a_binds_comment_in_an_unscannable_file_is_unresolved_once_per_extension() {
    let text = "# grimble:binds design:node/a\nputs 1\n";
    let b = bind_files(&[("src/a/x.rb", text), ("src/a/y.rb", text)]);
    let hits: Vec<_> = b
        .findings
        .iter()
        .filter(|f| f.rule == "SYS002" && f.anchor.starts_with("directive/unscanned/"))
        .collect();
    assert_eq!(hits.len(), 1, "{:?}", summary(&b));
    assert!(hits[0].message.contains(".rb"), "{:?}", hits[0].message);
}

// frob:tests crates/grimble-bind/src/directives.rs::scan
#[test]
fn a_binds_comment_in_python_typescript_and_csharp_is_scanned_not_dropped() {
    for (path, text) in [
        (
            "src/a/x.py",
            "# grimble:binds design:node/a\ndef f():\n    pass\n",
        ),
        (
            "src/a/x.ts",
            "// grimble:binds design:node/a\nexport function f() {}\n",
        ),
        (
            "src/a/x.cs",
            "// grimble:binds design:node/a\nclass C { void F() {} }\n",
        ),
    ] {
        let b = bind_files(&[(path, text)]);
        assert!(
            !b.findings
                .iter()
                .any(|f| f.anchor.starts_with("directive/unscanned/")),
            "{path}: {:?}",
            summary(&b)
        );
    }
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
