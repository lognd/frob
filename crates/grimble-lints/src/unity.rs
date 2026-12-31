//! Unity lifecycle pairing: a subscription or acquire made in `Awake`, `Start` or `OnEnable` that no
//! teardown root (`OnDisable`, `OnDestroy`) undoes (PAIR001, Unity vocabulary).
//!
//! The pairs live in the [`PAIRS`] table, so a new Unity acquire is a data change. The check is
//! structural and per class: it reads the setup roots, then the teardown roots (following calls to
//! methods of the same class), and pairs each acquire with a release.
//!
//! - An anonymous handler (`ev += x => ..`) can never be removed by text, so it is Unknown.
//! - A release under a branch or loop in the teardown root is conditional, so it is Unknown.
//! - A release of a different event, handler, receiver or handle does not pair the acquire.
//! - A `+=` counts as a subscription only when the target is a declared or well-known event, the
//!   handler is a method of the class or an anonymous function; `total += value` is arithmetic.
//! - A `partial` class may release in another part this file cannot see, so its sites are Unknown.
//! - Static events pair by their full target text (`GameManager.OnWin`).

// frob:ticket 01M4D955ZSR7MHM6TXXD49JJ4V
// frob:ticket 01M6VRR46TR8D8C4TG0GYNK2NK

use std::collections::{HashMap, HashSet};

use gob_languages::{Language, ParseLimits, ParseResult, parse};
use gob_text::TextRange;
use tree_sitter::Node;

use crate::res::{Certainty, ScanError, normalise, span, text};
use crate::unity_model;

mod release;
mod table;
use release::{judge, methods_of, releases};
use table::{ACTION_NAME_HINTS, KNOWN_EVENTS, SETUP_ROOTS, TEARDOWN_ROOTS};
pub use table::{PAIRS, Pair, Start, Tie};

/// Why an acquire is reported.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Reason {
    /// The class has no `OnDisable` or `OnDestroy` at all.
    NoTeardown,
    /// A teardown root exists but releases something else.
    TeardownMissesAcquire,
    /// The only pairing release sits under a branch or loop, so another path leaks.
    ConditionalTeardown,
    /// The handler is an anonymous function, which no release can name.
    AnonymousHandler,
    /// The acquire's handle is not bound to a name, so no release can be matched to it.
    UnboundHandle,
}

/// One Unity acquire with no pairing release.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Site {
    /// The [`Pair::id`] that is unpaired.
    pub pair: &'static str,
    /// The acquire, as byte offsets in the scanned text.
    pub range: TextRange,
    /// The name of the first teardown root where the release belongs, if the class has one.
    pub teardown: Option<TextRange>,
    /// Whether the syntax alone decides it.
    pub certainty: Certainty,
    /// Why the acquire is reported.
    pub reason: Reason,
}

/// An acquire found in a setup root.
struct Acquire<'t> {
    pair: &'static Pair,
    node: Node<'t>,
    receiver: String,
    generics: Option<String>,
    /// The handler: the `+=` right side, or the first call argument.
    handler: Option<Node<'t>>,
    bound: Option<String>,
    certainty: Certainty,
}

