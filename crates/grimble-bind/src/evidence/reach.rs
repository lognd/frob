//! Static component reach (reach-rules.md 1 and 2, slice 6a): does a cited test reach the unit it is cited for?
//!
//! One walk over `Must`, symbolic call edges from the test unit through test and product code. It answers
//! `Yes` when a unit the owner binds is reached, `No` only when no path exists **and** no gap on the walk could
//! hide one, and `Unknown` otherwise (fail closed). Nothing runs; the graph is the one the capability pass reads.

// frob:ticket 01MA229YD4XYRCH68AG3B2K7NV

use std::collections::{BTreeMap, BTreeSet};

use gob_symbols::{EdgeBasis, EdgeKind, GapReason, Status as EdgeStatus, StatusEdge, SymbolGraph};

use super::{Reach, want_of};
use crate::eval::path_of;

/// Test-code hops a walk follows (reach-rules.md 1; the `testq` constant).
pub(crate) const MAX_TEST_HOPS: u8 = 8;

/// Edge expansions one test may cost before the walk gives up as `Unknown` (reach-rules.md 1).
pub(crate) const MAX_EXPANSIONS: usize = 20_000;

/// The positions of the call edges of a graph's status edges by caller symref text, built once per run.
#[derive(Default)]
pub(crate) struct CallIndex {
    by_caller: BTreeMap<String, Vec<usize>>,
}

impl CallIndex {
    /// Index every call edge of `graph`.
    // frob:ticket 01MA229YD4XYRCH68AG3B2K7NV
    pub(crate) fn build(graph: &SymbolGraph) -> Self {
        let mut by_caller: BTreeMap<String, Vec<usize>> = BTreeMap::new();
        for (i, e) in graph.edges_with_status().iter().enumerate() {
            if e.kind == EdgeKind::Calls {
                by_caller.entry(e.from.to_string()).or_default().push(i);
            }
        }
        Self { by_caller }
    }

    /// The units whose calls a walk from `start` begins with: `start`, or every unit of a file cited whole.
    fn starts(&self, start: &str) -> Vec<String> {
        if start.contains("::") {
            return vec![start.to_owned()];
        }
        self.by_caller
            .keys()
            .filter(|k| path_of(k) == start)
            .cloned()
            .collect()
    }
}

/// What the component-reach walk decided for one test and the units one owner binds.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Component {
    /// A counting path reaches a bound unit.
    Yes,
    /// Decided: no path exists and no gap on the walk could hide one.
    No(String),
    /// A gap could hide a path, a call site cannot be read, or the walk ran out of budget; says which.
    Unknown(String),
}

/// True when the reached unit `t` is a bound `target`: the unit, a member of it, or any unit of a bound file.
fn is_target(t: &str, target: &str) -> bool {
    if target.contains("::") {
        t == target || t.strip_prefix(target).is_some_and(|r| r.starts_with('.'))
    } else {
        path_of(t) == target
    }
}

/// Why `e` could hide a path to a target, or `None` when it cannot (a logger, a library, a call elsewhere).
fn gap_of(e: &StatusEdge, wants: &BTreeSet<&str>) -> Option<String> {
    let name = e.name.as_deref().unwrap_or("?");
    let line = e.line.map(|l| format!(" at line {l}")).unwrap_or_default();
    let from = e.from.to_string();
    match (&e.to, e.status, e.basis) {
        (Some(_), EdgeStatus::Must, EdgeBasis::Symbolic) => None,
        (Some(_), _, _) => Some(format!(
            "{from}: the call `{name}`{line} is not proven (May or name-only)"
        )),
        (None, _, _) if matches!(e.reason, Some(GapReason::Dynamic | GapReason::LocalValue)) => {
            Some(format!("{from}: the call `{name}`{line} is dynamic"))
        }
        (None, _, _) if wants.contains(last_name(name)) => Some(format!(
            "{from}: the call `{name}`{line} is unresolved and could be the target"
        )),
        (None, _, _) => None,
    }
}

/// The last segment of a spelled callee (`svc.charge` gives `charge`).
fn last_name(name: &str) -> &str {
    let n = name.rsplit("::").next().unwrap_or(name);
    n.rsplit('.').next().unwrap_or(n)
}

/// One walk's mutable state.
struct Walk<'i> {
    index: &'i CallIndex,
    edges: &'i [StatusEdge],
    targets: &'i BTreeSet<&'i str>,
    wants: BTreeSet<&'i str>,
    seen: BTreeSet<String>,
    gap: Option<String>,
    spent: usize,
}

