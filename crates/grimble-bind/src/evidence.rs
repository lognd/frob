//! What makes an evidence item count (evidence-strength.md 4), for the checks binding can decide statically.
//!
//! Two questions live here. `classify` marks, per `verified_by` clause, the matched units that are
//! real test units (the universal model's test marker, the TypeScript runner convention, a test file
//! cited whole) or a non-stub case path; a handler or a helper under `tests/` is not evidence
//! (VMOD014). [`Reach::repeats`] answers the repeat half of the `idempotent` question: does one test call
//! the unit twice, on different lines or in a loop of two, with an unmodified argument in common.
//! [`Reach::idempotent`] adds the assertion rules of the strengthened two-call rule (step-properties.md 3.1,
//! evidence-strength slice 3), and [`Reach::item`] gives the kind and assertion sites of one evidence unit
//! for the plan graph.

// frob:ticket 01M9WXZ80AX255ZB5S864DVW47
// frob:ticket 01M9X0DNS8YE3DKM6SFW2G4ECA

use std::collections::{BTreeSet, HashMap, HashSet};

use gob_symbols::{EdgeKind, FileSymbols, Status as EdgeStatus, SymbolGraph};

use crate::assertions::{self, Asserts, Body, Kind, SecondResult, Stmt};
use crate::code::{Code, CodeFile};
use crate::eval::path_of;
use crate::relation::ClauseResult;
use crate::types::Role;

mod oracle;
mod reach;
mod unreached;
pub(crate) use reach::CallIndex;
pub use reach::Component;
pub(crate) use unreached::Inbound;
pub use unreached::Reached;

/// The symref texts of the units of `file` the universal model marks as tests.
fn test_symrefs(file: &CodeFile) -> HashSet<String> {
    let Some(sym) = file.symbols() else {
        return HashSet::new();
    };
    sym.symbols
        .iter()
        .filter(|r| r.test || gob_symbols::is_typescript_test_fn(r))
        .map(|r| r.symref.to_string())
        .collect()
}

/// Mark on `result` the units of a `verified_by` clause that are tests, whether each counts, and whether its paths name a real case.
///
/// Only the evidence clauses of planning items are marked; every other clause is left as it was.
// frob:ticket 01MA0ZVHA532NBG78VBJF9B0DR
// frob:ticket 01MA13SGZD7RE6R7A38659JDHZ
// frob:ticket 01MB783XW4BFCTK0GFCN1678V2
pub(crate) fn classify(code: &Code, result: &mut ClauseResult) {
    if !is_evidence_clause(result) {
        return;
    }
    result.tests = test_hits(code, result);
    if result.tests.is_empty() {
        let ev = case_evidence(code, result);
        result.case_ok = ev.counts();
        if result.case_ok {
            result.case_runners = ev.items;
        }
    }
    let judged: Vec<(String, Counts, Kind)> = result
        .tests
        .iter()
        .map(|t| {
            let (c, k) = judge_unit(code, t);
            (t.clone(), c, k)
        })
        .collect();
    result.verdicts = judged
        .iter()
        .map(|(t, c, _)| (t.clone(), c.clone()))
        .collect();
    result.kinds = judged.into_iter().map(|(t, _, k)| (t, k)).collect();
    tracing::debug!(
        anchor = %result.clause.anchor,
        tests = result.tests.len(),
        case = result.case_ok,
        "evidence clause classified"
    );
}

/// Whether one cited test unit counts towards an obligation (evidence-strength.md 4, rules 2 and 4).
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Counts {
    /// It asserts, and a property unit feeds a generated value to a call.
    Yes,
    /// Decided: it does not count, and why.
    No(String),
    /// The source cannot decide it (an assertion helper out of sight, a unit the walk cannot read): never a pass.
    Unknown(String),
}

impl Counts {
    /// `yes`, `no` or `unknown`, for the plan graph.
    pub fn word(&self) -> &'static str {
        match self {
            Self::Yes => "yes",
            Self::No(_) => "no",
            Self::Unknown(_) => "unknown",
        }
    }

    /// Why the item does not count; `None` when it does.
    pub fn why(&self) -> Option<&str> {
        match self {
            Self::Yes => None,
            Self::No(w) | Self::Unknown(w) => Some(w),
        }
    }
}

