//! Releases found in teardown roots, and the pairing of each acquire with one (PAIR001, Unity vocabulary).

use std::collections::{HashMap, HashSet};

use tree_sitter::Node;

use super::{
    Acquire, Reason, TEARDOWN_ROOTS, Tie, arguments_of, is_anonymous, is_branch,
    is_nested_function, member_call, named_children,
};
use crate::res::{Certainty, count_word, normalise, text};

/// A release found in a teardown root.
pub(super) struct Release {
    receiver: String,
    /// `-=`, or the method name without type arguments.
    name: String,
    generics: Option<String>,
    args: Vec<String>,
    conditional: bool,
}

/// The methods of the class by name.
pub(super) fn methods_of<'t>(body: Node<'t>, src: &str) -> Vec<(String, Node<'t>)> {
    named_children(body)
        .into_iter()
        .filter(|m| m.kind() == "method_declaration")
        .filter_map(|m| {
            let name = text(m.child_by_field_name("name")?, src).to_owned();
            Some((name, m))
        })
        .collect()
}

/// The callee name when `call` is `Helper()` or `this.Helper()`.
fn local_callee(call: Node<'_>, src: &str) -> Option<String> {
    let f = call.child_by_field_name("function")?;
    let t = normalise(text(f, src));
    (!t.contains('.') && !t.contains('<')).then_some(t)
}

/// Every release reachable from the teardown roots, following calls to methods of the class.
pub(super) fn releases(methods: &[(String, Node<'_>)], src: &str) -> Vec<Release> {
    let mut out = Vec::new();
    let mut visited: HashSet<String> = HashSet::new();
    let mut work: Vec<(Node<'_>, bool)> = Vec::new();
    // First method of each name, built once so a call is resolved without scanning every method.
    let mut by_name: HashMap<&str, Node<'_>> = HashMap::new();
    for (name, m) in methods {
        by_name.entry(name.as_str()).or_insert(*m);
    }
    for (name, m) in methods {
        if TEARDOWN_ROOTS.contains(&name.as_str()) {
            visited.insert(name.clone());
            work.push((*m, false));
        }
    }
    while let Some((start, start_cond)) = work.pop() {
        let mut stack = vec![(start, start_cond)];
        while let Some((n, cond)) = stack.pop() {
            if is_nested_function(n) {
                continue;
            }
            collect_release(n, cond, src, &mut out);
            if n.kind() == "invocation_expression"
                && let Some(callee) = local_callee(n, src)
                && let Some(m) = by_name.get(callee.as_str())
                && visited.insert(callee)
            {
                work.push((*m, cond));
            }
            let child_cond = cond || is_branch(n);
            stack.extend(named_children(n).into_iter().map(|c| (c, child_cond)));
        }
    }
    out
}

fn collect_release(n: Node<'_>, conditional: bool, src: &str, out: &mut Vec<Release>) {
    if n.kind() == "assignment_expression"
        && n.child_by_field_name("operator")
            .is_some_and(|o| text(o, src) == "-=")
        && let (Some(left), Some(right)) = (
            n.child_by_field_name("left"),
            n.child_by_field_name("right"),
        )
    {
        out.push(Release {
            receiver: normalise(text(left, src)),
            name: "-=".to_owned(),
            generics: None,
            args: vec![normalise(text(right, src))],
            conditional,
        });
    } else if n.kind() == "invocation_expression"
        && let Some(call) = member_call(n, src)
    {
        out.push(Release {
            receiver: call.receiver,
            name: call.name,
            generics: call.generics,
            args: arguments_of(n)
                .into_iter()
                .map(|a| normalise(text(a, src)))
                .collect(),
            conditional,
        });
    }
}

/// True when release `r` pairs acquire `a`.
fn pairs(a: &Acquire<'_>, r: &Release, src: &str) -> bool {
    let pair = a.pair;
    if r.receiver == a.receiver && pair.clears.contains(&r.name.as_str()) {
        return true;
    }
    let handler = a.handler.map(|h| normalise(text(h, src)));
    match pair.tie {
        Tie::Event => {
            r.name == "-=" && r.receiver == a.receiver && r.args.first() == handler.as_ref()
        }
        Tie::Handler => {
            pair.release.contains(&r.name.as_str())
                && r.receiver == a.receiver
                && r.args.first() == handler.as_ref()
                && (a.generics.is_none() || r.generics.is_none() || a.generics == r.generics)
        }
        Tie::Receiver => pair.release.contains(&r.name.as_str()) && r.receiver == a.receiver,
        Tie::HandleArg => {
            pair.release.contains(&r.name.as_str())
                && a.bound
                    .as_ref()
                    .is_some_and(|b| r.args.iter().any(|x| count_word(x, b) > 0))
        }
    }
}

pub(super) fn judge(
    a: &Acquire<'_>,
    rels: &[Release],
    has_teardown: bool,
    src: &str,
) -> Option<(Certainty, Reason)> {
    if matches!(a.pair.tie, Tie::Event | Tie::Handler) && a.handler.is_some_and(is_anonymous) {
        return Some((Certainty::Unknown, Reason::AnonymousHandler));
    }
    if a.pair.tie == Tie::HandleArg && a.bound.is_none() {
        return Some((Certainty::Unknown, Reason::UnboundHandle));
    }
    let hits: Vec<&Release> = rels.iter().filter(|r| pairs(a, r, src)).collect();
    if hits.iter().any(|r| !r.conditional) {
        return None;
    }
    if !hits.is_empty() {
        return Some((Certainty::Unknown, Reason::ConditionalTeardown));
    }
    Some((a.certainty, missing_release_reason(has_teardown)))
}

/// Why an acquire has no release: the teardown misses it, or there is no teardown.
fn missing_release_reason(has_teardown: bool) -> Reason {
    if has_teardown {
        Reason::TeardownMissesAcquire
    } else {
        Reason::NoTeardown
    }
}
