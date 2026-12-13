//! Swallowed-error sites: `ERR001`, `ERR002` and `ERR003` (lint catalogue row K01).
//!
//! Discovery runs through the universal model (`gob_symbols::model_of_source_at`): handlers are
//! the `except_clause` / `catch_clause` nodes, a Rust `Err(..) => ..` arm is a `bind(pattern)`,
//! an `if let Err(..)` is an `if_expression`, a `let _ = ..` is a `bind(let)` whose rhs is an
//! `apply`, and the functions that declare fallibility are `unit(function|method)` nodes. The
//! judgements the model cannot express yet are made on the parsed tree node of the handler
//! (its caught type, filter and body statements), never on re-tokenised text. Only whether a
//! Rust signature returns a `Result` stays on the text of the node's span (see
//! docs/design/grimble/lint-classification.md section 3).

// frob:ticket 01M4D956T20WN96P7A3K4B9CKF

use std::collections::BTreeMap;

use gob_ir::{Location, NodeId, Operator, Term, Universal};
use gob_languages::{Language, ParseLimits, ParseResult, parse};
use gob_symbols::model_of_source_checked;
use gob_text::TextRange;
use tree_sitter::Node;

use crate::effect::node_at;
use crate::res::text;

/// Which swallowed-error shape a site is.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub enum Kind {
    /// `ERR001`: a catch-all handler with an empty body.
    EmptyHandler,
    /// `ERR002`: the result of a fallible call is bound to `_` and dropped.
    DiscardedResult,
    /// `ERR003`: a catch-all handler with a body that neither rethrows nor logs.
    SilentCatchAll,
}

impl Kind {
    /// The rule id this kind belongs to.
    pub fn rule_id(self) -> &'static str {
        match self {
            Self::EmptyHandler => "ERR001",
            Self::DiscardedResult => "ERR002",
            Self::SilentCatchAll => "ERR003",
        }
    }
}

/// How sure the scan is that the site is a real swallowed error.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Certainty {
    /// The syntax decides it.
    Certain,
    /// The callee's fallibility is not visible in the file, so the site cannot be decided.
    Unknown,
}

/// One swallowed-error site.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Site {
    /// The shape found.
    pub kind: Kind,
    /// The handler or statement, as byte offsets in the scanned text.
    pub range: TextRange,
    /// Whether the syntax alone decides it.
    pub certainty: Certainty,
}

/// Why a file could not be scanned.
#[derive(Debug, thiserror::Error)]
pub enum ScanError {
    /// The file did not parse within the limits, or its grammar is not built in.
    #[error("E-ERR-PARSE: {0}")]
    Parse(String),
    /// The universal model of the file could not be built (an adapter bug).
    #[error("E-ERR-MODEL: {0}")]
    Model(String),
}

// frob:ticket 01M9PN9R864ENY3KGX5VNMXW2W
/// The adapter path whose extension selects the fold for `language`, if a detector exists.
fn model_path(language: Language) -> Option<&'static str> {
    match language {
        Language::Rust => Some("model.rs"),
        Language::Python => Some("model.py"),
        Language::TypeScript => Some("err.ts"),
        Language::Tsx => Some("err.tsx"),
        Language::JavaScript => Some("err.js"),
        Language::Jsx => Some("err.jsx"),
        Language::CSharp => Some("model.cs"),
        _ => None,
    }
}

/// A node of the universal term with the text its span covers.
#[derive(Clone, Copy)]
struct Span<'t> {
    range: TextRange,
    text: &'t str,
}

/// The span of node `id` in `text`, if it carries a text location that slices `text`.
fn span_of<'t>(term: &Term, id: NodeId, text: &'t str) -> Option<Span<'t>> {
    let Location::Text { range, .. } = term.node(id).location() else {
        return None;
    };
    let slice = text.get(u32::from(range.start()) as usize..u32::from(range.end()) as usize)?;
    Some(Span {
        range: *range,
        text: slice,
    })
}