/// Does the cited test unit `test` count: it asserts, and a property unit generates the input it feeds a call.
///
/// Unknown fails closed: a unit whose assertions cannot be read does not count, and only a May reading lets it.
// frob:ticket 01MA0ZVHA532NBG78VBJF9B0DR
pub fn counts(code: &Code, test: &str) -> Counts {
    judge_unit(code, test).0
}

/// Whether the cited test unit `test` counts, and its detected kind (evidence-strength.md 4), read once.
// frob:ticket 01MA13SGZD7RE6R7A38659JDHZ
fn judge_unit(code: &Code, test: &str) -> (Counts, Kind) {
    let item = item_in(code, test);
    (counts_of(code, test, &item), item.kind)
}

/// The counting verdict of the read item `item` of `test`.
// frob:ticket 01MA0ZVHA532NBG78VBJF9B0DR
fn counts_of(code: &Code, test: &str, item: &Item) -> Counts {
    match item.asserts {
        Asserts::No => return Counts::No("asserts nothing".to_owned()),
        Asserts::Unknown => {
            return Counts::Unknown(
                "its assertions cannot be read (a helper out of sight, or a unit the walk does not hold)"
                    .to_owned(),
            );
        }
        Asserts::Yes => {}
    }
    if item.kind != Kind::Property {
        return Counts::Yes;
    }
    unit_in(code, test).map_or_else(
        || Counts::Unknown("the property unit cannot be read".to_owned()),
        |(_, _, _, body)| generated_input_counts(&body),
    )
}

/// The generated-input rule for a property unit (evidence-strength.md 4, rule 4).
///
/// A strategy that generates one value, or generated values no call in the body receives, does not count;
/// a unit whose generated names cannot be read is judged by its assertion alone, as the idempotent rule does.
// frob:ticket 01MA0ZVHA532NBG78VBJF9B0DR
fn generated_input_counts(body: &Body) -> Counts {
    let g = body.generated();
    if g.constant {
        return Counts::No(
            "constant-strategy: the property strategy generates one value".to_owned(),
        );
    }
    if g.names.is_empty() || g.names.iter().any(|n| body.feeds_a_call(n)) {
        return Counts::Yes;
    }
    Counts::No("generated-input-unused: no generated value reaches a call".to_owned())
}

/// True for a clause that cites evidence: `verified_by`, a vmodel's `runnable`, `ref` or `evidence`, or a
/// boundary's `evidence` (boundaries.md 2 row 5). The status view reads the same marker, not a path rule.
// frob:ticket 01M9XVXBDJ6Z6XV48ZWVTTXYT7
// frob:ticket 01MA0FNTJVX213TZ33F41C1P15
fn is_evidence_clause(result: &ClauseResult) -> bool {
    matches!(
        result.clause.role,
        Role::VerifiedBy | Role::Ref | Role::Evidence
    )
}

/// The matched symbols of `result` that are tests.
fn test_hits(code: &Code, result: &ClauseResult) -> BTreeSet<String> {
    let mut by_file: HashMap<String, HashSet<String>> = HashMap::new();
    let mut tests = BTreeSet::new();
    for (hit, path) in &result.matches {
        let Some(file) = code.file(path) else {
            continue;
        };
        let units = by_file
            .entry(path.clone())
            .or_insert_with(|| test_symrefs(file));
        let whole_test_file = hit.kind == "module" && gob_symbols::is_test_path(&file.path);
        if hit.kind == "test" || units.contains(&hit.symref) || whole_test_file {
            tests.insert(hit.symref.clone());
        }
    }
    tests
}

/// What the case directories a clause names amount to: stubs, cases no runner selects, and the runners
/// that run the rest.
// frob:ticket 01MB783XW4BFCTK0GFCN1678V2
fn case_evidence(code: &Code, result: &ClauseResult) -> crate::runner::CaseEvidence {
    let expects: BTreeSet<String> = result
        .paths
        .iter()
        .map(|p| crate::vmodel_status::expect_of(p))
        .chain(crate::vmodel_status::bare_dir_expect(result))
        .collect();
    let cases: Vec<(String, bool)> = expects
        .into_iter()
        .filter_map(|e| {
            let text = code.file(&e)?.source()?;
            let stub = toml::from_str::<toml::Table>(&text)
                .ok()
                .and_then(|t| {
                    t.get("status")
                        .and_then(|s| s.as_str())
                        .map(|s| s == "stub")
                })
                .unwrap_or(false);
            Some((e, stub))
        })
        .collect();
    crate::runner::judge(code.runners(), &cases)
}

