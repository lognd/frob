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
const EXPECTED: &[Expected] = &[];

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
    Rewrite {
        name: "comment-in-args",
        apply: comment_in_args,
    },
    Rewrite {
        name: "line-continuation",
        apply: line_continuation,
    },
];

/// Rewrites that keep the program's meaning: the callee is reached through an import.
const IMPORTS: &[Rewrite] = &[
    Rewrite {
        name: "alias-import",
        apply: alias_import,
    },
    Rewrite {
        name: "from-import",
        apply: from_import,
    },
    Rewrite {
        name: "submodule-alias",
        apply: submodule_alias,
    },
    Rewrite {
        name: "assign-alias",
        apply: assign_alias,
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
    Rewrite {
        name: "function-string",
        apply: function_string,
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

/// A comment after every opening parenthesis and before every closing one.
// frob:ticket 01M9B4YF6VX3T222FS27WVNT4P
fn comment_in_args(t: &str) -> Option<String> {
    differs(
        t,
        outside_strings(t, |_, c, _| match c {
            '(' => Some("( # note\n    ".to_owned()),
            ')' => Some("\n# note\n)".to_owned()),
            _ => None,
        }),
    )
}

/// A backslash line continuation on both sides of every attribute dot.
// frob:ticket 01M9B4YF6VX3T222FS27WVNT4P
fn line_continuation(t: &str) -> Option<String> {
    differs(
        t,
        outside_strings(t, |p, c, n| {
            let attr = c == '.' && (n.is_alphabetic() || n == '_');
            (attr && (p.is_alphanumeric() || matches!(p, '_' | ')' | ']')))
                .then(|| " \\\n . \\\n ".to_owned())
        }),
    )
}

/// The byte ranges of the first `head.member` of plain names outside a string.
// frob:ticket 01M9B4YF6VX3T222FS27WVNT4P
fn first_member(t: &str) -> Option<(std::ops::Range<usize>, std::ops::Range<usize>)> {
    let name = |c: char| c.is_alphanumeric() || c == '_';
    let mut quote: Option<char> = None;
    let mut prev = ' ';
    for (i, c) in t.char_indices() {
        match quote {
            Some(q) => quote = (c != q || prev == '\\').then_some(q),
            None if c == '"' || c == '\'' => quote = Some(c),
            None if c == '.' && name(prev) => {
                let head_start = t[..i]
                    .char_indices()
                    .rev()
                    .take_while(|(_, h)| name(*h))
                    .last()?
                    .0;
                let rest = &t[i + 1..];
                let len = rest.find(|h: char| !name(h)).unwrap_or(rest.len());
                let before = t[..head_start].chars().next_back().unwrap_or(' ');
                if len > 0 && before != '.' && !t[head_start..i].starts_with(char::is_numeric) {
                    return Some((head_start..i, i + 1..i + 1 + len));
                }
            }
            None => {}
        }
        prev = c;
    }
    None
}

/// The first `head.member` reached through `import head as zz` and written `zz.member`.
// frob:ticket 01M9B4YF6VX3T222FS27WVNT4P
fn alias_import(t: &str) -> Option<String> {
    let (head, _) = first_member(t)?;
    Some(format!(
        "import {} as zz\n{}zz{}",
        &t[head.clone()],
        &t[..head.start],
        &t[head.end..]
    ))
}

/// The first `head.member` reached through `from head import member` and written `member`.
// frob:ticket 01M9B4YF6VX3T222FS27WVNT4P
fn from_import(t: &str) -> Option<String> {
    let (head, member) = first_member(t)?;
    Some(format!(
        "from {} import {}\n{}{}",
        &t[head.clone()],
        &t[member.clone()],
        &t[..head.start],
        &t[member.start..]
    ))
}

/// The first `a.b.c` of plain names outside a string: the ranges of `a.b` and of `c`.
// frob:ticket 01M9B9QPXM08F2S36MA8SDN19W
fn first_submodule(t: &str) -> Option<(std::ops::Range<usize>, std::ops::Range<usize>)> {
    let (head, member) = first_member(t)?;
    let rest = &t[member.end..];
    let inner = rest.strip_prefix('.')?;
    let len = inner.find(|h: char| !(h.is_alphanumeric() || h == '_'))?;
    (len > 0).then(|| {
        let start = member.end + 1;
        (head.start..member.end, start..start + len)
    })
}

/// The first `a.b.c` reached through `import a.b as zz` and written `zz.c`.
// frob:ticket 01M9B9QPXM08F2S36MA8SDN19W
fn submodule_alias(t: &str) -> Option<String> {
    let (module, tail) = first_submodule(t)?;
    Some(format!(
        "import {} as zz
{}zz.{}{}",
        &t[module.clone()],
        &t[..module.start],
        &t[tail.clone()],
        &t[tail.end..]
    ))
}

/// The first `head.member` reached through `import head` and `zz = head`, written `zz.member`.
// frob:ticket 01M9B9QPXM08F2S36MA8SDN19W
fn assign_alias(t: &str) -> Option<String> {
    let (head, _) = first_member(t)?;
    Some(format!(
        "import {0}
zz = {0}
{1}zz{2}",
        &t[head.clone()],
        &t[..head.start],
        &t[head.end..]
    ))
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

/// The text as one string literal assigned to a name inside a function body.
// frob:ticket 01M9BATMDSTXCH688T4FTGSJ2V
fn function_string(t: &str) -> Option<String> {
    Some(indented("def f():", "    ", &string_literal(t)?))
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
        .chain(IMPORTS)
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

/// The (rule, rewrite) pairs of `set` listed in `EXPECTED`, as "RULE rewrite".
// frob:ticket 01MA0G56B6WESXD6NHGY64FP7G
fn listed(set: &[Rewrite]) -> Vec<String> {
    EXPECTED
        .iter()
        .filter(|e| set.iter().any(|r| r.name == e.rewrite))
        .map(|e| format!("{} {}", e.rule, e.rewrite))
        .collect()
}

/// The entries of `xs` that `ys` does not hold.
// frob:ticket 01MA0G56B6WESXD6NHGY64FP7G
fn missing_from<'a>(xs: &'a [String], ys: &[String]) -> Vec<&'a String> {
    xs.iter().filter(|x| !ys.contains(x)).collect()
}

/// Fail on a wrong answer nobody listed and on a listed pair of `set` that now answers right.
// frob:ticket 01MA0G56B6WESXD6NHGY64FP7G
fn judged(set: &[Rewrite], want: bool) {
    let wrong = wrong(set, want);
    let listed = listed(set);
    let new = missing_from(&wrong, &listed);
    let stale = missing_from(&listed, &wrong);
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
fn import_rewrites_keep_every_rule_firing() {
    judged(IMPORTS, true);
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
