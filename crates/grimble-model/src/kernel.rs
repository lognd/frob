//! Kernel findings over the declared flows (grmb-spec 4.1, 4.2, 4.6): label closure against node
//! clearance, trust crossings without an endorsing boundary, and foreign flows without a rate.

// frob:ticket 01M4FGYG9TXDAMZ2VS2ZHGJKX1

use crate::ast::{ClauseKind, Direction, Entity, EntityKind, Header, LinkKind};
use crate::fold::{LABELS, TRUST_LEVELS};
use crate::model::{EntityRec, Index};
use crate::span::Span;
use crate::text::canonical_level;

/// Which kernel rule a [`FlowFinding`] belongs to.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum FlowRule {
    /// A label above the destination node's clearance, not declassified on the flow.
    LabelClosure,
    /// A flow into a higher-trust node with no endorsing boundary.
    Unendorsed,
    /// A flow from a foreign node with no `rate`.
    NoRate,
}

impl FlowRule {
    /// The rule id.
    pub const fn id(self) -> &'static str {
        match self {
            Self::LabelClosure => "FLOW001",
            Self::Unendorsed => "FLOW002",
            Self::NoRate => "FLOW003",
        }
    }
}

/// One kernel finding on a flow: the rule, the flow's span and the message naming the flow.
#[derive(Clone, PartialEq, Eq, Debug)]
pub struct FlowFinding {
    /// The rule.
    pub rule: FlowRule,
    /// The index of the file holding the flow.
    pub file: usize,
    /// The flow's full name (the finding anchor).
    pub flow: String,
    /// The span to report on (the flow's name).
    pub span: Span,
    /// The message.
    pub message: String,
}

/// The position of `name` in `lattice`, lowest first; `None` when it is no element.
pub(crate) fn rank(lattice: &[&str], name: &str) -> Option<usize> {
    lattice.iter().position(|e| *e == name)
}

/// The trust element and clearance of node record `rec`. A node with no `clearance` is MDL008 and
/// is read as `Public`, the lowest element, so any labelled flow into it fails closed.
// frob:ticket 01M9X5TCH4K3TSZ6JBEQM41GKK
pub(crate) fn node_levels(idx: &Index<'_>, rec: usize) -> (Option<String>, String) {
    let e = idx.entities[rec].entity;
    let trust = match &e.header {
        Header::Node { trust } => trust.as_ref().map(|t| t.text.clone()),
        _ => None,
    };
    let clearance = e
        .clauses
        .iter()
        .find_map(|c| match &c.kind {
            ClauseKind::Clearance(l) => Some(l.text.clone()),
            _ => None,
        })
        .unwrap_or_else(|| LABELS[0].to_owned());
    (trust, clearance)
}

/// A boundary acting on a flow: direction, the data direction it is limited to, from, to.
type Bound = (Direction, Option<String>, String, String);

/// The boundaries acting on flow record `flow`.
// frob:ticket 01MA5F92GVH1B44K3XGR1RXK5R
fn boundaries_on(idx: &Index<'_>, flow: usize) -> Vec<Bound> {
    idx.entities
        .iter()
        .filter_map(|b| match &b.entity.header {
            Header::Boundary {
                direction,
                flow: f,
                part,
                from,
                to,
                ..
            } if idx.resolve(&b.ctx, f).is_some_and(|r| r.rec == flow) => Some((
                *direction,
                part.as_ref().map(|p| p.text.clone()),
                from.text.clone(),
                to.text.clone(),
            )),
            _ => None,
        })
        .collect()
}

/// The kernel findings of the single flow record `rec` (index `at` in `idx`).
///
/// Each data direction of the verb is checked on its own (language-v2.md 3.1): `sends` moves its
/// label from the subject to the object, `returns` from the object to the subject.
// frob:ticket 01MA25AVGCQ34VDGTM7HC8K94P
fn flow_findings(idx: &Index<'_>, at: usize, rec: &EntityRec<'_>, out: &mut Vec<FlowFinding>) {
    let Header::Flow { from, to, .. } = &rec.entity.header else {
        return;
    };
    let resolve_node = |p| {
        idx.resolve(&rec.ctx, p)
            .filter(|r| idx.kind(r.rec) == EntityKind::Node)
            .map(|r| r.rec)
    };
    let (Some(subject), Some(object)) = (resolve_node(from), resolve_node(to)) else {
        return;
    };
    let bounds = boundaries_on(idx, at);
    let has_rate = rec
        .entity
        .clauses
        .iter()
        .any(|c| matches!(c.kind, ClauseKind::Quantity(crate::ast::QuantKey::Rate, _)));
    for c in &rec.entity.clauses {
        let (label, sender, receiver, word) = match &c.kind {
            ClauseKind::Sends(l) => (&l.label.text, subject, object, "sends"),
            ClauseKind::Returns(l) => (&l.label.text, object, subject, "returns"),
            _ => continue,
        };
        direction_findings(
            rec,
            &bounds,
            (label, word),
            (node_levels(idx, sender).0, node_levels(idx, receiver)),
            has_rate,
            out,
        );
    }
}

