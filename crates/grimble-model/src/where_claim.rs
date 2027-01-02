//! The members of a `where` claim (claim-compaction.md 4.2): the ordered pairs of distinct nodes that
//! carry `attr K` and satisfy the comparison. Membership depends on the attributes only, never on the
//! flows, so no flow edit adds or removes a member (section 3).

// frob:ticket 01MB9DQ8EEW8S9FEGP1E8R2HQ9

use std::collections::BTreeSet;

use crate::ast::{ClaimWhat, ClauseKind, CmpOp, EntityKind, Header, Value};
use crate::claim::Graph;
use crate::model::{EntityRec, Index};
use crate::span::Span;
use crate::text::value_text;
use crate::units::{Exact, Rational, builtin};

impl<'a> Spec<'a> {
    // frob:ticket 01MB9EGFYFKQFQ49DP2RZ5JZP1
    /// The lowering's view of a `where` clause; `None` for any other claim sentence.
    pub(crate) fn of(w: &'a ClaimWhat, span: Span, ctx: &'a [String]) -> Option<Self> {
        let ClaimWhat::Where {
            subject,
            object,
            key,
            cmp,
            lhs,
            rhs,
            subject_iface,
            object_iface,
            expr,
            ..
        } = w
        else {
            return None;
        };
        Some(Self {
            subject: &subject.text,
            object: &object.text,
            key: &key.text,
            cmp: *cmp,
            lhs: &lhs.text,
            rhs: &rhs.text,
            subject_iface: subject_iface.as_ref().map(|i| i.text.as_str()),
            object_iface: object_iface.as_ref().map(|i| i.text.as_str()),
            expr: expr.as_deref(),
            ctx,
            span,
        })
    }
}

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
    /// The interface the subject variable is bound to (`A: I`); `None` is the unbound form.
    pub subject_iface: Option<&'a str>,
    /// The interface the object variable is bound to.
    pub object_iface: Option<&'a str>,
    /// The condition when it is an expression (comptime.md 2.4, CT4); `None` is the single comparison above.
    pub expr: Option<&'a crate::ast::WhereExpr>,
    /// The scope the claim is written in, for the node paths of an expression.
    pub ctx: &'a [String],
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
    /// The domain, sorted by full name.
    pub domain: Vec<Carrier>,
}

/// The full names of the nodes that implement `iface`; every node for the built-in `node`.
// frob:ticket 01MBAN9Y16ACZ2FBHZC3BQ6FT5
pub(crate) fn implementers(idx: &Index<'_>, iface: &str) -> BTreeSet<String> {
    if iface == "node" {
        return idx
            .entities
            .iter()
            .filter(|r| r.entity.kind == EntityKind::Node)
            .map(|r| r.full.clone())
            .collect();
    }
    idx.entities
        .iter()
        .chain(idx.extensions.iter())
        .filter(|r| {
            r.entity
                .clauses
                .iter()
                .any(|c| matches!(&c.kind, ClauseKind::Implements(i) if i.text == iface))
        })
        .map(|r| r.full.clone())
        .collect()
}

/// One node of the domain: a node that carries the key.
#[derive(Clone)]
pub(crate) struct Carrier {
    pub full: String,
    /// The printed value, and the number when it is one.
    pub printed: String,
    pub number: Option<f64>,
    /// What the value measures, for the exact comparison.
    pub measure: Measure,
}

/// The exact reading of a value (types-quartzite.md Q9): the comparison never goes through text or a float.
#[derive(Clone)]
pub(crate) enum Measure {
    /// Not a number or a quantity: a string, ident, date, list or an unknown unit.
    Other,
    /// A number or quantity that does not fit exact arithmetic (UNIT004).
    Overflow,
    /// The node implements the bound interface but does not set the key: an undecided member, never dropped (comptime.md 4).
    Missing,
    /// An exact magnitude in base units, and the kind of its unit (`None` for a bare number).
    Exact(Exact, Option<String>),
}

