//! The PowerShell adapter: function units, command call sites, and case-insensitive resolution.

// frob:ticket 01MA0EJXY1PNPS1CQKY3WQPBAN

use gob_languages::{Language, comment_spans, parse_comment_spans};
use gob_symbols::{FileSymbols, Status, SymbolGraph, adapter_for_path, extract_file};
use gob_walk::{Digest, FileEntry, LanguageHint};

const FUNCTIONS: &str = include_str!("../corpus/powershell/functions.ps1");
const NESTED: &str = include_str!("../corpus/powershell/nested.ps1");
const HERE: &str = include_str!("../corpus/powershell/herestrings.ps1");
const COMMENTS: &str = include_str!("../corpus/powershell/comments.ps1");
const CASE: &str = include_str!("../corpus/powershell/case.ps1");
const BROKEN: &str = include_str!("../corpus/powershell/broken.ps1");

fn extract(path: &str, text: &str) -> FileSymbols {
    let entry = FileEntry {
        path: path.to_owned(),
        size: text.len() as u64,
        digest: Digest::of(text.as_bytes()),
        language: LanguageHint::from_path(path),
    };
    extract_file(&entry, text)
}

fn names(f: &FileSymbols) -> Vec<String> {
    f.symbols.iter().map(|s| s.symref.to_string()).collect()
}

/// `(caller, callee)` of every recorded call, in document order.
fn calls(f: &FileSymbols) -> Vec<(String, String)> {
    f.calls
        .iter()
        .map(|c| (c.caller.to_string(), c.callee.clone()))
        .collect()
}

fn pair(from: &str, to: &str) -> (String, String) {
    (from.to_owned(), to.to_owned())
}

// frob:tests crates/gob-symbols/src/powershell.rs::PowerShellAdapter
#[test]
fn functions_and_filters_are_units_and_param_blocks_are_not() {
    let f = extract("a.ps1", FUNCTIONS);
    assert_eq!(f.language, "powershell");
    assert_eq!(
        names(&f)
            .into_iter()
            .filter(|n| n != "a.ps1")
            .collect::<Vec<_>>(),
        ["a.ps1::Get-Thing", "a.ps1::Select-Big", "a.ps1::Invoke-All"]
    );
    assert!(f.parse_status.is_complete(), "{:?}", f.parse_status);
}

// frob:tests crates/gob-symbols/src/powershell_calls.rs::collect_commands
#[test]
fn commands_are_calls_and_captured_output_is_not() {
    let f = extract("a.ps1", FUNCTIONS);
    assert_eq!(
        calls(&f),
        [
            pair("a.ps1::Get-Thing", "Write-Host"),
            pair("a.ps1::Get-Thing", "Get-ChildItem"),
            pair("a.ps1::Invoke-All", "Get-Thing"),
            pair("a.ps1", "Write-Output"),
        ]
    );
    let top = f.calls.iter().find(|c| c.callee == "Write-Output");
    let top = top.expect("top-level command");
    assert_eq!(&FUNCTIONS[top.start..top.end], "Write-Output top");
    assert_eq!(top.args, Some(1));
    assert_eq!(top.caller.to_string(), "a.ps1");
}

// frob:tests crates/gob-symbols/src/powershell_calls.rs::is_captured
#[test]
fn script_blocks_are_judged_by_their_own_statement_and_nested_functions_fold_into_the_outer() {
    let f = extract("a.ps1", NESTED);
    let units: Vec<String> = names(&f).into_iter().filter(|n| n != "a.ps1").collect();
    assert_eq!(units, ["a.ps1::Outer"]);
    let got: Vec<&str> = f.calls.iter().map(|c| c.callee.as_str()).collect();
    assert_eq!(
        got,
        [
            "Write-Host",
            "Write-Host",
            "Get-Item",
            "Invoke-Command",
            "Get-Date",
            "Inner"
        ]
    );
    assert!(
        f.calls
            .iter()
            .all(|c| c.caller.to_string() == "a.ps1::Outer")
    );
}

#[test]
fn here_string_bodies_hold_no_functions_or_commands() {
    let f = extract("a.ps1", HERE);
    let units: Vec<String> = names(&f).into_iter().filter(|n| n != "a.ps1").collect();
    assert_eq!(units, ["a.ps1::Show-Text"]);
    let got: Vec<&str> = f.calls.iter().map(|c| c.callee.as_str()).collect();
    assert_eq!(got, ["Write-Output"]);
}

#[test]
fn comments_hold_no_functions_or_commands() {
    let f = extract("a.psm1", COMMENTS);
    let units: Vec<String> = names(&f).into_iter().filter(|n| n != "a.psm1").collect();
    assert_eq!(units, ["a.psm1::Real-One"]);
    let got: Vec<&str> = f.calls.iter().map(|c| c.callee.as_str()).collect();
    assert_eq!(got, ["Write-Host", "Write-Host"]);
}

// frob:tests crates/gob-languages/src/comments.rs::comment_spans
#[test]
fn hash_and_block_comments_are_found_with_and_without_a_tree() {
    let tree = parse_comment_spans(Language::PowerShell, COMMENTS);
    let plain = comment_spans(Language::PowerShell, COMMENTS, None);
    assert_eq!(tree, plain);
    let texts: Vec<&str> = tree.iter().map(|r| &COMMENTS[r.clone()]).collect();
    assert_eq!(texts.len(), 4, "{texts:?}");
    assert!(texts[0].starts_with("<#") && texts[0].ends_with("#>"));
    assert!(texts[1].starts_with("# function Fake-InLine"));
    assert_eq!(texts[2], "<# Remove-Item inline block #>");
    assert_eq!(texts[3], "# trailing Remove-Item");
}