/// The code a repeat check reads: the folded files and the call graph over them.
#[derive(Clone, Copy)]
pub struct Reach<'a> {
    /// Every walked file, for call-site text.
    pub code: &'a Code,
    /// The symbol graph, for resolved call edges.
    pub graph: &'a SymbolGraph,
    /// The units holding a use that may change state, from the capability pass; `None` when the pass read no call
    /// graph, so whether an impl writes cannot be decided.
    // frob:ticket 01MA13SGZD7RE6R7A38659JDHZ
    pub writes: Option<&'a std::collections::BTreeSet<String>>,
    /// `[grimble] reach = "component"`: a cited test must reach the impl it is cited for (VMOD018).
    // frob:ticket 01MA229YD4XYRCH68AG3B2K7NV
    pub component: bool,
    /// `[grimble] composition`: a failing leaf with no evidence of its own is covered when its arms have unit evidence (PLAN072).
    // frob:ticket 01MA2YSQ96ZE0F34N962ZQWXDT
    pub composition: bool,
}

/// Whether the reach of an impl may change state (evidence-strength.md 5, the derived `critical` of `idempotent`).
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Writes {
    /// Decided: no unit the impl reaches holds a state-changing use, and every call on the way resolves.
    No,
    /// This reached unit holds a state-changing use.
    Yes(String),
    /// It cannot be decided, and why: an unresolved call on the way, or no capability facts.
    Unknown(String),
}

impl Reach<'_> {
    /// Walk the resolved calls from `starts` and say whether a reached unit may change state.
    ///
    /// Unknown fails closed: an unresolved or May call on the way, or a run without capability facts, is `Unknown`.
    // frob:ticket 01MA13SGZD7RE6R7A38659JDHZ
    pub fn writes(&self, starts: &BTreeSet<&str>) -> Writes {
        let Some(units) = self.writes else {
            return Writes::Unknown("no capability facts were computed".to_owned());
        };
        let (reached, unknown) = self.reached(starts);
        for u in reached {
            // a use in code no node owns sits in its file unit, so a write anywhere in the file counts (fail closed)
            let file = gob_symbols::Symref::file(path_of(&u)).to_string();
            if units.contains(&u) || units.contains(&file) {
                return Writes::Yes(u);
            }
        }
        if let Some(why) = unknown {
            return Writes::Unknown(why);
        }
        Writes::No
    }

    /// The units reachable from `starts` over resolved Must calls (sorted, `starts` included), and why the walk is
    /// open when a call on the way is unresolved or only May.
    // frob:ticket 01MA13SGZD7RE6R7A38659JDHZ
    // frob:ticket 01MACRJ7C10GMSW16V2DVHQGQF
    pub fn reached(&self, starts: &BTreeSet<&str>) -> (Vec<String>, Option<String>) {
        let calls = self.calls_by_unit();
        let mut unknown: Option<String> = None;
        let seeds: Vec<String> = starts.iter().map(|s| (*s).to_owned()).collect();
        let mut reached = gob_ir::reach::reachable(seeds.clone(), |u: &String, next| {
            for e in calls.get(u.as_str()).into_iter().flatten() {
                match next_unit(e) {
                    Ok(Some(t)) => next.push(t),
                    Ok(None) => {}
                    Err(why) => {
                        unknown.get_or_insert_with(|| format!("{u}: {why}"));
                    }
                }
            }
        });
        reached.extend(seeds);
        let mut reached: Vec<String> = reached.into_iter().collect();
        reached.sort();
        (reached, unknown)
    }

    /// The call edges of the graph by caller symref.
    fn calls_by_unit(&self) -> std::collections::BTreeMap<String, Vec<&gob_symbols::StatusEdge>> {
        let mut out: std::collections::BTreeMap<String, Vec<&gob_symbols::StatusEdge>> =
            std::collections::BTreeMap::new();
        for e in self.graph.edges_with_status() {
            if e.kind == EdgeKind::Calls {
                out.entry(e.from.to_string()).or_default().push(e);
            }
        }
        out
    }
}

