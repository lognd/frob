//! `write!` / `writeln!` take the type of their first argument.

// frob:ticket 01MA4XB1VRE1BVMHM62Y9ZKW2C

use grimble_bind::{BindInput, Binding};
use grimble_model::ModelFiles;

fn bind(files: &[(&str, &str)]) -> Binding {
    let dir = tempfile::tempdir().unwrap();
    std::fs::create_dir_all(dir.path().join("design")).unwrap();
    for (p, s) in files {
        let full = dir.path().join(p);
        std::fs::create_dir_all(full.parent().unwrap()).unwrap();
        std::fs::write(full, s).unwrap();
    }
    let model =
        "grimble = \"2\";\nmodule m;\nnode a : trusted {\n  owns \"src/**\";\n}\n".to_owned();
    std::fs::write(dir.path().join("design/model.grmb"), &model).unwrap();
    let walked = gob_walk::walk(dir.path(), &gob_walk::WalkConfig::default()).unwrap();
    let mf = ModelFiles::new().with_file("design/model.grmb", model.into_bytes());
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

const HELPER: &str = "pub fn write(p: &str, s: &str) { std::fs::write(p, s).unwrap(); }\n";
const TESTS_GLOB: &str = "#[cfg(test)]\nmod tests {\n    use super::*;\n}\n";

/// The `fs.write` findings that name a site in `src/m.rs` (the macro file); the helper in
/// `src/h.rs` writes for real and is reported on its own.
fn macro_findings(source: &str) -> Vec<String> {
    let m = format!("{source}{TESTS_GLOB}");
    bind(&[("src/h.rs", HELPER), ("src/m.rs", &m)])
        .findings
        .iter()
        .filter(|f| f.message.contains("fs.write") && f.message.contains("src/m.rs"))
        .map(|f| f.message.clone())
        .collect()
}

// frob:ticket 01MA4XB1VRE1BVMHM62Y9ZKW2C
#[test]
fn write_macro_on_a_formatter_is_pure() {
    let src = "use std::fmt;\npub struct S;\nimpl fmt::Display for S {\n    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {\n        write!(f, \"{}\", 1)?;\n        writeln!(f)\n    }\n}\n";
    assert_eq!(macro_findings(src), Vec::<String>::new());
}

// frob:ticket 01MA4XB1VRE1BVMHM62Y9ZKW2C
#[test]
fn write_macro_on_a_string_or_fmt_write_impl_is_pure() {
    let src = "use std::fmt::Write as _;\npub fn a(s: &mut String) { write!(s, \"x\").ok(); }\npub fn b() -> String { let mut o = String::new(); writeln!(o, \"x\").ok(); o }\npub fn e() -> String { let mut o = format!(\"x\"); writeln!(o, \"y\").ok(); o }\npub fn g() -> String { let mut o = String::with_capacity(4); writeln!(o, \"y\").ok(); o }\npub fn c(w: &mut impl std::fmt::Write) { write!(w, \"x\").ok(); }\npub fn d(w: &mut dyn std::fmt::Write) { write!(w, \"x\").ok(); }\n";
    assert_eq!(macro_findings(src), Vec::<String>::new());
}

// frob:ticket 01MA4XB1VRE1BVMHM62Y9ZKW2C
#[test]
fn write_macro_on_a_file_is_fs_write() {
    let src =
        "use std::io::Write as _;\npub fn a(f: &mut std::fs::File) { write!(f, \"x\").ok(); }\n";
    let found = macro_findings(src);
    assert_eq!(found.len(), 1, "{found:?}");
    assert!(!found[0].contains("could not be resolved"), "{found:?}");
}

// frob:ticket 01MA4XB1VRE1BVMHM62Y9ZKW2C
#[test]
fn write_macro_on_an_unknown_receiver_stays_unresolved() {
    let src = "pub fn a<W: std::io::Write>(w: &mut W) { write!(w, \"x\").ok(); }\n";
    let found = macro_findings(src);
    assert_eq!(found.len(), 1, "{found:?}");
    assert!(found[0].contains("could not be resolved"), "{found:?}");
}
