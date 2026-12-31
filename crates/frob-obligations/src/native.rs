//! EXC017: native suppressions of rules bound through a `[[check.tool]]` stage.

// frob:ticket 01M3Z713C4RW0T6XK1ZB7VH1B4

use std::collections::BTreeMap;
use std::path::Path;

use gob_check::{CheckTable, ToolStage};
use gob_languages::{
    Language, ParseLimits, ParseResult, parse, parse_comment_spans, rust_attributes,
};
use gob_rules::{BoundException, ExceptionCtx, Finding, RuleId};
use gob_symbols::{SymbolGraph, Target};
use gob_text::{FileInterner, Span};

use crate::legacy::Exc017;
use crate::todo::range;
use crate::util::finding;

/// Largest file `EXC017` reads; bigger files are skipped as generated.
const MAX_BYTES: u64 = 2 * 1024 * 1024;

/// The tool id to frob rule id pairs that the `id_map` of `stages` bind.
fn bound_ids(stages: &[ToolStage]) -> BTreeMap<String, RuleId> {
    let mut out = BTreeMap::new();
    for stage in stages.iter().map(ToolStage::resolved) {
        for (tool_id, target) in &stage.id_map {
            match target.parse::<RuleId>() {
                Ok(rule) => {
                    out.insert(tool_id.clone(), rule);
                }
                Err(err) => {
                    tracing::warn!(stage = %stage.name, tool_id, %err, "id_map target is not a rule id");
                }
            }
        }
    }
    out
}

/// The tool-bound ids of the `[check]` table of the repository at `root`, empty when it cannot be read.
///
/// Only ids a stage names in its `id_map` count as bound; a parser's built-in
/// map is private to `gob-check` and is not consulted.
pub fn tool_bound_ids(root: &Path) -> BTreeMap<String, RuleId> {
    match CheckTable::load(root, "frob") {
        Ok(table) => bound_ids(&table.tool),
        Err(err) => {
            tracing::warn!(%err, "[check] unreadable; EXC017 has no bound tool ids");
            BTreeMap::new()
        }
    }
}

/// One native suppression comment or attribute and the tool ids it names.
#[derive(Debug, PartialEq, Eq)]
struct Suppression {
    /// Byte offset of the start of the attribute, or of the line for a comment.
    offset: usize,
    /// Length of the attribute, or of the line, in bytes.
    len: usize,
    /// The tool ids the suppression names.
    ids: Vec<String>,
    /// For an attribute, where the item it guards starts.
    item_start: Option<usize>,
}

/// The ids in the first `open ... close` group of `text` after `marker`, split on commas.
fn group<'t>(text: &'t str, marker: &str, open: char, close: char) -> Option<Vec<&'t str>> {
    let rest = &text[text.find(marker)? + marker.len()..];
    let rest = rest.strip_prefix(open)?;
    let inner = &rest[..rest.find(close)?];
    Some(
        inner
            .split(',')
            .map(str::trim)
            .filter(|s| !s.is_empty() && !s.contains('='))
            .collect(),
    )
}

/// The ids an `eslint-disable` comment lists (before any `--` reason).
fn eslint_ids(line: &str) -> Vec<&str> {
    let Some(at) = line.find("eslint-disable") else {
        return Vec::new();
    };
    let rest = &line[at + "eslint-disable".len()..];
    let rest = rest
        .strip_prefix("-next-line")
        .or_else(|| rest.strip_prefix("-line"))
        .unwrap_or(rest);
    let rest = rest.split("--").next().unwrap_or(rest);
    let rest = rest.split("*/").next().unwrap_or(rest);
    rest.split(',')
        .map(str::trim)
        .filter(|s| !s.is_empty())
        .collect()
}

// frob:ticket 01M9A2G2XYHTFZ2SBJXEV82Z3G
/// The parsed Rust `allow`/`expect` attributes of `text` as suppressions (multi-line and `cfg_attr` forms included).
fn rust_suppressions(text: &str) -> Vec<Suppression> {
    let ParseResult::Parsed(tree) = parse(Language::Rust, text, &ParseLimits::default()) else {
        return Vec::new();
    };
    let mut out: Vec<Suppression> = Vec::new();
    for a in rust_attributes(&tree) {
        if !matches!(a.path.as_str(), "allow" | "expect") || a.args.is_empty() {
            continue;
        }
        if let Some(last) = out.last_mut().filter(|l| l.offset == a.range.start) {
            last.ids.extend(a.args);
            continue;
        }
        out.push(Suppression {
            offset: a.range.start,
            len: a.range.len(),
            ids: a.args,
            item_start: a.item_start,
        });
    }
    out
}

