//! Command call sites of a PowerShell file.
//!
//! A simple command whose name is one plain word (`Get-ChildItem`, `Write-Host`, a user function,
//! an alias such as `ls`) is a call site: callee = the word as written, byte span of the command.
//! Commands whose output is not the script's own are not recorded: a stage of a pipeline with
//! other stages, a command with a redirection, and one inside `$( )`, `@( )` or `( )`. A command
//! inside a script block (`ForEach-Object { ... }`) is judged by its own statement, not by the
//! pipeline that holds the block. Invocations by `&` or `.`, and names built from a string or a
//! variable (`& $cmd`, `"a$b"`), are dynamic and not recorded.

// frob:ticket 01MA0EJXY1PNPS1CQKY3WQPBAN

use tree_sitter::Node;

use crate::fold::{children, text_of};
use crate::model::{CallSite, LocalBinding};
use crate::symref::Symref;

/// Longest command text kept for diagnostics.
const MAX_TEXT: usize = 96;

/// True when the output of command `n` is captured, piped or redirected.
// frob:ticket 01MA0G56B6WESXD6NHGY64FP7G
fn is_captured(n: Node<'_>) -> bool {
    is_redirected(n) || is_enclosed(n)
}

/// True when command `n` carries a redirection.
// frob:ticket 01MA0G56B6WESXD6NHGY64FP7G
fn is_redirected(n: Node<'_>) -> bool {
    children(n)
        .into_iter()
        .flat_map(children)
        .any(|c| matches!(c.kind(), "redirection" | "redirections"))
}

/// True when command `n` is a stage of a pipeline or sits in `$( )`, `@( )` or `( )` of its statement.
// frob:ticket 01MA0G56B6WESXD6NHGY64FP7G
fn is_enclosed(n: Node<'_>) -> bool {
    let mut cur = n.parent();
    while let Some(p) = cur {
        match p.kind() {
            "pipeline_chain" if children(p).iter().any(|c| c.kind() == "|") => return true,
            "sub_expression" | "parenthesized_expression" | "array_expression" => return true,
            "script_block" | "function_statement" | "program" => return false,
            _ => {}
        }
        cur = p.parent();
    }
    false
}

/// The plain-word name of command `x`, or `None` when it is dynamic.
fn plain_name<'t>(text: &'t str, x: Node<'_>) -> Option<&'t str> {
    let name = children(x)
        .into_iter()
        .find(|c| c.kind() == "command_name")?;
    let word = text_of(text, name);
    let plain =
        name.named_child_count() == 0 && !word.is_empty() && !word.contains(['"', '\'', '$', '`']);
    plain.then_some(word)
}

/// Number of arguments and parameters written after the command name.
fn arg_count(x: Node<'_>) -> usize {
    children(x)
        .into_iter()
        .filter(|c| c.kind() == "command_elements")
        .flat_map(children)
        .filter(|c| c.is_named() && !matches!(c.kind(), "comment" | "command_argument_sep"))
        .count()
}

/// The command text, whitespace collapsed and capped.
// frob:ticket 01MB6H7W72S99NPRKYWEB62ZHY
fn command_text(text: &str, x: Node<'_>) -> String {
    let mut t = text_of(text, x)
        .split_whitespace()
        .collect::<Vec<_>>()
        .join(" ");
    if t.len() > MAX_TEXT {
        let mut cut = MAX_TEXT;
        while !t.is_char_boundary(cut) {
            cut -= 1;
        }
        t.drain(cut..);
    }
    t
}

/// Every uncaptured plain-word simple command under `root`, as caller-less call sites in
/// document order.
pub(crate) fn collect_commands(text: &str, root: Node<'_>) -> Vec<CallSite> {
    let mut out = Vec::new();
    let mut stack = vec![root];
    while let Some(x) = stack.pop() {
        let mut kids = children(x);
        kids.reverse();
        stack.extend(kids);
        if x.kind() != "command" || is_captured(x) {
            continue;
        }
        let Some(callee) = plain_name(text, x) else {
            continue;
        };
        tracing::trace!(
            callee,
            start = x.start_byte(),
            "powershell command recorded"
        );
        out.push(CallSite {
            caller: Symref::file(""),
            callee: callee.to_owned(),
            qualifier: None,
            method: false,
            local: LocalBinding::None,
            in_macro: false,
            receiver: None,
            opaque_qualifier: false,
            macro_exact: None,
            args: Some(arg_count(x)),
            qual_path: Vec::new(),
            bound: Vec::new(),
            line: u32::try_from(x.start_position().row + 1).unwrap_or(u32::MAX),
            text: command_text(text, x),
            start: x.start_byte(),
            end: x.end_byte(),
            body_exact: false,
        });
    }
    out
}
