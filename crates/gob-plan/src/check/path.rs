//! GRL034: a path expression that says more than it means (docs/design/shared/grl-v2/03-core.md
//! section 3.6). Two things are caught: a repetition applied to a repetition (`calls+*`), which is
//! one repetition under a different name, and an alternative that lists the same branch twice
//! (`calls | calls`).

use super::{Code, Diagnostic};
use crate::grl::ast::{PathKind, PathRe};
use crate::grl::print_path;

// frob:ticket 01MADZH0DDF0C730P6CCEQCNSF
/// GRL034 for every path expression in `paths`.
pub(super) fn check(paths: &[&PathRe], out: &mut Vec<Diagnostic>) {
    for p in paths {
        visit(p, out);
    }
}

fn visit(p: &PathRe, out: &mut Vec<Diagnostic>) {
    match &p.node {
        PathKind::Verb(_) => {}
        PathKind::Seq(parts) => parts.iter().for_each(|q| visit(q, out)),
        PathKind::Alt(parts) => {
            for (i, q) in parts.iter().enumerate() {
                if let Some(first) = parts[..i].iter().find(|e| same(e, q)) {
                    out.push(
                        Diagnostic::new(
                            Code::Grl034,
                            format!("`{}` is listed twice in one alternative", print_path(q)),
                            q.span,
                            "repeated branch",
                        )
                        .with_secondary(first.span, "first written here")
                        .with_help(
                            "delete the repeat; an alternative matches when any branch does",
                        ),
                    );
                }
                visit(q, out);
            }
        }
        PathKind::Star(q) | PathKind::Plus(q) | PathKind::Opt(q) => {
            if matches!(
                q.node,
                PathKind::Star(_) | PathKind::Plus(_) | PathKind::Opt(_)
            ) {
                out.push(
                    Diagnostic::new(
                        Code::Grl034,
                        format!(
                            "`{}` repeats a repetition, which is the same as `{}`",
                            print_path(p),
                            print_path(&collapsed(p))
                        ),
                        p.span,
                        "one repetition says this",
                    )
                    .with_help("write a single `*`, `+` or `?` on the step"),
                );
            }
            visit(q, out);
        }
    }
}

/// Equal up to spans.
fn same(a: &PathRe, b: &PathRe) -> bool {
    print_path(a) == print_path(b)
}

/// The single repetition `outer(inner(x))` is the same as: `+` of `+` is `+`, `?` of `?` is `?`,
/// and any other pair allows zero repeats and many, so it is `*`.
fn collapsed(p: &PathRe) -> PathRe {
    let (outer, inner) = match &p.node {
        PathKind::Star(q) => ('*', q),
        PathKind::Plus(q) => ('+', q),
        PathKind::Opt(q) => ('?', q),
        _ => return p.clone(),
    };
    let (inner_op, x) = match &inner.node {
        PathKind::Star(x) => ('*', x),
        PathKind::Plus(x) => ('+', x),
        PathKind::Opt(x) => ('?', x),
        _ => return p.clone(),
    };
    let node = if outer == inner_op && outer != '*' {
        if outer == '+' {
            PathKind::Plus(x.clone())
        } else {
            PathKind::Opt(x.clone())
        }
    } else {
        PathKind::Star(x.clone())
    };
    PathRe { node, span: p.span }
}