// frob:ticket 01M9AEMJXGYP2JJP6ZR8XNV0XV
/// Every native suppression in `text` of `language`, in source order.
///
/// Rust `allow`/`expect` come from the parsed attributes; zizmor and eslint markers count only
/// when they sit inside a comment the grammar parses (only the comment's own text is searched),
/// one suppression per line.
// frob:ticket 01MB6VFE572X00Z1AJ7DBQ1YPN
fn scan(language: Option<Language>, text: &str) -> Vec<Suppression> {
    let Some(language) = language else {
        return Vec::new();
    };
    let mut out = if language == Language::Rust {
        rust_suppressions(text)
    } else {
        Vec::new()
    };
    let comments = parse_comment_spans(language, text);
    let mut offset = 0;
    for raw in text.split_inclusive('\n') {
        let line = raw.trim_end_matches(['\n', '\r']);
        let end = offset + line.len();
        let parts: Vec<&str> = comments
            .iter()
            .filter(|c| c.start.max(offset) < c.end.min(end))
            .filter_map(|c| text.get(c.start.max(offset)..c.end.min(end)))
            .collect();
        let ids = marker_ids(&parts);
        if !ids.is_empty() {
            out.push(Suppression {
                offset,
                len: line.len(),
                ids: ids.into_iter().map(str::to_owned).collect(),
                item_start: None,
            });
        }
        offset += raw.len();
    }
    out.sort_by_key(|s| s.offset);
    out
}

/// The rule ids named by the first zizmor or eslint marker among the comment `parts` of one line.
// frob:ticket 01MB6VFE572X00Z1AJ7DBQ1YPN
fn marker_ids<'a>(parts: &[&'a str]) -> Vec<&'a str> {
    parts
        .iter()
        .find_map(|part| {
            let at = part.find("zizmor: ignore")?;
            Some(group(&part[at..], "zizmor: ignore", '[', ']').unwrap_or_default())
        })
        .or_else(|| {
            parts
                .iter()
                .find(|part| part.contains("eslint-disable"))
                .map(|part| eslint_ids(part))
        })
        .unwrap_or_default()
}

/// True when `b` of the mapped rule binds to the item that starts right below the suppression line `s`.
///
/// An attribute sits above its item and may fall outside the item's bound range, so an
/// exception whose range starts after the line, with only attribute or blank lines between, guards it.
fn guards_next_item(
    b: &BoundException,
    rule: &RuleId,
    path: &str,
    s: &Suppression,
    text: &str,
) -> bool {
    let (Some(r), true) = (&b.range, b.path == path && b.exception.rule == *rule) else {
        return false;
    };
    let end = s.offset + s.len;
    if let Some(item) = s.item_start {
        return r.start >= end && r.start <= item;
    }
    r.start >= end
        && text.get(end..r.start).is_some_and(|gap| {
            gap.lines()
                .all(|l| l.trim().is_empty() || l.trim_start().starts_with("#["))
        })
}

