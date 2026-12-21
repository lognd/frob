//! The U encoding of planning items (grmb-spec 9.5), folded into the same owned tree.

// frob:ticket 01M4FDBAAEX7HMVM8H6VKN98M6

#![allow(clippy::too_many_lines, clippy::many_single_char_names)]

use std::collections::BTreeMap;

use gob_ir::{GroupOrder, Operator};

use super::{Folder, Place, T, apply, attr, group, lit, reference, select_t, unordered};
use crate::ast::{EntityKind, RefPath};
use crate::plan::{
    Arm, Chain, Elem, Hop, ImplTarget, PClause, PClauseKind, Pattern, PlanItem, ScMember, Tail,
};
use crate::span::Span;
use crate::text::{clause_key, quantity_text};

/// Anchor key of a planning clause (grmb-spec 9.4).
// frob:ticket 01MA13SGZD7RE6R7A38659JDHZ
fn pclause_key(k: &PClauseKind) -> &'static str {
    match k {
        PClauseKind::Title(_) => "doc",
        PClauseKind::Verified(_) => "verified_by",
        PClauseKind::Common(c) => clause_key(&c.kind),
        PClauseKind::Entry => "entry",
        PClauseKind::Critical => "critical",
        PClauseKind::From(_) => "from",
        PClauseKind::Realization(_) => "realization",
        PClauseKind::RequiresPage(_) => "on_page",
        PClauseKind::Node(_) | PClauseKind::InNode(_) => "in_node",
        PClauseKind::Hole(_) => "hole",
        PClauseKind::Ambient(_) => "on_fault",
        PClauseKind::NonGoal(_) => "non_goal",
        PClauseKind::Chain(_) => "chain",
        PClauseKind::Sorry(_) => "sorry",
        PClauseKind::NeverUses(_) => "never_uses",
        PClauseKind::Channel(_) => "channel",
        PClauseKind::Survives(_) => "survives",
        PClauseKind::Erases { .. } => "erases",
        PClauseKind::Bound { .. } => "bound",
    }
}

/// The element as a term: a step reference or an `invoke` of a scenario.
fn elem_t(e: &Elem) -> T {
    match e {
        Elem::Step(p) => reference(&p.written(), p.span),
        Elem::Include(p) => apply("invoke", p.span, vec![reference(&p.written(), p.span)]),
    }
}

/// The arm pattern as a term (`lit(ident)`, `ref . lit(ident)` or `lit(wildcard)`).
fn pattern_t(p: &Pattern) -> T {
    match p {
        Pattern::Wild(s) => lit("wildcard", "_", *s),
        Pattern::Path(path) => match path.segments.split_last() {
            Some((last, rest)) if !rest.is_empty() => group(
                GroupOrder::Sequence,
                path.span,
                vec![
                    reference(&rest.join("."), path.span),
                    lit("ident", last, path.span),
                ],
            ),
            _ => lit("ident", &path.dotted(), path.span),
        },
    }
}

/// A chain as one right-nested `seq`/`try` expression ending in its tail.
fn chain_t(c: &Chain) -> T {
    let mut acc = tail_t(&c.tail);
    // frob:ticket 01MA2YSN7BRXCCZRNF6W2E3V5N
    if !c.end_evidence.is_empty() {
        let kids: Vec<T> = c
            .end_evidence
            .iter()
            .filter_map(|e| match &e.kind {
                PClauseKind::Verified(v) => {
                    Some(attr("verified_by", e.span, vec![select_t(&v.sel)]))
                }
                _ => None,
            })
            .collect();
        let sp = c.span;
        acc = apply("end_evidence", sp, vec![acc, unordered(sp, kids)]);
    }
    for (elem, hop) in c.links.iter().rev() {
        let kind = match hop {
            Hop::Seq => "seq",
            Hop::Try => "try",
        };
        let sp = elem.path().span.to(c.span);
        acc = apply(kind, sp, vec![elem_t(elem), acc]);
    }
    acc
}

