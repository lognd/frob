//! What makes an evidence item count (evidence-strength.md 4), for the checks binding can decide statically.
//!
//! Two questions live here. [`classify`] marks, per `verified_by` clause, the matched units that are
//! real test units (the universal model's test marker, the TypeScript runner convention, a test file
//! cited whole) or a non-stub case path; a handler or a helper under `tests/` is not evidence
//! (VMOD014). [`Reach::repeats`] answers the `idempotent` question: does one test call the unit twice,
//! on different lines, with an argument in common. Assertions are not read here (slice 3).

// frob:ticket 01M9WXZ80AX255ZB5S864DVW47

use std::collections::{BTreeSet, HashMap, HashSet};

use gob_symbols::{EdgeKind, FileSymbols, Status as EdgeStatus, SymbolGraph};

use crate::code::{Code, CodeFile};
use crate::eval::path_of;
use crate::relation::ClauseResult;
use crate::types::Role;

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

/// Mark on `result` the units of a `verified_by` clause that are tests, and whether its paths name a real case.
///
/// Only the evidence clauses of planning entities are marked; every other clause is left as it was.
pub(crate) fn classify(code: &Code, result: &mut ClauseResult) {
    if result.clause.role != Role::VerifiedBy {
        return;
    }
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
    result.tests = tests;
    result.case_ok = result.tests.is_empty() && real_case(code, result);
    tracing::debug!(
        anchor = %result.clause.anchor,
        tests = result.tests.len(),
        case = result.case_ok,
        "evidence clause classified"
    );
}

/// True when the clause names at least one case directory and every one it names is a non-stub case.
fn real_case(code: &Code, result: &ClauseResult) -> bool {
    let expects: BTreeSet<String> = result
        .paths
        .iter()
        .map(|p| crate::vmodel_status::expect_of(p))
        .chain(crate::vmodel_status::bare_dir_expect(result))
        .collect();
    let stubs: Vec<bool> = expects
        .iter()
        .filter_map(|e| {
            let text = code.file(e)?.source()?;
            let stub = toml::from_str::<toml::Table>(&text)
                .ok()
                .and_then(|t| {
                    t.get("status")
                        .and_then(|s| s.as_str())
                        .map(|s| s == "stub")
                })
                .unwrap_or(false);
            Some(stub)
        })
        .collect();
    !stubs.is_empty() && !stubs.contains(&true)
}

/// The code a repeat check reads: the folded files and the call graph over them.
#[derive(Clone, Copy)]
pub struct Reach<'a> {
    /// Every walked file, for call-site text.
    pub code: &'a Code,
    /// The symbol graph, for resolved call edges.
    pub graph: &'a SymbolGraph,
}

/// What a repeat check decided about one test unit and one target unit.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Repeat {
    /// Two call sites on different lines share an argument.
    Yes,
    /// Decided no; says what the test does instead.
    No(String),
    /// A call the walk cannot place could be the target, or a call site cannot be read.
    Unknown,
}

/// A call site of the target: its line and the arguments as written.
struct Site {
    line: u32,
    args: Vec<String>,
}

impl Reach<'_> {
    /// Does the test unit `test` call `target` at two sites on different lines that share an argument binding?
    ///
    /// Direct calls only: the calls in the test's own body. A call through a helper, a fixture or an
    /// opaque receiver is Unknown when it could be the target, never a pass.
    pub fn repeats(&self, test: &str, target: &str) -> Repeat {
        let Some(file) = self.code.file(path_of(test)) else {
            return Repeat::Unknown;
        };
        let Some(sym) = file.symbols() else {
            return Repeat::Unknown;
        };
        if !sym.symbols.iter().any(|r| r.symref.to_string() == test) {
            return Repeat::Unknown;
        }
        let want = target.rsplit("::").next().unwrap_or(target);
        let want = want.rsplit('.').next().unwrap_or(want);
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
        if lines.len() < 2 {
            return if unknown {
                Repeat::Unknown
            } else {
                Repeat::No(format!(
                    "calls {want} on {} line(s), at least 2 are needed",
                    lines.len()
                ))
            };
        }
        let Some(sites) = sites_of(file, sym, test, want, &lines) else {
            return Repeat::Unknown;
        };
        if shares_binding(&sites) {
            Repeat::Yes
        } else {
            Repeat::No(format!(
                "calls {want} {} times with no argument in common",
                sites.len()
            ))
        }
    }
}

/// The call sites of `want` in the body of `test` on `lines`, with their arguments read from source.
fn sites_of(
    file: &CodeFile,
    sym: &FileSymbols,
    test: &str,
    want: &str,
    lines: &BTreeSet<u32>,
) -> Option<Vec<Site>> {
    let src = file.source()?;
    let mut out: Vec<Site> = Vec::new();
    for c in &sym.calls {
        if c.callee != want || c.caller.to_string() != test || !lines.contains(&c.line) {
            continue;
        }
        if c.end <= c.start {
            return None;
        }
        let call = src.get(c.start..c.end)?;
        out.push(Site {
            line: c.line,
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

/// True when two sites on different lines carry the same argument text, or both carry none.
fn shares_binding(sites: &[Site]) -> bool {
    sites.iter().enumerate().any(|(i, a)| {
        sites[i + 1..].iter().any(|b| {
            a.line != b.line
                && ((a.args.is_empty() && b.args.is_empty())
                    || a.args.iter().any(|x| b.args.contains(x)))
        })
    })
}

/// True when some planning clause is `verified_by ... for idempotent`, so the call graph is needed.
pub fn needs_reach(model: &crate::model::Model) -> bool {
    model.plan.iter().any(|p| {
        p.node.clauses.iter().any(|c| {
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

    #[test]
    fn a_shared_argument_on_two_lines_is_a_binding() {
        let site = |line, args: &[&str]| Site {
            line,
            args: args.iter().map(|s| (*s).to_owned()).collect(),
        };
        assert!(shares_binding(&[
            site(3, &["o", "1"]),
            site(4, &["o", "2"])
        ]));
        assert!(!shares_binding(&[site(3, &["o1"]), site(4, &["o2"])]));
        assert!(shares_binding(&[site(3, &[]), site(4, &[])]));
        assert!(!shares_binding(&[site(3, &["o"]), site(3, &["o"])]));
    }
}
