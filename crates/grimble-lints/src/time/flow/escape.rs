//! Whether a datetime value escapes display: stored, compared, returned or sent.

use std::collections::{BTreeSet, HashMap};

use tree_sitter::Node;

use super::vocab::{
    PY_CONVERT, PY_DISPLAY, PY_PASS, RUST_CONVERT, RUST_DISPLAY, RUST_PASS, RUST_WRAP,
};
use crate::syntax::{Lang, children, idents, text};

use super::Flow;

/// Where the value of an expression ends up.
enum Fate<'t> {
    /// Stored, compared, returned or sent.
    Escapes,
    /// Only shown, converted or dropped.
    Shown,
    /// Bound to the names of a `let` or assignment: the node and its target field.
    Bound(Node<'t>, &'static str),
}

/// What a method or field access does to the value it is called on.
pub(super) enum Climb<'t> {
    /// A plain field access: the value carries on.
    Field,
    /// The method converts the value to a fixed instant or zone.
    Converted,
    /// A call that carries the value on; the node is the call.
    Call(Node<'t>),
}

impl<'t> Flow<'t, '_, '_> {
    /// True when the value of `node` is stored, compared, returned or sent rather than only shown.
    ///
    /// A value bound to a name is followed through every use of that name on a worklist (each
    /// name once), so a long chain of reassignments cannot overflow the call stack.
    pub(super) fn escapes(&self, node: Node<'t>, seen: &mut BTreeSet<String>) -> bool {
        let mut work = vec![node];
        while let Some(start) = work.pop() {
            match self.climb_value(start) {
                Fate::Escapes => return true,
                Fate::Shown => {}
                Fate::Bound(bind, field) => {
                    if self.bound_uses(bind, field, seen, &mut work) {
                        return true;
                    }
                }
            }
        }
        false
    }