fn tail_t(t: &Tail) -> T {
    match t {
        Tail::Match { elem, arms } => apply(
            "match",
            elem.path().span,
            vec![
                elem_t(elem),
                unordered(elem.path().span, arms.iter().map(arm_t).collect()),
            ],
        ),
        Tail::Open(e) => elem_t(e),
        // frob:ticket 01M6CFZKEKAJM0YF9FB5820W3Y
        Tail::Sorry(d) => {
            let mut kids: Vec<T> = d
                .keys
                .iter()
                .map(|k| lit("ident", &k.key.text, k.key.span))
                .collect();
            if kids.is_empty() {
                kids.push(lit("ident", "sorry", d.span));
            }
            apply("sorry", d.span, kids)
        }
        Tail::EndOk(s) => apply("end", *s, vec![lit("ident", "ok", *s)]),
        Tail::EndErr(v) => apply(
            "end",
            v.span,
            vec![apply("err", v.span, vec![lit("ident", &v.text, v.span)])],
        ),
        Tail::Retry {
            step,
            max,
            otherwise,
            span,
            ..
        } => {
            let mut kids = vec![reference(&step.written(), step.span)];
            if let Some(m) = max {
                kids.push(lit("number", &m.value, m.span));
            }
            if let Some(o) = otherwise {
                kids.push(chain_t(o));
            }
            apply("retry", *span, kids)
        }
    }
}

fn arm_t(a: &Arm) -> T {
    apply(
        "arm",
        a.span,
        vec![pattern_t(&a.pattern), chain_t(&a.chain)],
    )
    .tagged(a.id)
}

fn dotted_ref(p: &RefPath) -> T {
    reference(&p.written(), p.span)
}