pub(crate) fn named_children(n: Node<'_>) -> Vec<Node<'_>> {
    let mut cur = n.walk();
    n.named_children(&mut cur)
        .filter(|c| c.kind() != "comment")
        .collect()
}

fn is_anonymous(n: Node<'_>) -> bool {
    matches!(
        n.kind(),
        "lambda_expression" | "anonymous_method_expression"
    )
}

fn is_nested_function(n: Node<'_>) -> bool {
    is_anonymous(n) || n.kind() == "local_function_statement"
}

fn is_branch(n: Node<'_>) -> bool {
    matches!(
        n.kind(),
        "if_statement"
            | "switch_statement"
            | "for_statement"
            | "foreach_statement"
            | "while_statement"
            | "do_statement"
            | "conditional_expression"
            | "switch_expression"
            | "catch_clause"
            | "conditional_access_expression"
    )
}

/// The expression an `argument` node wraps (the node itself for anything else).
fn unity_arg_expr(arg: Node<'_>) -> Node<'_> {
    if arg.kind() == "argument" {
        named_children(arg).first().copied().unwrap_or(arg)
    } else {
        arg
    }
}

pub(crate) fn arguments_of(call: Node<'_>) -> Vec<Node<'_>> {
    call.child_by_field_name("arguments")
        .map(|a| {
            named_children(a)
                .into_iter()
                .map(|a| unity_arg_expr(a))
                .collect()
        })
        .unwrap_or_default()
}

/// The last dotted segment of a target (`GameManager.OnWin` gives `OnWin`).
pub(crate) fn last_segment(s: &str) -> &str {
    s.rsplit('.').next().unwrap_or(s).trim()
}

/// A member call split into receiver, method name and type arguments.
pub(crate) struct MemberCall {
    pub(crate) receiver: String,
    pub(crate) name: String,
    pub(crate) generics: Option<String>,
}

pub(crate) fn member_call(call: Node<'_>, src: &str) -> Option<MemberCall> {
    let f = call.child_by_field_name("function")?;
    if f.kind() != "member_access_expression" {
        return None;
    }
    let obj = f.child_by_field_name("expression")?;
    let name = f.child_by_field_name("name")?;
    let (base, generics) = if name.kind() == "generic_name" {
        let kids = named_children(name);
        let base = kids.first().map(|k| text(*k, src).to_owned())?;
        let args = kids
            .iter()
            .find(|k| k.kind() == "type_argument_list")
            .map(|k| text(*k, src).to_owned());
        (base, args)
    } else {
        (text(name, src).to_owned(), None)
    };
    Some(MemberCall {
        receiver: normalise(text(obj, src)),
        name: base,
        generics,
    })
}

/// The name an acquire's result is bound to (`var h = ..`, `h = ..`), looking through `await`.
fn bound_name(node: Node<'_>, src: &str) -> Option<String> {
    let mut cur = node;
    let mut parent = node.parent()?;
    while matches!(
        parent.kind(),
        "await_expression" | "parenthesized_expression" | "cast_expression"
    ) {
        cur = parent;
        parent = parent.parent()?;
    }
    match parent.kind() {
        "variable_declarator" => parent
            .child_by_field_name("name")
            .map(|n| normalise(text(n, src))),
        "assignment_expression"
            if parent
                .child_by_field_name("right")
                .is_some_and(|r| r.id() == cur.id()) =>
        {
            parent
                .child_by_field_name("left")
                .map(|n| normalise(text(n, src)))
        }
        _ => None,
    }
}

/// Declared type text per receiver name, filled on first use while one class is scanned.
type TypeMemo = HashMap<String, Option<String>>;

/// Per-class facts the acquire filter needs.
struct ClassFacts {
    methods: HashSet<String>,
    events: HashSet<String>,
}

fn class_facts(body: Node<'_>, src: &str) -> ClassFacts {
    let mut facts = ClassFacts {
        methods: HashSet::new(),
        events: HashSet::new(),
    };
    for m in named_children(body) {
        match m.kind() {
            "method_declaration" => {
                if let Some(n) = m.child_by_field_name("name") {
                    facts.methods.insert(text(n, src).to_owned());
                }
            }
            "event_field_declaration" | "event_declaration" => {
                let mut stack = vec![m];
                while let Some(n) = stack.pop() {
                    if matches!(n.kind(), "variable_declarator" | "event_declaration")
                        && let Some(name) = n.child_by_field_name("name")
                    {
                        facts.events.insert(text(name, src).to_owned());
                    }
                    stack.extend(named_children(n));
                }
            }
            _ => {}
        }
    }
    facts
}

/// True when `target += handler` is a subscription rather than arithmetic.
fn is_subscription(target: &str, handler: Node<'_>, facts: &ClassFacts, src: &str) -> bool {
    let last = last_segment(target);
    let on_style = last
        .strip_prefix("On")
        .or_else(|| last.strip_prefix("on"))
        .and_then(|rest| rest.chars().next())
        .is_some_and(char::is_uppercase);
    is_anonymous(handler)
        || facts.events.contains(last)
        || KNOWN_EVENTS.contains(&last)
        || on_style
        || (matches!(handler.kind(), "identifier" | "member_access_expression")
            && facts.methods.contains(last_segment(text(handler, src))))
}

/// The declared type text of the variable, field, property or parameter `name` in `class`.
pub(crate) fn declared_type(class: Node<'_>, name: &str, src: &str) -> Option<String> {
    let mut stack = vec![class];
    while let Some(n) = stack.pop() {
        let named = |field: &str| {
            n.child_by_field_name(field)
                .is_some_and(|c| text(c, src) == name)
        };
        match n.kind() {
            "property_declaration" | "parameter" if named("name") => {
                return n
                    .child_by_field_name("type")
                    .map(|t| text(t, src).to_owned());
            }
            "variable_declaration" => {
                let declares = named_children(n).into_iter().any(|d| {
                    d.kind() == "variable_declarator" && {
                        d.child_by_field_name("name")
                            .is_some_and(|c| text(c, src) == name)
                    }
                });
                if declares {
                    return n
                        .child_by_field_name("type")
                        .map(|t| text(t, src).to_owned());
                }
            }
            _ => {}
        }
        stack.extend(named_children(n));
    }
    None
}

/// How sure the acquire is: a typed receiver is certain, a name hint is Unknown, else not an acquire.
///
/// Looking a declared type up walks the whole class, so `declared` remembers each name's answer: one walk per distinct receiver name, not per acquire.
// frob:ticket 01MB6VTA2NPB3Z0YPZ4772XKXX
fn gate(
    pair: &Pair,
    receiver: &str,
    (class, declared): (Node<'_>, &mut TypeMemo),
    src: &str,
) -> Option<Certainty> {
    let Some(hint) = pair.type_hint else {
        return Some(Certainty::Certain);
    };
    let last = last_segment(receiver);
    let ty = declared
        .entry(last.to_owned())
        .or_insert_with(|| declared_type(class, last, src));
    if ty.as_deref().is_some_and(|t| t.contains(hint)) {
        return Some(Certainty::Certain);
    }
    name_hints_action(last).then_some(Certainty::Unknown)
}

// frob:ticket 01MB6VTA2NPB3Z0YPZ4772XKXX
/// True when a receiver name (lowercased) contains one of the action-name hints.
fn name_hints_action(receiver: &str) -> bool {
    let lower = receiver.to_lowercase();
    ACTION_NAME_HINTS.iter().any(|h| lower.contains(h))
}

fn event_acquire<'t>(n: Node<'t>, facts: &ClassFacts, src: &str) -> Option<Acquire<'t>> {
    if n.kind() != "assignment_expression" {
        return None;
    }
    let op = n.child_by_field_name("operator")?;
    let left = n.child_by_field_name("left")?;
    let right = n.child_by_field_name("right")?;
    let target = normalise(text(left, src));
    if text(op, src) != "+=" || !is_subscription(&target, right, facts, src) {
        return None;
    }
    Some(Acquire {
        pair: &PAIRS[0],
        node: n,
        receiver: target,
        generics: None,
        handler: Some(right),
        bound: None,
        certainty: Certainty::Certain,
    })
}

fn call_acquire<'t>(
    n: Node<'t>,
    class_types: (Node<'t>, &mut TypeMemo),
    src: &str,
) -> Option<Acquire<'t>> {
    if n.kind() != "invocation_expression" {
        return None;
    }
    let call = member_call(n, src)?;
    let pair = PAIRS.iter().find(|p| match p.start {
        Start::Method { receiver, names } => {
            names.contains(&call.name.as_str()) && receiver.is_none_or(|r| r == call.receiver)
        }
        Start::Event => false,
    })?;
    let certainty = gate(pair, &call.receiver, class_types, src)?;
    Some(Acquire {
        pair,
        node: n,
        receiver: call.receiver,
        generics: call.generics,
        handler: arguments_of(n).first().copied(),
        bound: bound_name(n, src),
        certainty,
    })
}

/// Acquires in the body of one setup root, skipping nested functions.
fn acquires_in<'t>(
    body: Node<'t>,
    class_types: (Node<'t>, &mut TypeMemo),
    facts: &ClassFacts,
    src: &str,
) -> Vec<Acquire<'t>> {
    let mut out = Vec::new();
    let (class, declared) = class_types;
    let mut stack = vec![body];
    while let Some(n) = stack.pop() {
        if let Some(a) =
            event_acquire(n, facts, src).or_else(|| call_acquire(n, (class, &mut *declared), src))
        {
            out.push(a);
        }
        stack.extend(
            named_children(n)
                .into_iter()
                .filter(|c| !is_nested_function(*c)),
        );
    }
    out
}