/// The unit a call edge leads to: `Ok(None)` for a call out of the repository (the capability pass judged it at the
/// caller), an error naming the call when it is unresolved or only May.
// frob:ticket 01MA13SGZD7RE6R7A38659JDHZ
fn next_unit(e: &gob_symbols::StatusEdge) -> Result<Option<String>, String> {
    let name = e.name.as_deref().unwrap_or("?");
    match &e.to {
        Some(_) if e.status != EdgeStatus::Must => {
            Err(format!("the call `{name}` is not resolved"))
        }
        Some(t) => Ok(Some(t.to_string())),
        None if crate::edges::is_external_gap(e) => Ok(None),
        None => Err(format!("the call `{name}` has no resolved target")),
    }
}

/// What a repeat check decided about one test unit and one target unit.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Repeat {
    /// The test repeats the call with a shared binding and asserts on the second result.
    Yes,
    /// Decided no; says what the test does instead.
    No(String),
    /// A call the walk cannot place could be the target, a call site cannot be read, or an assertion helper is out of sight.
    Unknown,
}

/// One evidence item as the plan graph shows it (evidence-strength.md 4, 5.1): a unit and what it is.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Item {
    /// The unit's symref.
    pub unit: String,
    /// `test`, `property`, `static` (`differential` needs runners, slice 7).
    pub kind: Kind,
    /// Whether it asserts at all.
    pub asserts: Asserts,
    /// The distinct assertion sites: `path:line` of a direct assertion, the symref of an asserting same-file helper.
    /// Two items whose only sites are the same helper are one item.
    pub sites: Vec<String>,
    /// True when every site is a helper's, none is in the unit itself.
    pub via_helper: bool,
    /// A skip or `xfail` marker on the unit: a derived `sorry` bound to it (evidence-foundations.md 7).
    pub skip: Option<crate::assertions::SkipMark>,
}

/// A call site of the target: its line, last line and the arguments as written.
#[derive(Clone, Debug)]
struct Site {
    line: u32,
    end: u32,
    args: Vec<String>,
}

/// How two call sites bind their arguments.
#[derive(Debug, PartialEq, Eq)]
enum Share {
    /// A shared argument no line between the calls touches.
    Shared,
    /// Nothing in common.
    Disjoint,
    /// Something in common, but a line between the calls reassigns or mutates it.
    Modified(String),
}

/// The repeated calls of one test.
struct Repeated {
    sites: Vec<Site>,
    body: Body,
    /// The second call (start and end line): the later of two sites, or the one site inside a loop of 2 or more.
    second: (u32, u32),
}

/// The unit `test` in `code`: its own symref (a title hit's runner unit), symbols, source and body lines.
// frob:ticket 01MA0ZVHA532NBG78VBJF9B0DR
fn unit_in<'c>(code: &'c Code, test: &str) -> Option<(String, &'c FileSymbols, String, Body)> {
    let file = code.file(path_of(test))?;
    let sym = file.symbols()?;
    let found = sym
        .symbols
        .iter()
        .find(|r| r.symref.to_string() == test)
        .or_else(|| title_unit(sym, test));
    let src = file.source()?;
    let Some(rec) = found else {
        // a test file cited whole is judged over the whole file
        let whole = !test.contains("::");
        let body = Body::of(&file.path, &src, 0, src.len()).filter(|_| whole)?;
        return Some((test.to_owned(), sym, src, body));
    };
    let body = Body::of(
        &file.path,
        &src,
        u32::from(rec.span.start()) as usize,
        u32::from(rec.span.end()) as usize,
    )?;
    Some((rec.symref.to_string(), sym, src, body))
}

/// The runner test unit a title hit (`file::[suite > title]`) names: the one TypeScript test unit of the file
/// named for the last title; `None` when there is none or more than one, so the verdict stays unknown.
// frob:ticket 01MA0ZVHA532NBG78VBJF9B0DR
// frob:ticket 01MA0G56B6WESXD6NHGY64FP7G
fn title_unit<'s>(sym: &'s FileSymbols, test: &str) -> Option<&'s gob_symbols::SymbolRecord> {
    let titles = test.rsplit_once("::[")?.1.strip_suffix(']')?;
    let last = titles.rsplit(" > ").next()?.trim();
    only_test_unit_named(sym, &gob_symbols::test_unit_name("case", last))
}

