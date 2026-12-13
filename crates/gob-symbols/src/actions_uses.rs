//! Capability uses of a GitHub Actions workflow: what its `run:` scripts, `uses:` actions and
//! `${{ secrets.* }}` expressions do.
//!
//! The YAML is parsed (tree-sitter), never scanned by spelling. Each use is a [`PathUse`]:
//!
//! - a step's `run:` scalar is shell: it is blanked out of the file around the script (same byte
//!   length, so offsets and rows stay the file's own), every `${{ }}` becomes a `$` expansion, and
//!   the shell command-word resolver ([`crate::shell_uses`]) reads it, so `curl` is `sh.curl`. A
//!   `shell:` other than `bash` / `sh` is an interpreter this scan does not read: `gha.shell.other`;
//! - a non-local `uses:` (an action, a reusable workflow, a `docker://` image) fetches and runs
//!   code the repository does not own: `gha.action`;
//! - a `${{ secrets.* }}` expression reads a secret: `gha.secret`.
//!
//! A `run:` script that does not parse is one computed use, which a consumer reports Unresolved.
//! Not modelled: `defaults.run.shell`, folded (`>`) block scalars read as literal text, quoted
//! scalars' escapes, composite actions defined in the repository.

// frob:ticket 01M9QTR45AEB94EHD9HBD14EVM

use gob_languages::{Language, ParseLimits, ParseResult, parse};
use tree_sitter::Node;

use crate::canon::PathUse;

/// Path of a use of an action, reusable workflow or container image.
pub(crate) const ACTION: &str = "gha.action";
/// Path of a read of a `secrets.*` context value.
pub(crate) const SECRET: &str = "gha.secret";
/// Path of a `run:` executed by an interpreter other than `bash` / `sh`.
pub(crate) const OTHER_SHELL: &str = "gha.shell.other";

/// Every capability use in the workflow `src`, in document order; empty when it does not parse.
pub(crate) fn scan(src: &str) -> Vec<PathUse> {
    let ParseResult::Parsed(tree) = parse(Language::Yaml, src, &ParseLimits::default()) else {
        return Vec::new();
    };
    let mut out = Vec::new();
    visit(&tree.text, tree.root(), &mut out);
    out
}

fn visit(text: &str, node: Node<'_>, out: &mut Vec<PathUse>) {
    match node.kind() {
        "block_mapping" => mapping(text, node, out),
        kind if is_scalar(kind) => secrets(text, node, out),
        _ => {}
    }
    let mut cur = node.walk();
    for c in node.named_children(&mut cur) {
        visit(text, c, out);
    }
}

fn is_scalar(kind: &str) -> bool {
    matches!(
        kind,
        "plain_scalar" | "double_quote_scalar" | "single_quote_scalar" | "block_scalar"
    )
}

/// The innermost scalar under `n`.
fn leaf(n: Node<'_>) -> Option<Node<'_>> {
    if is_scalar(n.kind()) {
        return Some(n);
    }
    let mut cur = n.walk();
    n.named_children(&mut cur).find_map(leaf)
}

/// The `key: value` pairs of one block mapping, as (key text, scalar value).
fn pairs<'t>(text: &'t str, map: Node<'t>) -> Vec<(&'t str, Node<'t>)> {
    let mut cur = map.walk();
    map.named_children(&mut cur)
        .filter(|p| p.kind() == "block_mapping_pair")
        .filter_map(|p| {
            let key = text.get(p.child_by_field_name("key")?.byte_range())?.trim();
            Some((key, leaf(p.child_by_field_name("value")?)?))
        })
        .collect()
}

fn mapping(text: &str, map: Node<'_>, out: &mut Vec<PathUse>) {
    let pairs = pairs(text, map);
    let shell = pairs
        .iter()
        .find(|(k, _)| *k == "shell")
        .and_then(|(_, v)| text.get(v.byte_range()))
        .map(|s| s.trim().trim_matches(['"', '\'']).to_owned());
    for &(key, value) in &pairs {
        match key {
            "uses" => {
                let reference = text
                    .get(value.byte_range())
                    .map_or("", |s| s.trim().trim_matches(['"', '\'']));
                if !reference.is_empty() && !reference.starts_with('.') {
                    out.push(use_at(text, value, ACTION, reference, false));
                }
            }
            "run" => run(text, value, shell.as_deref(), out),
            _ => {}
        }
    }
}

fn use_at(text: &str, at: Node<'_>, path: &str, spelled: &str, computed: bool) -> PathUse {
    PathUse {
        offset: at.start_byte(),
        line: line_of(text, at),
        spelled: spelled.to_owned(),
        path: path.to_owned(),
        call: true,
        dynamic: computed,
        external_root: false,
        computed,
        wildcards: Vec::new(),
        maybe: false,
    }
}

fn line_of(_text: &str, at: Node<'_>) -> u32 {
    u32::try_from(at.start_position().row + 1).unwrap_or(u32::MAX)
}

/// Reads the `run:` scalar `value` as the shell script it holds.
fn run(text: &str, value: Node<'_>, shell: Option<&str>, out: &mut Vec<PathUse>) {
    if let Some(sh) = shell
        && !matches!(sh.split_whitespace().next(), Some("bash" | "sh"))
    {
        out.push(use_at(text, value, OTHER_SHELL, sh, false));
        return;
    }
    let masked = masked_script(text, value);
    match parse(Language::Shell, &masked, &ParseLimits::default()) {
        ParseResult::Parsed(tree) if !tree.root().has_error() => {
            out.extend(crate::shell_uses::scan(&tree.text, tree.root()));
        }
        _ => {
            tracing::debug!(
                line = value.start_position().row + 1,
                "workflow run script not parsed"
            );
            out.push(use_at(text, value, "", "run", true));
        }
    }
}

