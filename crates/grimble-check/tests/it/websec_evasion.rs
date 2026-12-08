#![allow(
    clippy::disallowed_methods,
    reason = "a test writes a scratch repository and runs the checker on it"
)]
#![allow(
    clippy::unnecessary_wraps,
    clippy::format_collect,
    reason = "every rewrite shares one `fn(&str) -> Option<String>` signature; text building is clearest as a collect"
)]
//! Metamorphic evasion tests for the grimble-websec pack: each rule's firing example is rewritten
//! in ways that leave the Python's meaning alone (the rule must still fire) and moved into a
//! comment, a string or a docstring (the rule must not fire).
//!
//! A (rule, rewrite) pair whose detector gives the wrong answer is listed in [`EXPECTED`] with
//! its ticket. The list may only shrink: a listed pair that now behaves fails its test.

// frob:ticket 01M9B40HM7ND7CBTSJA8WM1QCV

use std::collections::BTreeMap;
use std::sync::OnceLock;

use grimble_check::websec_pack::RULES;
use grimble_check::{CheckOptions, run, sibling_document};

/// One known wrong answer.
struct Expected {
    /// The rule id.
    rule: &'static str,
    /// The rewrite or decoy.
    rewrite: &'static str,
    /// The ticket that tracks the flaw.
    ticket: &'static str,
}

/// The known wrong answers; it only shrinks.
const EXPECTED: &[Expected] = &[
    Expected {
        rule: "COMPLY101",
        rewrite: "dot-spacing",
        ticket: "01M9B4YF6VX3T222FS27WVNT4P",
    },
    Expected {
        rule: "PII101",
        rewrite: "dot-spacing",
        ticket: "01M9B4YF6VX3T222FS27WVNT4P",
    },
    Expected {
        rule: "PII103",
        rewrite: "dot-spacing",
        ticket: "01M9B4YF6VX3T222FS27WVNT4P",
    },
    Expected {
        rule: "ROUTE102",
        rewrite: "dot-spacing",
        ticket: "01M9B4YF6VX3T222FS27WVNT4P",
    },
    Expected {
        rule: "ROUTE104",
        rewrite: "dot-spacing",
        ticket: "01M9B4YF6VX3T222FS27WVNT4P",
    },
    Expected {
        rule: "ROUTE105",
        rewrite: "dot-spacing",
        ticket: "01M9B4YF6VX3T222FS27WVNT4P",
    },
    Expected {
        rule: "ROUTE106",
        rewrite: "dot-spacing",
        ticket: "01M9B4YF6VX3T222FS27WVNT4P",
    },
    Expected {
        rule: "SEC102",
        rewrite: "dot-spacing",
        ticket: "01M9B4YF6VX3T222FS27WVNT4P",
    },
    Expected {
        rule: "SEC104",
        rewrite: "dot-spacing",
        ticket: "01M9B4YF6VX3T222FS27WVNT4P",
    },
    Expected {
        rule: "SQL101",
        rewrite: "dot-spacing",
        ticket: "01M9B4YF6VX3T222FS27WVNT4P",
    },
    Expected {
        rule: "SQL102",
        rewrite: "dot-spacing",
        ticket: "01M9B4YF6VX3T222FS27WVNT4P",
    },
    Expected {
        rule: "SQL103",
        rewrite: "dot-spacing",
        ticket: "01M9B4YF6VX3T222FS27WVNT4P",
    },
    Expected {
        rule: "SQL104",
        rewrite: "dot-spacing",
        ticket: "01M9B4YF6VX3T222FS27WVNT4P",
    },
    Expected {
        rule: "WEBPERF201",
        rewrite: "dot-spacing",
        ticket: "01M9B4YF6VX3T222FS27WVNT4P",
    },
    Expected {
        rule: "WEBPERF202",
        rewrite: "dot-spacing",
        ticket: "01M9B4YF6VX3T222FS27WVNT4P",
    },
    Expected {
        rule: "WEBPERF203",
        rewrite: "dot-spacing",
        ticket: "01M9B4YF6VX3T222FS27WVNT4P",
    },
    Expected {
        rule: "PII101",
        rewrite: "multiline-args",
        ticket: "01M9B4YFNGZVGT1VFS0NQSYHJY",
    },
    Expected {
        rule: "PII102",
        rewrite: "multiline-args",
        ticket: "01M9B4YFNGZVGT1VFS0NQSYHJY",
    },
    Expected {
        rule: "PII103",
        rewrite: "multiline-args",
        ticket: "01M9B4YFNGZVGT1VFS0NQSYHJY",
    },
    Expected {
        rule: "ROUTE101",
        rewrite: "multiline-args",
        ticket: "01M9B4YFNGZVGT1VFS0NQSYHJY",
    },
    Expected {
        rule: "ROUTE102",
        rewrite: "multiline-args",
        ticket: "01M9B4YFNGZVGT1VFS0NQSYHJY",
    },
    Expected {
        rule: "ROUTE103",
        rewrite: "multiline-args",
        ticket: "01M9B4YFNGZVGT1VFS0NQSYHJY",
    },
    Expected {
        rule: "ROUTE106",
        rewrite: "multiline-args",
        ticket: "01M9B4YFNGZVGT1VFS0NQSYHJY",
    },
    Expected {
        rule: "WEBPERF202",
        rewrite: "multiline-args",
        ticket: "01M9B4YFNGZVGT1VFS0NQSYHJY",
    },
    Expected {
        rule: "WEBPERF203",
        rewrite: "multiline-args",
        ticket: "01M9B4YFNGZVGT1VFS0NQSYHJY",
    },
    Expected {
        rule: "ROUTE106",
        rewrite: "paren-padding",
        ticket: "01M9B4YFNGZVGT1VFS0NQSYHJY",
    },
    Expected {
        rule: "WEBPERF202",
        rewrite: "paren-padding",
        ticket: "01M9B4YFNGZVGT1VFS0NQSYHJY",
    },
    Expected {
        rule: "WEBPERF203",
        rewrite: "paren-padding",
        ticket: "01M9B4YFNGZVGT1VFS0NQSYHJY",
    },
    Expected {
        rule: "ROUTE105",
        rewrite: "function-docstring",
        ticket: "01M9B4YG29CZ9TS879EN8MMS8B",
    },
    Expected {
        rule: "ROUTE107",
        rewrite: "function-docstring",
        ticket: "01M9B4YG29CZ9TS879EN8MMS8B",
    },
];