/// The one TypeScript test unit of `sym` named `want`; `None` when there is none or more than one.
// frob:ticket 01MA0G56B6WESXD6NHGY64FP7G
fn only_test_unit_named<'s>(
    sym: &'s FileSymbols,
    want: &str,
) -> Option<&'s gob_symbols::SymbolRecord> {
    let mut hits = sym.symbols.iter().filter(|r| {
        gob_symbols::is_typescript_test_fn(r) && r.symref.name().unwrap_or_default() == want
    });
    let one = hits.next()?;
    hits.next().is_none().then_some(one)
}

/// What kind of evidence `test` is and what it asserts; a unit the walk cannot read is an unknown `test`.
// frob:ticket 01M9X5TB8M96VC9EYCBTZFNR69
// frob:ticket 01MA0ZVHA532NBG78VBJF9B0DR
fn item_in(code: &Code, test: &str) -> Item {
    let Some((me, sym, src, body)) = unit_in(code, test) else {
        return Item {
            unit: test.to_owned(),
            kind: Kind::Test,
            asserts: Asserts::Unknown,
            sites: Vec::new(),
            via_helper: false,
            skip: None,
        };
    };
    let stmts = Reach::statements(sym, &src, &me, &body);
    let path = path_of(test);
    let mut sites: Vec<String> = stmts
        .iter()
        .filter(|s| !s.opaque)
        .map(|s| {
            s.helper
                .clone()
                .unwrap_or_else(|| format!("{path}:{}", s.start))
        })
        .collect();
    sites.sort();
    sites.dedup();
    let asserts = if !sites.is_empty() {
        Asserts::Yes
    } else if stmts.iter().any(|s| s.opaque) {
        Asserts::Unknown
    } else {
        Asserts::No
    };
    let via_helper = !stmts.is_empty() && stmts.iter().all(|s| s.helper.is_some());
    tracing::debug!(
        unit = test,
        kind = body.kind().word(),
        asserts = asserts.word(),
        sites = sites.len(),
        "evidence item"
    );
    Item {
        unit: test.to_owned(),
        kind: body.kind(),
        asserts,
        sites,
        via_helper,
        skip: body.skip_mark(),
    }
}

