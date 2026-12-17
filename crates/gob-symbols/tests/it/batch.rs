//! The batch adapter and capability scanner: label units, and every capability and fail-closed
//! fixture line of `tests/corpus/batch` (ticket 01MA1338J7JJFF79BJ63K9ATQF).

// frob:ticket 01MA1338J7JJFF79BJ63K9ATQF

use gob_symbols::{FileSymbols, adapter_for_path, extract_file};
use gob_walk::{Digest, FileEntry, LanguageHint};

const SCRIPT: &str = include_str!("../corpus/batch/script.bat");
const CAPS_FS_READ: &str = include_str!("../corpus/batch/caps_fs_read.bat");
const CAPS_FS_WRITE: &str = include_str!("../corpus/batch/caps_fs_write.bat");
const CAPS_NET: &str = include_str!("../corpus/batch/caps_net.bat");
const CAPS_SPAWN: &str = include_str!("../corpus/batch/caps_spawn.bat");
const CAPS_ENV: &str = include_str!("../corpus/batch/caps_env.bat");
const CAPS_NESTED: &str = include_str!("../corpus/batch/caps_nested.bat");
const CAPS_FAIL_CLOSED: &str = include_str!("../corpus/batch/caps_fail_closed.bat");

const OPAQUE: &str = "unbounded-effect/opaque-value";
const ARBITRARY: &str = "unbounded-effect/arbitrary-execution";

fn extract(path: &str, text: &str) -> FileSymbols {
    let entry = FileEntry {
        path: path.to_owned(),
        size: text.len() as u64,
        digest: Digest::of(text.as_bytes()),
        language: LanguageHint::from_path(path),
    };
    extract_file(&entry, text)
}

/// Every `(line, expectation)` of a fixture whose trailing `& rem <marker> ` names one.
fn cases<'a>(fixture: &'a str, marker: &str) -> Vec<(&'a str, &'a str)> {
    let tag = format!("& rem {marker} ");
    fixture
        .lines()
        .filter(|l| !l.starts_with("rem "))
        .filter_map(|l| {
            let at = l.find(&tag)?;
            Some((l, l[at + tag.len()..].trim()))
        })
        .collect()
}

/// Every `(path, spelled)` the capability scanner reports for `src`.
fn scanned(src: &str) -> Vec<(String, String)> {
    gob_symbols::path_uses("batch", src)
        .into_iter()
        .map(|u| (u.path, u.spelled))
        .collect()
}

// frob:tests crates/gob-symbols/src/batch.rs::BatchAdapter
#[test]
fn labels_are_units_and_comments_are_not() {
    let f = extract("tools/build.bat", SCRIPT);
    assert_eq!(f.language, "batch");
    let names: Vec<String> = f
        .symbols
        .iter()
        .map(|s| s.symref.to_string())
        .filter(|n| n != "tools/build.bat")
        .collect();
    assert_eq!(
        names,
        [
            "tools/build.bat::build",
            "tools/build.bat::publish",
            "tools/build.bat::fail"
        ]
    );
    assert!(f.parse_status.is_complete(), "{:?}", f.parse_status);
}

// frob:tests crates/gob-symbols/src/batch.rs::BatchAdapter
#[test]
fn a_statement_that_does_not_read_is_a_partial_parse() {
    let f = extract("a.cmd", ":main\r\nif exist x (\r\n  del x\r\n");
    assert!(!f.parse_status.is_complete(), "{:?}", f.parse_status);
}

// frob:tests crates/gob-symbols/src/registry.rs::adapter_for
#[test]
fn bat_and_cmd_are_claimed() {
    for p in ["a.bat", "A.BAT", "tools/setup.cmd"] {
        let a = adapter_for_path(p).unwrap_or_else(|| panic!("{p} has no adapter"));
        assert_eq!(a.language(), "batch", "{p}");
    }
}

// frob:tests crates/gob-symbols/src/canon.rs::path_uses
#[test]
fn the_script_fixture_maps_each_effect_to_its_label() {
    let u = gob_symbols::path_uses("batch", SCRIPT);
    let paths: Vec<&str> = u.iter().map(|u| u.path.as_str()).collect();
    for want in [
        "bat.native-program",
        "bat.mkdir",
        "bat.if-exist",
        "bat.>",
        "bat.copy",
        "bat.%var%",
    ] {
        assert!(paths.contains(&want), "{want}: {paths:?}");
    }
    assert!(!paths.contains(&OPAQUE), "{u:?}");
    let copy = u.iter().find(|u| u.path == "bat.copy").expect("copy");
    assert_eq!(copy.line, 19, "{copy:?}");
}

// frob:tests crates/gob-symbols/src/canon.rs::path_uses
#[test]
fn every_mapped_fixture_line_yields_its_path() {
    let all: Vec<_> = [
        CAPS_FS_READ,
        CAPS_FS_WRITE,
        CAPS_NET,
        CAPS_SPAWN,
        CAPS_ENV,
        CAPS_NESTED,
    ]
    .into_iter()
    .flat_map(|f| cases(f, "expect"))
    .collect();
    assert!(all.len() > 120, "{}", all.len());
    for (line, want) in all {
        let got = scanned(line);
        assert!(got.iter().any(|(p, _)| p == want), "{line}: {got:?}");
        let unbounded = got.iter().any(|(p, _)| p == OPAQUE || p == ARBITRARY);
        assert!(!unbounded, "a mapped line fails closed: {line}: {got:?}");
    }
}

// frob:tests crates/gob-symbols/src/canon.rs::path_uses
#[test]
fn every_unreadable_nested_script_is_arbitrary_execution_naming_why() {
    let all = cases(CAPS_NESTED, "arbitrary");
    assert!(all.len() >= 6, "{}", all.len());
    for (line, why) in all {
        let got = scanned(line);
        assert!(
            got.iter().any(|(p, s)| p == ARBITRARY && s.contains(why)),
            "{line}: {got:?}"
        );
    }
}

// frob:tests crates/gob-symbols/src/canon.rs::path_uses
#[test]
fn every_fail_closed_fixture_line_is_an_opaque_use_naming_why() {
    let all = cases(CAPS_FAIL_CLOSED, "opaque");
    assert!(all.len() >= 20, "{}", all.len());
    for (line, why) in all {
        let got = scanned(line);
        assert!(
            got.iter().any(|(p, s)| p == OPAQUE && s.contains(why)),
            "{line}: {got:?}"
        );
    }
}