/// Why two values cannot be compared; `Left` says which side a single-sided reason is about.
#[derive(PartialEq, Eq, Debug)]
pub(crate) enum Clash {
    /// An order over a value that is not a number or quantity (the left one when true).
    NotNumber(bool),
    /// A value outside exact arithmetic (the left one when true).
    Overflow(bool),
    /// A node that does not set the key (the left one when true).
    Missing(bool),
    /// The dimensions differ.
    Dimension,
    /// The dimensions agree and the kinds differ.
    Kind,
}

// frob:ticket 01MBAHJBT9E1GMDQBPF38TYPB6
/// The exact reading of a value, read once when the carrier is built.
pub(crate) fn measure_of(v: &Value) -> Measure {
    let base = |q: &crate::ast::Quantity| match q.to_base(builtin()) {
        Ok(e) => Measure::Exact(e, builtin().unit_kind(&q.unit).map(str::to_owned)),
        Err(crate::units::UnitError::Overflow(_)) => Measure::Overflow,
        Err(_) => Measure::Other,
    };
    match v {
        Value::Number(n) => match Rational::parse_decimal(n) {
            Some(value) => Measure::Exact(
                Exact {
                    value,
                    dim: crate::units::Dimension::zero(builtin().bases().len()),
                },
                None,
            ),
            None => Measure::Overflow,
        },
        Value::Quantity(q) => base(q),
        _ => Measure::Other,
    }
}

/// True for the one-capital-letter variables of 4.1.
pub(crate) fn is_var(s: &str) -> bool {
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

/// A problem of a `where` claim, with the pointer to its explanation.
pub(crate) fn problem(file: usize, span: Span, m: &str) -> Problem {
    Problem {
        file,
        span,
        message: format!("{m}; see `grimble explain where`"),
    }
}

// frob:ticket 01MBBB3WF18BFXKP3RH66E1038
// frob:ticket 01MB9EG7NZ769G7WM67N43JYD5
/// The carrier a node gives a `where` claim, or `None` when it has no such attribute; its problems go to `problems`.
fn carrier(
    rec: &EntityRec<'_>,
    spec: &Spec<'_>,
    problems: &mut Vec<Problem>,
    bound: bool,
) -> Option<Carrier> {
    let numeric = matches!(spec.cmp, CmpOp::Lt | CmpOp::Le | CmpOp::Gt | CmpOp::Ge);
    let mut measure = Measure::Other;
    let Some((span, value)) = rec.entity.clauses.iter().find_map(|c| match &c.kind {
        ClauseKind::Attr { key, value } if key.text == spec.key => Some((c.span, value)),
        _ => None,
    }) else {
        return bound.then(|| Carrier {
            full: rec.full.clone(),
            printed: String::new(),
            number: None,
            measure: Measure::Missing,
        });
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
            &format!(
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
                &format!(
                    "where-list-value: `attr {}` of `{}` is a list; a `where` claim compares a string, ident or number",
                    spec.key, rec.full
                ),
            ));
            (String::new(), None)
        }
        Some(v) => {
            measure = measure_of(v);
            (
                value_text(v),
                match v {
                    Value::Number(n) => n.parse::<f64>().ok(),
                    _ => None,
                },
            )
        }
    };
    if numeric && matches!(measure, Measure::Other) {
        problems.push(problem(
            rec.file,
            span,
            &format!(
                "where-not-number: `attr {}` of `{}` is not a number, and `{}` compares numbers",
                spec.key,
                rec.full,
                spec.cmp.text()
            ),
        ));
    }
    Some(Carrier {
        full: rec.full.clone(),
        printed,
        number,
        measure,
    })
}