impl Reach<'_> {
    /// The unit `test`: its own symref (a title hit's runner unit), symbols, source and body lines.
    // frob:ticket 01MA0ZVHA532NBG78VBJF9B0DR
    fn unit(&self, test: &str) -> Option<(String, &FileSymbols, String, Body)> {
        unit_in(self.code, test)
    }

    /// The assertion statements of a unit: its own, and the calls to a same-file helper that asserts
    /// (or an assertion-like helper out of sight, which is `opaque`).
    fn statements(sym: &FileSymbols, src: &str, test: &str, body: &Body) -> Vec<Stmt> {
        let mut out = body.direct_assertions();
        let mut seen: BTreeSet<String> = BTreeSet::new();
        for c in sym.calls.iter().filter(|c| c.caller.to_string() == test) {
            let Some(helper) = sym.symbols.iter().find(|r| {
                name_of(&r.symref.to_string()) == c.callee && r.symref.to_string() != test
            }) else {
                if assertions::helper_like(&c.callee)
                    && let Some((end, text)) = body.statement_at(c.line)
                {
                    out.push(Stmt {
                        start: c.line,
                        end,
                        text,
                        helper: None,
                        opaque: true,
                    });
                }
                continue;
            };
            let h = helper.symref.to_string();
            if !seen.insert(format!("{h}@{}", c.line)) || !asserts_in(sym, src, helper, 0) {
                continue;
            }
            if let Some((end, text)) = body.statement_at(c.line) {
                out.push(Stmt {
                    start: c.line,
                    end,
                    text,
                    helper: Some(h),
                    opaque: false,
                });
            }
        }
        out
    }

    // frob:ticket 01M9X5TB8M96VC9EYCBTZFNR69
    // frob:ticket 01MA0ZVHA532NBG78VBJF9B0DR
    /// What kind of evidence `test` is and what it asserts; a unit the walk cannot read is an unknown `test`.
    pub fn item(&self, test: &str) -> Item {
        item_in(self.code, test)
    }

    /// Does the test unit `test` call `target` twice with a shared, unmodified argument binding?
    ///
    /// Two call sites on different lines, or one inside a loop with a literal bound of 2 or more
    /// (step-properties.md 3.1). Assertions are not read here; see [`Reach::idempotent`].
    pub fn repeats(&self, test: &str, target: &str) -> Repeat {
        match self.repeated(test, target) {
            Ok(_) => Repeat::Yes,
            Err(r) => r,
        }
    }

    /// The full `idempotent` evidence shape for one test and one target (step-properties.md 3.1).
    ///
    /// The unit repeats the call with a shared unmodified binding, an assertion is derived from the second
    /// result or a state read after it, and a property unit's strategy is not constant and feeds the call.
    pub fn idempotent(&self, test: &str, target: &str) -> Repeat {
        let rep = match self.repeated(test, target) {
            Ok(r) => r,
            Err(r) => return r,
        };
        let want = want_of(target);
        let Some((_, sym, src, _)) = self.unit(test) else {
            return Repeat::Unknown;
        };
        if rep.body.kind() == Kind::Property {
            let g = rep.body.generated();
            if g.constant {
                return Repeat::No(
                    "constant-strategy: the property strategy generates one value".to_owned(),
                );
            }
            let fed = !g.names.is_empty()
                && g.names.iter().any(|n| {
                    rep.sites
                        .iter()
                        .flat_map(|s| &s.args)
                        .any(|a| assertions::mentions(a, n))
                });
            if !g.names.is_empty() && !fed {
                return Repeat::No(
                    "generated-input-unused: no generated value reaches the call".to_owned(),
                );
            }
        }
        let stmts = Self::statements(sym, &src, test, &rep.body);
        match assertions::second_result_asserted(&rep.body, &stmts, want, rep.second) {
            SecondResult::Yes => Repeat::Yes,
            SecondResult::No(why) => Repeat::No(format!(
                "{why}: no assertion reads the second result or a later state read"
            )),
            SecondResult::Unknown => Repeat::Unknown,
        }
    }

    /// The repeated call sites of `target` in `test`, or why there are none.
    ///
    /// Direct calls only: the calls in the test's own body. A call through a helper, a fixture or an
    /// opaque receiver is Unknown when it could be the target, never a pass.
    fn repeated(&self, test: &str, target: &str) -> Result<Repeated, Repeat> {
        let Some((_, sym, src, body)) = self.unit(test) else {
            return Err(Repeat::Unknown);
        };
        let want = want_of(target);
        let mut lines: BTreeSet<u32> = BTreeSet::new();
        let mut unknown = false;
        for e in self.graph.edges_with_status() {
            if e.kind != EdgeKind::Calls || e.from.to_string() != test {
                continue;
            }
            match &e.to {
                Some(to) if to.to_string() == target => match (e.status, e.line) {
                    (EdgeStatus::Must, Some(l)) => {
                        lines.insert(l);
                    }
                    _ => unknown = true,
                },
                None if e.name.as_deref() == Some(want) => unknown = true,
                Some(_) | None => {}
            }
        }
        let Some(sites) = sites_of(&src, sym, test, want, &lines) else {
            return Err(Repeat::Unknown);
        };
        if lines.len() < 2 {
            let looped = lines
                .iter()
                .next()
                .and_then(|l| body.loop_of(*l).map(|(_, v)| (*l, v)));
            if let (Some((l, var)), Some(s)) = (looped, sites.first()) {
                if var != "_" && s.args.iter().any(|a| assertions::mentions(a, &var)) {
                    return Err(Repeat::No(format!(
                        "the loop variable {var} is an argument, so the repeated calls differ"
                    )));
                }
                let second = (l, s.end);
                return Ok(Repeated {
                    sites,
                    body,
                    second,
                });
            }
            return Err(if unknown {
                Repeat::Unknown
            } else {
                Repeat::No(format!(
                    "calls {want} on {} line(s), at least 2 are needed",
                    lines.len()
                ))
            });
        }
        match shared_binding(&sites, &body) {
            Share::Shared => {
                let second = sites.get(1).map_or((0, 0), |s| (s.line, s.end));
                Ok(Repeated {
                    sites,
                    body,
                    second,
                })
            }
            Share::Disjoint => Err(Repeat::No(format!(
                "calls {want} {} times with no argument in common",
                sites.len()
            ))),
            Share::Modified(a) => Err(Repeat::No(format!(
                "modified-between-calls: {a} changes between the calls to {want}"
            ))),
        }
    }
}

