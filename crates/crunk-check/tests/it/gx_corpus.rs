//! The GX014-GX021 rule pages of `tests/mdtest` as one mdtest corpus (the pages share a directory,
//! so one runner serves every page).

// frob:ticket 01M4CXSD8DEYB69E5J7Q1ABGXK
// frob:ticket 01M4CXSEFJEZDQFGESPKDEW049
// frob:ticket 01M4D95TNEY7MCTS3A4F9HC26C

use crunk_check::{CheckOptions, run};

/// Name of the project config; a case file with this name extends the preset instead of replacing it.
const CONFIG: &str = "crunk.toml";

/// Run `crunk check` over the case's files in a fresh repository holding the default preset, the
/// case's section config (a `[game]` table) appended to `crunk.toml`.
fn runner(case: &gob_mdtest::Case) -> Vec<gob_rules::Finding> {
    // frob:tests crates/crunk-check/src/ugui.rs::Gx014
    // frob:tests crates/crunk-check/src/ugui.rs::UguiLiteralCheck
    // frob:tests crates/crunk-check/src/gx_pack.rs::Gx015
    // frob:tests crates/crunk-check/src/gx_pack.rs::Gx016
    // frob:tests crates/crunk-check/src/gx_pack.rs::Gx017
    // frob:tests crates/crunk-check/src/gx_pack.rs::Gx018
    // frob:tests crates/crunk-check/src/gx_pack.rs::Gx019
    // frob:tests crates/crunk-check/src/gx_pack.rs::Gx020
    // frob:tests crates/crunk-check/src/gx_pack.rs::Gx021
    // frob:tests crates/crunk-check/src/gx_pack.rs::group
    // frob:tests crates/crunk-check/src/gx_pack.rs::decide
    // frob:ticket 01M4CXSFVWX6H3PNV29ZTQ7YT9
    // frob:tests crates/crunk-check/src/design_cycle.rs::Ux001
    // frob:tests crates/crunk-check/src/design_cycle.rs::Ux002
    // frob:tests crates/crunk-check/src/design_cycle.rs::Ux003
    // frob:tests crates/crunk-check/src/design_cycle.rs::Ux004
    // frob:tests crates/crunk-check/src/design_cycle.rs::Ux005
    // frob:tests crates/crunk-check/src/design_cycle.rs::Ux006
    // frob:tests crates/crunk-check/src/design_cycle.rs::Ux007
    // frob:tests crates/crunk-check/src/design_cycle.rs::group
    // frob:tests crates/crunk-check/src/design_cycle.rs::fingerprint
    // frob:ticket 01M912BCVEZBNHAVBT4J83C68P
    // frob:tests crates/crunk-check/src/research_pack.rs::Ux008
    // frob:tests crates/crunk-check/src/research_pack.rs::Ux009
    // frob:tests crates/crunk-check/src/research_pack.rs::Ux010
    // frob:tests crates/crunk-check/src/research_pack.rs::Ux011
    // frob:tests crates/crunk-check/src/research_pack.rs::Ux012
    // frob:tests crates/crunk-check/src/research_pack.rs::group
    // frob:tests crates/crunk-check/src/research_pack.rs::fingerprint
    // frob:tests crates/crunk-check/src/route_a11y.rs::A11y104
    // frob:tests crates/crunk-check/src/route_a11y.rs::group
    // frob:tests crates/crunk-check/src/route_a11y.rs::fingerprint
    // frob:tests crates/crunk-check/src/route_a11y.rs::to_unresolved
    let dir = tempfile::tempdir().expect("tempdir");
    let mut top = String::new();
    let mut config = crunk_spec::presets::preset("default")
        .expect("default preset")
        .to_string();
    let sources = std::iter::once((&case.file_name, &case.text)).chain(
        case.files
            .iter()
            .filter(|f| f.file_name != case.file_name)
            .map(|f| (&f.file_name, &f.text)),
    );
    if let Some(section) = &case.config {
        config.push('\n');
        config.push_str(section);
    }
    for (name, text) in sources {
        if name == CONFIG {
            let (head, rest) = split_top_level(text);
            top.push_str(head);
            config.push('\n');
            config.push_str(rest);
        } else {
            write_source(dir.path(), name, text);
        }
    }
    std::fs::write(dir.path().join(CONFIG), format!("{top}{config}")).expect("write config");
    run(dir.path(), &CheckOptions::default())
        .expect("run")
        .report
        .findings
        .into_iter()
        .filter(|f| f.rule.as_str() == case.rule.as_str())
        .collect()
}

/// `text` split into its leading top-level keys (before the first table header) and the rest, so a
/// case can set a top-level key such as `phase` ahead of the preset's tables.
fn split_top_level(text: &str) -> (&str, &str) {
    let at = if text.starts_with('[') {
        Some(0)
    } else {
        text.find("\n[").map(|i| i + 1)
    };
    at.map_or((text, ""), |i| text.split_at(i))
}

/// Write one corpus source file under `root`, creating its parent directories.
fn write_source(root: &std::path::Path, name: &str, text: &str) {
    let path = root.join(name);
    std::fs::create_dir_all(path.parent().expect("parent")).expect("mkdir");
    std::fs::write(&path, text).expect("write source");
}

gob_mdtest::mdtest!(dir = "tests/mdtest", runner = runner);