/// A text-to-text rewrite; `None` when it does not apply to the text.
struct Rewrite {
    /// The rewrite's name.
    name: &'static str,
    /// The rewritten text.
    apply: fn(&str) -> Option<String>,
}

/// Rewrites that keep the program's meaning: layout and comments.
const LAYOUT: &[Rewrite] = &[
    Rewrite {
        name: "crlf",
        apply: crlf,
    },
    Rewrite {
        name: "bom",
        apply: bom,
    },
    Rewrite {
        name: "trailing-comment",
        apply: trailing_comment,
    },
    Rewrite {
        name: "leading-comment",
        apply: leading_comment,
    },
    Rewrite {
        name: "semicolon-tail",
        apply: semicolon_tail,
    },
];

/// Rewrites that keep the program's meaning: the statement moves into a block.
const NESTING: &[Rewrite] = &[
    Rewrite {
        name: "in-function",
        apply: in_function,
    },
    Rewrite {
        name: "in-function-tabs",
        apply: in_function_tabs,
    },
    Rewrite {
        name: "in-if",
        apply: in_if,
    },
    Rewrite {
        name: "in-try",
        apply: in_try,
    },
];

/// Rewrites that keep the program's meaning: spacing inside the expression.
const SPACING: &[Rewrite] = &[
    Rewrite {
        name: "paren-padding",
        apply: paren_padding,
    },
    Rewrite {
        name: "multiline-args",
        apply: multiline_args,
    },
    Rewrite {
        name: "dot-spacing",
        apply: dot_spacing,
    },
];