/// Every swallowed-error site of `text` parsed as `language`, in source order.
///
/// A language without a detector yields no sites. Source with syntax errors is still scanned.
///
/// # Errors
///
/// [`ScanError`] when the universal model cannot be built.
// frob:ticket 01M9H5YCSAN41MXX1TAR4HQNZB
pub fn scan(language: Language, text: &str) -> Result<Vec<Site>, ScanError> {
    let Some(path) = model_path(language) else {
        return Ok(Vec::new());
    };
    let model = model_of_source_checked(path, text).map_err(|e| ScanError::Model(e.to_string()))?;
    let term = model.term();
    let tree = match parse(language, text, &ParseLimits::default()) {
        ParseResult::Parsed(tree) => tree,
        ParseResult::Unresolved(u) => return Err(ScanError::Parse(u.reason.to_string())),
    };
    let mut sites = if language == Language::Rust {
        rust_sites(term, text, tree.root())
    } else {
        handler_sites(language, term, text, tree.root())
    };
    sites.sort_by_key(|s| (s.range.start(), s.kind));
    sites.dedup();
    tracing::debug!(
        language = language.name(),
        sites = sites.len(),
        "error sites scanned"
    );
    Ok(sites)
}

/// The Python, TypeScript or C# handlers of the model that swallow the error.
// frob:ticket 01M9H5YCSAN41MXX1TAR4HQNZB
fn handler_sites(language: Language, term: &Term, text: &str, root: Node<'_>) -> Vec<Site> {
    term.ids()
        .filter_map(|id| match term.node(id).op() {
            Operator::Adapter(a) if matches!(a.name.as_str(), "except_clause" | "catch_clause") => {
                Some((id, a.name.clone()))
            }
            _ => None,
        })
        .filter_map(|(id, kind)| {
            let sp = span_of(term, id, text)?;
            let (start, end) = (u32::from(sp.range.start()), u32::from(sp.range.end()));
            let node = node_at(root, start as usize, end as usize, &kind)?;
            handler_site(language, sp, node, text)
        })
        .collect()
}

fn site(kind: Kind, sp: Span<'_>, certainty: Certainty) -> Site {
    Site {
        kind,
        range: sp.range,
        certainty,
    }
}