// frob:ticket 01MB9DQ8EEW8S9FEGP1E8R2HQ9
/// The carriers of every node, sorted by full name; nodes that carry the attribute badly add a problem. A node of a
/// bound variable's interface that lacks the key gets a `Missing` carrier; a node outside every bound interface adds none.
fn domain_of(
    idx: &Index<'_>,
    spec: &Spec<'_>,
    (subj, obj): (&Option<BTreeSet<String>>, &Option<BTreeSet<String>>),
    problems: &mut Vec<Problem>,
) -> Vec<Carrier> {
    let mut domain = Vec::new();
    for rec in idx
        .entities
        .iter()
        .filter(|r| r.entity.kind == EntityKind::Node)
    {
        let bound = [subj, obj]
            .into_iter()
            .flatten()
            .any(|s| s.contains(&rec.full));
        if subj.is_some() && obj.is_some() && !bound {
            continue;
        }
        domain.extend(carrier(rec, spec, problems, bound));
    }
    domain.sort_by(|a, b| a.full.cmp(&b.full));
    domain
}

// frob:ticket 01MB9DQ8EEW8S9FEGP1E8R2HQ9
/// The where-vacuous problem for a claim no two nodes satisfy.
fn vacuous(file: usize, spec: &Spec<'_>) -> Problem {
    problem(
        file,
        spec.span,
        &format!(
            "where-vacuous: no two nodes satisfy `attr {} of {} {} attr {} of {}`; the claim says nothing",
            spec.key,
            spec.lhs,
            spec.cmp.text(),
            spec.key,
            spec.rhs
        ),
    )
}

// frob:ticket 01MB9DQ8EEW8S9FEGP1E8R2HQ9
/// The lowering of a claim whose shape is wrong: no members, one `where-shape` problem per mistake; `None` when the shape is sound.
fn shape_failure(file: usize, spec: &Spec<'_>) -> Option<Lowered> {
    let shape = shape_errors(spec);
    if shape.is_empty() {
        return None;
    }
    Some(Lowered {
        members: Vec::new(),
        problems: shape
            .into_iter()
            .map(|m| problem(file, spec.span, &format!("where-shape: {m}")))
            .collect(),
        domain: Vec::new(),
    })
}

// frob:ticket 01MB9DQ8EEW8S9FEGP1E8R2HQ9
/// Lower a `where` claim against the loaded model.
pub(crate) fn lower(idx: &Index<'_>, file: usize, spec: &Spec<'_>) -> Lowered {
    if let Some(e) = spec.expr {
        return lower_expr(idx, file, spec, e);
    }
    if let Some(failed) = shape_failure(file, spec) {
        return failed;
    }
    let mut problems = Vec::new();
    let sets = (
        spec.subject_iface.map(|i| implementers(idx, i)),
        spec.object_iface.map(|i| implementers(idx, i)),
    );
    let domain = domain_of(idx, spec, (&sets.0, &sets.1), &mut problems);
    let members = members(spec, &domain, (&sets.0, &sets.1));
    if members.is_empty() && problems.is_empty() {
        problems.push(vacuous(file, spec));
    }
    Lowered {
        members,
        problems,
        domain,
    }
}

// frob:ticket 01MBASPG0AG43JNHT831WKPCW3
/// The ordered pairs of distinct nodes of the bound interfaces (every node for an unbound variable) for which the
/// condition holds or cannot be decided. A variable the head does not bind is `where-shape`, and there are no members.
fn lower_expr(
    idx: &Index<'_>,
    file: usize,
    spec: &Spec<'_>,
    expr: &crate::ast::WhereExpr,
) -> Lowered {
    let shape = where_shape_problems(spec, expr);
    if !shape.is_empty() {
        return expr_shape_failure(file, spec.span, shape);
    }
    let members = expr_members(idx, spec, expr);
    let problems = vacuous_problems(file, spec, expr, members.is_empty());
    Lowered {
        members,
        problems,
        domain: Vec::new(),
    }
}

/// A lowering with no member and one `where-shape` problem for each reason in `shape`.
// frob:ticket 01MBBD1N6W1C3VCEKQGBJNP0ZX
fn expr_shape_failure(file: usize, span: Span, shape: Vec<String>) -> Lowered {
    Lowered {
        members: Vec::new(),
        problems: shape
            .into_iter()
            .map(|m| problem(file, span, &format!("where-shape: {m}")))
            .collect(),
        domain: Vec::new(),
    }
}

