//! Static component reach (reach-rules.md 1 and 2, slice 6a): does a cited test reach the unit it is cited for?
//!
//! One walk over `Must`, symbolic call edges from the test unit through test and product code. It answers
//! `Yes` when a unit the owner binds is reached, `No` only when no path exists **and** no gap on the walk could
//! hide one, and `Unknown` otherwise (fail closed). Nothing runs; the graph is the one the capability pass reads.

// frob:ticket 01MA229YD4XYRCH68AG3B2K7NV

use std::collections::{BTreeMap, BTreeSet};

use gob_symbols::{EdgeBasis, EdgeKind, GapReason, Status as EdgeStatus, StatusEdge, SymbolGraph};

use super::{Reach, want_of};
use crate::assertions::{Body, Lang, Patch, PatchTarget};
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
    /// A path exists but a patch whose target is computed or not resolvable could replace the unit on it
    /// (`patch-opaque`); undecided, never clean.
    Opaque(String),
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

/// The last segment of a target unit symref (`api/pay.py::Svc.charge` gives `charge`), `None` for a file.
// frob:ticket 01M9X0DQAW4HENKNPCQ3R8B4VP
fn unit_name(target: &str) -> Option<&str> {
    let (_, unit) = target.split_once("::")?;
    unit.rsplit('.').next()
}

/// `base` joined with the relative module specifier `spec`, lexically (`tests/` + `../src/w` gives `src/w`).
// frob:ticket 01M9X0DQAW4HENKNPCQ3R8B4VP
fn join_spec(base: &str, spec: &str) -> Option<String> {
    let mut parts: Vec<&str> = base.split('/').collect();
    parts.pop();
    for seg in spec.split('/') {
        match seg {
            "." | "" => {}
            ".." => {
                parts.pop()?;
            }
            s => parts.push(s),
        }
    }
    Some(parts.join("/"))
}

/// A path without its extension and a trailing `/index`.
// frob:ticket 01M9X0DQAW4HENKNPCQ3R8B4VP
fn module_stem(path: &str) -> &str {
    let p = path.rsplit_once('.').map_or(path, |(a, _)| a);
    p.strip_suffix("/index").unwrap_or(p)
}

/// How one patch site bears on the bound `target` of a test in `test_file`.
enum Hit {
    /// Not the target.
    Miss,
    /// Decided: it patches the target, with the words naming it.
    Mocked(String),
    /// It could patch the target and the text cannot say.
    Opaque(String),
}

/// The effect of `p` on `target`, a bound file or unit symref, for a test in `test_file` (reach-rules.md 3, cheat 4).
// frob:ticket 01M9X0DQAW4HENKNPCQ3R8B4VP
fn hit_of(p: &Patch, target: &str, test_file: &str) -> Hit {
    let unit = unit_name(target);
    match &p.target {
        PatchTarget::Opaque(why) => Hit::Opaque(why.clone()),
        PatchTarget::Dotted(d) => dotted(target)
            .filter(|full| names_same(d, full))
            .map_or(Hit::Miss, |_| Hit::Mocked(format!("patches `{d}`"))),
        PatchTarget::Attr { obj, attr } => {
            if unit != Some(attr.as_str()) {
                return Hit::Miss;
            }
            let full = format!("{obj}.{attr}");
            let stem = module_stem(target.split("::").next().unwrap_or(target));
            let same = dotted(target).is_some_and(|d| names_same(&full, &d))
                || stem.rsplit('/').next() == Some(obj.as_str());
            if same {
                Hit::Mocked(format!("patches `{full}`"))
            } else {
                Hit::Opaque(format!(
                    "`{full}` is named `{attr}` like the bound unit and `{obj}` is not resolved"
                ))
            }
        }
        PatchTarget::Module { spec: None, .. } => {
            Hit::Opaque("the module of a `jest.mock`/`vi.mock` is computed".to_owned())
        }
        PatchTarget::Module {
            spec: Some(spec),
            partial,
        } => {
            let file = target.split("::").next().unwrap_or(target);
            let want = module_stem(file);
            let relative = spec.starts_with('.');
            let same = if relative {
                join_spec(test_file, spec).is_some_and(|j| module_stem(&j) == want)
            } else {
                false
            };
            let alias =
                !relative && module_stem(spec).rsplit('/').next() == want.rsplit('/').next();
            if same && !partial {
                Hit::Mocked(format!("mocks the module `{spec}`"))
            } else if same {
                Hit::Opaque(format!(
                    "the mock of `{spec}` spreads the real module, so which units it replaces is not read"
                ))
            } else if alias {
                Hit::Opaque(format!("the mocked module `{spec}` may be the bound file"))
            } else {
                Hit::Miss
            }
        }
        PatchTarget::Expect(name) => {
            if unit == Some(name.as_str()) {
                Hit::Opaque(format!(
                    "`expect_{name}` is named like the bound unit and the trait the mock stands for is not read"
                ))
            } else {
                Hit::Miss
            }
        }
    }
}