    /// Follow the value of `node` up its expression until it is shown, escapes or is bound to a name.
    fn climb_value(&self, node: Node<'t>) -> Fate<'t> {
        let mut cur = node;
        loop {
            let Some(p) = cur.parent() else {
                return Fate::Shown;
            };
            match (self.lang, p.kind()) {
                (
                    _,
                    "parenthesized_expression"
                    | "reference_expression"
                    | "try_expression"
                    | "await"
                    | "interpolation"
                    | "string"
                    | "concatenated_string",
                )
                | (Lang::Python, "binary_operator") => cur = p,
                (Lang::Rust, "binary_expression") => {
                    let op = p
                        .child_by_field_name("operator")
                        .map_or("", |o| text(o, self.src));
                    if matches!(op, "+" | "-" | "*" | "/") {
                        cur = p;
                    } else {
                        return Fate::Escapes;
                    }
                }
                (_, "expression_statement") => return Fate::Shown,
                (Lang::Python, "attribute") | (Lang::Rust, "field_expression") => {
                    match self.climb_method(p) {
                        Climb::Call(next) => cur = next,
                        Climb::Converted => return Fate::Shown,
                        Climb::Field => cur = p,
                    }
                }
                (_, "argument_list" | "arguments") => {
                    let Some(call) = p.parent() else {
                        return Fate::Escapes;
                    };
                    match self.call_role(call) {
                        Role::Display => return Fate::Shown,
                        Role::Pass => cur = call,
                        Role::Sink => return Fate::Escapes,
                    }
                }
                (Lang::Rust, "token_tree") => {
                    let Some(mac) = p.parent().filter(|m| m.kind() == "macro_invocation") else {
                        return Fate::Escapes;
                    };
                    let name = mac
                        .child_by_field_name("macro")
                        .map_or("", |m| text(m, self.src));
                    let name = name.rsplit("::").next().unwrap_or(name);
                    if RUST_DISPLAY.contains(&name) {
                        return Fate::Shown;
                    }
                    if RUST_PASS.contains(&name) {
                        cur = mac;
                    } else {
                        return Fate::Escapes;
                    }
                }
                (Lang::Python, "assignment") if p.child_by_field_name("right") == Some(cur) => {
                    return Fate::Bound(p, "left");
                }
                (Lang::Rust, "let_declaration") if p.child_by_field_name("value") == Some(cur) => {
                    return Fate::Bound(p, "pattern");
                }
                _ => return Fate::Escapes,
            }
        }
    }

    /// For a method or field access on `cur`: `Converted` when the method converts the value to a
    /// fixed instant or zone (no longer local), `Call` when the call carries on, `Field` for a
    /// plain field access.
    pub(super) fn climb_method(&self, access: Node<'t>) -> Climb<'t> {
        let Some(call) = access
            .parent()
            .filter(|c| matches!(c.kind(), "call" | "call_expression"))
            .filter(|c| c.child_by_field_name("function") == Some(access))
        else {
            return Climb::Field;
        };
        let method = access
            .child_by_field_name("attribute")
            .or_else(|| access.child_by_field_name("field"))
            .map_or("", |m| text(m, self.src));
        let converts = match self.lang {
            Lang::Python => {
                PY_CONVERT.contains(&method)
                    && (method == "timestamp" || !Self::args(call).is_empty())
                    || (method == "replace" && self.tz_given(call, usize::MAX, "tzinfo"))
            }
            Lang::Rust => RUST_CONVERT.contains(&method),
        };
        if converts {
            Climb::Converted
        } else {
            Climb::Call(call)
        }
    }

    pub(super) fn call_role(&self, call: Node<'_>) -> Role {
        let Some(callee) = call
            .child_by_field_name("function")
            .map(|f| text(f, self.src))
        else {
            return Role::Sink;
        };
        let last = callee.rsplit(['.', ':']).next().unwrap_or(callee);
        match self.lang {
            Lang::Python if PY_DISPLAY.contains(&last) => Role::Display,
            Lang::Python if PY_PASS.contains(&last) => Role::Pass,
            Lang::Rust if RUST_WRAP.contains(&callee) => Role::Pass,
            _ => Role::Sink,
        }
    }

    /// Queue every use of the names bound by `bind.<field>` not seen yet; true when the target
    /// is stored by definition (an attribute, subscript or field).
    fn bound_uses(
        &self,
        bind: Node<'t>,
        field: &str,
        seen: &mut BTreeSet<String>,
        work: &mut Vec<Node<'t>>,
    ) -> bool {
        let Some(target) = bind.child_by_field_name(field) else {
            return true;
        };
        if !matches!(
            target.kind(),
            "identifier" | "tuple_pattern" | "pattern_list" | "tuple"
        ) {
            return true;
        }
        let mut names = Vec::new();
        idents(target, self.src, &mut names);
        for name in names {
            if seen.insert(name.clone())
                && let Some(uses) = self.use_index().get(&name)
            {
                work.extend(uses.iter().copied());
            }
        }
        false
    }

    /// Every identifier under the scope that is a use, not a binding target, by name, in source order.
    fn use_index(&self) -> &HashMap<String, Vec<Node<'t>>> {
        self.uses.get_or_init(|| {
            let mut index: HashMap<String, Vec<Node<'t>>> = HashMap::new();
            let mut stack = vec![self.scope];
            while let Some(n) = stack.pop() {
                if n.kind() == "identifier" && !Self::is_target(n) && !Self::is_member_name(n) {
                    index
                        .entry(text(n, self.src).to_owned())
                        .or_default()
                        .push(n);
                }
                stack.extend(children(n).into_iter().rev());
            }
            index
        })
    }

    /// True when `ident` names a path segment, attribute or keyword, not a variable.
    pub(super) fn is_member_name(ident: Node<'_>) -> bool {
        ident.parent().is_some_and(|p| {
            matches!(
                p.kind(),
                "scoped_identifier" | "attribute" | "keyword_argument"
            ) && p
                .child_by_field_name("name")
                .or_else(|| p.child_by_field_name("attribute"))
                == Some(ident)
        })
    }

    /// True when `ident` sits in the left side of an assignment or `let` pattern.
    pub(super) fn is_target(ident: Node<'_>) -> bool {
        let mut cur = ident;
        while let Some(p) = cur.parent() {
            if matches!(
                p.kind(),
                "assignment" | "let_declaration" | "assignment_expression"
            ) {
                let target = p
                    .child_by_field_name("left")
                    .or_else(|| p.child_by_field_name("pattern"));
                return target.is_some_and(|t| t == cur);
            }
            cur = p;
        }
        false
    }
}

/// What a call does with an argument that is a datetime.
pub(super) enum Role {
    /// Shows it (print, log): not kept.
    Display,
    /// Hands the same value back: keep following.
    Pass,
    /// Anything else: the value is sent.
    Sink,
}
