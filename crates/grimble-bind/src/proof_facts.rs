//! The completeness facts of one snapshot, built from data the symbol graph and the owner table
//! already hold (code-proofs.md section 7, slice 2b; CAP 6.1).
//!
//! Every call edge of the graph is either a `Must` symbolic edge (a closure edge) or a gap on its
//! caller; every parse hole, failed parse, unparsed file and not-`Must`-owned unit is a gap on the
//! unit that carries it. A fact is never dropped. The adapter data that does not exist yet (an
//! unexpanded macro site, an import-time effect) leaves P4 and P6 `no-fact-kind`, so no
//! certificate built here is `proven`.

// frob:ticket 01M9YWFADKKEPWXS5JFC4DGNK3

use std::collections::BTreeSet;

use gob_symbols::{
    EdgeBasis, EdgeKind, GapReason, ParseStatus, Status, StatusEdge, Symref, Target,
};
use grimble_model::completeness::{Gap, ScopeFacts};
use grimble_model::proof::Certificate;

use crate::caps::is_test_source;
use crate::eval::Cx;

/// One walked file: its path, how it parsed, and the units it holds.
pub(crate) struct FileFacts<'a> {
    pub(crate) path: &'a str,
    pub(crate) parse: &'a ParseStatus,
    pub(crate) units: &'a [String],
}

/// The gap a call edge without a proven `Must` target leaves on its caller.
// frob:ticket 01MA0FFN61Z9JR680WMNXDP62M
fn open_gap(e: &StatusEdge) -> Gap {
    if e.to.is_none() {
        return match e.reason {
            Some(GapReason::Dynamic) => Gap::UnboundedEffect,
            Some(GapReason::LocalValue) => Gap::FunctionValue,
            _ => Gap::OpenEdge,
        };
    }
    if e.basis == EdgeBasis::NameOnly {
        Gap::NameOnlyEdge
    } else {
        Gap::OpenEdge
    }
}