/// True when the class declaration carries the `partial` modifier.
fn is_partial(class: Node<'_>, src: &str) -> bool {
    named_children(class)
        .iter()
        .any(|c| c.kind() == "modifier" && text(*c, src) == "partial")
}

/// Scans one class declaration.
fn scan_class(class: Node<'_>, src: &str, spans: &[(usize, usize)], out: &mut Vec<Site>) {
    let Some(body) = class.child_by_field_name("body") else {
        return;
    };
    let partial = is_partial(class, src);
    let methods = unity_model::gated(methods_of(body, src), spans);
    let facts = class_facts(body, src);
    let mut declared = TypeMemo::new();
    let rels = releases(&methods, src);
    let teardown = methods
        .iter()
        .find(|(name, _)| TEARDOWN_ROOTS.contains(&name.as_str()))
        .and_then(|(_, m)| m.child_by_field_name("name"))
        .map(|n| span(n.start_byte(), n.end_byte()));
    for (name, m) in &methods {
        if !SETUP_ROOTS.contains(&name.as_str()) {
            continue;
        }
        let Some(mbody) = m.child_by_field_name("body") else {
            continue;
        };
        for a in acquires_in(mbody, (class, &mut declared), &facts, src) {
            if let Some((mut certainty, reason)) = judge(&a, &rels, teardown.is_some(), src) {
                // The release may sit in another part of a partial class, which this file cannot see.
                if partial {
                    certainty = Certainty::Unknown;
                }
                out.push(Site {
                    pair: a.pair.id,
                    range: span(a.node.start_byte(), a.node.end_byte()),
                    teardown,
                    certainty,
                    reason,
                });
            }
        }
    }
}

/// Every Unity acquire in `text` parsed as `language` with no pairing release, in source order.
///
/// A language other than C# yields no sites; a tree with syntax errors is still scanned.
///
/// # Errors
///
/// [`ScanError::Parse`] when the file does not parse within the limits.
pub fn scan(language: Language, text: &str) -> Result<Vec<Site>, ScanError> {
    if language != Language::CSharp {
        return Ok(Vec::new());
    }
    let tree = match parse(language, text, &ParseLimits::default()) {
        ParseResult::Parsed(tree) => tree,
        ParseResult::Unresolved(u) => return Err(ScanError::Parse(u.reason.to_string())),
    };
    let spans = unity_model::method_spans(text)?;
    let mut sites = Vec::new();
    let mut stack = vec![tree.root()];
    while let Some(n) = stack.pop() {
        if n.kind() == "class_declaration" {
            scan_class(n, text, &spans, &mut sites);
        }
        stack.extend(named_children(n));
    }
    sites.sort_by_key(|s| (s.range.start(), s.pair));
    tracing::debug!(
        language = language.name(),
        sites = sites.len(),
        "unpaired unity acquires scanned"
    );
    Ok(sites)
}
