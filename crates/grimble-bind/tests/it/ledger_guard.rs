//! The grant ledger cannot be skipped by breaking it, and a literal argument outside a narrowed
//! grant is an Error (grimble re-audit HIGH-2, HIGH-3, HIGH-5).

// frob:ticket 01M8MRTD3NZ9QTVDC2GESFQA1G
// frob:ticket 01M8MRTDYYF173MYP80QG525HZ
// frob:ticket 01M8NH6RNTJDFY1CYFR53T9873

use grimble_bind::{BindInput, Binding};
use grimble_model::ModelFiles;

const WRITE: &str = "pub fn go(p: &str) {\n    let _ = std::fs::write(p, \"x\");\n}\n";

fn bind_with(grant: &str, files: &[(&str, &str)]) -> Binding {
    let dir = tempfile::tempdir().unwrap();
    std::fs::create_dir_all(dir.path().join("design")).unwrap();
    for (rel, text) in files {
        let p = dir.path().join(rel);
        std::fs::create_dir_all(p.parent().unwrap()).unwrap();
        std::fs::write(p, text).unwrap();
    }
    let text = format!(
        "grimble = \"2\";\nmodule m;\nnode a : trusted {{\n  owns \"src/**\";\n  {grant}\n}}\n"
    );
    std::fs::write(dir.path().join("design/model.grmb"), &text).unwrap();
    let walked = gob_walk::walk(dir.path(), &gob_walk::WalkConfig::default()).unwrap();
    let model = ModelFiles::new().with_file("design/model.grmb", text.into_bytes());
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

fn cap005(b: &Binding) -> Vec<&grimble_bind::BindFinding> {
    b.findings.iter().filter(|f| f.rule == "CAP005").collect()
}

const GRANT: &str = "may fs.write because=\"w\";";

// frob:tests crates/grimble-bind/src/lib.rs::bind
#[test]
fn an_unparsable_ledger_is_a_cap005_error() {
    let b = bind_with(
        GRANT,
        &[
            ("src/w.rs", WRITE),
            ("grimble.grants.toml", "[[grant]\nnode = "),
        ],
    );
    let f = cap005(&b);
    assert!(
        f.iter()
            .any(|f| f.anchor == "cap/ledger" && f.message.contains("cannot be used")),
        "{:?}",
        b.findings
    );
    assert!(
        f.iter().all(|f| f.severity == gob_rules::Severity::Error),
        "{f:?}"
    );
}

// frob:tests crates/grimble-bind/src/lib.rs::bind
#[test]
fn an_absent_ledger_is_silent_unless_required() {
    let b = bind_with(GRANT, &[("src/w.rs", WRITE)]);
    assert!(cap005(&b).is_empty(), "{:?}", b.findings);
    let b = bind_with(
        GRANT,
        &[
            ("src/w.rs", WRITE),
            ("grimble.toml", "[grimble]\nrequire_ledger = true\n"),
        ],
    );
    assert!(
        cap005(&b)
            .iter()
            .any(|f| f.anchor == "cap/ledger" && f.message.contains("require_ledger")),
        "{:?}",
        b.findings
    );
}

// frob:tests crates/grimble-bind/src/caps.rs::evaluate
#[test]
fn a_literal_argument_outside_a_narrowed_grant_is_an_error() {
    let py = "import os\n\ndef go():\n    os.getenv(\"API_TOKEN\")\n";
    let b = bind_with(
        "may process.env(\"HOME\") because=\"p\";",
        &[("src/x.py", py)],
    );
    let f: Vec<_> = b.findings.iter().filter(|f| f.rule == "CAP001").collect();
    assert_eq!(f.len(), 1, "{:?}", b.findings);
    assert_eq!(f[0].severity, gob_rules::Severity::Error, "{:?}", f[0]);
}

// frob:tests crates/grimble-bind/src/grant_ack.rs::require_ledger
#[test]
fn an_unparseable_grimble_toml_does_not_switch_the_ledger_requirement_off() {
    for toml in [
        "[grimble
require_ledger = true",
        "[grimble]
require_ledger = \"yes\"
",
    ] {
        let b = bind_with(GRANT, &[("src/w.rs", WRITE), ("grimble.toml", toml)]);
        assert!(
            cap005(&b)
                .iter()
                .any(|f| f.anchor == "cap/ledger" && f.severity == gob_rules::Severity::Error),
            "{toml:?}: {:?}",
            b.findings
        );
    }
}