/// Build the facts. `is_unit` says whether a symref text is a computed ownership unit; a caller
/// or callee that is not one is placed on its file unit. `not_must_owned` lists the units no
/// `Must` owner covers.
pub(crate) fn build(
    edges: &[StatusEdge],
    is_unit: &dyn Fn(&str) -> bool,
    not_must_owned: &[String],
    files: &[FileFacts<'_>],
) -> ScopeFacts {
    let mut f = ScopeFacts::new();
    let unit_of = |s: &Symref| -> String {
        let t = s.to_string();
        if is_unit(&t) {
            t
        } else {
            Symref::file(s.path()).to_string()
        }
    };
    for u in not_must_owned {
        f.gap(u, Gap::Unowned, None);
    }
    for file in files {
        let gap = match file.parse {
            ParseStatus::Complete => continue,
            ParseStatus::Partial { .. } | ParseStatus::Failed { .. } => Gap::ParseHole,
            ParseStatus::NotParsed => Gap::SkippedFile,
        };
        let file_unit = Symref::file(file.path).to_string();
        for u in file.units.iter().chain(std::iter::once(&file_unit)) {
            f.gap(u, gap, Some(file.path));
        }
    }
    // a reference to a function used as a value is a May hop unless the same site is a call
    let called: BTreeSet<(String, Option<u32>, String)> = edges
        .iter()
        .filter(|e| e.kind == EdgeKind::Calls)
        .filter_map(|e| Some((e.from.to_string(), e.line, e.to.as_ref()?.to_string())))
        .collect();
    for e in edges {
        if !matches!(e.kind, EdgeKind::Calls | EdgeKind::References) {
            continue;
        }
        let from = unit_of(&e.from);
        f.unit(&from);
        let site = format!("{}:{}", e.from.path(), e.line.unwrap_or(0));
        let by_value = e.kind == EdgeKind::References;
        if let (Some(to), false) = (&e.to, by_value) {
            if !matches!(to.target(), Target::Symbol(_)) {
                f.gap(&from, Gap::OpenEdge, Some(&site));
            } else if e.basis == EdgeBasis::Symbolic && e.status == Status::Must {
                f.must_edge(&from, &unit_of(to));
            } else {
                f.gap(&from, open_gap(e), Some(&site));
            }
            if e.basis == EdgeBasis::NameOnly && is_test_source(e.from.path()) {
                f.gap(&from, Gap::DroppedByTestPath, Some(&site));
            }
        } else if let Some(to) = &e.to {
            if !called.contains(&(e.from.to_string(), e.line, to.to_string())) {
                f.gap(&from, Gap::FunctionValue, Some(&site));
            }
        } else if !by_value {
            f.gap(&from, open_gap(e), Some(&site));
        }
    }
    f
}

/// The completeness facts of the whole snapshot. Built once per run: they do not depend on the
/// claimed node, and rebuilding them per `never` claim walked every edge again each time.
// frob:ticket 01MA2BYCK3VSK9WM3CQ223JRPM
pub(crate) fn scope_facts(cx: &Cx<'_>) -> ScopeFacts {
    let not_must: Vec<String> = cx
        .owners
        .units
        .iter()
        .filter(|(_, uo)| !matches!(uo.merged.owner, gob_walk::Owner::Must(_)))
        .map(|(k, _)| k.clone())
        .collect();
    let infos: Vec<(String, ParseStatus, Vec<String>)> = cx
        .graph
        .files()
        .map(|(path, info)| {
            let units = cx
                .owners
                .files
                .get(path)
                .map(|fo| fo.units.clone())
                .unwrap_or_default();
            (path.to_owned(), info.parse_status.clone(), units)
        })
        .collect();
    let files: Vec<FileFacts<'_>> = infos
        .iter()
        .map(|(path, parse, units)| FileFacts { path, parse, units })
        .collect();
    build(
        cx.graph.edges_with_status(),
        &|u| cx.owners.units.contains_key(u),
        &not_must,
        &files,
    )
}

/// The certificate for `claim never NODE ...`: the scope is every unit `node` owns or may own,
/// closed over `Must` edges. `facts` is [`scope_facts`] of the same snapshot.
// frob:ticket 01M9YWFADKKEPWXS5JFC4DGNK3
// frob:ticket 01MA2BYCK3VSK9WM3CQ223JRPM
pub(crate) fn never_certificate(cx: &Cx<'_>, facts: &ScopeFacts, node: &str) -> Certificate {
    let roots: Vec<String> = cx
        .owners
        .units
        .iter()
        .filter(|(_, uo)| match &uo.merged.owner {
            gob_walk::Owner::Must(n) => n.as_str() == node,
            gob_walk::Owner::May(set) | gob_walk::Owner::Unknown(set) => {
                set.is_empty() || set.iter().any(|n| n.as_str() == node)
            }
            gob_walk::Owner::Foreign => false,
        })
        .map(|(k, _)| k.clone())
        .collect();
    let cert = facts.certificate_over("never", node, &roots);
    tracing::debug!(
        node,
        roots = roots.len(),
        "never certificate built from facts"
    );
    cert
}

#[cfg(test)]
mod tests {
    use super::*;
    use grimble_model::proof::PremiseId;

    fn sym(s: &str) -> Symref {
        s.parse().expect("symref")
    }

    fn edge(from: &str, to: Option<&str>, status: Status, basis: EdgeBasis) -> StatusEdge {
        StatusEdge {
            basis,
            from: sym(from),
            to: to.map(sym),
            kind: EdgeKind::Calls,
            status,
            name: None,
            reason: None,
            qualifier: None,
            line: Some(3),
            text: None,
        }
    }

    fn reason(c: &Certificate, id: PremiseId) -> Option<&'static str> {
        c.premises()
            .iter()
            .find(|(p, _)| *p == id)
            .and_then(|(_, p)| p.reason().map(|r| r.kind))
    }

    fn run(edges: &[StatusEdge], files: &[FileFacts<'_>]) -> Certificate {
        let units = ["src/a.py::a", "src/a.py::b"];
        let f = build(edges, &|u| units.contains(&u), &[], files);
        f.certificate_over("never", "n", &["src/a.py::a".to_string()])
    }

    #[test]
    fn a_must_symbolic_edge_closes_and_a_clean_scope_still_is_not_proven() {
        let e = edge(
            "src/a.py::a",
            Some("src/a.py::b"),
            Status::Must,
            EdgeBasis::Symbolic,
        );
        let c = run(&[e], &[]);
        assert!(reason(&c, PremiseId::CallClosed).is_none());
        assert!(c.proven().is_none());
    }

    #[test]
    fn an_unresolved_callee_is_an_open_edge() {
        let c = run(
            &[edge("src/a.py::a", None, Status::May, EdgeBasis::Symbolic)],
            &[],
        );
        assert_eq!(reason(&c, PremiseId::CallClosed), Some("open-edge"));
    }

    // frob:ticket 01MA0FFN61Z9JR680WMNXDP62M
    #[test]
    fn a_computed_call_is_an_unbounded_effect() {
        let mut e = edge("src/a.py::a", None, Status::May, EdgeBasis::Symbolic);
        e.reason = Some(GapReason::Dynamic);
        assert_eq!(
            reason(&run(&[e], &[]), PremiseId::NotDynamic),
            Some("dynamic")
        );
    }

    #[test]
    fn a_name_guess_is_name_only() {
        let n = edge(
            "src/a.py::a",
            Some("src/a.py::b"),
            Status::May,
            EdgeBasis::NameOnly,
        );
        assert_eq!(
            reason(&run(&[n], &[]), PremiseId::CallClosed),
            Some("name-only")
        );
    }

    #[test]
    fn a_hole_in_a_reached_callee_file_names_parse_hole() {
        let e = edge(
            "src/a.py::a",
            Some("src/a.py::b"),
            Status::Must,
            EdgeBasis::Symbolic,
        );
        let parse = ParseStatus::Partial { holes: 1 };
        let units = vec!["src/a.py::b".to_string()];
        let c = run(
            &[e],
            &[FileFacts {
                path: "src/a.py",
                parse: &parse,
                units: &units,
            }],
        );
        assert_eq!(reason(&c, PremiseId::Parsed), Some("parse-hole"));
    }

    #[test]
    fn an_unparsed_file_is_skipped() {
        let parse = ParseStatus::NotParsed;
        let units = vec!["src/a.py::a".to_string()];
        let c = run(
            &[],
            &[FileFacts {
                path: "src/a.py",
                parse: &parse,
                units: &units,
            }],
        );
        assert_eq!(reason(&c, PremiseId::Owned), Some("skipped-file"));
    }
}
