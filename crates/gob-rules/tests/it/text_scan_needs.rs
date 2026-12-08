//! Ratchet: a rule whose code scans source text must declare `needs = Lexical`.
//!
//! A rule that matches `Regex::new(..)` or `text.contains("..")` over the file it reads is a
//! text rule. `needs` defaults to structural, so such a rule claims a parse it does not use and the
//! island coverage (`expect=fire cell=island`) that only Lexical rules owe is never asked of it.
//!
//! What counts as scanning source text (and what does not): only a pattern whose subject is a
//! value that comes from file contents. That is `Regex::new` (a regex in a rule file is only ever
//! run over text), or `contains`/`starts_with`/`ends_with`/`find`/`rfind`/`split_once` called on
//! a receiver named like file contents: a bare `text`, `source`, `src`, `line`, `content(s)`,
//! `rest`, `head`, `tail`, `code`, `body`, `lower`, `trimmed`, `before`, `after`; a field
//! `cx.text`, `self.text`, `file.text`, `seg.text`, `snap.text`, `doc.text`; or any `.source`
//! field; optionally sliced (`text[i..]`). A config value, a CLI arg or a path is called
//! something else (`name`, `arg`, `path`, `key`), and a field of a non-source record (`a.text`,
//! `ticket.body`, `reply.body`) is not preceded by a source-owner name, so none of those is a hit. Comments and everything after the
//! first `#[cfg(test)]` are skipped.
//!
//! Where the check looks for a rule: the whole file when it declares only that rule; otherwise
//! the `impl` block or `fn` around each mention of the rule struct (`Exc017` for `EXC017`) in its
//! crate, and the fn named like the rule (`doc006` for `DOC006`). From each such region it follows calls that hand the file text to a same-crate fn
//! (`scan(cx.text)`, `scan(&text)`), one hop.
#![allow(
    clippy::disallowed_methods,
    reason = "a source scan reads the disk, not a walked Core"
)]
#![allow(
    clippy::unnecessary_debug_formatting,
    reason = "Path::display is banned (PATH001); a failure message shows the quoted path"
)]

use std::collections::BTreeMap;
use std::fs;
use std::path::{Path, PathBuf};
use std::sync::LazyLock;

use regex::Regex;

/// Offenders that predate the check, each with the ticket that rewrites or re-declares it.
/// This list can only shrink: an entry that no longer offends fails the check.
const ALLOWLIST: &[(&str, &str)] = &[
    // frob-obligations/src/tick_paths.rs: `text.contains(".md")`. TICK006 reads the ledger, so over
    // a file with no grammar it is Unresolved (no repository adapter), not a fire: it cannot honestly
    // declare Lexical island coverage until it can classify a path without the ledger.
    ("TICK006", "01M9AB0WAY59KTBJH7SQZ1CJ19"),
];

/// A text-scanning pattern: a regex built in a rule file, or a text-named receiver searched.
static SCAN: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(
        r"Regex::new\(|(?:(?:^|[^.\w])(?:text|source|src|line|content|contents|rest|head|tail|code|body|lower|trimmed|before|after)|\b(?:cx|self|file|seg|snap|doc)\.(?:text|content|source)|\.source)\b(?:\[[^\]]*\])?(?:\.\w+\(\))*\.(?:contains|starts_with|ends_with|find|rfind|split_once)\(",
    )
    .expect("scan pattern compiles")
});

/// A call that hands the file text to a function: `scan(cx.text)`, `scan(&text)`, `of(path, &text)`.
static TEXT_CALL: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(
        r"\b(\w+)\(\s*(?:[^()]*,\s*)?&?(?:cx\.|self\.)?(?:text|source|src|content|contents)\b",
    )
    .expect("call pattern compiles")
});

/// A line that opens a fn.
pub(super) static FN_LINE: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r"(?m)^[ \t]*(?:pub(?:\([^)]*\))?\s+)?(?:const\s+|async\s+|unsafe\s+)*fn\s+(\w+)")
        .expect("fn pattern compiles")
});

/// One declared rule: its id and whether it says `needs = Lexical`.
#[derive(Debug, PartialEq, Eq)]
struct Decl {
    id: String,
    lexical: bool,
}