/// The findings of one data direction of a flow: the label closure, the trust crossing and the rate.
// frob:ticket 01MA5F92GVH1B44K3XGR1RXK5R
fn direction_findings(
    rec: &EntityRec<'_>,
    all_bounds: &[Bound],
    (label, word): (&str, &str),
    (src_trust, (dst_trust, clearance)): (Option<String>, (Option<String>, String)),
    has_rate: bool,
    out: &mut Vec<FlowFinding>,
) {
    let span = rec.entity.name.span;
    let name = &rec.full;
    // A boundary written `for sends` / `for returns` acts on that data direction only.
    let bounds: Vec<(Direction, &str, &str)> = all_bounds
        .iter()
        .filter(|(_, part, _, _)| part.as_deref().is_none_or(|p| p == word))
        .map(|(d, _, f, t)| (*d, f.as_str(), t.as_str()))
        .collect();
    // Label closure: the label on arrival (after any declassify) must not exceed the clearance.
    let arriving = bounds
        .iter()
        .filter(|(d, f, _)| *d == Direction::Declassify && *f == label)
        .filter_map(|(_, _, t)| rank(&LABELS, t))
        .min()
        .or_else(|| rank(&LABELS, label));
    if let (Some(have), Some(max)) = (arriving, rank(&LABELS, &clearance))
        && have > max
    {
        out.push(FlowFinding {
            rule: FlowRule::LabelClosure,
            file: rec.file,
            flow: name.clone(),
            span,
            message: format!(
                "flow `{name}` {word} `{label}` into a node with clearance `{clearance}` and no declassify boundary lowers it"
            ),
        });
    }

    // Trust crossing: a flow into a higher-trust node needs an endorse boundary reaching it.
    if let (Some(s), Some(d)) = (
        src_trust.as_deref().and_then(|t| rank(&TRUST_LEVELS, t)),
        dst_trust.as_deref().and_then(|t| rank(&TRUST_LEVELS, t)),
    ) {
        // The endorse boundaries of a flow form one chain from the source trust to the
        // destination trust (boundaries.md 2 row 3): follow steps that start at or below the
        // trust reached so far.
        let steps: Vec<(usize, usize)> = bounds
            .iter()
            .filter(|(dir, _, _)| *dir == Direction::Endorse)
            .filter_map(|(_, f, t)| Some((rank(&TRUST_LEVELS, f)?, rank(&TRUST_LEVELS, t)?)))
            .collect();
        let mut reached = s;
        while reached < d {
            let next = steps
                .iter()
                .filter(|(f, t)| *f <= reached && *t > reached)
                .map(|(_, t)| *t)
                .max();
            match next {
                Some(t) => reached = t,
                None => break,
            }
        }
        let endorsed = reached >= d;
        if s < d && !endorsed {
            out.push(FlowFinding {
                rule: FlowRule::Unendorsed,
                file: rec.file,
                flow: name.clone(),
                span,
                message: format!(
                    "flow `{name}` {word} data from `{}` to `{}` trust with no endorse boundary on it{}",
                    TRUST_LEVELS[s],
                    TRUST_LEVELS[d],
                    if reached > s {
                        format!(" past `{}`: the chain of boundaries has a gap there", TRUST_LEVELS[reached])
                    } else {
                        String::new()
                    }
                ),
            });
        }
        if s == 0 && !has_rate {
            out.push(FlowFinding {
                rule: FlowRule::NoRate,
                file: rec.file,
                flow: name.clone(),
                span,
                message: format!(
                    "flow `{name}` {word} data from a foreign node and declares no `rate`"
                ),
            });
        }
    }
}