/// EXC017 over the repository: suppressions of `bound` ids with no covering exception in `exceptions`.
pub(crate) fn exc017(
    root: &Path,
    graph: &SymbolGraph,
    files: &mut FileInterner,
    bound: &BTreeMap<String, RuleId>,
    exceptions: &[BoundException],
) -> Vec<Finding> {
    if bound.is_empty() {
        return Vec::new();
    }
    let paths: Vec<String> = graph
        .records()
        .filter(|r| matches!(r.symref.target(), Target::File))
        .map(|r| r.symref.path().to_owned())
        .collect();
    let mut out = Vec::new();
    for path in paths {
        if Language::detect(&path).is_none()
            || Path::new(&path)
                .extension()
                .is_some_and(|e| e.eq_ignore_ascii_case("md"))
        {
            continue;
        }
        let full = root.join(&path);
        if std::fs::metadata(&full).map_or(true, |m| m.len() > MAX_BYTES) {
            continue;
        }
        let Ok(text) = gob_walk::read_text_normalized(root, &path) else {
            continue;
        };
        let file = files.intern(&path);
        for s in scan(Language::detect(&path), &text) {
            for id in &s.ids {
                let Some(rule) = bound.get(id) else { continue };
                let probe = Finding::new(
                    rule.clone(),
                    gob_rules::Severity::Error,
                    Some(Span::new(file, range(s.offset, s.len))),
                    "probe",
                    &path,
                );
                let ctx = ExceptionCtx { files };
                if exceptions
                    .iter()
                    .any(|b| b.covers(&probe, &ctx) || guards_next_item(b, rule, &path, &s, &text))
                {
                    continue;
                }
                tracing::debug!(path, id, %rule, "native suppression without exception");
                out.push(finding(
                    &Exc017,
                    probe.span,
                    format!(
                        "native suppression of `{id}` hides {rule} from frob; add `frob:accept {rule} because=\"...\"` or `frob:defer {rule}` at this site"
                    ),
                    &format!("{path}:{id}"),
                ));
            }
        }
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    // frob:ticket 01M9WY708KW3MV9N79D7BKV1ST
    /// The rule ids of each found suppression, in source order.
    fn suppression_ids(found: &[Suppression]) -> Vec<Vec<String>> {
        found.iter().map(|s| s.ids.clone()).collect()
    }

    // frob:tests crates/frob-obligations/src/native.rs::scan
    #[test]
    fn finds_rust_zizmor_and_eslint_suppressions() {
        let text = "#[allow(clippy::a, reason = \"x\")]\nfn f() {}\n  # zizmor: ignore[unpinned-uses, artipacked]\n// eslint-disable-next-line no-eval, no-var -- why\nlet x = 1; // plain\n";
        let rust = scan(Some(Language::Rust), text);
        // The zizmor and eslint lines are not Rust comments of that form, but `// eslint-disable` is a comment.
        assert_eq!(
            suppression_ids(&rust),
            vec![
                vec!["clippy::a".to_owned()],
                vec!["no-eval".to_owned(), "no-var".to_owned()]
            ]
        );
    }

    // frob:ticket 01M9WY708KW3MV9N79D7BKV1ST
    // frob:tests crates/frob-obligations/src/native.rs::scan
    #[test]
    fn finds_a_yaml_zizmor_suppression() {
        let yaml = "on: push\n  # zizmor: ignore[unpinned-uses, artipacked]\n";
        let found = scan(Some(Language::Yaml), yaml);
        assert_eq!(
            suppression_ids(&found),
            vec![vec!["unpinned-uses".to_owned(), "artipacked".to_owned()]]
        );
        assert_eq!(found[0].offset, yaml.find("  # zizmor").unwrap());
    }

    // frob:ticket 01M9A2G2XYHTFZ2SBJXEV82Z3G
    // frob:tests crates/frob-obligations/src/native.rs::scan
    #[test]
    fn a_multi_line_allow_is_one_suppression_and_a_string_is_none() {
        let text = "#[allow(\n    clippy::a,\n    reason = \"x\"\n)]\nfn f() {}\n#[cfg_attr(feature = \"q\", allow(clippy::b))]\nfn g() {}\n";
        let found = scan(Some(Language::Rust), text);
        let ids: Vec<_> = found.iter().map(|s| s.ids.clone()).collect();
        assert_eq!(
            ids,
            vec![vec!["clippy::a".to_owned()], vec!["clippy::b".to_owned()]]
        );
        assert_eq!(found[0].item_start, text.find("fn f"));
        let forged = "const A: &str = \"#[allow(clippy::a)]\";\n// not eslint-disable here\nconst B: &str = \"// eslint-disable-next-line no-eval\";\n";
        assert!(
            scan(Some(Language::Rust), forged)
                .iter()
                .all(|s| s.ids != ["clippy::a"] && s.ids != ["no-eval"])
        );
        let js = "const s = \"// eslint-disable-next-line no-eval\";\n";
        assert!(scan(Some(Language::JavaScript), js).is_empty());
        assert!(scan(None, "#[allow(clippy::a)]").is_empty());
    }

    #[test]
    fn only_id_map_targets_are_bound() {
        let mut stage = ToolStage {
            name: "x".to_owned(),
            def: None,
            command: "x".to_owned(),
            args: Vec::new(),
            timeout_secs: 5,
            fail_on_nonzero: true,
            parser: gob_check::ToolParser::None,
            labels: Vec::new(),
            id_map: BTreeMap::new(),
            min_version: None,
            max_version: None,
            version_args: None,
            optional: false,
            inputs: Vec::new(),
            tier: gob_check::ToolTier::Ticket,
            unscoped_packages: Vec::new(),
            requires: Vec::new(),
        };
        stage.id_map.insert("a".into(), "CI001".into());
        stage.id_map.insert("b".into(), "not a rule".into());
        let bound = bound_ids(&[stage]);
        assert_eq!(bound.len(), 1);
        assert_eq!(bound["a"].as_str(), "CI001");
    }
}
