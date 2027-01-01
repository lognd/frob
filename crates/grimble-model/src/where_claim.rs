//! The members of a `where` claim (claim-compaction.md 4.2): the ordered pairs of distinct nodes that
//! carry `attr K` and satisfy the comparison. Membership depends on the attributes only, never on the
//! flows, so no flow edit adds or removes a member (section 3).

// frob:ticket 01MB9DQ8EEW8S9FEGP1E8R2HQ9

use crate::ast::{ClauseKind, CmpOp, EntityKind, Value};
use crate::model::Index;
use crate::span::Span;
use crate::text::value_text;

/// The parts of `never V1 REL V2 where attr K of L CMP attr K of R;` the lowering reads.
pub(crate) struct Spec<'a> {
    /// The subject variable.
    pub subject: &'a str,
    /// The object variable.
    pub object: &'a str,
    /// The attribute key.
    pub key: &'a str,
    /// The comparison.
    pub cmp: CmpOp,
    /// The variable of the left term.
    pub lhs: &'a str,
    /// The variable of the right term.
    pub rhs: &'a str,
    /// The claim's span (the anchor of a finding with no better place).
    pub span: Span,
}

/// One derived `never X rel Y`.
pub(crate) struct Member {
    /// Full names of the subject and object nodes.
    pub ends: (String, String),
    /// `attr layer 7 <= 8`: the key and the two values as the comparison read them.
    pub note: String,
    /// Why the comparison cannot be decided (a value is not a number), or `None`.
    pub undecided: Option<String>,
}

/// A mistake in the claim or in the attributes it reads (MDL009).
pub(crate) struct Problem {
    /// Index of the file holding the place.
    pub file: usize,
    /// The place.
    pub span: Span,
    /// The message.
    pub message: String,
}

/// The lowering of one claim.
pub(crate) struct Lowered {
    /// The members in sorted order of (subject, object).
    pub members: Vec<Member>,
    /// The MDL009 findings.
    pub problems: Vec<Problem>,
}

/// One node of the domain: a node that carries the key.
struct Carrier {
    full: String,
    /// The printed value, and the number when it is one.
    printed: String,
    number: Option<f64>,
}

/// True for the one-capital-letter variables of 4.1.
fn is_var(s: &str) -> bool {
    s.len() == 1 && s.bytes().all(|b| b.is_ascii_uppercase())
}

/// The variable mistakes of the claim head, as MDL009 `where-shape` reasons.
fn shape_errors(spec: &Spec<'_>) -> Vec<String> {
    let mut out = Vec::new();
    for v in [spec.subject, spec.object] {
        if !is_var(v) {
            out.push(format!(
                "`{v}` is not a variable: write one capital letter, for example `never A depends on B where ...`"
            ));
        }
    }
    if spec.subject == spec.object {
        out.push("the two variables must differ".to_owned());
    }
    let pair = [spec.subject, spec.object];
    if spec.lhs == spec.rhs || !pair.contains(&spec.lhs) || !pair.contains(&spec.rhs) {
        out.push(format!(
            "the comparison is between the two variables, `attr {} of {} ... attr {} of {}`",
            spec.key, spec.subject, spec.key, spec.object
        ));
    }
    out
}