/// The `where-vacuous` problem of a condition no pair satisfies, and none otherwise.
// frob:ticket 01MBBD1N6W1C3VCEKQGBJNP0ZX
fn vacuous_problems(
    file: usize,
    spec: &Spec<'_>,
    expr: &crate::ast::WhereExpr,
    empty: bool,
) -> Vec<Problem> {
    if !empty {
        return Vec::new();
    }
    vec![problem(
        file,
        spec.span,
        &format!(
            "where-vacuous: no two nodes satisfy `{}`; the claim says nothing",
            expr.written()
        ),
    )]
}

// frob:ticket 01MBASPG0AG43JNHT831WKPCW3
/// Why the head and the condition do not form a two-variable claim: a non-variable end, equal ends, or a condition
/// variable the head does not name.
fn where_shape_problems(spec: &Spec<'_>, expr: &crate::ast::WhereExpr) -> Vec<String> {
    let mut problems = Vec::new();
    for v in [spec.subject, spec.object] {
        if !is_var(v) {
            problems.push(format!(
                "`{v}` is not a variable: write one capital letter, for example `never A depends on B where ...`"
            ));
        }
    }
    if spec.subject == spec.object {
        problems.push("the two variables must differ".to_owned());
    }
    for v in expr.variables() {
        if v != spec.subject && v != spec.object {
            problems.push(format!(
                "`{v}` is not a variable of this claim; the condition may name `{}` and `{}`",
                spec.subject, spec.object
            ));
        }
    }
    problems
}

// frob:ticket 01MBASPG0AG43JNHT831WKPCW3
/// Every ordered pair of distinct nodes for which the condition holds or cannot be decided.
fn expr_members(idx: &Index<'_>, spec: &Spec<'_>, expr: &crate::ast::WhereExpr) -> Vec<Member> {
    let (subj, obj) = pair_sets(idx, spec);
    let all = all_nodes(idx);
    let eval = crate::expr::Eval::new(idx, spec.ctx, (spec.subject, spec.object), expr);
    let mut members = Vec::new();
    for x in subj.as_ref().unwrap_or(&all) {
        for y in obj.as_ref().unwrap_or(&all) {
            if x == y {
                continue;
            }
            let undecided = match eval.holds(expr, (x.as_str(), y.as_str())) {
                Ok(false) => continue,
                Ok(true) => None,
                Err(why) => Some(why),
            };
            members.push(Member {
                ends: (x.clone(), y.clone()),
                note: format!("where {}", expr.written()),
                undecided,
            });
        }
    }
    members
}

/// The nodes each variable ranges over: the implementers of its interface, `None` for an unbound variable.
fn pair_sets(
    idx: &Index<'_>,
    spec: &Spec<'_>,
) -> (Option<BTreeSet<String>>, Option<BTreeSet<String>>) {
    (
        spec.subject_iface.map(|i| implementers(idx, i)),
        spec.object_iface.map(|i| implementers(idx, i)),
    )
}

/// The full name of every node.
fn all_nodes(idx: &Index<'_>) -> BTreeSet<String> {
    implementers(idx, "node")
}