impl Walk<'_> {
    /// Expand one unit; `Some(true)` when a target is reached, `Some(false)` when the budget is spent.
    fn expand(&mut self, unit: &str, hops: u8, todo: &mut Vec<(String, u8)>) -> Option<bool> {
        for e in self
            .index
            .by_caller
            .get(unit)
            .into_iter()
            .flatten()
            .map(|i| &self.edges[*i])
        {
            self.spent += 1;
            if self.spent > MAX_EXPANSIONS {
                return Some(false);
            }
            if let Some(g) = gap_of(e, &self.wants) {
                self.gap.get_or_insert(g);
                continue;
            }
            let Some(t) = e.to.as_ref().map(ToString::to_string) else {
                continue;
            };
            if self.targets.iter().any(|x| is_target(&t, x)) {
                return Some(true);
            }
            self.follow(t, hops, todo);
        }
        None
    }

    /// Queue `t` unless seen; a test-code hop costs one of the eight.
    fn follow(&mut self, t: String, hops: u8, todo: &mut Vec<(String, u8)>) {
        let next = hops + u8::from(gob_symbols::is_test_path(path_of(&t)));
        if next > MAX_TEST_HOPS {
            self.gap
                .get_or_insert_with(|| format!("{t}: more than {MAX_TEST_HOPS} test-code hops"));
        } else if self.seen.insert(t.clone()) {
            todo.push((t, next));
        }
    }
}

/// The dotted name a target symref has as a Python import path: `api/pay.py::Svc.charge` is `api.pay.Svc.charge`.
fn dotted(target: &str) -> Option<String> {
    let (file, unit) = target.split_once("::")?;
    let module = file.strip_suffix(".py")?.replace('/', ".");
    let module = module.strip_suffix(".__init__").unwrap_or(&module);
    Some(format!("{module}.{unit}"))
}

/// True when the patched dotted name `patch` is the dotted name `full` (either may carry extra leading packages).
fn names_same(patch: &str, full: &str) -> bool {
    patch == full || full.ends_with(&format!(".{patch}")) || patch.ends_with(&format!(".{full}"))
}

impl Reach<'_> {
    /// A walk found a path: it counts unless the test patches a unit the owner binds (reach-rules.md 3, cheat 4).
    ///
    /// Only a Python string-literal `patch`, `mocker.patch` or `monkeypatch.setattr` of the target's own dotted name
    /// is read (`Body::patches`); a mock below the target, a `with patch` block, `patch.object` and a computed target
    /// are not seen, so this stays a decided miss only for what it names.
    // frob:ticket 01M9X0DQAW4HENKNPCQ3R8B4VP
    fn unmocked(&self, test: &str, targets: &BTreeSet<&str>) -> Component {
        let Some((_, _, _, body)) = self.unit(test) else {
            return Component::Yes;
        };
        for p in body.patches() {
            let hit = targets
                .iter()
                .find(|t| dotted(t).is_some_and(|d| names_same(&p.target, &d)));
            if let Some(t) = hit {
                let at = p
                    .line
                    .map_or("its decorator".to_owned(), |l| format!("line {l}"));
                return Component::No(format!(
                    "mocked: {test} patches `{}` at {at}, which is {t}; a patched unit does not count",
                    p.target
                ));
            }
        }
        Component::Yes
    }

    /// Does `test` reach one of `targets` over `Must` call edges, through at most eight test-code hops?
    ///
    /// `index` is [`CallIndex::build`] over this reach's graph. A test with no readable unit, a walk over
    /// budget, or a gap that could hide a path when none is found, is `Unknown`, never a pass.
    // frob:ticket 01MA229YD4XYRCH68AG3B2K7NV
    pub(crate) fn component(
        &self,
        index: &CallIndex,
        test: &str,
        targets: &BTreeSet<&str>,
    ) -> Component {
        let Some((start, ..)) = self.unit(test) else {
            return Component::Unknown(format!("{test}: the test unit cannot be read"));
        };
        let mut walk = Walk {
            index,
            edges: self.graph.edges_with_status(),
            targets,
            wants: targets.iter().map(|t| want_of(t)).collect(),
            seen: BTreeSet::new(),
            gap: None,
            spent: 0,
        };
        let mut todo: Vec<(String, u8)> =
            index.starts(&start).into_iter().map(|s| (s, 0)).collect();
        while let Some((unit, hops)) = todo.pop() {
            match walk.expand(&unit, hops, &mut todo) {
                Some(true) => return self.unmocked(test, targets),
                Some(false) => {
                    return Component::Unknown(format!("budget: {MAX_EXPANSIONS} edges expanded"));
                }
                None => {}
            }
        }
        match walk.gap {
            Some(g) => Component::Unknown(g),
            None => Component::No(format!(
                "{start} makes no call that reaches {}",
                targets.iter().copied().collect::<Vec<_>>().join(", ")
            )),
        }
    }
}
