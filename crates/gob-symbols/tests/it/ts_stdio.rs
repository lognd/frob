//! TypeScript and JavaScript standard-stream uses resolve to the `process.*` and `console.*` rows.

// frob:ticket 01MAF11STKN75KN4XPHYJDQTYD

use gob_symbols::path_uses;

fn has(lang: &str, src: &str, path: &str) -> bool {
    path_uses(lang, src).iter().any(|u| u.path == path)
}

// frob:tests crates/gob-symbols/src/canon.rs::path_uses
#[test]
fn literal_descriptors_resolve_to_the_standard_streams() {
    let imp = "import * as fs from 'node:fs';\n";
    for lang in ["typescript", "javascript"] {
        assert!(has(
            lang,
            &format!("{imp}fs.readSync(0, b);"),
            "process.stdin"
        ));
        assert!(has(
            lang,
            &format!("{imp}fs.writeSync(1, 'x');"),
            "process.stdout"
        ));
        assert!(has(
            lang,
            &format!("{imp}fs.writeSync(2, 'x');"),
            "process.stderr"
        ));
    }
}

// frob:tests crates/gob-symbols/src/canon.rs::path_uses
#[test]
fn other_descriptors_and_local_fs_are_not_standard_streams() {
    let imp = "import * as fs from 'node:fs';\n";
    assert!(!has(
        "typescript",
        &format!("{imp}fs.writeSync(3, 'x');"),
        "process.stderr"
    ));
    assert!(!has(
        "typescript",
        &format!("{imp}fs.readSync(1, b);"),
        "process.stdin"
    ));
    assert!(!has(
        "typescript",
        "const fs = { writeSync(a: number, b: string) {} };\nfs.writeSync(1, 'x');",
        "process.stdout"
    ));
}

// frob:tests crates/gob-symbols/src/canon.rs::path_uses
#[test]
fn ambient_console_resolves_unless_bound() {
    assert!(has("typescript", "console.log('x');", "console.log"));
    assert!(!has(
        "typescript",
        "const console = mk();\nconsole.log('x');",
        "console.log"
    ));
    assert!(!has(
        "typescript",
        "function f(console: L) { console.log('x'); }",
        "console.log"
    ));
}

// frob:tests crates/gob-symbols/src/canon.rs::path_uses
#[test]
fn a_non_literal_descriptor_is_a_may_use_of_the_stream() {
    let imp = "import * as fs from 'node:fs';\n";
    for (call, path) in [
        ("fs.writeSync(fd, 'x');", "process.stdout"),
        ("fs.readSync(fd, b);", "process.stdin"),
    ] {
        let uses = path_uses("typescript", &format!("{imp}{call}"));
        assert!(
            uses.iter().any(|u| u.path == path && u.maybe),
            "{call}: {uses:?}"
        );
    }
    let uses = path_uses("typescript", &format!("{imp}fs.readFileSync(0);"));
    assert!(uses.iter().any(|u| u.path == "process.stdin" && !u.maybe));
}