// frob:ticket 01MB9DQ8EEW8S9FEGP1E8R2HQ9
/// Lower a `where` claim against the loaded model.
pub(crate) fn lower(idx: &Index<'_>, file: usize, spec: &Spec<'_>) -> Lowered {
    let problem = |file: usize, span: Span, m: String| Problem {
        file,
        span,
        message: format!("{m}; see `grimble explain where`"),
    };
    let shape = shape_errors(spec);
    if !shape.is_empty() {
        return Lowered {
            members: Vec::new(),
            problems: shape
                .into_iter()
                .map(|m| problem(file, spec.span, format!("where-shape: {m}")))
                .collect(),
        };
    }
    let numeric = matches!(spec.cmp, CmpOp::Lt | CmpOp::Le);
    let mut problems = Vec::new();
    let mut domain = Vec::new();
    for rec in idx
        .entities
        .iter()
        .filter(|r| r.entity.kind == EntityKind::Node)
    {
        let Some((span, value)) = rec.entity.clauses.iter().find_map(|c| match &c.kind {
            ClauseKind::Attr { key, value } if key.text == spec.key => Some((c.span, value)),
            _ => None,
        }) else {
            continue;
        };
        if rec
            .entity
            .clauses
            .iter()
            .any(|c| matches!(&c.kind, ClauseKind::Kind(k) if k.text == "test"))
        {
            problems.push(problem(
                rec.file,
                span,
                format!(
                    "where-test-node: `{}` is a `kind test` node carrying `attr {}`; its outgoing edges need no flow, so no declared path could refute a member with it as subject",
                    rec.full, spec.key
                ),
            ));
        }
        let (printed, number) = match value.as_ref().map(|v| &v.value) {
            None => (String::new(), None),
            Some(Value::List(_)) => {
                problems.push(problem(
                    rec.file,
                    span,
                    format!(
                        "where-list-value: `attr {}` of `{}` is a list; a `where` claim compares a string, ident or number",
                        spec.key, rec.full
                    ),
                ));
                (String::new(), None)
            }
            Some(v) => (
                value_text(v),
                match v {
                    Value::Number(n) => n.parse::<f64>().ok(),
                    _ => None,
                },
            ),
        };
        if numeric && number.is_none() {
            problems.push(problem(
                rec.file,
                span,
                format!(
                    "where-not-number: `attr {}` of `{}` is not a number, and `{}` compares numbers",
                    spec.key,
                    rec.full,
                    spec.cmp.text()
                ),
            ));
        }
        domain.push(Carrier {
            full: rec.full.clone(),
            printed,
            number,
        });
    }
    domain.sort_by(|a, b| a.full.cmp(&b.full));
    let members = members(spec, &domain);
    if members.is_empty() && problems.is_empty() {
        problems.push(problem(
            file,
            spec.span,
            format!(
                "where-vacuous: no two nodes satisfy `attr {} of {} {} attr {} of {}`; the claim says nothing",
                spec.key,
                spec.lhs,
                spec.cmp.text(),
                spec.key,
                spec.rhs
            ),
        ));
    }
    Lowered { members, problems }
}

/// The ordered pairs of distinct carriers for which the comparison holds, or cannot be decided.
fn members(spec: &Spec<'_>, domain: &[Carrier]) -> Vec<Member> {
    let mut out = Vec::new();
    for x in domain {
        for y in domain {
            if x.full == y.full {
                continue;
            }
            let (l, r) = if spec.lhs == spec.subject {
                (x, y)
            } else {
                (y, x)
            };
            let note = format!(
                "attr {} {} {} {}",
                spec.key,
                l.printed,
                spec.cmp.text(),
                r.printed
            );
            let member = |undecided: Option<String>| Member {
                ends: (x.full.clone(), y.full.clone()),
                note: note.clone(),
                undecided,
            };
            match (spec.cmp, l.number, r.number) {
                (CmpOp::Lt | CmpOp::Le, Some(a), Some(b)) => {
                    let hit = if spec.cmp == CmpOp::Lt { a < b } else { a <= b };
                    if hit {
                        out.push(member(None));
                    }
                }
                (CmpOp::Lt | CmpOp::Le, _, _) => {
                    let bad = if l.number.is_none() { l } else { r };
                    out.push(member(Some(format!(
                        "attr-undecided: `attr {}` of `{}` is not a number, so `{}` cannot be decided",
                        spec.key,
                        bad.full,
                        spec.cmp.text()
                    ))));
                }
                (CmpOp::Eq, _, _) => {
                    if l.printed == r.printed {
                        out.push(member(None));
                    }
                }
                (CmpOp::Ne, _, _) => {
                    if l.printed != r.printed {
                        out.push(member(None));
                    }
                }
            }
        }
    }
    out
}