// frob:ticket 01MBBB3WF18BFXKP3RH66E1038
// frob:ticket 01MBAHJBT9E1GMDQBPF38TYPB6
/// Whether the comparison holds between the left and right values. Two measures compare exactly after scaling, and only
/// within one dimension and kind; anything else is a `Clash`, never `false`. `=` and `!=` on values that are not numbers
/// compare the printed text.
pub(crate) fn compare(cmp: CmpOp, l: &Carrier, r: &Carrier) -> Result<bool, Clash> {
    match (&l.measure, &r.measure) {
        (Measure::Missing, _) => Err(Clash::Missing(true)),
        (_, Measure::Missing) => Err(Clash::Missing(false)),
        (Measure::Overflow, _) => Err(Clash::Overflow(true)),
        (_, Measure::Overflow) => Err(Clash::Overflow(false)),
        (Measure::Exact(a, ka), Measure::Exact(b, kb)) => {
            if a.dim != b.dim {
                return Err(Clash::Dimension);
            }
            if ka != kb {
                return Err(Clash::Kind);
            }
            Ok(holds(cmp, a.value.exact_cmp(b.value)))
        }
        _ => match cmp {
            CmpOp::Eq => Ok(l.printed == r.printed),
            CmpOp::Ne => Ok(l.printed != r.printed),
            CmpOp::Lt | CmpOp::Le | CmpOp::Gt | CmpOp::Ge => {
                Err(Clash::NotNumber(matches!(l.measure, Measure::Other)))
            }
        },
    }
}

// frob:ticket 01MBBB3WF18BFXKP3RH66E1038
/// Whether `cmp` holds for the order of the left value against the right.
fn holds(cmp: CmpOp, ord: std::cmp::Ordering) -> bool {
    match cmp {
        CmpOp::Lt => ord.is_lt(),
        CmpOp::Le => ord.is_le(),
        CmpOp::Eq => ord.is_eq(),
        CmpOp::Ne => ord.is_ne(),
        CmpOp::Gt => ord.is_gt(),
        CmpOp::Ge => ord.is_ge(),
    }
}

/// The carriers of the pair (subject, object) in the order the comparison reads them.
fn read_order<'a>(spec: &Spec<'_>, x: &'a Carrier, y: &'a Carrier) -> (&'a Carrier, &'a Carrier) {
    if spec.lhs == spec.subject {
        (x, y)
    } else {
        (y, x)
    }
}

// frob:ticket 01MBAHJBT9E1GMDQBPF38TYPB6
/// The CLAIM003 reason of a comparison that cannot be decided: what is wrong, and where, what is wanted, what was got, the
/// fix and the page.
pub(crate) fn clash_message(
    (key, cmp): (&str, &str),
    (l, r): (&Carrier, &Carrier),
    clash: &Clash,
) -> String {
    let side = |left: bool| if left { l } else { r };
    let (head, wants, fix) = match clash {
        Clash::NotNumber(left) => (
            format!(
                "attr-undecided: `attr {}` of `{}` is not a number, so `{}` cannot be decided",
                key,
                side(*left).full,
                cmp
            ),
            "a number or a quantity on both sides",
            "write a number or a quantity, for example `attr K = 5s`",
        ),
        Clash::Missing(left) => (
            format!(
                "attr-undecided: `{}` implements the bound interface but does not set `attr {}`, so `{}` cannot be decided",
                side(*left).full,
                key,
                cmp
            ),
            "`attr KEY` set on both nodes",
            "set the key on that node, or bind the claim to an interface whose nodes all set it",
        ),
        Clash::Overflow(left) => (
            format!(
                "attr-undecided: `attr {}` of `{}` does not fit exact arithmetic",
                key,
                side(*left).full
            ),
            "a value within about 10^38 in base units",
            "write a smaller number or a larger unit, such as `1TiB` for `1024GiB`",
        ),
        Clash::Dimension => (
            format!(
                "attr-undecided: `attr {}` of `{}` and of `{}` differ in dimension, so `{}` is not decided",
                key, l.full, r.full, cmp
            ),
            "one dimension on both sides",
            "write both values in one dimension, for example both in seconds",
        ),
        Clash::Kind => (
            format!(
                "attr-undecided: `attr {}` of `{}` and of `{}` differ in kind, so `{}` is not decided",
                key, l.full, r.full, cmp
            ),
            "one kind on both sides",
            "write both values in units of one kind",
        ),
    };
    report(
        &head,
        &format!(
            "`{}` is {} and `{}` is {}",
            l.full, l.printed, r.full, r.printed
        ),
        (wants, &got_text(l, r), fix),
    )
}