impl Folder<'_> {
    /// Folds one planning item into `out`, recursing into a system interior.
    pub(super) fn plan_item(
        &mut self,
        p: &PlanItem,
        ns: &[String],
        out: &mut Vec<T>,
        extra: &mut Vec<T>,
    ) {
        match p {
            PlanItem::System(s) => {
                let mut inner_ns = ns.to_vec();
                inner_ns.push(s.name.text.clone());
                let mut inner = Vec::new();
                self.items(&s.items, &inner_ns, &mut inner, extra);
                let full = self.full_name(ns, &s.name.text);
                let anchor = format!("system/{full}");
                let mut u =
                    self.plan_unit("system", "declaration", &s.name.text, &anchor, s.id, s.span);
                let (sig, body, direct) = self.pclauses(&anchor, &s.clauses, Some(s.id));
                inner.extend(body);
                u.children.extend(sig);
                if !inner.is_empty() {
                    u.children.push(unordered(s.span, inner));
                }
                u.children.extend(direct);
                u.children.extend(self.attachments(Some(s.id)));
                out.push(u);
            }
            PlanItem::Actor(a) => {
                let full = self.full_name(ns, &a.name.text);
                let anchor = format!("actor/{full}");
                let mut u =
                    self.plan_unit("actor", "declaration", &a.name.text, &anchor, a.id, a.span);
                u.children.push(
                    attr(
                        "kind",
                        a.kind.span,
                        vec![reference(&a.kind.text, a.kind.span)],
                    )
                    .sig(),
                );
                self.finish_unit(&mut u, &anchor, &a.clauses, a.id, a.span);
                out.push(u);
            }
            PlanItem::Goal(g) => {
                let full = self.full_name(ns, &g.path.dotted());
                let anchor = format!("goal/{full}");
                let mut u =
                    self.plan_unit("goal", "extension", &g.path.dotted(), &anchor, g.id, g.span);
                let mut variants = Vec::new();
                for v in &g.variants {
                    let vfull = format!("{full}.{}", v.name.text);
                    let vanchor = format!("goal/{vfull}");
                    let mut vu =
                        self.plan_unit("goal", "declaration", &v.name.text, &vanchor, v.id, v.span);
                    let mut body: Vec<T> = v
                        .requires
                        .iter()
                        .map(|r| apply("requires", r.span, vec![dotted_ref(r)]))
                        .collect();
                    let (sig, cbody, direct) = self.pclauses(&vanchor, &v.clauses, Some(v.id));
                    vu.children.extend(sig);
                    body.extend(cbody);
                    if !body.is_empty() {
                        vu.children.push(unordered(v.span, body));
                    }
                    vu.children.extend(direct);
                    vu.children.extend(self.attachments(Some(v.id)));
                    variants.push(vu);
                }
                if !variants.is_empty() {
                    u.children.push(unordered(g.span, variants));
                }
                if let Some(k) = &g.key {
                    // D186: the dimension is a plain `attr:dimension` attribute, not a signature child.
                    u.children.push(attr(
                        "attr:dimension",
                        k.span,
                        vec![lit("ident", &k.text, k.span)],
                    ));
                }
                u.children.extend(self.attachments(Some(g.id)));
                out.push(u);
            }
            PlanItem::Step(s) => {
                let full = self.full_name(ns, &s.target.dotted());
                let anchor = format!("step/{full}");
                let mut u = self.plan_unit(
                    "step",
                    "declaration",
                    &s.target.dotted(),
                    &anchor,
                    s.id,
                    s.span,
                );
                let owner = if s.is_system() {
                    lit("ident", "system", s.target.span)
                } else {
                    dotted_ref(&s.owner())
                };
                u.children
                    .push(attr("owner", s.target.span, vec![owner]).sig());
                if let Some(outs) = &s.outcome {
                    let vs = outs
                        .iter()
                        .map(|o| {
                            let mut kids = vec![lit("ident", &o.name.text, o.name.span)];
                            if let Some(p) = &o.payload {
                                kids.push(dotted_ref(p));
                            }
                            apply("variant", o.name.span, kids)
                        })
                        .collect();
                    u.children
                        .push(attr("outcome", s.span, vec![unordered(s.span, vs)]).sig());
                }
                self.finish_unit(&mut u, &anchor, &s.clauses, s.id, s.span);
                out.push(u);
            }
            PlanItem::Scenario(s) => {
                let full = self.full_name(ns, &s.name.text);
                let anchor = format!("scenario/{full}");
                let mut u = self.plan_unit(
                    "scenario",
                    "declaration",
                    &s.name.text,
                    &anchor,
                    s.id,
                    s.span,
                );
                if !s.realizes.is_empty() {
                    u.children.push(
                        apply(
                            "realizes",
                            s.span,
                            s.realizes.iter().map(dotted_ref).collect(),
                        )
                        .sig(),
                    );
                }
                if let Some(f) = &s.fails {
                    let vs = f.iter().map(|v| lit("ident", &v.text, v.span)).collect();
                    u.children
                        .push(attr("fails", s.span, vec![unordered(s.span, vs)]).sig());
                }
                let mut body = Vec::new();
                let mut n_chain = 0usize;
                let mut direct = Vec::new();
                let mut clauses: Vec<PClause> = Vec::new();
                for m in &s.members {
                    match m {
                        ScMember::Chain(id, c) => {
                            let a = if n_chain == 0 {
                                format!("{anchor}/chain")
                            } else {
                                format!("{anchor}/chain[{n_chain}]")
                            };
                            n_chain += 1;
                            self.anchors.insert(*id, a.clone());
                            self.chain_arm_anchors(c, &anchor);
                            let mut n = attr(
                                "chain",
                                c.span,
                                vec![group(GroupOrder::Sequence, c.span, vec![chain_t(c)])],
                            )
                            .with("grmb.anchor", a)
                            .tagged(*id);
                            n.children.extend(self.attachments(Some(*id)));
                            body.push(n);
                        }
                        ScMember::Handle(h) => {
                            let a = format!("{anchor}/handle");
                            self.anchors.insert(h.id, a.clone());
                            for arm in &h.arms {
                                self.anchors.insert(
                                    arm.id,
                                    format!("{anchor}/handle[{}]", arm.pattern.written()),
                                );
                                self.chain_arm_anchors(&arm.chain, &anchor);
                            }
                            let mut n = attr(
                                "handle",
                                h.span,
                                vec![unordered(h.span, h.arms.iter().map(arm_t).collect())],
                            )
                            .with("grmb.anchor", a)
                            .tagged(h.id);
                            n.children.extend(self.attachments(Some(h.id)));
                            body.push(n);
                        }
                        ScMember::Clause(c) => clauses.push(c.clone()),
                    }
                }
                let (sig, cbody, cdirect) = self.pclauses(&anchor, &clauses, Some(s.id));
                u.children.extend(sig);
                body.extend(cbody);
                direct.extend(cdirect);
                if !body.is_empty() {
                    u.children.push(unordered(s.span, body));
                }
                u.children.extend(direct);
                u.children.extend(self.attachments(Some(s.id)));
                out.push(u);
            }
            PlanItem::Impl(i) => {
                let tname = match &i.target {
                    ImplTarget::Scenario(p) => p.dotted(),
                    ImplTarget::Any(_) => "_".to_owned(),
                };
                // grmb-spec 11.7: `S.SCENARIO.OWNER.STEP`, and `S._.OWNER.STEP` for `for *`.
                let uname = format!("{tname}.{}", i.step.dotted());
                let full = self.full_name(ns, &uname);
                let anchor = format!("impl/{full}");
                let mut u = self.plan_unit("impl", "declaration", &uname, &anchor, i.id, i.span);
                let target = match &i.target {
                    ImplTarget::Scenario(p) => dotted_ref(p),
                    ImplTarget::Any(s) => lit("any", "*", *s),
                };
                u.children
                    .push(apply("realize", i.span, vec![dotted_ref(&i.step), target]).sig());
                self.finish_unit(&mut u, &anchor, &i.clauses, i.id, i.span);
                out.push(u);
            }
            PlanItem::NeverUses(n) => {
                let steps: Vec<String> = n.steps.iter().map(RefPath::dotted).collect();
                let full = self.full_name(ns, &format!("{}.{}", n.actor.dotted(), steps.join("+")));
                let anchor = format!("never/{full}");
                let mut u = self.plan_unit(
                    "actor",
                    "extension",
                    &n.actor.dotted(),
                    &anchor,
                    n.id,
                    n.span,
                );
                u.children.push(
                    attr(
                        "never_uses",
                        n.span,
                        n.steps.iter().map(dotted_ref).collect(),
                    )
                    .sig(),
                );
                u.children.extend(self.attachments(Some(n.id)));
                out.push(u);
            }
            PlanItem::Page(pg) => {
                let full = self.full_name(ns, &pg.name.text);
                let anchor = format!("page/{full}");
                let mut u = self.plan_unit(
                    "page",
                    "declaration",
                    &pg.name.text,
                    &anchor,
                    pg.id,
                    pg.span,
                );
                self.finish_unit(&mut u, &anchor, &pg.clauses, pg.id, pg.span);
                out.push(u);
            }
        }
    }

    /// Registers the anchors of the arms nested in `c` as `arm[OWNER.STEP.VARIANT]`.
    fn chain_arm_anchors(&mut self, c: &Chain, scenario_anchor: &str) {
        if let Tail::Match { elem, arms } = &c.tail {
            for arm in arms {
                let owner = elem.path().dotted();
                let tail = match &arm.pattern {
                    Pattern::Wild(_) => "_".to_owned(),
                    Pattern::Path(p) if p.segments.len() > 1 => p.dotted(),
                    Pattern::Path(p) => format!("{owner}.{}", p.dotted()),
                };
                self.anchors
                    .insert(arm.id, format!("{scenario_anchor}/arm[{tail}]"));
                self.chain_arm_anchors(&arm.chain, scenario_anchor);
            }
        }
        if let Tail::Retry {
            otherwise: Some(o), ..
        } = &c.tail
        {
            self.chain_arm_anchors(o, scenario_anchor);
        }
    }

    fn plan_unit(
        &mut self,
        kind: &str,
        role: &str,
        name: &str,
        anchor: &str,
        id: usize,
        span: Span,
    ) -> T {
        self.anchors.insert(id, anchor.to_owned());
        T::new(Operator::unit(kind, role), span, vec![])
            .named(name)
            .with("grmb.anchor", anchor.to_owned())
            .tagged(id)
    }

    /// Adds the clauses and attachments of `id` to a unit whose sig is already set.
    fn finish_unit(&mut self, u: &mut T, anchor: &str, clauses: &[PClause], id: usize, span: Span) {
        let (sig, body, direct) = self.pclauses(anchor, clauses, Some(id));
        u.children.extend(sig);
        if !body.is_empty() {
            u.children.push(unordered(span, body));
        }
        u.children.extend(direct);
        u.children.extend(self.attachments(Some(id)));
    }

    /// Folds planning clauses into (sig, body, direct) node lists.
    ///
    /// `owner` is the item the clauses belong to: when it carries a `///` doc comment the bridged
    /// `title` clause folds to nothing, so the item has one Doc facet (grmb-spec 2.3, D159).
    // frob:ticket 01MA13SGZD7RE6R7A38659JDHZ
    fn pclauses(
        &mut self,
        anchor: &str,
        clauses: &[PClause],
        owner: Option<usize>,
    ) -> (Vec<T>, Vec<T>, Vec<T>) {
        let (mut sig, mut body, mut direct) = (Vec::new(), Vec::new(), Vec::new());
        let mut counters: BTreeMap<&'static str, usize> = BTreeMap::new();
        for c in clauses {
            let key = pclause_key(&c.kind);
            let n = counters.entry(key).or_insert(0);
            let ca = format!("{anchor}/{key}[{n}]");
            *n += 1;
            self.anchors.insert(c.id, ca.clone());
            let sp = c.span;
            let (nodes, place): (Vec<T>, Place) = match &c.kind {
                PClauseKind::Title(_) if self.has_doc_comment(owner) => {
                    tracing::debug!(anchor, "title clause dropped: item has a /// doc comment");
                    (vec![], Place::Attr)
                }
                PClauseKind::Title(t) => (
                    vec![attr("doc", sp, vec![lit("prose", &t.value, t.span)])],
                    Place::Attr,
                ),
                PClauseKind::Verified(v) => {
                    let mut kids = vec![select_t(&v.sel)];
                    if let Some(p) = &v.pair {
                        let (last, rest) = p.segments.split_last().expect("non-empty path");
                        kids.push(apply(
                            "arm_ref",
                            p.span,
                            vec![
                                reference(&rest.join("."), p.span),
                                lit("ident", last, p.span),
                            ],
                        ));
                    }
                    if let Some(sp) = v.idempotent {
                        kids.push(lit("ident", "idempotent", sp));
                    }
                    // frob:ticket 01M9PNSY1RAXAV8K2MM9C2EJE2
                    if let Some(p) = v.planned {
                        kids.push(lit("ident", "planned", p));
                    }
                    (vec![attr("verified_by", sp, kids)], Place::Body)
                }
                PClauseKind::Common(cl) => {
                    let (t, place) = Self::clause(EntityKind::Node, cl);
                    (vec![t], place)
                }
                PClauseKind::Entry => (vec![attr("entry", sp, vec![])], Place::Body),
                PClauseKind::Critical => (vec![attr("critical", sp, vec![])], Place::Body),
                // frob:ticket 01M6CFZKEKAJM0YF9FB5820W3Y
                PClauseKind::Ambient(_) => (vec![attr("on_fault", sp, vec![])], Place::Body),
                PClauseKind::NonGoal(n) => (
                    vec![attr("non_goal", sp, vec![lit("ident", &n.text, n.span)])],
                    Place::Body,
                ),
                PClauseKind::Chain(_) => (vec![attr("chain", sp, vec![])], Place::Body),
                PClauseKind::Sorry(d) => (
                    vec![attr(
                        "sorry",
                        sp,
                        d.keys
                            .iter()
                            .map(|k| lit("ident", &k.key.text, k.key.span))
                            .collect(),
                    )],
                    Place::Body,
                ),
                // frob:ticket 01MA2YSN7BRXCCZRNF6W2E3V5N
                PClauseKind::NeverUses(ps) | PClauseKind::Survives(ps) => (
                    vec![attr(
                        pclause_key(&c.kind),
                        sp,
                        ps.iter().map(dotted_ref).collect(),
                    )],
                    Place::Body,
                ),
                // frob:ticket 01MA7EE2T7SXFP40FYB4CKTWQG
                PClauseKind::Erases { label, within } => (
                    vec![attr(
                        "erases",
                        sp,
                        vec![
                            lit("ident", &label.text, label.span),
                            lit("quantity", &quantity_text(within), within.span),
                        ],
                    )],
                    Place::Body,
                ),
                // frob:ticket 01MA301K2VX5ZK84SRBEC77FYZ
                PClauseKind::Bound { metric, limit } => (
                    vec![attr(
                        "bound",
                        sp,
                        vec![
                            lit("ident", &metric.text, metric.span),
                            lit("quantity", &quantity_text(limit), limit.span),
                        ],
                    )],
                    Place::Body,
                ),
                // frob:ticket 01MA301J8PJD31S6D6Q8FCPVTG
                PClauseKind::Channel(ks) => (
                    vec![attr(
                        "channel",
                        sp,
                        ks.iter().map(|k| lit("ident", &k.text, k.span)).collect(),
                    )],
                    Place::Body,
                ),
                PClauseKind::From(ps) => (
                    ps.iter()
                        .map(|p| apply("from", p.span, vec![dotted_ref(p)]))
                        .collect(),
                    Place::Body,
                ),
                PClauseKind::Realization(r) => {
                    let mut kids = vec![reference(&r.kind.text, r.kind.span)];
                    if let Some(n) = &r.name {
                        kids.push(lit("ident", &n.text, n.span));
                    }
                    kids.push(select_t(&r.sel));
                    (
                        vec![attr("realization", sp, vec![unordered(sp, kids)])],
                        Place::Body,
                    )
                }
                PClauseKind::RequiresPage(p) => {
                    (vec![attr("on_page", sp, vec![dotted_ref(p)])], Place::Body)
                }
                PClauseKind::Node(p) | PClauseKind::InNode(p) => {
                    (vec![attr("in_node", sp, vec![dotted_ref(p)])], Place::Body)
                }
                PClauseKind::Hole(_) => (
                    vec![T::new(Operator::hole("parse-error"), sp, vec![])],
                    Place::Body,
                ),
            };
            let mut first = true;
            for mut node in nodes {
                if first {
                    node = node.with("grmb.anchor", ca.clone()).tagged(c.id);
                    if matches!(node.op, Operator::Universal(gob_ir::Universal::Hole { .. })) {
                        // Holes take no children: their comments hang off the file.
                    } else {
                        node.children.extend(self.attachments(Some(c.id)));
                    }
                    first = false;
                }
                match place {
                    Place::Sig => sig.push(node.sig()),
                    Place::Body => body.push(node),
                    Place::Attr => direct.push(node),
                }
            }
        }
        (sig, body, direct)
    }
}
