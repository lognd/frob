//! PLAN046: does anything running call the unit a realization binds? (D32, review-2026-12)
//!
//! The walk of the review (from whatever starts the program to everything it reaches) needs start tables that
//! only HTTP has. This slice asks the one question the symbol graph answers by itself: does any product unit
//! call or refer to the bound unit? A unit only tests call is `Unreached`. A call the graph cannot resolve
//! that is spelled like the unit, or a unit a decorator or attribute may register with a framework, is
//! `Unknown` (fail closed): the finding is Unresolved, never a pass and never an Error.

// frob:ticket 01MANDD60S3YV5MGEMSADX2JZT

use std::collections::{BTreeMap, BTreeSet};

use gob_symbols::{EdgeKind, SymbolGraph};

use crate::code::Code;
use crate::eval::path_of;

/// What the walk decided for one bound unit.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Reached {
    /// A product unit calls or refers to it, or it is a program start (`main`).
    Yes,
    /// Decided: only tests call it, or nothing does. Carries how many test units call it.
    No(usize),
    /// A gap could hide the caller; says which.
    Unknown(String),
}

/// The callers of every unit, built once per run.
#[derive(Default)]
pub(crate) struct Inbound {
    /// Callee symref text to the callers that are product units, by symref text.
    product: BTreeMap<String, BTreeSet<String>>,
    /// Callee symref text to the callers that are test units.
    tests: BTreeMap<String, BTreeSet<String>>,
    /// The last names of the calls no edge resolves, from product code.
    unresolved: BTreeSet<String>,
}

/// The last segment of a spelled callee (`svc.charge` gives `charge`).
fn last_name(name: &str) -> &str {
    let n = name.rsplit("::").next().unwrap_or(name);
    n.rsplit('.').next().unwrap_or(n)
}

impl Inbound {
    /// Index every call and reference edge of `graph`.
    pub(crate) fn build(graph: &SymbolGraph) -> Self {
        let mut me = Self::default();
        for e in graph.edges_with_status() {
            if !matches!(e.kind, EdgeKind::Calls | EdgeKind::References) {
                continue;
            }
            let from = e.from.to_string();
            let test = gob_symbols::is_test_path(path_of(&from));
            match &e.to {
                Some(to) => {
                    let side = if test { &mut me.tests } else { &mut me.product };
                    side.entry(to.to_string()).or_default().insert(from);
                }
                None if !test => {
                    if let Some(n) = &e.name {
                        me.unresolved.insert(last_name(n).to_owned());
                    }
                }
                None => {}
            }
        }
        me
    }

    /// Whether a caller other than `unit` itself or one of its members is in `callers`.
    fn outside(callers: Option<&BTreeSet<String>>, unit: &str) -> bool {
        callers.is_some_and(|c| {
            c.iter()
                .any(|f| f != unit && !f.strip_prefix(unit).is_some_and(|r| r.starts_with('.')))
        })
    }

    /// Decide `unit`, a unit symref a `handler` realization binds.
    pub(crate) fn reached(&self, graph: &SymbolGraph, code: &Code, unit: &str) -> Reached {
        let Ok(sym) = unit.parse::<gob_symbols::Symref>() else {
            return Reached::Unknown(format!("{unit} is not a symref"));
        };
        let Some(rec) = graph.get(&sym) else {
            return Reached::Unknown(format!("{unit} is not in the symbol graph"));
        };
        let path = path_of(unit);
        let name = unit.rsplit("::").next().and_then(|u| u.rsplit('.').next());
        if rec.test || gob_symbols::is_test_path(path) {
            return Reached::Unknown(format!("{unit} is test code"));
        }
        if name == Some("main") || Self::outside(self.product.get(unit), unit) {
            return Reached::Yes;
        }
        if let Some(n) = name.filter(|n| self.unresolved.contains(*n)) {
            return Reached::Unknown(format!(
                "a call spelled `{n}` resolves to no unit and could be the caller"
            ));
        }
        if registered(code, path, rec.span.start().to_usize()) {
            return Reached::Unknown(format!(
                "{unit} carries a decorator or attribute that may register it with a framework no table covers"
            ));
        }
        Reached::No(self.tests.get(unit).map_or(0, BTreeSet::len))
    }
}

/// Whether the line before the unit at byte `start` of `path` is a decorator (`@x`) or attribute (`#[x]`).
fn registered(code: &Code, path: &str, start: usize) -> bool {
    let Some(text) = code
        .file(path)
        .and_then(super::super::code::CodeFile::source)
    else {
        return true;
    };
    let from = text.get(start..).unwrap_or("").trim_start();
    if from.starts_with('@') || from.starts_with("#[") {
        return true;
    }
    let before = text.get(..start).unwrap_or("");
    let line = before.lines().rev().find(|l| !l.trim().is_empty());
    // the unit's own line starts at `start` only when it is the first token; look at the line holding it
    let own = before.rsplit('\n').next().unwrap_or("");
    if !own.trim().is_empty() {
        return own.trim_start().starts_with('@') || own.trim_start().starts_with("#[");
    }
    line.is_some_and(|l| {
        let l = l.trim_start();
        l.starts_with('@') || (l.starts_with("#[") && !l.starts_with("#[test]"))
    })
}