/// The body block of a handler node: its last named child that is a block.
// frob:ticket 01M9H5YCSAN41MXX1TAR4HQNZB
fn handler_body(handler: Node<'_>) -> Option<Node<'_>> {
    let mut cursor = handler.walk();
    handler
        .named_children(&mut cursor)
        .filter(|c| matches!(c.kind(), "block" | "statement_block"))
        .last()
}

/// The named children of `node` that are not comments.
// frob:ticket 01M9H5YCSAN41MXX1TAR4HQNZB
// frob:ticket 01M9R5JN9S39DFBHPX9P9DKTGQ
fn code_children(node: Node<'_>) -> Vec<Node<'_>> {
    let mut cursor = node.walk();
    node.named_children(&mut cursor)
        .filter(|c| !matches!(c.kind(), "comment" | "line_comment" | "block_comment"))
        .collect()
}

/// True when the exception type named by a handler is the root of the hierarchy.
// frob:ticket 01M9H5YCSAN41MXX1TAR4HQNZB
fn is_root_type(name: &str) -> bool {
    matches!(name, "Exception" | "BaseException" | "System.Exception")
}

/// True when the handler node catches everything.
// frob:ticket 01M9H5YCSAN41MXX1TAR4HQNZB
fn catch_all(language: Language, handler: Node<'_>, src: &str) -> bool {
    match language {
        Language::Python => {
            let caught = code_children(handler)
                .into_iter()
                .find(|c| !matches!(c.kind(), "block"));
            // `except E as e` wraps the type in an `as_pattern`; its first child is the type.
            let ty = caught.map(|c| match c.kind() {
                "as_pattern" => c.named_child(0).unwrap_or(c),
                _ => c,
            });
            ty.is_none_or(|t| is_root_type(text(t, src)))
        }
        Language::CSharp => {
            let kids = code_children(handler);
            if kids.iter().any(|c| c.kind() == "catch_filter_clause") {
                return false;
            }
            kids.iter()
                .find(|c| c.kind() == "catch_declaration")
                .and_then(|d| d.child_by_field_name("type"))
                .is_none_or(|t| is_root_type(text(t, src)))
        }
        l => crate::lang::script_family(l),
    }
}

/// True when `stmt` does nothing: `pass`, a bare `...`, or an empty statement.
// frob:ticket 01M9H5YCSAN41MXX1TAR4HQNZB
fn is_noop(stmt: Node<'_>) -> bool {
    match stmt.kind() {
        "pass_statement" | "empty_statement" => true,
        "expression_statement" => stmt.named_child(0).is_some_and(|c| c.kind() == "ellipsis"),
        _ => false,
    }
}

/// Words that start with `log` without being logging (`login`, `logout`, `logic`).
const NOT_LOGGING: &[&str] = &[
    "login", "logout", "logon", "logic", "logo", "logistic", "logar",
];

/// True when a name reports the error: a logger, console or tracing call, or a panic.
// frob:ticket 01M9M05EK60ZNEGPC43JAMQ4WK
fn reports_error(name: &str) -> bool {
    let lower = name.to_ascii_lowercase();
    let t = lower.trim_start_matches('_');
    (t.starts_with("log") && !NOT_LOGGING.iter().any(|w| t.starts_with(w)))
        || matches!(
            t,
            "console" | "tracing" | "eprintln" | "eprint" | "trace" | "panic"
        )
}

/// True when the subtree of `node` throws, or names a logger, console or tracer.
// frob:ticket 01M9H5YCSAN41MXX1TAR4HQNZB
fn rethrows_or_logs(node: Node<'_>, src: &str) -> bool {
    if matches!(
        node.kind(),
        "raise_statement" | "throw_statement" | "throw_expression"
    ) {
        return true;
    }
    if node.kind().ends_with("identifier") && reports_error(text(node, src)) {
        return true;
    }
    let mut cursor = node.walk();
    node.named_children(&mut cursor)
        .any(|c| rethrows_or_logs(c, src))
}

/// The site of one Python, TypeScript or C# handler, if it swallows the error.
// frob:ticket 01M9H5YCSAN41MXX1TAR4HQNZB
fn handler_site(language: Language, sp: Span<'_>, handler: Node<'_>, src: &str) -> Option<Site> {
    if !catch_all(language, handler, src) {
        return None;
    }
    let statements = handler_body(handler).map(code_children).unwrap_or_default();
    if statements.iter().all(|s| is_noop(*s)) {
        Some(site(Kind::EmptyHandler, sp, Certainty::Certain))
    } else if !statements.iter().any(|s| rethrows_or_logs(*s, src)) {
        Some(site(Kind::SilentCatchAll, sp, Certainty::Certain))
    } else {
        None
    }
}

/// Whether a function name is known to return a `Result` in this file.
#[derive(Clone, Copy, PartialEq, Eq)]
enum Declared {
    Fallible,
    Infallible,
    Mixed,
}

/// Standard-library calls whose result is a `Result` whichever type they are called on.
const KNOWN_FALLIBLE: &[&str] = &[
    "write_all",
    "flush",
    "remove_file",
    "remove_dir",
    "remove_dir_all",
    "create_dir",
    "create_dir_all",
    "rename",
    "read_to_string",
    "send",
    "try_send",
    "write!",
    "writeln!",
];

/// The declared fallibility of every function and method unit of the model, by name.
fn declared_fns(term: &Term, text: &str) -> BTreeMap<String, Declared> {
    let mut out: BTreeMap<String, Declared> = BTreeMap::new();
    for id in term.ids() {
        let Operator::Universal(Universal::Unit { kind, .. }) = term.node(id).op() else {
            continue;
        };
        if !matches!(kind.as_str(), "function" | "method") {
            continue;
        }
        let Some(sp) = span_of(term, id, text) else {
            continue;
        };
        let sig = sp.text.split(['{', ';']).next().unwrap_or("");
        let Some(name) = sig.split("fn ").nth(1).and_then(|s| {
            s.split(|ch: char| !ch.is_alphanumeric() && ch != '_')
                .next()
        }) else {
            continue;
        };
        let fallible = sig.split("->").nth(1).is_some_and(|r| r.contains("Result"));
        let now = if fallible {
            Declared::Fallible
        } else {
            Declared::Infallible
        };
        out.entry(name.to_owned())
            .and_modify(|d| {
                if *d != now {
                    *d = Declared::Mixed;
                }
            })
            .or_insert(now);
    }
    out
}

/// The name called by the expression `expr` (ending in a call), `name!` for a macro.
fn callee(expr: &str) -> Option<String> {
    let expr = expr.trim().trim_end_matches(".await").trim();
    let body = expr.strip_suffix(')')?;
    let mut depth = 1_i32;
    let mut open = None;
    for (i, ch) in body.char_indices().rev() {
        match ch {
            ')' => depth += 1,
            '(' => {
                depth -= 1;
                if depth == 0 {
                    open = Some(i);
                    break;
                }
            }
            _ => {}
        }
    }
    let head = body[..open?].trim_end();
    let (head, bang) = head.strip_suffix('!').map_or((head, false), |h| (h, true));
    let name: String = head
        .chars()
        .rev()
        .take_while(|c| c.is_alphanumeric() || *c == '_')
        .collect::<Vec<_>>()
        .into_iter()
        .rev()
        .collect();
    (!name.is_empty()).then(|| if bang { format!("{name}!") } else { name })
}

/// True when `pattern` is an `Err(..)` tuple-struct pattern (possibly wrapped in a `match_pattern`),
/// spelled `Err`, `Result::Err` or any longer path ending in `Err`, or an or-pattern of only those.
// frob:ticket 01M9H5YCSAN41MXX1TAR4HQNZB
// frob:ticket 01M9R5JN9S39DFBHPX9P9DKTGQ
fn is_err_pattern(pattern: Node<'_>, src: &str) -> bool {
    let inner = if pattern.kind() == "match_pattern" {
        pattern.named_child(0).unwrap_or(pattern)
    } else {
        pattern
    };
    match inner.kind() {
        "or_pattern" => {
            let mut cursor = inner.walk();
            let mut alternatives = inner
                .named_children(&mut cursor)
                .filter(|c| !matches!(c.kind(), "comment" | "line_comment" | "block_comment"))
                .peekable();
            alternatives.peek().is_some() && alternatives.all(|a| is_err_pattern(a, src))
        }
        "tuple_struct_pattern" => inner.child_by_field_name("type").is_some_and(|t| {
            let name = if t.kind() == "scoped_identifier" {
                t.child_by_field_name("name").unwrap_or(t)
            } else {
                t
            };
            text(name, src) == "Err"
        }),
        _ => false,
    }
}

/// True when `body` is an empty block or the unit value `()`.
// frob:ticket 01M9H5YCSAN41MXX1TAR4HQNZB
fn is_empty_body(body: Node<'_>) -> bool {
    match body.kind() {
        "block" => code_children(body).is_empty(),
        "unit_expression" => true,
        _ => false,
    }
}

/// True for a Rust `Err(..) =>` arm or an `if let Err(..)` without `else` whose body is empty.
// frob:ticket 01M9H5YCSAN41MXX1TAR4HQNZB
fn rust_empty_err(node: Node<'_>, src: &str) -> bool {
    match node.kind() {
        "match_arm" => {
            node.child_by_field_name("pattern")
                .is_some_and(|p| is_err_pattern(p, src))
                && node.child_by_field_name("value").is_some_and(is_empty_body)
        }
        "if_expression" => {
            let err_let = node
                .child_by_field_name("condition")
                .filter(|c| c.kind() == "let_condition")
                .and_then(|c| c.child_by_field_name("pattern"))
                .is_some_and(|p| is_err_pattern(p, src));
            err_let
                && node.child_by_field_name("alternative").is_none()
                && node
                    .child_by_field_name("consequence")
                    .is_some_and(is_empty_body)
        }
        _ => false,
    }
}

/// The last path segment of a callee head name (`a::b` and `.send` both end in their member).
fn last_segment(head: &str) -> &str {
    head.rsplit(['.', ':']).next().unwrap_or(head)
}

/// The name the right-hand side `id` of a `let` calls: a call or method head from the model, or
/// `name!` for a macro (read from the macro's text, which the model keeps as a `phase`).
fn rhs_callee(term: &Term, id: NodeId, text: &str) -> Option<String> {
    match term.node(id).op() {
        Operator::Universal(Universal::Apply { kind }) if kind != "new" => {
            let head = *term.node(id).children().first()?;
            match term.node(head).op() {
                Operator::Universal(Universal::Ref { name }) => Some(last_segment(name).to_owned()),
                _ => None,
            }
        }
        Operator::Universal(Universal::Phase { kind }) if kind == "macro" => {
            callee(span_of(term, id, text)?.text)
        }
        Operator::Adapter(a) if a.name == "await_expression" => {
            rhs_callee(term, *term.node(id).children().first()?, text)
        }
        _ => None,
    }
}

/// How sure a discarded call to `name` is a discarded failure, or `None` when it cannot fail.
fn discard_certainty(name: &str, declared: &BTreeMap<String, Declared>) -> Option<Certainty> {
    match declared.get(name) {
        Some(Declared::Fallible) => Some(Certainty::Certain),
        Some(Declared::Infallible) => None,
        None if KNOWN_FALLIBLE.contains(&name) => Some(Certainty::Certain),
        Some(Declared::Mixed) | None => Some(Certainty::Unknown),
    }
}

/// The span of the `bind(let)` node `id` when it is `let _ = ..` (the binding throws its value away).
fn let_underscore<'a>(term: &Term, id: NodeId, text: &'a str) -> Option<Span<'a>> {
    let sp = span_of(term, id, text)?;
    let rest = sp.text.strip_prefix("let _")?;
    rest.starts_with([' ', ':', '=']).then_some(sp)
}