impl Reach<'_> {
    /// A walk found a path: it counts unless the test patches a unit the owner binds (reach-rules.md 3, cheat 4).
    ///
    /// A literal patch of a bound unit (Python `patch`, `patch.object`, `mocker.patch`, `monkeypatch.setattr`; a
    /// TypeScript `jest.mock`/`vi.mock` of the bound file or a mocked `spyOn`) is a decided `mocked` miss. A target
    /// that is computed, or named like a bound unit without a resolvable owner, is `Opaque`: Unresolved
    /// `patch-opaque`, never clean. A mock below the target is not seen.
    // frob:ticket 01M9X0DQAW4HENKNPCQ3R8B4VP
    fn unmocked(&self, test: &str, targets: &BTreeSet<&str>) -> Component {
        let Some((_, _, src, body)) = self.unit(test) else {
            return Component::Yes;
        };
        let file = path_of(test);
        let mut patches = body.patches();
        if body.lang == Lang::Js {
            // a hoisted `jest.mock` sits outside the test unit and covers the whole file
            patches.extend(
                Body::of(file, &src, 0, src.len())
                    .map(|b| b.patches())
                    .unwrap_or_default()
                    .into_iter()
                    .filter(|p| matches!(p.target, PatchTarget::Module { .. })),
            );
        }
        let mut opaque: Option<String> = None;
        for p in &patches {
            let at = p
                .line
                .map_or("its decorator".to_owned(), |l| format!("line {l}"));
            for t in targets {
                match hit_of(p, t, file) {
                    Hit::Miss => {}
                    Hit::Mocked(what) => {
                        return Component::No(format!(
                            "mocked: {test} {what} at {at}, which is {t}; a patched unit does not count"
                        ));
                    }
                    Hit::Opaque(why) => {
                        opaque.get_or_insert(format!(
                            "patch-opaque: {test} at {at}: {why}, so the test may not call the real {t}"
                        ));
                    }
                }
            }
        }
        opaque.map_or(Component::Yes, Component::Opaque)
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

#[cfg(test)]
mod tests {
    use super::*;

    fn hits(test_file: &str, text: &str, target: &str) -> Vec<&'static str> {
        let b = Body::of(test_file, text, 0, text.len()).expect("body");
        b.patches()
            .iter()
            .map(|p| match hit_of(p, target, test_file) {
                Hit::Miss => "miss",
                Hit::Mocked(_) => "mocked",
                Hit::Opaque(_) => "opaque",
            })
            .collect()
    }

    // frob:ticket 01M9X0DQAW4HENKNPCQ3R8B4VP
    // frob:tests crates/grimble-bind/src/evidence/reach.rs::hit_of
    #[test]
    fn a_module_mock_of_the_bound_file_is_decided_and_of_another_file_is_a_miss() {
        let t = "import { run } from '../src/work';\njest.mock('../src/work');\nit('runs', () => { expect(run()).toBe(1); });\n";
        assert_eq!(hits("tests/w.test.ts", t, "src/work.ts::run"), ["mocked"]);
        assert_eq!(hits("tests/w.test.ts", t, "src/other.ts::run"), ["miss"]);
    }

    // frob:ticket 01M9X0DQAW4HENKNPCQ3R8B4VP
    // frob:tests crates/grimble-bind/src/evidence/reach.rs::hit_of
    #[test]
    fn a_module_mock_that_spreads_the_real_module_or_is_computed_is_opaque() {
        let partial =
            "jest.mock('../src/work', () => ({ ...jest.requireActual('../src/work'), x: 1 }));\n";
        assert_eq!(
            hits("tests/w.test.ts", partial, "src/work.ts::run"),
            ["opaque"]
        );
        let computed = "vi.mock(path);\n";
        assert_eq!(
            hits("tests/w.test.ts", computed, "src/work.ts::run"),
            ["opaque"]
        );
        let alias = "vi.mock('@/work');\n";
        assert_eq!(
            hits("tests/w.test.ts", alias, "src/work.ts::run"),
            ["opaque"]
        );
        let package = "vi.mock('axios');\n";
        assert_eq!(
            hits("tests/w.test.ts", package, "src/work.ts::run"),
            ["miss"]
        );
    }

    // frob:ticket 01M9X0DQAW4HENKNPCQ3R8B4VP
    // frob:tests crates/grimble-bind/src/evidence/reach.rs::hit_of
    #[test]
    fn a_spy_is_a_mock_only_when_it_replaces_the_implementation() {
        let mocked = "const s = jest.spyOn(work, 'run').mockReturnValue(1);\n";
        assert_eq!(
            hits("tests/w.test.ts", mocked, "src/work.ts::run"),
            ["mocked"]
        );
        let unknown_owner = "vi.spyOn(svc, 'run').mockImplementation(() => 1);\n";
        assert_eq!(
            hits("tests/w.test.ts", unknown_owner, "src/work.ts::run"),
            ["opaque"]
        );
        let bare = "const s = jest.spyOn(work, 'run');\nexpect(work.run()).toBe(1);\n";
        assert!(hits("tests/w.test.ts", bare, "src/work.ts::run").is_empty());
        let computed = "jest.spyOn(work, name).mockReturnValue(1);\n";
        assert_eq!(
            hits("tests/w.test.ts", computed, "src/work.ts::run"),
            ["opaque"]
        );
        let other = "jest.spyOn(work, 'other').mockReturnValue(1);\n";
        assert_eq!(hits("tests/w.test.ts", other, "src/work.ts::run"), ["miss"]);
    }

    // frob:ticket 01M9X0DQAW4HENKNPCQ3R8B4VP
    // frob:tests crates/grimble-bind/src/evidence/reach.rs::hit_of
    #[test]
    fn a_mockall_expectation_named_like_the_unit_is_opaque_and_another_is_a_miss() {
        let t = "#[test]\nfn t() {\n    let mut m = MockStore::new();\n    m.expect_run().returning(|| 1);\n    m.expect_save().returning(|| ());\n}\n";
        assert_eq!(
            hits("tests/t.rs", t, "src/work.rs::run"),
            ["opaque", "miss"]
        );
        let none = "#[test]\nfn t() {\n    assert_eq!(run(), 1);\n}\n";
        assert!(hits("tests/t.rs", none, "src/work.rs::run").is_empty());
    }
}