/// The file text with everything but the script of scalar `value` blanked, `${{ }}` turned into a
/// `$` expansion and a flow scalar's line breaks folded to spaces. Same byte length as `text`.
fn masked_script(text: &str, value: Node<'_>) -> String {
    let mut bytes: Vec<u8> = text
        .bytes()
        .map(|b| if b == b'\n' { b } else { b' ' })
        .collect();
    let range = value.byte_range();
    let raw = text.get(range.clone()).unwrap_or("");
    let (from, to, block) = match value.kind() {
        "block_scalar" => (
            range.start + raw.find('\n').map_or(raw.len(), |i| i + 1),
            range.end,
            true,
        ),
        "double_quote_scalar" | "single_quote_scalar" => {
            (range.start + 1, range.end.saturating_sub(1).max(range.start + 1), false)
        }
        _ => (range.start, range.end, false),
    };
    for (dst, &b) in bytes[from..to].iter_mut().zip(&text.as_bytes()[from..to]) {
        *dst = if b == b'\n' && !block { b' ' } else { b };
    }
    let body = text.get(from..to).unwrap_or("");
    for (start, end, _) in expressions(body) {
        bytes[from + start] = b'$';
        for b in &mut bytes[from + start + 1..from + end] {
            if *b != b'\n' {
                *b = b'_';
            }
        }
    }
    String::from_utf8(bytes).unwrap_or_default()
}

/// Byte ranges and inner text of each `${{ ... }}` in `raw`.
fn expressions(raw: &str) -> Vec<(usize, usize, &str)> {
    let mut out = Vec::new();
    let mut from = 0;
    while let Some(open) = raw[from..].find("${{") {
        let start = from + open;
        let Some(close) = raw[start..].find("}}") else {
            break;
        };
        let end = start + close + 2;
        out.push((start, end, raw[start + 3..end - 2].trim()));
        from = end;
    }
    out
}

/// One `gha.secret` use per `${{ }}` expression of scalar `node` that reads the `secrets` context.
fn secrets(text: &str, node: Node<'_>, out: &mut Vec<PathUse>) {
    let Some(raw) = text.get(node.byte_range()) else {
        return;
    };
    for (start, _, inner) in expressions(raw) {
        if reads_secrets(inner) {
            let mut u = use_at(text, node, SECRET, inner, false);
            u.offset = node.start_byte() + start;
            u.line = u32::try_from(
                text[..u.offset].bytes().filter(|b| *b == b'\n').count() + 1,
            )
            .unwrap_or(u32::MAX);
            out.push(u);
        }
    }
}

/// True when the expression names the `secrets` context as an identifier (not as part of a longer
/// name, a property or a string literal).
fn reads_secrets(expr: &str) -> bool {
    let (mut in_str, mut after_dot) = (false, false);
    let mut word = String::new();
    for c in expr.chars().chain(std::iter::once(' ')) {
        if c == '\'' {
            in_str = !in_str;
            word.clear();
        } else if in_str {
            // inside a string literal: nothing to read
        } else if c.is_ascii_alphanumeric() || matches!(c, '_' | '-') {
            word.push(c);
        } else {
            if word == "secrets" && !after_dot {
                return true;
            }
            word.clear();
            after_dot = c == '.';
        }
    }
    false
}

#[cfg(test)]
mod tests {
    use crate::canon::path_uses;

    fn paths(src: &str) -> Vec<String> {
        path_uses("github-actions", src)
            .into_iter()
            .map(|u| u.path)
            .collect()
    }

    // frob:tests crates/gob-symbols/src/actions_uses.rs::scan
    #[test]
    fn run_scripts_resolve_to_shell_commands_at_file_lines() {
        let src = "jobs:\n  b:\n    steps:\n      - run: |\n          echo hi\n          curl -s https://x | tee out\n";
        let uses = path_uses("github-actions", src);
        let got: Vec<(&str, u32)> = uses.iter().map(|u| (u.path.as_str(), u.line)).collect();
        assert_eq!(got, [("sh.echo", 5), ("sh.curl", 6), ("sh.tee", 6)]);
    }

    // frob:tests crates/gob-symbols/src/actions_uses.rs::scan
    #[test]
    fn external_actions_are_uses_and_local_ones_are_not() {
        let src = "jobs:\n  b:\n    steps:\n      - uses: actions/checkout@v4\n      - uses: ./.github/actions/x\n";
        assert_eq!(paths(src), ["gha.action"]);
    }

    // frob:tests crates/gob-symbols/src/actions_uses.rs::scan
    #[test]
    fn secrets_context_reads_are_uses_but_text_and_properties_are_not() {
        let src = "env:\n  A: ${{ secrets.TOKEN }}\n  B: ${{ github.event.secrets }}\n  C: ${{ 'secrets' }}\n  D: ${{ format('{0}', secrets['k']) }}\n";
        assert_eq!(paths(src), ["gha.secret", "gha.secret"]);
    }

    // frob:tests crates/gob-symbols/src/actions_uses.rs::scan
    #[test]
    fn other_interpreters_and_expression_commands_are_not_clean() {
        let src = "jobs:\n  b:\n    steps:\n      - shell: pwsh\n        run: Get-Date\n      - run: ${{ matrix.cmd }} --go\n";
        let uses = path_uses("github-actions", src);
        assert_eq!(uses[0].path, "gha.shell.other");
        assert!(uses[1].computed, "{uses:?}");
    }

    // frob:tests crates/gob-symbols/src/actions_uses.rs::scan
    #[test]
    fn a_flow_scalar_run_is_one_command_line() {
        let src = "steps:\n  - run: \"rm -rf\n      target\"\n";
        assert_eq!(paths(src), ["sh.rm"]);
    }
}
