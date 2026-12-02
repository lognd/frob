//! Whether a datetime value escapes display: stored, compared, returned or sent.

use std::collections::BTreeSet;

use tree_sitter::Node;

use super::vocab::{
    PY_CONVERT, PY_DISPLAY, PY_PASS, RUST_CONVERT, RUST_DISPLAY, RUST_PASS, RUST_WRAP,
};
use crate::syntax::{Lang, children, idents, text};

use super::Flow;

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
    pub(super) fn escapes(&self, node: Node<'t>, seen: &mut BTreeSet<String>) -> bool {
        let mut cur = node;
        loop {
            let Some(p) = cur.parent() else {
                return false;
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
                        return true;
                    }
                }
                (_, "expression_statement") => return false,
                (Lang::Python, "attribute") | (Lang::Rust, "field_expression") => {
                    match self.climb_method(p) {
                        Climb::Call(next) => cur = next,
                        Climb::Converted => return false,
                        Climb::Field => cur = p,
                    }
                }
                (_, "argument_list" | "arguments") => {
                    let Some(call) = p.parent() else {
                        return true;
                    };
                    match self.call_role(call) {
                        Role::Display => return false,
                        Role::Pass => cur = call,
                        Role::Sink => return true,
                    }
                }
                (Lang::Rust, "token_tree") => {
                    let Some(mac) = p.parent().filter(|m| m.kind() == "macro_invocation") else {
                        return true;
                    };
                    let name = mac
                        .child_by_field_name("macro")
                        .map_or("", |m| text(m, self.src));
                    let name = name.rsplit("::").next().unwrap_or(name);
                    if RUST_DISPLAY.contains(&name) {
                        return false;
                    }
                    if RUST_PASS.contains(&name) {
                        cur = mac;
                    } else {
                        return true;
                    }
                }
                (Lang::Python, "assignment") if p.child_by_field_name("right") == Some(cur) => {
                    return self.bound_escapes(p, "left", seen);
                }
                (Lang::Rust, "let_declaration") if p.child_by_field_name("value") == Some(cur) => {
                    return self.bound_escapes(p, "pattern", seen);
                }
                _ => return true,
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

    /// True when any use of the names bound by `bind.<field>` escapes display.
    pub(super) fn bound_escapes(
        &self,
        bind: Node<'t>,
        field: &str,
        seen: &mut BTreeSet<String>,
    ) -> bool {
        let Some(target) = bind.child_by_field_name(field) else {
            return true;
        };
        if !matches!(
            target.kind(),
            "identifier" | "tuple_pattern" | "pattern_list" | "tuple"
        ) {
            // An attribute, subscript or field target is stored by definition.
            return true;
        }
        let mut names = Vec::new();
        idents(target, self.src, &mut names);
        let mut uses = Vec::new();
        for name in names {
            if seen.insert(name.clone()) {
                self.collect_uses(self.scope, &name, &mut uses);
            }
        }
        uses.into_iter().any(|u| self.escapes(u, seen))
    }

    /// Every identifier named `name` under `node` that is a use, not a binding target.
    pub(super) fn collect_uses(&self, node: Node<'t>, name: &str, out: &mut Vec<Node<'t>>) {
        if node.kind() == "identifier"
            && text(node, self.src) == name
            && !Self::is_target(node)
            && !Self::is_member_name(node)
        {
            out.push(node);
        }
        for c in children(node) {
            self.collect_uses(c, name, out);
        }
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