/// An undecided member's reason in the checker's fixed order: what is wrong, here, wants, got, fix, see.
pub(crate) fn report(head: &str, here: &str, (wants, got, fix): (&str, &str, &str)) -> String {
    format!(
        "{head}\n  here: {here}\n  wants: {wants}\n  got: {got}\n  fix: {fix}\n  see: `grimble explain where`"
    )
}

// frob:ticket 01MBAHJBT9E1GMDQBPF38TYPB6
/// What the two values are, in the checker's words: `Time (s^1) and Size (B^1)`.
fn got_text(l: &Carrier, r: &Carrier) -> String {
    let one = |c: &Carrier| match &c.measure {
        Measure::Exact(e, _) => {
            format!(
                "{} ({})",
                builtin().class(&e.dim),
                builtin().describe(&e.dim)
            )
        }
        _ => "not a number".to_owned(),
    };
    format!("{} and {}", one(l), one(r))
}

/// The ordered pairs of distinct carriers for which the comparison holds, or cannot be decided.
// frob:ticket 01MB9EGFYFKQFQ49DP2RZ5JZP1
fn members(
    spec: &Spec<'_>,
    domain: &[Carrier],
    (subj, obj): (&Option<BTreeSet<String>>, &Option<BTreeSet<String>>),
) -> Vec<Member> {
    let mut out = Vec::new();
    // A bound variable ranges over its interface's implementers; an unbound one over the nodes that carry the key.
    let allowed = |set: &Option<BTreeSet<String>>, c: &Carrier| match set {
        Some(s) => s.contains(&c.full),
        None => !matches!(c.measure, Measure::Missing),
    };
    for x in domain.iter().filter(|c| allowed(subj, c)) {
        for y in domain.iter().filter(|c| allowed(obj, c)) {
            if x.full == y.full {
                continue;
            }
            let (l, r) = read_order(spec, x, y);
            let verdict = compare(spec.cmp, l, r);
            if verdict == Ok(false) {
                continue;
            }
            let undecided = verdict
                .err()
                .map(|c| clash_message((spec.key, spec.cmp.text()), (l, r), &c));
            out.push(Member {
                ends: (x.full.clone(), y.full.clone()),
                note: format!(
                    "attr {} {} {} {}",
                    spec.key,
                    l.printed,
                    spec.cmp.text(),
                    r.printed
                ),
                undecided,
            });
        }
    }
    out
}

// frob:ticket 01MB9EGFYFKQFQ49DP2RZ5JZP1
/// The `(subject, object)` full names of every member of a `where` claim, in sorted order; empty for any other sentence
/// and for a claim with a shape mistake. The binding reads these to give each member its own entity.
#[must_use]
pub fn member_pairs(
    idx: &Index<'_>,
    (file, ctx): (usize, &[String]),
    w: &ClaimWhat,
    span: Span,
) -> Vec<(String, String)> {
    let Some(spec) = Spec::of(w, span, ctx) else {
        return Vec::new();
    };
    lower(idx, file, &spec)
        .members
        .into_iter()
        .map(|m| m.ends)
        .collect()
}