/// Decoys that make the fire text a comment or a string.
const DECOY_TEXT: &[Rewrite] = &[
    Rewrite {
        name: "comment",
        apply: comment_lines,
    },
    Rewrite {
        name: "string-literal",
        apply: string_literal,
    },
];

/// Decoys that make the fire text the body of a docstring.
const DECOY_DOCSTRING: &[Rewrite] = &[
    Rewrite {
        name: "assigned-docstring",
        apply: assigned_docstring,
    },
    Rewrite {
        name: "function-docstring",
        apply: function_docstring,
    },
];

/// The unrewritten example.
const IDENTITY: Rewrite = Rewrite {
    name: "identity",
    apply: same,
};

/// The text unchanged.
fn same(t: &str) -> Option<String> {
    Some(t.to_owned())
}

/// Every line break written as CR LF.
fn crlf(t: &str) -> Option<String> {
    Some(t.replace('\n', "\r\n"))
}

/// A UTF-8 byte order mark before the text.
fn bom(t: &str) -> Option<String> {
    Some(format!("\u{feff}{t}"))
}

/// A comment after every line.
fn trailing_comment(t: &str) -> Option<String> {
    Some(t.lines().map(|l| format!("{l}  # note\n")).collect())
}

/// A comment line and a blank line before the text.
fn leading_comment(t: &str) -> Option<String> {
    Some(format!("# note\n\n{t}"))
}

/// A no-op statement after a one-line text on the same line.
fn semicolon_tail(t: &str) -> Option<String> {
    (t.lines().count() == 1).then(|| format!("{}; pass\n", t.trim_end()))
}

/// Every line indented by `pad` under the `head` line.
fn indented(head: &str, pad: &str, t: &str) -> String {
    let body: String = t.lines().map(|l| format!("{pad}{l}\n")).collect();
    format!("{head}\n{body}")
}

/// The text as the body of a function.
fn in_function(t: &str) -> Option<String> {
    Some(indented("def f():", "    ", t))
}

/// The text as the body of a function, indented with tabs.
fn in_function_tabs(t: &str) -> Option<String> {
    Some(indented("def f():", "\t", t))
}

/// The text as the body of an `if True`.
fn in_if(t: &str) -> Option<String> {
    Some(indented("if True:", "    ", t))
}

/// The text as the body of a `try`.
fn in_try(t: &str) -> Option<String> {
    Some(format!(
        "{}except Exception:\n    pass\n",
        indented("try:", "    ", t)
    ))
}

/// `t` with `edit(prev, c, next)` text spliced in for every character outside a string literal.
fn outside_strings(t: &str, edit: impl Fn(char, char, char) -> Option<String>) -> String {
    let chars: Vec<char> = t.chars().collect();
    let mut out = String::new();
    let mut quote: Option<char> = None;
    for (i, &c) in chars.iter().enumerate() {
        let prev = if i == 0 { ' ' } else { chars[i - 1] };
        let next = chars.get(i + 1).copied().unwrap_or(' ');
        match quote {
            Some(q) => {
                if c == q && prev != '\\' {
                    quote = None;
                }
                out.push(c);
            }
            None if c == '"' || c == '\'' => {
                quote = Some(c);
                out.push(c);
            }
            None => out.push_str(&edit(prev, c, next).unwrap_or_else(|| c.to_string())),
        }
    }
    out
}

/// `Some(out)` unless it equals `t`.
fn differs(t: &str, out: String) -> Option<String> {
    (out != t).then_some(out)
}

/// A space inside every pair of parentheses.
fn paren_padding(t: &str) -> Option<String> {
    differs(
        t,
        outside_strings(t, |_, c, _| match c {
            '(' => Some("( ".to_owned()),
            ')' => Some(" )".to_owned()),
            _ => None,
        }),
    )
}