/// The full name of every flow whose label, trust and rate the kernel rules judged: both ends
/// resolve to nodes. A flow with an end that does not is not judged, so it cannot be said to hold.
// frob:ticket 01MA5M8VXEHXEYQ8R45PZG4K9H
pub fn examined_flows(idx: &Index<'_>) -> Vec<String> {
    idx.entities
        .iter()
        .filter(|rec| rec.entity.kind == EntityKind::Flow)
        .filter(|rec| {
            let Header::Flow { from, to, .. } = &rec.entity.header else {
                return false;
            };
            [from, to].into_iter().all(|p| {
                idx.resolve(&rec.ctx, p)
                    .is_some_and(|r| idx.kind(r.rec) == EntityKind::Node)
            })
        })
        .map(|rec| rec.full.clone())
        .collect()
}

/// Every kernel finding over the flows of `idx`, in entity order.
pub fn kernel_findings(idx: &Index<'_>) -> Vec<FlowFinding> {
    let mut out = Vec::new();
    for (at, rec) in idx.entities.iter().enumerate() {
        if rec.entity.kind == EntityKind::Flow {
            flow_findings(idx, at, rec, &mut out);
        }
    }
    tracing::debug!(count = out.len(), "kernel flow findings");
    out
}

/// Which V-model closure rule a [`VmodelFinding`] belongs to (grmb-spec 4.5).
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum VmodelRule {
    /// A `requirements` artifact no design artifact satisfies.
    OrphanRequirement,
    /// A design artifact that satisfies no requirement.
    UnjustifiedDesign,
}

impl VmodelRule {
    /// The rule id.
    pub const fn id(self) -> &'static str {
        match self {
            Self::OrphanRequirement => "VMOD001",
            Self::UnjustifiedDesign => "VMOD002",
        }
    }
}

/// One closure finding on a vmodel artifact: the rule, its span and a message naming it.
#[derive(Clone, PartialEq, Eq, Debug)]
pub struct VmodelFinding {
    /// The rule.
    pub rule: VmodelRule,
    /// The index of the file holding the artifact.
    pub file: usize,
    /// The artifact's full name (the finding anchor).
    pub vmodel: String,
    /// The span to report on (the artifact's name).
    pub span: Span,
    /// The message.
    pub message: String,
}

/// The canonical level of vmodel entity `e`, when it declares one.
fn level_of(e: &Entity) -> Option<&str> {
    e.vmodel_level().map(|l| canonical_level(&l.text))
}

/// Whether vmodel entity `e` is an `artifact` (not a decision or a test).
fn is_artifact(e: &Entity) -> bool {
    e.vmodel_kind() == Some("artifact")
}

/// The V-model closure findings of `idx` (grmb-spec 4.5): an orphan requirement is a
/// `requirements`-level artifact no artifact `satisfies`; an unjustified design is a
/// `system_spec`, `system_design` or `component_design` artifact with no resolving `satisfies`
/// link. Each artifact is one root cause and yields at most one finding.
// frob:ticket 01M9PFVXNJ0M0NAZ8NGK6BB3EP
pub fn vmodel_findings(idx: &Index<'_>) -> Vec<VmodelFinding> {
    let mut satisfied = vec![false; idx.entities.len()];
    for rec in &idx.entities {
        if rec.entity.kind != EntityKind::Vmodel {
            continue;
        }
        for c in &rec.entity.clauses {
            if let ClauseKind::Link(l) = &c.kind
                && l.kind == LinkKind::Satisfies
                && let Some(r) = idx.resolve(&rec.ctx, &l.target)
            {
                satisfied[r.rec] = true;
            }
        }
    }
    let mut out = Vec::new();
    for (at, rec) in idx.entities.iter().enumerate() {
        let e = rec.entity;
        if e.kind != EntityKind::Vmodel || !is_artifact(e) {
            continue;
        }
        let name = &rec.full;
        let satisfies_any = e.clauses.iter().any(|c| {
            matches!(&c.kind, ClauseKind::Link(l) if l.kind == LinkKind::Satisfies
                && idx.resolve(&rec.ctx, &l.target).is_some())
        });
        let (rule, message) = match level_of(e) {
            Some("requirements") if !satisfied[at] => (
                VmodelRule::OrphanRequirement,
                format!("requirement `{name}` is satisfied by no design artifact"),
            ),
            Some("system_spec" | "system_design" | "component_design") if !satisfies_any => (
                VmodelRule::UnjustifiedDesign,
                format!("design `{name}` satisfies no requirement"),
            ),
            _ => continue,
        };
        out.push(VmodelFinding {
            rule,
            file: rec.file,
            vmodel: name.clone(),
            span: e.name.span,
            message,
        });
    }
    tracing::debug!(count = out.len(), "kernel vmodel findings");
    out
}