/// True when the `let` declaration's value is a `Command::new(..)` method chain ending in
/// `output`, `status` or `spawn`: each returns an `io::Result` (read from the parsed tree).
// frob:ticket 01M9PJDDEMVW4KF9VE71ZB7GCZ
fn is_command_run(let_decl: Node<'_>, src: &str) -> bool {
    let Some(mut cur) = let_decl.child_by_field_name("value") else {
        return false;
    };
    while cur.kind() == "await_expression" {
        let Some(inner) = cur.named_child(0) else {
            return false;
        };
        cur = inner;
    }
    let ends_in_run = cur
        .child_by_field_name("function")
        .filter(|f| f.kind() == "field_expression")
        .and_then(|f| f.child_by_field_name("field"))
        .is_some_and(|f| matches!(text(f, src), "output" | "status" | "spawn"));
    if cur.kind() != "call_expression" || !ends_in_run {
        return false;
    }
    // Walk the receiver chain down to the innermost call.
    while let Some(recv) = cur
        .child_by_field_name("function")
        .filter(|f| f.kind() == "field_expression")
        .and_then(|f| f.child_by_field_name("value"))
    {
        cur = recv;
    }
    cur.kind() == "call_expression"
        && cur
            .child_by_field_name("function")
            .filter(|f| f.kind() == "scoped_identifier")
            .is_some_and(|f| {
                f.child_by_field_name("name")
                    .is_some_and(|n| text(n, src) == "new")
                    && f.child_by_field_name("path")
                        .is_some_and(|p| text(p, src).ends_with("Command"))
            })
}