// frob:tests crates/gob-symbols/src/graph/flat.rs::SymbolGraph.resolve_flat
#[test]
fn calls_resolve_ignoring_case_and_keep_the_declared_spelling() {
    let f = extract("a.ps1", CASE);
    assert_eq!(names(&f), ["a.ps1::Get-Widget", "a.ps1::Run-All"]);
    let g = SymbolGraph::from_files(vec![f]);
    let hits: Vec<_> = g
        .edges_with_status()
        .iter()
        .filter(|e| {
            e.to.as_ref()
                .is_some_and(|t| t.to_string() == "a.ps1::Get-Widget")
        })
        .collect();
    assert_eq!(hits.len(), 3, "{hits:?}");
    assert!(hits.iter().all(|e| e.status == Status::Must));
    let missing = g
        .edges_with_status()
        .iter()
        .any(|e| e.to.is_none() && e.name.as_deref() == Some("Missing-Thing"));
    assert!(missing, "an undefined command stays an unresolved call");
}

#[test]
fn a_call_in_another_file_resolves_by_name_alone() {
    let lib = extract("lib.psm1", "function Get-Widget { 1 }\n");
    let main = extract("main.ps1", "GET-WIDGET\n");
    let g = SymbolGraph::from_files(vec![lib, main]);
    assert!(g.edges_with_status().iter().any(|e| {
        e.to.as_ref()
            .is_some_and(|t| t.to_string() == "lib.psm1::Get-Widget")
    }));
}

#[test]
fn aliases_are_recorded_under_the_name_as_written() {
    let f = extract("a.ps1", "ls\niex $x\ncurl http://x\ncat f.txt\n");
    let got: Vec<&str> = f.calls.iter().map(|c| c.callee.as_str()).collect();
    assert_eq!(got, ["ls", "iex", "curl", "cat"]);
}

#[test]
fn a_syntax_error_is_a_partial_parse_that_keeps_the_good_functions() {
    let f = extract("a.ps1", BROKEN);
    assert!(!f.parse_status.is_complete(), "{:?}", f.parse_status);
    assert!(
        names(&f).iter().any(|n| n == "a.ps1::Good-One"),
        "{:?}",
        names(&f)
    );
}

#[test]
fn ps1_and_psm1_are_claimed_and_psd1_is_not() {
    for p in ["a.ps1", "A.PS1", "m.psm1"] {
        let a = adapter_for_path(p).unwrap_or_else(|| panic!("{p} has no adapter"));
        assert_eq!(a.language(), "powershell", "{p}");
    }
    assert!(adapter_for_path("m.psd1").is_none());
}

// Capability scanner fixtures (ticket 01MA0EK0F7MTRYY6PHKJJFRS14): each line is scanned alone and
// must yield the path, or the opaque-value reason, its trailing comment names.
const CAPS_MAPPED: &str = include_str!("../corpus/powershell/caps_mapped.ps1");
const CAPS_ALIASES: &str = include_str!("../corpus/powershell/caps_aliases.ps1");
const CAPS_FAIL_CLOSED: &str = include_str!("../corpus/powershell/caps_fail_closed.ps1");

/// Every `(line, expectation)` of a fixture whose comment starts with `marker`.
fn cases<'a>(fixture: &'a str, marker: &str) -> Vec<(&'a str, &'a str)> {
    let tag = format!("# {marker} ");
    fixture
        .lines()
        .filter(|l| !l.starts_with('#'))
        .filter_map(|l| {
            let at = l.find(&tag)?;
            Some((l, l[at + tag.len()..].trim()))
        })
        .collect()
}

/// Every `(path, spelled)` the capability scanner reports for `src`.
fn scanned(src: &str) -> Vec<(String, String)> {
    gob_symbols::path_uses("powershell", src)
        .into_iter()
        .map(|u| (u.path, u.spelled))
        .collect()
}

// frob:ticket 01MA0EK0F7MTRYY6PHKJJFRS14
// frob:tests crates/gob-symbols/src/canon.rs::path_uses
#[test]
fn every_mapped_and_aliased_fixture_line_yields_its_path() {
    let all: Vec<_> = cases(CAPS_MAPPED, "expect")
        .into_iter()
        .chain(cases(CAPS_ALIASES, "expect"))
        .collect();
    assert!(all.len() > 70, "{}", all.len());
    for (line, want) in all {
        let got = scanned(line);
        assert!(got.iter().any(|(p, _)| p == want), "{line}: {got:?}");
        let opaque = got
            .iter()
            .any(|(p, _)| p == "unbounded-effect/opaque-value");
        assert!(!opaque, "a mapped line fails closed: {line}: {got:?}");
    }
}

// frob:ticket 01MA0EK0F7MTRYY6PHKJJFRS14
// frob:tests crates/gob-symbols/src/canon.rs::path_uses
#[test]
fn every_fail_closed_fixture_line_is_an_opaque_use_naming_why() {
    let all = cases(CAPS_FAIL_CLOSED, "opaque");
    assert!(all.len() >= 15, "{}", all.len());
    for (line, why) in all {
        let got = scanned(line);
        assert!(
            got.iter()
                .any(|(p, s)| p == "unbounded-effect/opaque-value" && s.contains(why)),
            "{line}: {got:?}"
        );
    }
}
