//! The PowerShell adapter (fidelity F1): tree-sitter tree to a U term of function units.
//!
//! # Mapping (rho)
//!
//! - The file is a `unit(file, impl)`. Each outermost `function`, `filter` or `workflow`
//!   definition is one `unit(function)` named after it, in its declared spelling; its body is one
//!   `lit` of its source text. Every function is `public`: a script has no visibility. A
//!   `param(...)` block, a parameter list and a nested function are not units.
//! - Commands, aliases and redirections are not units; they are call sites (see
//!   [`crate::powershell_calls`]), not folded into the term.
//! - Command names are case-insensitive: a function keeps the spelling it was declared with and
//!   the call graph resolves a call to it ignoring case.
//! - Syntax errors become `hole(parse-error)` nodes, so the file reads as a partial parse.
//!
//! Aliases (`ls`, `iex`, `curl`, `cat`) are recorded under the name as written; a table that
//! resolves them to cmdlets belongs to the capability scanner, not to this adapter.

// frob:ticket 01MA0EJXY1PNPS1CQKY3WQPBAN

use gob_ir::{NodeId, NodeSpec, Operator, TermError};
use gob_languages::{Language, ParseLimits, ParseResult, grammar_identity, parse};
use tree_sitter::Node;

use crate::adapter::{
    Adapter, CapabilityDecl, ConcreteTree, Fidelity, FileInput, FoldError, Folded, Lang,
};
use crate::fold::{Cx, children, failed_file, finish_tree, text_of};
use crate::model::CallSite;
use crate::pipeline::EXTRACTOR_VERSION;
use crate::powershell_calls::collect_commands;
use crate::symref::Symref;
use crate::view::ATTR_VISIBILITY;

type R<T> = Result<T, TermError>;

/// The adapter tag (`powershell`).
const TAG: &str = "powershell";

/// The PowerShell adapter.
#[derive(Debug, Clone, Copy, Default)]
pub struct PowerShellAdapter;

impl Adapter for PowerShellAdapter {
    fn language(&self) -> &'static str {
        TAG
    }

    fn identity(&self) -> String {
        format!(
            "gob-symbols/v{EXTRACTOR_VERSION}/{}",
            grammar_identity(Language::PowerShell)
        )
    }

    fn fidelity(&self) -> Fidelity {
        gob_caps::lang_fidelity(Lang::PowerShell)
    }

    fn capabilities(&self) -> CapabilityDecl {
        CapabilityDecl::for_lang(Lang::PowerShell)
    }

    fn parse(&self, text: &str, limits: &ParseLimits) -> ConcreteTree {
        match parse(Language::PowerShell, text, limits) {
            ParseResult::Parsed(t) => ConcreteTree::Parsed(t),
            ParseResult::Unresolved(u) => {
                tracing::debug!(reason = ?u.reason, "powershell file not parsed");
                ConcreteTree::Unparsed(u.reason)
            }
        }
    }

    fn fold(&self, tree: &ConcreteTree, input: &FileInput<'_>) -> Result<Folded, FoldError> {
        match tree {
            ConcreteTree::Parsed(t) => fold_tree(&t.text, t.root(), input),
            ConcreteTree::Unparsed(reason) => failed_file(input, TAG, *reason),
            ConcreteTree::Leaf | ConcreteTree::Source(_) => failed_file(
                input,
                TAG,
                gob_languages::UnresolvedReason::GrammarUnavailable,
            ),
        }
    }
}

/// True when `path` is a PowerShell script or module (`.ps1` or `.psm1`, any case).
pub fn is_powershell_path(path: &str) -> bool {
    std::path::Path::new(path)
        .extension()
        .is_some_and(|e| e.eq_ignore_ascii_case("ps1") || e.eq_ignore_ascii_case("psm1"))
}

/// One outermost declaration or stray fragment found in a file.
enum Item<'t> {
    /// A `function`, `filter` or `workflow` definition and its name node.
    Function(Node<'t>, Node<'t>),
    /// A syntax error or a missing token.
    Broken(Node<'t>),
}

/// Every outermost function definition and syntax error under `root`, in source order.
///
/// A function nested in a function belongs to the outer one.
fn items(root: Node<'_>) -> Vec<Item<'_>> {
    let mut out = Vec::new();
    let mut stack = vec![root];
    while let Some(n) = stack.pop() {
        if n.kind() == "function_statement" {
            let name = children(n)
                .into_iter()
                .find(|c| c.kind() == "function_name");
            if let Some(name) = name {
                out.push(Item::Function(n, name));
                continue;
            }
        }
        if n.kind() == "ERROR" || n.is_missing() {
            out.push(Item::Broken(n));
            continue;
        }
        let mut kids = children(n);
        kids.reverse();
        stack.extend(kids);
    }
    out
}

/// Folds a parsed PowerShell file into one unit per function definition.
fn fold_tree(text: &str, root: Node<'_>, input: &FileInput<'_>) -> Result<Folded, FoldError> {
    let mut cx = Cx::new(input.path, TAG, text);
    let mut kids = Vec::new();
    let mut owners: Vec<(NodeId, usize, usize)> = Vec::new();
    for item in items(root) {
        match item {
            Item::Function(n, name) => {
                let id = unit(&mut cx, text, n, text_of(text, name))?;
                owners.push((id, n.start_byte(), n.end_byte()));
                kids.push(id);
            }
            Item::Broken(n) => kids.push(cx.hole(n)?),
        }
    }
    let (mut folded, by_node) = finish_tree(cx, &kids, input, TAG)?;
    for site in collect_commands(text, root) {
        let owner = owners
            .iter()
            .find(|(_, from, to)| *from <= site.start && site.end <= *to);
        let caller = match owner {
            Some((id, _, _)) => match by_node.get(id) {
                Some(sym) => sym.clone(),
                None => continue,
            },
            None => Symref::file(input.path),
        };
        folded.file.calls.push(CallSite { caller, ..site });
    }
    tracing::debug!(
        path = input.path,
        calls = folded.file.calls.len(),
        symbols = folded.file.symbols.len(),
        "powershell file folded"
    );
    Ok(folded)
}

/// One function unit spanning `n` whose body is its source text.
fn unit(cx: &mut Cx<'_>, text: &str, n: Node<'_>, name: &str) -> R<NodeId> {
    let body = cx.lit("text", text_of(text, n), n)?;
    let spec = NodeSpec::new(Operator::unit("function", "impl"), cx.node_loc(n))
        .named(name)
        .attr(ATTR_VISIBILITY, "public");
    cx.add(spec, &[body])
}