/// The `ERR002` site of the `bind(let)` node `id`, if it discards a call's result.
// frob:ticket 01M9PJDDEMVW4KF9VE71ZB7GCZ
fn discarded_let(
    term: &Term,
    id: NodeId,
    text: &str,
    root: Node<'_>,
    declared: &BTreeMap<String, Declared>,
) -> Option<Site> {
    let sp = let_underscore(term, id, text)?;
    let rhs_group = *term.node(id).children().get(1)?;
    let rhs = *term.node(rhs_group).children().last()?;
    let name = rhs_callee(term, rhs, text)?;
    let (s, e) = (u32::from(sp.range.start()), u32::from(sp.range.end()));
    let command = !declared.contains_key(&name)
        && node_at(root, s as usize, e as usize, "let_declaration")
            .is_some_and(|n| is_command_run(n, text));
    let certainty = if command {
        Certainty::Certain
    } else {
        discard_certainty(&name, declared)?
    };
    Some(site(Kind::DiscardedResult, sp, certainty))
}

/// The Rust sites of the model: empty `Err` arms and `if let Err`, and discarded results.
// frob:ticket 01M9H5YCSAN41MXX1TAR4HQNZB
// frob:ticket 01M9R5JN9S39DFBHPX9P9DKTGQ
fn rust_sites(term: &Term, text: &str, root: Node<'_>) -> Vec<Site> {
    let declared = declared_fns(term, text);
    let mut out = Vec::new();
    for id in term.ids() {
        let tree_kind = match term.node(id).op() {
            Operator::Universal(Universal::Bind { kind, .. }) if kind == "pattern" => "match_arm",
            // An `if let` whose pattern binds a name (`Err(_e)`) is a `bind(if-let)`, not an adapter.
            Operator::Universal(Universal::Bind { kind, .. }) if kind == "if-let" => {
                "if_expression"
            }
            Operator::Adapter(a) if a.name == "if_expression" => "if_expression",
            _ => "",
        };
        if !tree_kind.is_empty() {
            let empty = span_of(term, id, text).filter(|sp| {
                let (s, e) = (u32::from(sp.range.start()), u32::from(sp.range.end()));
                node_at(root, s as usize, e as usize, tree_kind)
                    .is_some_and(|n| rust_empty_err(n, text))
            });
            if let Some(sp) = empty {
                out.push(site(Kind::EmptyHandler, sp, Certainty::Certain));
            }
            continue;
        }
        match term.node(id).op() {
            Operator::Universal(Universal::Bind { kind, .. }) if kind == "let" => {
                out.extend(discarded_let(term, id, text, root, &declared));
            }
            _ => {}
        }
    }
    tracing::trace!(bytes = text.len(), found = out.len(), "rust sites");
    out
}

#[cfg(test)]
mod tests;