// frob:ticket 01MB9EGFYFKQFQ49DP2RZ5JZP1
/// The first edge of the witness path of a refuted member that is not known to go strictly down (claim-compaction.md 4.5):
/// an edge whose pair itself satisfies the comparison or cannot be decided, or one with an end outside the domain. The
/// answer is the anchor of that edge's flow, or `None` when the path has no such edge.
pub(crate) fn root_of(
    idx: &Index<'_>,
    graph: Graph,
    ends: (&str, &str),
    spec: &Spec<'_>,
    domain: &[Carrier],
) -> Option<String> {
    let node = |full: &str| {
        idx.entities
            .iter()
            .position(|r| r.entity.kind == EntityKind::Node && r.full == full)
    };
    let carrier = |n: usize| domain.iter().find(|c| c.full == idx.entities[n].full);
    let by_expr = spec.expr.map(|e| {
        let (subj, obj) = pair_sets(idx, spec);
        (
            e,
            subj,
            obj,
            crate::expr::Eval::new(idx, spec.ctx, (spec.subject, spec.object), e),
        )
    });
    let mut at = node(ends.0)?;
    let to = node(ends.1)?;
    for name in crate::claim::flow_path(idx, graph, at, to)? {
        let rec = idx
            .entities
            .iter()
            .find(|r| r.entity.kind == EntityKind::Flow && r.full == name)?;
        let Header::Flow { from, to: end, .. } = &rec.entity.header else {
            return None;
        };
        let (tail, head) = (
            crate::claim::node_of(idx, &rec.ctx, from)?,
            crate::claim::node_of(idx, &rec.ctx, end)?,
        );
        let next = if tail == at { head } else { tail };
        let not_down = match (carrier(at), carrier(next)) {
            _ if by_expr.is_some() => by_expr.as_ref().is_none_or(|(e, subj, obj, eval)| {
                let (a, b) = (&idx.entities[at].full, &idx.entities[next].full);
                let inside = |set: &Option<BTreeSet<String>>, n: &String| {
                    set.as_ref().is_none_or(|s| s.contains(n))
                };
                !(inside(subj, a) && inside(obj, b))
                    || eval.holds(e, (a.as_str(), b.as_str())) != Ok(false)
            }),
            (Some(from_c), Some(to_c)) => {
                let (lhs, rhs) = read_order(spec, from_c, to_c);
                compare(spec.cmp, lhs, rhs) != Ok(false)
            }
            _ => true,
        };
        if not_down {
            return Some(format!("flow/{name}"));
        }
        at = next;
    }
    None
}

// frob:ticket 01MB9EGFYFKQFQ49DP2RZ5JZP1
/// The anchor of the `where` claim a member's anchor belongs to: `claim/fence[a, b]`, `claim/fence[a, b]|e1` and a clause
/// anchor of the member all give `claim/fence`. `None` for every anchor that is not a member's.
#[must_use]
pub fn member_parent(anchor: &str) -> Option<&str> {
    let head = anchor.split('|').next()?;
    let (parent, _) = head.split_once('[')?;
    let name = parent.strip_prefix("claim/")?;
    (!name.is_empty() && !name.contains('/')).then_some(parent)
}

/// What an `accept ... on ITEM` or `accept ... on ITEM[X, Y]` names, judged against the item's `where` sentence.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum AcceptTarget {
    /// The item has no `where` sentence and no member was written: an ordinary accept.
    Plain,
    /// A member was written but the item has no `where` sentence.
    NotWhere,
    /// The item is a `where` claim and no member was written (MDL009 `accept-names-member`); the members it has.
    Parent(Vec<String>),
    /// A member was written that the claim does not have; the members it has.
    NoMember(Vec<String>),
    /// The member's anchor, `claim/C[X, Y]` (or `claim/C[X]` for a family).
    Member(String),
}

// frob:ticket 01MBAZN5Z3QJ7WXS9GKMZGNBV8
/// The nodes of every member of a `where` claim (two each) or of a one-variable family (one each), in sorted order.
fn member_keys(
    idx: &Index<'_>,
    at: (usize, &[String]),
    w: &ClaimWhat,
    span: Span,
) -> Vec<Vec<String>> {
    match w {
        ClaimWhat::Family { .. } => crate::family::family_members(idx, at, w, span)
            .into_iter()
            .map(|x| vec![x])
            .collect(),
        _ => member_pairs(idx, at, w, span)
            .into_iter()
            .map(|(x, y)| vec![x, y])
            .collect(),
    }
}