/// The simple name of a target symref (`api/pay.py::charge` gives `charge`).
fn want_of(target: &str) -> &str {
    let w = target.rsplit("::").next().unwrap_or(target);
    w.rsplit('.').next().unwrap_or(w)
}

/// The simple name of a symref text.
fn name_of(symref: &str) -> &str {
    want_of(symref)
}

/// True when the unit `rec` holds an assertion itself or calls a same-file helper that does (two levels deep).
fn asserts_in(sym: &FileSymbols, src: &str, rec: &gob_symbols::SymbolRecord, depth: u8) -> bool {
    let Some(body) = Body::of(
        &sym.path,
        src,
        u32::from(rec.span.start()) as usize,
        u32::from(rec.span.end()) as usize,
    ) else {
        return false;
    };
    if !body.direct_assertions().is_empty() {
        return true;
    }
    depth < 2 && a_helper_asserts(sym, src, rec, depth)
}

/// True when `rec` calls a same-file helper that asserts, at most `2 - depth` levels down.
fn a_helper_asserts(
    sym: &FileSymbols,
    src: &str,
    rec: &gob_symbols::SymbolRecord,
    depth: u8,
) -> bool {
    let me = rec.symref.to_string();
    sym.calls
        .iter()
        .filter(|c| c.caller.to_string() == me)
        .any(|c| {
            sym.symbols
                .iter()
                .find(|r| name_of(&r.symref.to_string()) == c.callee && r.symref.to_string() != me)
                .is_some_and(|h| asserts_in(sym, src, h, depth + 1))
        })
}

/// The call sites of `want` in the body of `test` on `lines`, with their arguments read from source.
fn sites_of(
    src: &str,
    sym: &FileSymbols,
    test: &str,
    want: &str,
    lines: &BTreeSet<u32>,
) -> Option<Vec<Site>> {
    let mut out: Vec<Site> = Vec::new();
    for c in &sym.calls {
        if c.callee != want || c.caller.to_string() != test || !lines.contains(&c.line) {
            continue;
        }
        if c.end <= c.start {
            return None;
        }
        let call = src.get(c.start..c.end)?;
        let end = c.line + u32::try_from(call.bytes().filter(|b| *b == b'\n').count()).ok()?;
        out.push(Site {
            line: c.line,
            end,
            args: arguments(call)?,
        });
    }
    let seen: BTreeSet<u32> = out.iter().map(|s| s.line).collect();
    (seen == *lines).then_some(out)
}

/// The top-level arguments of the first call in `text`, whitespace trimmed; `None` when the parentheses do not balance.
fn arguments(text: &str) -> Option<Vec<String>> {
    let open = text.find('(')?;
    let (mut depth, mut quote) = (0usize, None::<char>);
    let (mut args, mut cur) = (Vec::new(), String::new());
    for ch in text[open..].chars() {
        if let Some(q) = quote {
            cur.push(ch);
            if ch == q {
                quote = None;
            }
            continue;
        }
        match ch {
            '"' | '\'' => {
                quote = Some(ch);
                cur.push(ch);
            }
            '(' | '[' | '{' => {
                depth += 1;
                if depth > 1 {
                    cur.push(ch);
                }
            }
            ')' | ']' | '}' => {
                depth = depth.checked_sub(1)?;
                if depth == 0 {
                    let last = cur.trim().to_owned();
                    if !last.is_empty() {
                        args.push(last);
                    }
                    return Some(args);
                }
                cur.push(ch);
            }
            ',' if depth == 1 => {
                let a = cur.trim().to_owned();
                if !a.is_empty() {
                    args.push(a);
                }
                cur.clear();
            }
            _ => cur.push(ch),
        }
    }
    None
}

