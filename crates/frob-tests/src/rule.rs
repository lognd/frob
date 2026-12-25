//! `TEST001`: a `frob:tests` directive names nothing the graph can find.

use std::collections::HashMap;

use gob_directives::DirectiveRecord;
use gob_rules::{Finding, RuleDecl, RuleId};
use gob_symbols::{ResolveError, SymbolGraph};
use rayon::prelude::*;

use crate::catalog::is_test_fn;
use crate::rules::test001::Test001;

/// `TEST001` using only the naming heuristic to recognise tests.
pub fn test001(records: &[DirectiveRecord], graph: &SymbolGraph) -> Vec<Finding> {
    test001_with_sources(records, graph, &|_| None)
}

// frob:ticket 01MAHQJ0F6036KBJGMN4XKPXZ1
/// `TEST001` with `read(path)` supplying file text for the `#[test]` attribute scan.
pub fn test001_with_sources(
    records: &[DirectiveRecord],
    graph: &SymbolGraph,
    read: &dyn Fn(&str) -> Option<String>,
) -> Vec<Finding> {
    let id: RuleId = Test001::DEF
        .id
        .parse()
        .unwrap_or_else(|e| unreachable!("the rule macro validates the id: {e}"));
    let mut out = Vec::new();
    let (targets, resolved) = resolve_targets(records, graph);
    let mut texts: HashMap<String, Option<String>> = HashMap::new();
    let mut is_test = |rec: &gob_symbols::SymbolRecord| {
        let text = texts
            .entry(rec.symref.path().to_owned())
            .or_insert_with(|| read(rec.symref.path()));
        is_test_fn(rec, text.as_deref())
    };
    for ((rec, target), resolved) in targets.into_iter().zip(resolved) {
        let covers = rec.source.is_some();
        let ok = match &resolved {
            Ok(found) => covers || is_test(found),
            Err(ResolveError::Ambiguous(candidates)) => {
                covers
                    || candidates
                        .iter()
                        .filter_map(|c| graph.get(c))
                        .any(&mut is_test)
            }
            Err(ResolveError::NotFound(_)) => false,
        };
        if ok {
            continue;
        }
        let dotted = dotted_member_form(target)
            .filter(|d| !matches!(graph.resolve(d), Err(ResolveError::NotFound(_))));
        let message = if let Some(d) = dotted {
            tracing::debug!(target, dotted = %d, "TEST001 dotted-member hint");
            format!(
                "`frob:tests {target}` names no symbol in the graph; members nest with `.` (code-model.md section 2), write `{d}`"
            )
        } else if covers {
            format!(
                "`frob:tests {target}` names no symbol in the graph; fix the symref or remove the directive"
            )
        } else {
            format!(
                "`frob:tests {target}` names no test function in the graph; fix the symref or remove the directive"
            )
        };
        tracing::debug!(target, covers, "TEST001");
        out.push(Finding::new(
            id.clone(),
            Test001::DEF.severity,
            Some(rec.span),
            message,
            target,
        ));
    }
    out
}

/// A `frob:tests` directive with its first argument.
type Targets<'a> = Vec<(&'a DirectiveRecord, &'a str)>;

/// What a `frob:tests` argument resolves to.
type Resolved<'a> = Result<&'a gob_symbols::SymbolRecord, ResolveError>;

// frob:ticket 01MAHQJ0F6036KBJGMN4XKPXZ1
/// Every `frob:tests` directive with its first argument, and what each argument resolves to in `graph`.
fn resolve_targets<'a>(
    records: &'a [DirectiveRecord],
    graph: &'a SymbolGraph,
) -> (Targets<'a>, Vec<Resolved<'a>>) {
    let targets: Targets<'a> = records
        .iter()
        .filter(|r| r.namespace == "frob" && r.verb == "tests")
        .filter_map(|r| r.args.positional.first().map(|t| (r, t.value.as_str())))
        .collect();
    // Resolving a symref that is not exact scans the whole graph, so the lookups run side by side;
    // the host-bound text reads and the findings stay sequential, in directive order.
    let resolved: Vec<Resolved<'a>> = targets
        .par_iter()
        .map(|(_, target)| graph.resolve(target))
        .collect();
    (targets, resolved)
}

/// The `path::Type.method` spelling of a `path::Type::method` symref, when it nests more than one qualname segment.
// frob:ticket 01M4BMRXQ0H30CBE9V02RPYTC8
fn dotted_member_form(target: &str) -> Option<String> {
    let (locator, qualname) = target.split_once("::")?;
    qualname
        .contains("::")
        .then(|| format!("{locator}::{}", qualname.replace("::", ".")))
}