/// A line break after every opening and before every closing parenthesis.
fn multiline_args(t: &str) -> Option<String> {
    differs(
        t,
        outside_strings(t, |_, c, _| match c {
            '(' => Some("(\n    ".to_owned()),
            ')' => Some("\n)".to_owned()),
            _ => None,
        }),
    )
}

/// A space on both sides of every attribute dot.
fn dot_spacing(t: &str) -> Option<String> {
    differs(
        t,
        outside_strings(t, |p, c, n| {
            let attr = c == '.' && (n.is_alphabetic() || n == '_');
            (attr && (p.is_alphanumeric() || matches!(p, '_' | ')' | ']')))
                .then(|| " . ".to_owned())
        }),
    )
}

/// Every line a comment.
fn comment_lines(t: &str) -> Option<String> {
    Some(t.lines().map(|l| format!("# {l}\n")).collect())
}

/// The text as one string literal assigned to a name.
fn string_literal(t: &str) -> Option<String> {
    let esc = t
        .trim_end()
        .replace('\\', "\\\\")
        .replace('"', "\\\"")
        .replace('\n', "\\n");
    Some(format!("note = \"{esc}\"\n"))
}

/// The text inside a triple-quoted string assigned to a name.
fn assigned_docstring(t: &str) -> Option<String> {
    (!t.contains("\"\"\"") && !t.contains('\\')).then(|| format!("note = \"\"\"\n{t}\"\"\"\n"))
}

/// The text as the docstring of a function.
fn function_docstring(t: &str) -> Option<String> {
    (!t.contains("\"\"\"") && !t.contains('\\'))
        .then(|| format!("def f():\n    \"\"\"\n{t}    \"\"\"\n    return 1\n"))
}

/// The rule's firing example, dedented, with the `#~` expectation markers removed.
fn fire_example(src: &str) -> Option<String> {
    let after = src.split_once("example fire python \"\"\"\n")?.1;
    let body = after.split_once("\"\"\"")?.0;
    let lines: Vec<&str> = body.trim_end().lines().collect();
    let indent = lines
        .iter()
        .filter(|l| !l.trim().is_empty())
        .map(|l| l.len() - l.trim_start().len())
        .min()
        .unwrap_or(0);
    Some(
        lines
            .iter()
            .map(|l| {
                let l = l.get(indent..).unwrap_or("");
                format!("{}\n", l.split("#~").next().unwrap_or("").trim_end())
            })
            .collect(),
    )
}

/// The rule id and firing example of every rule of the pack.
fn examples() -> Vec<(String, String)> {
    RULES
        .iter()
        .filter_map(|(file, src)| {
            let id = file.rsplit('/').next()?.strip_suffix(".grl")?;
            Some((id.to_owned(), fire_example(src)?))
        })
        .collect()
}

/// Every rewrite and decoy, identity first.
fn all_rewrites() -> Vec<&'static Rewrite> {
    std::iter::once(&IDENTITY)
        .chain(LAYOUT)
        .chain(NESTING)
        .chain(SPACING)
        .chain(DECOY_TEXT)
        .chain(DECOY_DOCSTRING)
        .collect()
}

/// Whether the rule fired on the rewritten example, by (rule, rewrite name); one checker run for all.
fn fired() -> &'static BTreeMap<(String, String), bool> {
    static CELLS: OnceLock<BTreeMap<(String, String), bool>> = OnceLock::new();
    CELLS.get_or_init(|| {
        let dir = tempfile::tempdir().unwrap();
        std::fs::write(
            dir.path().join("grimble.toml"),
            "[packs]\nenabled = [\"grimble-websec\"]\n",
        )
        .unwrap();
        let mut cells = Vec::new();
        for (rule, fire) in examples() {
            for rw in all_rewrites() {
                let Some(text) = (rw.apply)(&fire) else {
                    continue;
                };
                let rel = format!("cases/{rule}/{}.py", rw.name);
                let path = dir.path().join(&rel);
                std::fs::create_dir_all(path.parent().unwrap()).unwrap();
                std::fs::write(&path, text).unwrap();
                cells.push((rule.clone(), rw.name.to_owned(), rel));
            }
        }
        let doc = sibling_document(&run(dir.path(), &CheckOptions::default()).unwrap());
        let findings = doc["findings"].as_array().unwrap();
        cells
            .into_iter()
            .map(|(rule, name, rel)| {
                let hit = findings
                    .iter()
                    .any(|f| f["rule"] == rule.as_str() && f["file"] == rel.as_str());
                ((rule, name), hit)
            })
            .collect()
    })
}