/// How the sites on different lines bind their arguments: a shared argument no line between them changes.
fn shared_binding(sites: &[Site], body: &Body) -> Share {
    let mut modified: Option<String> = None;
    for (i, a) in sites.iter().enumerate() {
        for b in sites[i + 1..].iter().filter(|b| a.line != b.line) {
            if a.args.is_empty() && b.args.is_empty() {
                return Share::Shared;
            }
            for x in a.args.iter().filter(|x| b.args.contains(x)) {
                let plain = x.chars().all(|c| c.is_alphanumeric() || c == '_');
                let (lo, hi) = (a.line.min(b.line), a.line.max(b.line));
                if plain && body.modified_between(x, lo, hi) {
                    modified.get_or_insert_with(|| x.clone());
                } else {
                    return Share::Shared;
                }
            }
        }
    }
    modified.map_or(Share::Disjoint, Share::Modified)
}

/// True when some planning clause is `verified_by ... for idempotent`, or a retry repeats an `idempotent` step whose
/// impl is walked for writes, so the call graph is needed.
// frob:ticket 01MA13SGZD7RE6R7A38659JDHZ
// frob:ticket 01MANDD60S3YV5MGEMSADX2JZT
pub fn needs_reach(model: &crate::model::Model) -> bool {
    model.plan.iter().any(|p| {
        (p.node.idempotent && p.node.repeated)
            || p.node.kind == "impl"
                && !p.node.whole_sorry
                && p.node
                    .clauses
                    .iter()
                    .any(|c| c.realization_kind.as_deref() == Some("handler"))
            || p.node.clauses.iter().any(|c| {
                matches!(
                    c.pair,
                    Some(grimble_model::plan_index::ClauseFor::Idempotent)
                )
            })
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn arguments_split_at_the_top_level_only() {
        assert_eq!(
            arguments("svc.charge(order, {\"a\": 1, \"b\": 2}, \"x,y\")"),
            Some(vec![
                "order".to_owned(),
                "{\"a\": 1, \"b\": 2}".to_owned(),
                "\"x,y\"".to_owned()
            ])
        );
        assert_eq!(arguments("run()"), Some(vec![]));
        assert_eq!(arguments("run(a"), None);
    }

    fn site(line: u32, args: &[&str]) -> Site {
        Site {
            line,
            end: line,
            args: args.iter().map(|s| (*s).to_owned()).collect(),
        }
    }

    // frob:ticket 01M9ZZQXEV20H6T10AA9TEHWKR
    // frob:tests crates/grimble-bind/src/evidence.rs::Reach.repeats
    #[test]
    fn a_unit_the_walk_does_not_hold_is_unknown_never_a_repeat() {
        let code = Code::default();
        let graph = SymbolGraph::default();
        let reach = Reach {
            code: &code,
            graph: &graph,
            writes: None,
            component: false,
            composition: true,
        };
        assert_eq!(
            reach.repeats("t.py::test_a", "m.py::charge"),
            Repeat::Unknown
        );
    }

    // frob:tests crates/grimble-bind/src/evidence.rs::shared_binding
    #[test]
    fn a_shared_argument_on_two_lines_is_a_binding() {
        let body = Body::of("t.py", "def t():\n    a\n    b\n    c\n", 0, 28).expect("body");
        assert_eq!(
            shared_binding(&[site(3, &["o", "1"]), site(4, &["o", "2"])], &body),
            Share::Shared
        );
        assert_eq!(
            shared_binding(&[site(3, &["o1"]), site(4, &["o2"])], &body),
            Share::Disjoint
        );
        assert_eq!(
            shared_binding(&[site(3, &[]), site(4, &[])], &body),
            Share::Shared
        );
        assert_eq!(
            shared_binding(&[site(3, &["o"]), site(3, &["o"])], &body),
            Share::Disjoint
        );
    }

    // frob:tests crates/grimble-bind/src/evidence.rs::shared_binding
    #[test]
    fn a_shared_argument_changed_between_the_calls_is_not_a_binding() {
        let src = "def t():\n    charge(o)\n    o = other()\n    charge(o)\n";
        let body = Body::of("t.py", src, 0, src.len()).expect("body");
        assert_eq!(
            shared_binding(&[site(2, &["o"]), site(4, &["o"])], &body),
            Share::Modified("o".to_owned())
        );
    }
}
