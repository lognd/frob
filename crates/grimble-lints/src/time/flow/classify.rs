//! Classifying an expression as a naive or aware datetime, from annotations, callees and receivers.

use std::collections::BTreeSet;

use tree_sitter::Node;

use super::vocab::{
    PY_FROM, PY_NAIVE_READS, PY_NOW, PY_PARSE, RUST_AWARE, RUST_LOCAL_READS, RUST_NAIVE,
    RUST_UNWRAP,
};
use crate::syntax::{Lang, text};

use super::{Class, Flow, Kind, Zone};

impl<'t, 's> Flow<'t, 's, '_> {
    /// The class a type annotation states, if it states one.
    pub(super) fn annotation(&self, ty: &str) -> Option<Class> {
        let ty = ty.trim().trim_start_matches('&');
        match self.lang {
            Lang::Python => match ty.rsplit('.').next().unwrap_or(ty) {
                "AwareDatetime" => Some(Class::Aware),
                "NaiveDatetime" => Some(Class::Naive(Zone::Unknown)),
                _ => None,
            },
            Lang::Rust => {
                let ty = ty.rsplit("::").next().unwrap_or(ty);
                if ty == "NaiveDateTime" {
                    Some(Class::Naive(Zone::Unknown))
                } else if ty.starts_with("DateTime<") || ty == "Zoned" {
                    Some(Class::Aware)
                } else {
                    None
                }
            }
        }
    }

    /// The callee text of a call with its import alias resolved, `::` segments as written.
    // frob:ticket 01MA0G56B6WESXD6NHGY64FP7G
    pub(super) fn aliased_callee(&self, call: Node<'_>) -> Option<String> {
        let f = call.child_by_field_name("function")?;
        let raw: String = text(f, self.src).split_whitespace().collect();
        let sep = if self.lang == Lang::Python { "." } else { "::" };
        let (head, rest) = raw
            .split_once(sep)
            .map_or((raw.as_str(), None), |(h, r)| (h, Some(r)));
        Some(match (self.aliases.get(head), rest) {
            (Some(full), Some(rest)) => format!("{full}{sep}{rest}"),
            (Some(full), None) => full.clone(),
            (None, _) => raw,
        })
    }

    /// `(receiver, method)` of a method call, if `call` is one.
    pub(super) fn method<'n>(&self, call: Node<'n>) -> Option<(Node<'n>, &'s str)> {
        let f = call.child_by_field_name("function")?;
        let (recv, name) = match (self.lang, f.kind()) {
            (Lang::Rust, "field_expression") => (
                f.child_by_field_name("value")?,
                f.child_by_field_name("field")?,
            ),
            (Lang::Python, "attribute") => (
                f.child_by_field_name("object")?,
                f.child_by_field_name("attribute")?,
            ),
            _ => return None,
        };
        Some((recv, text(name, self.src)))
    }

    /// The argument nodes of a call.
    pub(super) fn args(call: Node<'_>) -> Vec<Node<'_>> {
        call.child_by_field_name("arguments")
            .map(|a| {
                let mut cur = a.walk();
                a.named_children(&mut cur)
                    .filter(|c| c.kind() != "comment")
                    .collect()
            })
            .unwrap_or_default()
    }

    /// True when the argument at `pos` (or keyword `kw`) is present and is not `None`.
    pub(super) fn tz_given(&self, call: Node<'_>, pos: usize, kw: &str) -> bool {
        Self::args(call).into_iter().enumerate().any(|(i, a)| {
            if a.kind() == "keyword_argument" {
                a.child_by_field_name("name")
                    .is_some_and(|n| text(n, self.src) == kw)
                    && a.child_by_field_name("value")
                        .is_some_and(|v| text(v, self.src) != "None")
            } else {
                i == pos && text(a, self.src) != "None"
            }
        })
    }

    /// `(type, function)` of the last two `::` segments of a Rust callee.
    pub(super) fn rust_pair(callee: &str) -> Option<(&str, &str)> {
        let mut it = callee.rsplit("::");
        let func = it.next()?;
        Some((it.next()?, func))
    }

    /// True when `call` is a current-time read in the local zone or without a zone.
    pub(super) fn is_local_read(&self, call: Node<'_>) -> bool {
        let Some(callee) = self.aliased_callee(call) else {
            return false;
        };
        match self.lang {
            Lang::Python => {
                PY_NAIVE_READS.iter().any(|(c, _)| *c == callee)
                    || (PY_NOW.contains(&callee.as_str()) && !self.tz_given(call, 0, "tz"))
            }
            Lang::Rust => Self::rust_pair(&callee).is_some_and(|p| RUST_LOCAL_READS.contains(&p)),
        }
    }

    /// `TIME001`: flag a local read whose value is stored, compared or sent.
    pub(super) fn read(&mut self, call: Node<'t>) {
        if self.is_local_read(call) && self.escapes(call, &mut BTreeSet::new()) {
            tracing::trace!(
                line = call.start_position().row + 1,
                "local clock read kept"
            );
            self.flag_time(Kind::LocalClockRead, call);
        }
    }

    /// The class of a datetime-valued expression, when it is decidable.
    pub(super) fn class_of(&self, node: Node<'_>) -> Option<Class> {
        match node.kind() {
            "parenthesized_expression" | "reference_expression" | "try_expression" | "await" => {
                node.named_child(0).and_then(|c| self.class_of(c))
            }
            "identifier" => self.classes.get(text(node, self.src)).copied(),
            "call" | "call_expression" => self.call_class(node),
            "binary_operator" | "binary_expression" => self.shifted_class(node),
            _ => None,
        }
    }

    /// `a + delta` and `a - delta` keep the class of `a`; two classed operands are a mix, not a value.
    pub(super) fn shifted_class(&self, node: Node<'_>) -> Option<Class> {
        let op = node
            .child_by_field_name("operator")
            .map(|o| text(o, self.src))?;
        if !matches!(op, "+" | "-") {
            return None;
        }
        let left = self.class_of(node.child_by_field_name("left")?)?;
        match node
            .child_by_field_name("right")
            .and_then(|r| self.class_of(r))
        {
            None => Some(left),
            Some(_) => None,
        }
    }

    pub(super) fn call_class(&self, call: Node<'_>) -> Option<Class> {
        let callee = self.aliased_callee(call)?;
        match self.lang {
            Lang::Python => self.py_call_class(call, &callee),
            Lang::Rust => self.rust_call_class(call, &callee),
        }
    }

    pub(super) fn py_call_class(&self, call: Node<'_>, callee: &str) -> Option<Class> {
        if let Some((_, zone)) = PY_NAIVE_READS.iter().find(|(c, _)| *c == callee) {
            return Some(Class::Naive(*zone));
        }
        if PY_NOW.contains(&callee) {
            return Some(if self.tz_given(call, 0, "tz") {
                Class::Aware
            } else {
                Class::Naive(Zone::Local)
            });
        }
        if let Some((_, pos, kw, zone)) = PY_FROM.iter().find(|(c, ..)| *c == callee) {
            return Some(if self.tz_given(call, *pos, kw) {
                Class::Aware
            } else {
                Class::Naive(*zone)
            });
        }
        if PY_PARSE.contains(&callee) {
            let zoned = Self::args(call)
                .get(1)
                .is_some_and(|f| text(*f, self.src).contains("%z"));
            return (!zoned).then_some(Class::Naive(Zone::Unknown));
        }
        let (recv, method) = self.method(call)?;
        match method {
            "astimezone" => Some(Class::Aware),
            "replace" => {
                let has_kw = Self::args(call).iter().any(|a| {
                    a.child_by_field_name("name")
                        .is_some_and(|n| text(n, self.src) == "tzinfo")
                });
                if has_kw {
                    Some(if self.tz_given(call, usize::MAX, "tzinfo") {
                        Class::Aware
                    } else {
                        Class::Naive(Zone::Unknown)
                    })
                } else {
                    self.class_of(recv)
                }
            }
            _ => None,
        }
    }

    pub(super) fn rust_call_class(&self, call: Node<'_>, callee: &str) -> Option<Class> {
        if let Some(pair) = Self::rust_pair(callee) {
            if RUST_AWARE.contains(&pair) {
                return Some(Class::Aware);
            }
            if RUST_NAIVE.contains(&pair) {
                return Some(Class::Naive(Zone::Unknown));
            }
        }
        let (recv, method) = self.method(call)?;
        match method {
            "naive_utc" => Some(Class::Naive(Zone::Utc)),
            "naive_local" => Some(Class::Naive(Zone::Local)),
            "with_timezone" | "and_utc" | "to_utc" | "in_tz" | "intz" | "with_time_zone" => {
                Some(Class::Aware)
            }
            m if RUST_UNWRAP.contains(&m) => self.class_of(recv),
            _ => None,
        }
    }
}