// frob:ticket 01M9AB0T4FNKT50JDHXW63SJC9
/// The bodies of every `#[rule(..)]` attribute in `text`, parentheses balanced.
fn rule_attrs(text: &str) -> Vec<String> {
    const OPEN: &str = "#[rule(";
    let mut out = Vec::new();
    let mut rest = text;
    while let Some(at) = rest.find(OPEN) {
        let body = &rest[at + OPEN.len()..];
        let mut depth = 1usize;
        let end = body.char_indices().find(|&(_, c)| {
            match c {
                '(' => depth += 1,
                ')' => depth -= 1,
                _ => {}
            }
            depth == 0
        });
        let Some((end, _)) = end else { break };
        out.push(body[..end].to_owned());
        rest = &body[end..];
    }
    out
}

// frob:ticket 01M9AB0T4FNKT50JDHXW63SJC9
/// Rules declared in `text` (`#[rule(..)]` attributes), with their `needs` word.
fn declared(text: &str) -> Vec<Decl> {
    let id = Regex::new(r#"\bid\s*=\s*"([A-Z]+[0-9]+)""#).expect("id pattern compiles");
    let needs = Regex::new(r"\bneeds\s*=\s*(?:Needs::)?(\w+)").expect("needs pattern compiles");
    rule_attrs(text)
        .into_iter()
        .filter_map(|attr| {
            let attr = attr.as_str();
            let rule_id = id.captures(attr)?.get(1)?.as_str().to_owned();
            let lexical = needs
                .captures(attr)
                .is_some_and(|n| n.get(1).is_some_and(|w| w.as_str() == "Lexical"));
            Some(Decl {
                id: rule_id,
                lexical,
            })
        })
        .collect()
}

// frob:ticket 01M9AB0T4FNKT50JDHXW63SJC9
/// The first text-scanning line of `text`'s non-test, non-comment code, as `(1-based line, line)`.
fn scan_evidence(text: &str) -> Option<(usize, String)> {
    let body = text.split("#[cfg(test)]").next().unwrap_or(text);
    body.lines().enumerate().find_map(|(i, line)| {
        let code = line.trim_start();
        (!code.starts_with("//") && SCAN.is_match(code)).then(|| (i + 1, code.to_owned()))
    })
}

// frob:ticket 01M9AB0T4FNKT50JDHXW63SJC9
/// Every `.rs` file under `dir`, recursively.
pub(super) fn rust_files(dir: &Path, out: &mut Vec<PathBuf>) {
    let Ok(read) = fs::read_dir(dir) else { return };
    for entry in read.flatten() {
        let path = entry.path();
        if path.is_dir() {
            rust_files(&path, out);
        } else if path.extension().is_some_and(|e| e == "rs") {
            out.push(path);
        }
    }
}

/// One non-test source file.
pub(super) struct Src {
    pub(super) path: PathBuf,
    pub(super) text: String,
}

// frob:ticket 01M9AB0T4FNKT50JDHXW63SJC9
/// The non-test part of every source file of the crate whose `src` is `src_root`.
pub(super) fn load_crate(crates: &Path, src_root: &Path) -> Vec<Src> {
    let mut paths = Vec::new();
    rust_files(src_root, &mut paths);
    paths
        .into_iter()
        .filter_map(|path| {
            let text = fs::read_to_string(&path).ok()?;
            let body = text
                .split(
                    "
#[cfg(test)]",
                )
                .next()
                .unwrap_or(&text)
                .to_owned();
            let path = path
                .strip_prefix(crates)
                .map_or(path.clone(), Path::to_path_buf);
            Some(Src { path, text: body })
        })
        .collect()
}

// frob:ticket 01M9AB0T4FNKT50JDHXW63SJC9
/// The `{..}` block that starts at the first `{` at or after `from`, braces balanced.
pub(super) fn block_from(text: &str, from: usize) -> Option<std::ops::Range<usize>> {
    let open = from + text[from..].find('{')?;
    let mut depth = 0usize;
    for (i, c) in text[open..].char_indices() {
        match c {
            '{' => depth += 1,
            '}' => {
                depth -= 1;
                if depth == 0 {
                    return Some(from..open + i + 1);
                }
            }
            _ => {}
        }
    }
    None
}

// frob:ticket 01M9AB0T4FNKT50JDHXW63SJC9
/// The `impl` block or `fn` that contains byte `at` of `text`, as a byte range.
fn region_around(text: &str, at: usize) -> Option<std::ops::Range<usize>> {
    let line_start = text[..at].rfind('\n').map_or(0, |i| i + 1);
    let start = if text[line_start..].trim_start().starts_with("impl") {
        line_start
    } else {
        FN_LINE.find_iter(&text[..at]).last()?.start()
    };
    block_from(text, start).filter(|r| r.end > at)
}

// frob:ticket 01M9AB0T4FNKT50JDHXW63SJC9
/// `EXC017` -> `Exc017`, the struct name the `#[rule]` macro keeps.
fn struct_name(id: &str) -> String {
    let mut chars = id.chars();
    chars
        .next()
        .map(|c| c.to_string() + &chars.as_str().to_lowercase())
        .unwrap_or_default()
}

// frob:ticket 01M9AB0T4FNKT50JDHXW63SJC9
/// `path:line: code` for the first scan hit in `text[range]`, else a hit in a fn it hands the text to.
fn region_evidence(krate: &[Src], file: &Src, range: std::ops::Range<usize>) -> Option<String> {
    let region = &file.text[range.clone()];
    let base = file.text[..range.start].matches('\n').count();
    if let Some((n, line)) = scan_evidence(region) {
        return Some(format!("{:?}:{}: {line}", file.path, base + n));
    }
    TEXT_CALL.captures_iter(region).find_map(|c| {
        let name = c.get(1)?.as_str();
        let needle = Regex::new(&format!(r"\bfn\s+{name}\b")).ok()?;
        krate.iter().find_map(|f| {
            let at = needle.find(&f.text)?.start();
            let r = block_from(&f.text, at)?;
            let helper_base = f.text[..r.start].matches('\n').count();
            let (n, line) = scan_evidence(&f.text[r])?;
            Some(format!("{:?}:{}: {line}", f.path, helper_base + n))
        })
    })
}

// frob:ticket 01M9AB0T4FNKT50JDHXW63SJC9
/// Evidence from the whole declaring file, when it declares only this rule.
fn whole_file_evidence(krate: &[Src], decl: &Src) -> Option<String> {
    if declared(&decl.text).len() == 1 {
        return region_evidence(krate, decl, 0..decl.text.len());
    }
    None
}

// frob:ticket 01M9AB0T4FNKT50JDHXW63SJC9
/// Evidence from the rule's entry fn (`fn <id lowercased>`) anywhere in the crate.
fn entry_fn_evidence(krate: &[Src], id: &str) -> Option<String> {
    let entry = Regex::new(&format!(r"\bfn\s+{}\b", id.to_lowercase())).ok()?;
    krate.iter().find_map(|f| {
        let at = entry.find(&f.text)?.start();
        region_evidence(krate, f, block_from(&f.text, at)?)
    })
}

// frob:ticket 01M9AB0T4FNKT50JDHXW63SJC9
/// Evidence from the regions around the rule struct's non-import mentions in the crate.
fn mention_evidence(krate: &[Src], id: &str) -> Option<String> {
    let mention = Regex::new(&format!(r"\b{}\b", struct_name(id))).ok()?;
    krate.iter().find_map(|f| {
        mention.find_iter(&f.text).find_map(|m| {
            let line_start = f.text[..m.start()].rfind('\n').map_or(0, |i| i + 1);
            let head = f.text[line_start..].trim_start();
            if head.starts_with("use ") || head.starts_with("pub use ") {
                return None;
            }
            region_evidence(krate, f, region_around(&f.text, m.start())?)
        })
    })
}

// frob:ticket 01M9AB0T4FNKT50JDHXW63SJC9
/// Evidence that rule `id`, declared in `decl`, scans source text, from the narrowest source first.
fn rule_evidence(krate: &[Src], decl: &Src, id: &str) -> Option<String> {
    whole_file_evidence(krate, decl)
        .or_else(|| entry_fn_evidence(krate, id))
        .or_else(|| mention_evidence(krate, id))
}

// frob:ticket 01M9AB0T4FNKT50JDHXW63SJC9
/// Rule id -> evidence line, for every rule declared without `needs = Lexical` whose code scans text.
fn offenders() -> BTreeMap<String, String> {
    let crates = Path::new(env!("CARGO_MANIFEST_DIR")).join("..");
    let mut found = BTreeMap::new();
    for entry in fs::read_dir(&crates)
        .expect("crates dir readable")
        .flatten()
    {
        let krate = load_crate(&crates, &entry.path().join("src"));
        for decl in &krate {
            for rule in declared(&decl.text).into_iter().filter(|r| !r.lexical) {
                if let Some(evidence) = rule_evidence(&krate, decl, &rule.id) {
                    found.insert(rule.id, evidence);
                }
            }
        }
    }
    found
}

// frob:ticket 01M9AB0T4FNKT50JDHXW63SJC9
// frob:tests crates/gob-rules/tests/it/text_scan_needs.rs::scan_evidence
#[test]
fn scanner_flags_regex_and_text_receivers() {
    assert!(scan_evidence("let re = Regex::new(\"a\");").is_some());
    assert!(scan_evidence("if cx.text.contains(\"TODO\") {}").is_some());
    assert!(scan_evidence("if line.trim().starts_with(\"//\") {}").is_some());
}

// frob:ticket 01M9AB0T4FNKT50JDHXW63SJC9
// frob:tests crates/gob-rules/tests/it/text_scan_needs.rs::scan_evidence
#[test]
fn scanner_ignores_config_paths_comments_and_tests() {
    assert!(scan_evidence("if name.contains(\"x\") {}").is_none());
    assert!(scan_evidence("if arg.starts_with(\"--\") {}").is_none());
    assert!(scan_evidence("// Regex::new(\"a\")").is_none());
    assert!(
        scan_evidence("fn a() {}\n#[cfg(test)]\nmod t { fn b() { Regex::new(\"a\"); } }").is_none()
    );
}

// frob:ticket 01M9AEMK9KKST9RKPKNP4JN994
// frob:tests crates/gob-rules/tests/it/text_scan_needs.rs::region_evidence
#[test]
fn a_call_handing_the_text_in_any_argument_position_is_followed() {
    assert!(TEXT_CALL.is_match("citations_of(path, &text)"));
    assert!(TEXT_CALL.is_match("scan(cx.text)"));
    assert!(!TEXT_CALL.is_match("citations_of(path, name)"));
}

// frob:ticket 01M9AB0T4FNKT50JDHXW63SJC9
// frob:tests crates/gob-rules/tests/it/text_scan_needs.rs::declared
#[test]
fn declared_reads_id_and_needs() {
    let src = "#[rule(id = \"AAA001\", needs = Lexical, scope = File)]\n#[rule(id = \"BBB002\", applies = universal(needs = [Comments]))]";
    assert_eq!(
        declared(src),
        vec![
            Decl {
                id: "AAA001".into(),
                lexical: true
            },
            Decl {
                id: "BBB002".into(),
                lexical: false
            },
        ]
    );
}

// frob:ticket 01M9AB0T4FNKT50JDHXW63SJC9
// frob:tests crates/gob-rules/tests/it/text_scan_needs.rs::offenders
#[test]
fn no_new_rule_scans_text_without_declaring_lexical() {
    let allowed: Vec<&str> = ALLOWLIST.iter().map(|(id, _)| *id).collect();
    let fresh: Vec<String> = offenders()
        .into_iter()
        .filter(|(id, _)| !allowed.contains(&id.as_str()))
        .map(|(id, evidence)| format!("{id}: {evidence}"))
        .collect();
    assert!(
        fresh.is_empty(),
        "rules scan source text but do not declare `needs = Lexical` (rewrite structurally or declare Lexical):\n{}",
        fresh.join("\n")
    );
}

// frob:ticket 01M9AB0T4FNKT50JDHXW63SJC9
// frob:tests crates/gob-rules/tests/it/text_scan_needs.rs::offenders
#[test]
fn allowlist_holds_only_current_offenders() {
    let found = offenders();
    let stale: Vec<&str> = ALLOWLIST
        .iter()
        .map(|(id, _)| *id)
        .filter(|id| !found.contains_key(*id))
        .collect();
    assert!(
        stale.is_empty(),
        "allowlist entries that no longer offend (delete them): {stale:?}"
    );
}