// frob:ticket 01MB9EGJ5QRTKTMDTMV0WG9WKN
// frob:ticket 01MBAZN5Z3QJ7WXS9GKMZGNBV8
/// Judge what an accept on the item `rec` names (claim-compaction.md 4.4). `ends` holds the full names of the nodes of
/// `on C[X, Y]` or `on C[X]`, `None` when no member was written. Pure: it reads the lowering only.
#[must_use]
pub fn accept_target(
    rec: &EntityRec<'_>,
    idx: &Index<'_>,
    ends: Option<&[String]>,
) -> AcceptTarget {
    let found = rec.entity.clauses.iter().find_map(|c| match &c.kind {
        ClauseKind::What(w @ (ClaimWhat::Where { .. } | ClaimWhat::Family { .. })) => {
            Some((w, c.span))
        }
        _ => None,
    });
    let Some((w, span)) = found else {
        return if ends.is_some() {
            AcceptTarget::NotWhere
        } else {
            AcceptTarget::Plain
        };
    };
    let keys = member_keys(idx, (rec.file, &rec.ctx), w, span);
    let names = || {
        keys.iter()
            .map(|k| format!("{}[{}]", rec.full, k.join(", ")))
            .collect::<Vec<_>>()
    };
    match ends {
        None => AcceptTarget::Parent(names()),
        Some(e) if keys.iter().any(|k| k.as_slice() == e) => {
            AcceptTarget::Member(format!("claim/{}[{}]", rec.full, e.join(", ")))
        }
        Some(_) => AcceptTarget::NoMember(names()),
    }
}

// frob:ticket 01MB9EGJ5QRTKTMDTMV0WG9WKN
// frob:ticket 01MBAZN5Z3QJ7WXS9GKMZGNBV8
/// The anchor of the member an `accept ... on C[X, Y]` (or `C[X]`) names, resolved from the scope `ctx`; `None` when the
/// exception writes no member or any part does not resolve to one.
#[must_use]
pub fn accept_member_anchor(
    idx: &Index<'_>,
    ctx: &[String],
    x: &crate::ast::Exception,
) -> Option<String> {
    let (on, ends) = (x.on.as_ref()?, x.member.as_ref()?);
    let node = |p: &crate::ast::RefPath| {
        let r = idx.resolve(ctx, p)?;
        (idx.kind(r.rec) == EntityKind::Node).then(|| idx.entities[r.rec].full.clone())
    };
    let rec = &idx.entities[idx.resolve(ctx, on)?.rec];
    let full: Option<Vec<String>> = ends.iter().map(node).collect();
    match accept_target(rec, idx, Some(&full?)) {
        AcceptTarget::Member(anchor) => Some(anchor),
        _ => None,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A carrier of `value` base units of seconds (or bytes when `size`) and the given kind.
    fn carrier(value: i128, size: bool, kind: Option<&str>) -> Carrier {
        Carrier {
            full: "n".to_owned(),
            printed: value.to_string(),
            number: None,
            measure: Measure::Exact(
                Exact {
                    value: Rational::new(value, 1).unwrap(),
                    dim: builtin().base_dim(if size { "B" } else { "s" }).unwrap(),
                },
                kind.map(str::to_owned),
            ),
        }
    }

    // frob:tests crates/grimble-model/src/where_claim.rs::compare
    // frob:ticket 01MBAHJBT9E1GMDQBPF38TYPB6
    #[test]
    fn equal_dimensions_of_different_kind_clash() {
        let (a, b) = (
            carrier(1, false, Some("duration")),
            carrier(1, false, Some("instant")),
        );
        assert_eq!(compare(CmpOp::Eq, &a, &b), Err(Clash::Kind));
        assert_eq!(compare(CmpOp::Lt, &a, &b), Err(Clash::Kind));
        let c = carrier(1, false, Some("duration"));
        assert_eq!(compare(CmpOp::Eq, &a, &c), Ok(true));
        assert_eq!(compare(CmpOp::Ne, &a, &c), Ok(false));
    }

    // frob:tests crates/grimble-model/src/where_claim.rs::compare
    // frob:ticket 01MBAHJBT9E1GMDQBPF38TYPB6
    #[test]
    fn different_dimensions_clash_before_kinds() {
        let (a, b) = (carrier(1, false, None), carrier(1, true, None));
        assert_eq!(compare(CmpOp::Eq, &a, &b), Err(Clash::Dimension));
    }
}