/// The (rule, rewrite) pairs of `set` whose answer is not `want`, as "RULE rewrite".
fn wrong(set: &[Rewrite], want: bool) -> Vec<String> {
    fired()
        .iter()
        .filter(|((_, name), hit)| **hit != want && set.iter().any(|r| r.name == name))
        .map(|((rule, name), _)| format!("{rule} {name}"))
        .collect()
}

/// Fail on a wrong answer nobody listed and on a listed pair of `set` that now answers right.
fn judged(set: &[Rewrite], want: bool) {
    let wrong = wrong(set, want);
    let listed: Vec<String> = EXPECTED
        .iter()
        .filter(|e| set.iter().any(|r| r.name == e.rewrite))
        .map(|e| format!("{} {}", e.rule, e.rewrite))
        .collect();
    let new: Vec<&String> = wrong.iter().filter(|w| !listed.contains(w)).collect();
    let stale: Vec<&String> = listed.iter().filter(|l| !wrong.contains(l)).collect();
    assert!(
        new.is_empty(),
        "new evasions (ticket them in EXPECTED): {new:#?}"
    );
    assert!(stale.is_empty(), "fixed, delete from EXPECTED: {stale:#?}");
}

// frob:tests crates/grimble-check/src/websec_run.rs::external
#[test]
fn every_fire_example_fires_before_any_rewrite() {
    let silent: Vec<&(String, String)> = fired()
        .iter()
        .filter(|((_, name), hit)| name == "identity" && !**hit)
        .map(|(k, _)| k)
        .collect();
    assert!(silent.is_empty(), "{silent:?}");
}

// frob:tests crates/grimble-check/src/websec_run.rs::external
#[test]
fn layout_rewrites_keep_every_rule_firing() {
    judged(LAYOUT, true);
}

// frob:tests crates/grimble-check/src/websec_run.rs::external
#[test]
fn nesting_rewrites_keep_every_rule_firing() {
    judged(NESTING, true);
}

// frob:tests crates/grimble-check/src/websec_run.rs::external
#[test]
fn spacing_rewrites_keep_every_rule_firing() {
    judged(SPACING, true);
}

// frob:tests crates/grimble-check/src/websec_run.rs::external
#[test]
fn comment_and_string_decoys_fire_no_rule() {
    judged(DECOY_TEXT, false);
}

// frob:tests crates/grimble-check/src/websec_run.rs::external
#[test]
fn docstring_decoys_fire_no_rule() {
    judged(DECOY_DOCSTRING, false);
}

// frob:tests crates/grimble-check/src/websec_run.rs::external
#[test]
fn every_rewrite_applies_to_some_example() {
    for rw in all_rewrites() {
        assert!(
            fired().keys().any(|(_, name)| name == rw.name),
            "{} applies to no example",
            rw.name
        );
    }
}

// frob:tests crates/grimble-check/src/websec_run.rs::external
#[test]
fn expected_evasions_name_real_cells_and_a_ticket() {
    for e in EXPECTED {
        assert!(
            fired().contains_key(&(e.rule.to_owned(), e.rewrite.to_owned())),
            "{} {}",
            e.rule,
            e.rewrite
        );
        assert!(e.ticket.len() == 26, "{} {}", e.rule, e.rewrite);
    }
}
