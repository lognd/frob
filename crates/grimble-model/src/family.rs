//! The members of a one-variable family (comptime.md 2.5, slice CT5): `never A: I uses ATOM [where EXPR]` and
//! `never A: I depends on REF [where EXPR]`. One member per implementer of `I` for which the condition holds, named
//! `C[X]`. Membership depends on interfaces, attrs and names only, never on flows or code, so no edit to either adds or
//! removes a member.

// frob:ticket 01MBAZN5Z3QJ7WXS9GKMZGNBV8

use crate::ast::{ClaimWhat, WhereExpr};
use crate::expr::Eval;
use crate::model::Index;
use crate::span::Span;
use crate::where_claim::{Problem, implementers, is_var, problem};

/// One derived `never X ...`.
pub(crate) struct FamilyMember {
    /// Full name of the node.
    pub full: String,
    /// Why the condition cannot be decided for this node, or `None`.
    pub undecided: Option<String>,
}

/// The lowering of one family.
pub(crate) struct FamilyLowered {
    /// The members in sorted order of node name.
    pub members: Vec<FamilyMember>,
    /// The MDL009 findings.
    pub problems: Vec<Problem>,
}

/// The parts of a family the lowering reads.
pub(crate) struct FamilySpec<'a> {
    /// The variable.
    pub var: &'a str,
    /// The interface it is bound to.
    pub iface: &'a str,
    /// The condition, if written.
    pub expr: Option<&'a WhereExpr>,
    /// The scope the claim is written in.
    pub ctx: &'a [String],
    /// The claim's span.
    pub span: Span,
}

impl<'a> FamilySpec<'a> {
    /// The lowering's view of a family sentence; `None` for any other claim.
    pub(crate) fn of(w: &'a ClaimWhat, span: Span, ctx: &'a [String]) -> Option<Self> {
        let ClaimWhat::Family {
            var, iface, expr, ..
        } = w
        else {
            return None;
        };
        Some(Self {
            var: &var.text,
            iface: &iface.text,
            expr: expr.as_deref(),
            ctx,
            span,
        })
    }
}

/// The mistakes of the head and the condition as MDL009 `where-shape` reasons.
fn shape_errors(spec: &FamilySpec<'_>) -> Vec<String> {
    let mut out = Vec::new();
    if !is_var(spec.var) {
        out.push(format!(
            "`{}` is not a variable: write one capital letter, for example `never A: I uses fs.write;`",
            spec.var
        ));
    }
    if let Some(e) = spec.expr {
        for v in e.variables() {
            if v != spec.var {
                out.push(format!(
                    "`{v}` is not a variable of this claim; a one-variable family may name only `{}`",
                    spec.var
                ));
            }
        }
    }
    out
}

// frob:ticket 01MBAZN5Z3QJ7WXS9GKMZGNBV8
/// Lower a family against the loaded model: the implementers of the bound interface for which the condition holds or cannot
/// be decided.
pub(crate) fn lower_family(idx: &Index<'_>, file: usize, spec: &FamilySpec<'_>) -> FamilyLowered {
    let shape = shape_errors(spec);
    if !shape.is_empty() {
        return FamilyLowered {
            members: Vec::new(),
            problems: shape
                .into_iter()
                .map(|m| problem(file, spec.span, &format!("where-shape: {m}")))
                .collect(),
        };
    }
    let members = decided_members(idx, spec);
    let problems = vacuity_problems(file, spec, members.is_empty());
    FamilyLowered { members, problems }
}

/// The implementers of the bound interface for which the condition holds or cannot be decided.
// frob:ticket 01MBBD1N6W1C3VCEKQGBJNP0ZX
fn decided_members(idx: &Index<'_>, spec: &FamilySpec<'_>) -> Vec<FamilyMember> {
    let domain = implementers(idx, spec.iface);
    let eval = spec
        .expr
        .map(|e| (e, Eval::new(idx, spec.ctx, (spec.var, ""), e)));
    let mut members = Vec::new();
    for x in &domain {
        let undecided = match &eval {
            None => None,
            Some((e, ev)) => match ev.holds(e, (x.as_str(), "")) {
                Ok(false) => continue,
                Ok(true) => None,
                Err(why) => Some(why),
            },
        };
        members.push(FamilyMember {
            full: x.clone(),
            undecided,
        });
    }
    members
}

/// The `where-vacuous` problem of a family with no member, and none otherwise.
// frob:ticket 01MBBD1N6W1C3VCEKQGBJNP0ZX
fn vacuity_problems(file: usize, spec: &FamilySpec<'_>, empty: bool) -> Vec<Problem> {
    if !empty {
        return Vec::new();
    }
    let says = match spec.expr {
        Some(e) => format!(
            "no implementer of `{}` satisfies `{}`",
            spec.iface,
            e.written()
        ),
        None => format!("no node implements `{}`", spec.iface),
    };
    vec![problem(
        file,
        spec.span,
        &format!("where-vacuous: {says}; the claim says nothing"),
    )]
}

// frob:ticket 01MBAZN5Z3QJ7WXS9GKMZGNBV8
/// The full node names of the members of a family sentence, in sorted order; empty for any other sentence and for a
/// family with a shape mistake. The binding reads these to give each member an entity of its own.
#[must_use]
pub fn family_members(
    idx: &Index<'_>,
    (file, ctx): (usize, &[String]),
    w: &ClaimWhat,
    span: Span,
) -> Vec<String> {
    let Some(spec) = FamilySpec::of(w, span, ctx) else {
        return Vec::new();
    };
    lower_family(idx, file, &spec)
        .members
        .into_iter()
        .map(|m| m.full)
        .collect()
}
