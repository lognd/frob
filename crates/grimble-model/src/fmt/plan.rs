//! Printing of planning items (grmb-spec 9.6).

// frob:ticket 01M4FDBAAEX7HMVM8H6VKN98M6

use std::collections::{BTreeMap, BTreeSet};
use std::fmt::Write as _;

use super::Printer;
use crate::ast::{Item, ParsedFile, RefPath};
use crate::plan::{
    Arm, Chain, Debt, Elem, Impl, ImplTarget, Outcome, PClause, PClauseKind, PlanItem, Policy,
    Realization, ScMember, Step, Tail, Verified,
};
use crate::text::{clause_text, quantity_text, quote, selector_text};

fn outcome_text(o: &[Outcome]) -> String {
    let parts: Vec<String> = o
        .iter()
        .map(|v| match &v.payload {
            Some(p) => format!("{}({})", v.name.written(), p.written()),
            None => v.name.written(),
        })
        .collect();
    format!("{{ {} }}", parts.join(", "))
}

/// One evidence row: `[planned] SELECTOR`.
// frob:ticket 01MA2YSP89QF77NVD780NTVW0K
fn row_text(v: &Verified) -> String {
    let planned = if v.planned.is_some() { "planned " } else { "" };
    format!("{planned}{}", selector_text(&v.sel))
}

/// The part of `step` a `verified_by` is for, when it can be written arm-first (`ok verified_by ..`).
// frob:ticket 01MA2YSP89QF77NVD780NTVW0K
fn arm_part(step: &RefPath, v: &Verified) -> Option<String> {
    if v.idempotent.is_some() {
        return Some("idempotent".to_owned());
    }
    let p = v.pair.as_ref()?;
    let n = step.segments.len();
    let part = p.segments.last()?;
    let ok = p.rooted == step.rooted
        && p.segments.len() == n + 1
        && p.segments[..n] == step.segments[..]
        && !crate::keywords::is_keyword(part)
        && !matches!(
            part.as_str(),
            "verified_by"
                | "chain"
                | "in"
                | "sorry"
                | "atomic"
                | "within"
                | "compensate"
                | "idempotent"
        );
    ok.then(|| part.clone())
}

/// The text of one planning clause, without its `;`. Inside the body of `step` (`Some`) evidence is written arm-first.
// frob:ticket 01M9P4MVCR90A7QNZCWMS9JRK8
// frob:ticket 01MA13SGZD7RE6R7A38659JDHZ
// frob:ticket 01MA2YSP89QF77NVD780NTVW0K
fn pclause_text(c: &PClause, step: Option<&RefPath>) -> String {
    match &c.kind {
        PClauseKind::Title(s) => format!("title {}", quote(&s.value)),
        PClauseKind::Verified(v) => {
            // frob:ticket 01M9PNSY1RAXAV8K2MM9C2EJE2
            if let Some(part) = step.and_then(|s| arm_part(s, v)) {
                return format!("{part} verified_by {}", row_text(v));
            }
            let mut t = format!("verified_by {}", row_text(v));
            if let Some(p) = &v.pair {
                write!(t, " for {}", p.written()).ok();
            } else if v.idempotent.is_some() {
                t.push_str(" for idempotent");
            }
            t
        }
        PClauseKind::Common(c) => clause_text(&c.kind),
        PClauseKind::Node(r) | PClauseKind::InNode(r) => format!("in node {}", r.written()),
        PClauseKind::Entry => "entry".to_owned(),
        PClauseKind::Critical => "critical".to_owned(),
        PClauseKind::From(rs) => {
            let parts: Vec<String> = rs.iter().map(crate::ast::RefPath::written).collect();
            format!("from {}", parts.join(", "))
        }
        PClauseKind::Realization(r) => realization_text(r),
        // frob:ticket 01M6CFZKEKAJM0YF9FB5820W3Y
        PClauseKind::Ambient(a) => format!("on_fault {}", policy_text(&a.policy)),
        PClauseKind::NonGoal(n) => format!("non_goal {}", n.written()),
        PClauseKind::Chain(_) => "chain".to_owned(),
        PClauseKind::Sorry(d) => debt_text(d),
        PClauseKind::RequiresPage(r) => format!("on page {}", r.written()),
        // frob:ticket 01MA2YSN7BRXCCZRNF6W2E3V5N
        PClauseKind::NeverUses(rs) => format!("never uses {}", ref_list_text(rs)),
        // frob:ticket 01MA301J8PJD31S6D6Q8FCPVTG
        PClauseKind::Channel(ks) => {
            let parts: Vec<&str> = ks.iter().map(|k| k.text.as_str()).collect();
            format!("channel {}", parts.join(", "))
        }
        PClauseKind::Survives(rs) => format!("survives {}", ref_list_text(rs)),
        // frob:ticket 01MA7EE2T7SXFP40FYB4CKTWQG
        PClauseKind::Erases { label, within } => {
            format!(
                "erases {} everywhere within {}",
                label.text,
                quantity_text(within)
            )
        }
        // frob:ticket 01MA301K2VX5ZK84SRBEC77FYZ
        PClauseKind::Bound { metric, limit } => {
            format!("bound {} <= {}", metric.text, quantity_text(limit))
        }
        PClauseKind::Hole(_) => unreachable!("a file with a hole is never printed"),
    }
}

/// `KIND [NAME] SELECTOR`, shared by realization clauses and chain waypoints.
fn realization_text(r: &Realization) -> String {
    let mut t = r.kind.text.clone();
    if let Some(n) = &r.name {
        write!(t, " {}", n.text).ok();
    }
    write!(t, " {}", selector_text(&r.sel)).ok();
    t
}

/// The printed `on_fault` policy: `action [max N] [within Q] [else POLICY]`.
pub(crate) fn policy_text(p: &Policy) -> String {
    let mut t = p.action.text.clone();
    if let Some(m) = &p.max {
        write!(t, " max {}", m.value).ok();
    }
    if let Some(w) = &p.within {
        write!(t, " within {}", quantity_text(w)).ok();
    }
    if let Some(o) = &p.otherwise {
        write!(t, " else {}", policy_text(o)).ok();
    }
    t
}

/// A debt value is bare only when it is a date, otherwise quoted.
fn debt_value_text(v: &str) -> String {
    let date = v.len() == 10
        && v.char_indices().all(|(i, c)| match i {
            4 | 7 => c == '-',
            _ => c.is_ascii_digit(),
        });
    if date { v.to_owned() } else { quote(v) }
}

/// The printed `sorry` hole with its `key = value` pairs in written order.
fn debt_text(d: &Debt) -> String {
    let mut t = "sorry".to_owned();
    for k in &d.keys {
        write!(
            t,
            " {} = {}",
            k.key.written(),
            debt_value_text(&k.value.value)
        )
        .ok();
    }
    t
}

// frob:ticket 01MA13SGZD7RE6R7A38659JDHZ
fn clause_rank(k: &PClauseKind) -> u8 {
    match k {
        PClauseKind::Title(_) => 0,
        PClauseKind::Node(_)
        | PClauseKind::Entry
        | PClauseKind::From(_)
        | PClauseKind::Critical => 1,
        PClauseKind::RequiresPage(_) | PClauseKind::InNode(_) => 2,
        PClauseKind::Verified(_) => 4,
        PClauseKind::Realization(_)
        | PClauseKind::Ambient(_)
        | PClauseKind::NonGoal(_)
        | PClauseKind::Chain(_)
        | PClauseKind::NeverUses(_)
        | PClauseKind::Channel(_)
        | PClauseKind::Survives(_)
        | PClauseKind::Erases { .. }
        | PClauseKind::Bound { .. }
        | PClauseKind::Sorry(_) => 3,
        PClauseKind::Common(_) | PClauseKind::Hole(_) => 5,
    }
}

/// The sortable rows of a clause list: rank, text, clause. Inside a step body the evidence rows of
/// one arm without comments merge into one line (`ok verified_by "a", "b"`).
// frob:ticket 01MA2YSP89QF77NVD780NTVW0K
fn clause_rows<'c>(
    clauses: &'c [PClause],
    step: Option<&RefPath>,
    bare: impl Fn(usize) -> bool,
) -> Vec<(u8, String, &'c PClause)> {
    let mut rows: Vec<(u8, String, &PClause)> = Vec::new();
    let mut merged: BTreeMap<String, usize> = BTreeMap::new();
    for c in clauses {
        let arm = match (&c.kind, step) {
            (PClauseKind::Verified(v), Some(s)) if bare(c.id) => arm_part(s, v).map(|p| (p, v)),
            _ => None,
        };
        if let Some((part, v)) = arm {
            if let Some(&at) = merged.get(&part) {
                write!(rows[at].1, ", {}", row_text(v)).ok();
                continue;
            }
            merged.insert(part.clone(), rows.len());
            rows.push((
                clause_rank(&c.kind),
                format!("{part} verified_by {}", row_text(v)),
                c,
            ));
            continue;
        }
        rows.push((clause_rank(&c.kind), pclause_text(c, step), c));
    }
    rows
}

fn elem_text(e: &Elem) -> String {
    match e {
        Elem::Step(p) => p.written(),
        Elem::Include(p) => format!("include {}", p.written()),
    }
}

/// Renders the comments attached to a target id at an indent (arms print theirs through this).
type Lead<'a> = &'a dyn Fn(usize, usize) -> String;

/// The lines of a chain's inline tail (`end ...` or `retry ...`) as one string.
fn terminal_text(t: &Tail, out: &mut String, indent: usize, lead: Lead<'_>, via: &str) {
    match t {
        Tail::Open(e) => {
            out.push_str(&elem_text(e));
            out.push_str(via);
        }
        Tail::Sorry(d) => out.push_str(&debt_text(d)),
        Tail::EndOk(_) => out.push_str("end ok"),
        Tail::EndErr(v) => {
            write!(out, "end err({})", v.written()).ok();
        }
        Tail::Retry {
            step,
            step_written,
            max,
            within,
            otherwise,
            ..
        } => {
            out.push_str("retry");
            if *step_written {
                write!(out, " {}", step.written()).ok();
            }
            if let Some(m) = max {
                write!(out, " max {}", m.value).ok();
            }
            if let Some(w) = within {
                write!(out, " within {}", quantity_text(w)).ok();
            }
            if let Some(c) = otherwise {
                out.push_str(" else ");
                chain_text(c, out, indent, lead);
            }
        }
        Tail::Match { elem, arms } => {
            writeln!(out, "{}{via} => {{", elem_text(elem)).ok();
            arms_text(arms, out, indent + 2, lead);
            out.push_str(&" ".repeat(indent));
            out.push('}');
        }
    }
}

/// ` via FLOW` after the element at `index`, or nothing.
fn via_text(c: &Chain, index: usize) -> String {
    c.vias
        .iter()
        .find(|(i, _)| *i == index)
        .map_or_else(String::new, |(_, r)| format!(" via {}", r.written()))
}

/// A chain as text: links one per line with the link token leading, continuation two spaces in.
fn chain_text(c: &Chain, out: &mut String, indent: usize, lead: Lead<'_>) {
    let base = if c.links.is_empty() {
        indent
    } else {
        indent + 2
    };
    let pad = " ".repeat(base);
    let mut pending: Option<&str> = None;
    for (j, (e, hop)) in c.links.iter().enumerate() {
        if let Some(h) = pending {
            push_hop(out, &pad, h);
        }
        out.push_str(&elem_text(e));
        out.push_str(&via_text(c, j));
        pending = Some(hop.text());
    }
    if let Some(h) = pending {
        push_hop(out, &pad, h);
    }
    terminal_text(&c.tail, out, base, lead, &via_text(c, c.links.len()));
    end_evidence_text(c, out);
}

/// The ` verified_by ...` clause a chain's end carries, when it has evidence.
// frob:ticket 01MA2YSN7BRXCCZRNF6W2E3V5N
fn end_evidence_text(c: &Chain, out: &mut String) {
    let rows: Vec<String> = c
        .end_evidence
        .iter()
        .filter_map(|e| match &e.kind {
            PClauseKind::Verified(v) => Some(row_text(v)),
            _ => None,
        })
        .collect();
    if !rows.is_empty() {
        write!(out, " verified_by {}", rows.join(", ")).ok();
    }
}

/// `A, B, C` as written.
fn ref_list_text(rs: &[crate::ast::RefPath]) -> String {
    let parts: Vec<String> = rs.iter().map(crate::ast::RefPath::written).collect();
    parts.join(", ")
}

/// Starts a new chain line: the padding, then the link token.
fn push_hop(out: &mut String, pad: &str, hop: &str) {
    write!(out, "\n{pad} {hop} ").ok();
}

/// The printed pattern of an arm.
fn pattern_key(a: &Arm) -> (bool, String) {
    (
        matches!(a.pattern, crate::plan::Pattern::Wild(_)),
        a.pattern.written(),
    )
}

/// Arms sorted by printed pattern with `_` last, arrows aligned; each arm ends in `;` unless a brace.
fn arms_text(arms: &[Arm], out: &mut String, indent: usize, lead: Lead<'_>) {
    let mut sorted: Vec<&Arm> = arms.iter().collect();
    sorted.sort_by_key(|a| pattern_key(a));
    let width = sorted
        .iter()
        .map(|a| a.pattern.written().chars().count())
        .max()
        .unwrap_or(0);
    let pad = " ".repeat(indent);
    for a in sorted {
        let pat = a.pattern.written();
        let fill = " ".repeat(width - pat.chars().count());
        let mut body = String::new();
        chain_text(&a.chain, &mut body, indent, lead);
        out.push_str(&lead(a.id, indent));
        write!(out, "{pad}{pat}{fill} {} {body}", a.arrow.text()).ok();
        if !a.chain.ends_with_brace() {
            out.push(';');
        }
        out.push('\n');
    }
}

/// Which impls fold into the step they realize (language-v3-exploration.md 6, 13): `impl S for *`
/// becomes the body of `S` and `impl S for SCENARIO` becomes `in scenario SCENARIO` inside it, when
/// that loses nothing: the step and the impl are in one list, each written once, the impl has no
/// comments and no clause that would change owner (`attr`, `critical`) in a step body.
pub(super) struct Regroup<'a> {
    /// Step id to the impl that is its body.
    own: BTreeMap<usize, &'a Impl>,
    /// Step id to its `in scenario` overrides.
    overrides: BTreeMap<usize, Vec<&'a Impl>>,
    /// Ids of the impls folded away.
    absorbed: BTreeSet<usize>,
    /// Ids of the steps printed inside an `step OWNER { .. }` group.
    groupable: BTreeSet<usize>,
}

impl<'a> Regroup<'a> {
    // frob:ticket 01MA2YSP89QF77NVD780NTVW0K
    pub(super) fn new(f: &ParsedFile, items: &[&'a Item]) -> Self {
        let mut steps: BTreeMap<String, Vec<&Step>> = BTreeMap::new();
        for it in items {
            if let Item::Plan(p) = it
                && let PlanItem::Step(s) = &**p
            {
                steps.entry(s.target.written()).or_default().push(s);
            }
        }
        let unique: BTreeMap<String, &Step> = steps
            .into_iter()
            .filter_map(|(k, v)| (v.len() == 1).then(|| (k, v[0])))
            .collect();
        let mut rg = Self {
            own: BTreeMap::new(),
            overrides: BTreeMap::new(),
            absorbed: BTreeSet::new(),
            groupable: BTreeSet::new(),
        };
        // a lone step of an owner keeps the one-line `step OWNER.NAME` spelling
        let mut owners: BTreeMap<&str, Vec<usize>> = BTreeMap::new();
        for s in unique.values() {
            if s.target.segments.len() == 2 && !s.target.rooted {
                owners.entry(&s.target.segments[0]).or_default().push(s.id);
            }
        }
        rg.groupable = owners
            .into_values()
            .filter(|v| v.len() > 1)
            .flatten()
            .collect();
        let mut seen: BTreeMap<(usize, String), Vec<&'a Impl>> = BTreeMap::new();
        for it in items {
            if let Item::Plan(p) = it
                && let PlanItem::Impl(i) = &**p
                && let Some(s) = unique.get(&i.step.written())
                && s.target.segments.len() >= 2
                && foldable(f, i)
            {
                let target = match &i.target {
                    ImplTarget::Scenario(r) => r.written(),
                    ImplTarget::Any(_) => "*".to_owned(),
                };
                seen.entry((s.id, target)).or_default().push(i);
            }
        }
        for ((step, target), v) in seen {
            let [i] = v.as_slice() else { continue };
            rg.absorbed.insert(i.id);
            if target == "*" {
                rg.own.insert(step, i);
            } else {
                rg.overrides.entry(step).or_default().push(i);
            }
        }
        for v in rg.overrides.values_mut() {
            v.sort_by_key(|i| match &i.target {
                ImplTarget::Scenario(r) => r.written(),
                ImplTarget::Any(_) => String::new(),
            });
        }
        rg
    }

    /// True for an impl printed inside its step.
    pub(super) fn is_absorbed(&self, item: &Item) -> bool {
        matches!(item, Item::Plan(p) if matches!(&**p, PlanItem::Impl(i) if self.absorbed.contains(&i.id)))
    }

    /// The owner word of a step printed in a group.
    pub(super) fn group_owner(&self, item: &Item) -> Option<String> {
        match item {
            Item::Plan(p) => match &**p {
                PlanItem::Step(s) if self.groupable.contains(&s.id) => {
                    Some(escaped(&s.target.segments[0]))
                }
                _ => None,
            },
            _ => None,
        }
    }
}

/// A segment as the formatter prints it.
fn escaped(seg: &str) -> String {
    if crate::keywords::is_keyword(seg) {
        format!("r#{seg}")
    } else {
        seg.to_owned()
    }
}

/// True when `i` can move into its step's body and read back as the same impl.
// frob:ticket 01MA2YSP89QF77NVD780NTVW0K
fn foldable(f: &ParsedFile, i: &Impl) -> bool {
    if i.clauses.is_empty() || !f.attachments.of(i.id).is_empty() {
        return false;
    }
    let any = matches!(i.target, ImplTarget::Any(_));
    i.clauses.iter().all(|c| match &c.kind {
        PClauseKind::Hole(_) => false,
        PClauseKind::Common(_) | PClauseKind::Critical => !any,
        _ => true,
    })
}

/// The head facts of a step after its name: `[: [open] { outcomes }] [idempotent] [atomic]`.
fn step_facts(s: &Step) -> String {
    let mut head = String::new();
    if let Some(o) = &s.outcome {
        write!(
            head,
            " : {}{}",
            if s.open { "open " } else { "" },
            outcome_text(o)
        )
        .ok();
    }
    if s.idempotent {
        head.push_str(" idempotent");
    }
    if s.atomic {
        head.push_str(" atomic");
    }
    head
}

impl Printer<'_> {
    /// Prints `step OWNER { .. }` with one member per step.
    // frob:ticket 01MA2YSP89QF77NVD780NTVW0K
    pub(super) fn step_group(
        &mut self,
        owner: &str,
        members: &[&Item],
        rg: &Regroup<'_>,
        indent: usize,
    ) {
        self.line(indent, &format!("step {owner} {{"));
        let mut multi = false;
        for m in members {
            if let Item::Plan(p) = m
                && let PlanItem::Step(s) = &**p
            {
                if multi {
                    self.out.push('\n');
                }
                let before = self.out.len();
                let name = escaped(s.name());
                self.step_decl(s, &name, rg, indent + 2);
                multi = self.out[before..].matches('\n').count() > 1;
            }
        }
        self.line(indent, "}");
    }

    /// Prints one step: `LEAD facts ;` or with its body, its impl and its `in scenario` blocks.
    // frob:ticket 01MA2YSP89QF77NVD780NTVW0K
    pub(super) fn step_decl(&mut self, s: &Step, lead: &str, rg: &Regroup<'_>, indent: usize) {
        let head = format!("{lead}{}", step_facts(s));
        let own = rg.own.get(&s.id);
        let overrides = rg.overrides.get(&s.id);
        if own.is_none() && overrides.is_none() {
            self.head_body(s.id, &head, s.braced, &s.clauses, indent);
            return;
        }
        self.comments(self.f.attachments.of(s.id), indent);
        self.line(indent, &format!("{head} {{"));
        let mut body = s.clauses.clone();
        if let Some(i) = own {
            body.extend(i.clauses.iter().cloned());
        }
        self.arm_of = Some(s.target.clone());
        self.pclauses(&body, indent + 2);
        for i in overrides.into_iter().flatten() {
            let ImplTarget::Scenario(sc) = &i.target else {
                continue;
            };
            self.line(indent + 2, &format!("in scenario {} {{", sc.written()));
            self.arm_of = Some(s.target.clone());
            self.pclauses(&i.clauses, indent + 4);
            self.line(indent + 2, "}");
        }
        self.line(indent, "}");
    }

    /// Prints a chain statement at `indent`.
    fn chain_stmt(&mut self, c: &Chain, id: usize, indent: usize) {
        self.comments(self.f.attachments.of(id), indent);
        let mut text = String::new();
        chain_text(c, &mut text, indent, &|id, n| self.lead_comments(id, n));
        if !c.ends_with_brace() {
            text.push(';');
        }
        let pad = " ".repeat(indent);
        self.out.push_str(&pad);
        self.out.push_str(&text);
        self.out.push('\n');
    }

    // frob:ticket 01MA2YSP89QF77NVD780NTVW0K
    fn pclauses(&mut self, clauses: &[PClause], indent: usize) {
        // the arm context applies to this body only, not to bodies nested in it
        let step = self.arm_of.take();
        let mut sorted = clause_rows(clauses, step.as_ref(), |id| {
            self.f.attachments.of(id).is_empty()
        });
        sorted.sort_by(|a, b| (a.0, &a.1).cmp(&(b.0, &b.1)));
        for (_, text, c) in sorted {
            match &c.kind {
                // `head_body` prints the clause's own comments.
                PClauseKind::Ambient(a) if a.braced => {
                    self.head_body(c.id, &text, true, &a.clauses, indent);
                }
                PClauseKind::Chain(ws) => {
                    self.comments(self.f.attachments.of(c.id), indent);
                    self.chain_block(ws, indent);
                }
                _ => {
                    self.comments(self.f.attachments.of(c.id), indent);
                    self.line(indent, &format!("{text};"));
                }
            }
        }
    }

    /// Prints an impl `chain { ... }` block of waypoints (no trailing `;`).
    fn chain_block(&mut self, ws: &[crate::plan::Waypoint], indent: usize) {
        self.line(indent, "chain {");
        for w in ws {
            self.comments(self.f.attachments.of(w.id), indent + 2);
            let head = realization_text(&w.real);
            if !w.braced {
                self.line(indent + 2, &format!("{head};"));
                continue;
            }
            self.line(indent + 2, &format!("{head} {{"));
            for m in &w.maps {
                let srcs: Vec<&str> = m.sources.iter().map(|s| s.value.as_str()).collect();
                self.line(
                    indent + 4,
                    &format!("{} => {};", srcs.join(", "), m.target.written()),
                );
            }
            self.pclauses(&w.clauses, indent + 4);
            self.line(indent + 2, "}");
        }
        self.line(indent, "}");
    }

    /// Prints a head plus either `;` or a braced clause body.
    fn head_body(
        &mut self,
        id: usize,
        head: &str,
        braced: bool,
        clauses: &[PClause],
        indent: usize,
    ) {
        self.comments(self.f.attachments.of(id), indent);
        if braced && !clauses.is_empty() {
            self.line(indent, &format!("{head} {{"));
            self.pclauses(clauses, indent + 2);
            self.line(indent, "}");
        } else if braced {
            self.line(indent, &format!("{head} {{ }}"));
        } else {
            self.line(indent, &format!("{head};"));
        }
    }

    /// Prints one goal variant with its `requires` list.
    fn variant(&mut self, v: &crate::plan::Variant, indent: usize) {
        let mut vh = v.name.written();
        if !v.requires.is_empty() {
            let mut rs: Vec<String> = v
                .requires
                .iter()
                .map(crate::ast::RefPath::written)
                .collect();
            rs.sort();
            write!(vh, " requires {}", rs.join(", ")).ok();
        }
        self.head_body(v.id, &vh, v.braced, &v.clauses, indent);
    }

    fn goal_item(&mut self, g: &crate::plan::GoalBlock, indent: usize) {
        self.comments(self.f.attachments.of(g.id), indent);
        self.line(indent, &format!("goal {} {{", g.path.written()));
        if let Some(k) = &g.key {
            // the spec spelling; `goal P as K` is a bridged (MDL012) form (grmb-spec 11.1)
            self.line(indent + 2, &format!("attr dimension = {};", k.written()));
        }
        let mut vs: Vec<&crate::plan::Variant> = g.variants.iter().collect();
        vs.sort_by(|a, b| a.name.text.cmp(&b.name.text));
        for v in vs {
            self.variant(v, indent + 2);
        }
        for o in &g.groups {
            self.comments(self.f.attachments.of(o.id), indent + 2);
            let head = if o.exclusive {
                "one_of exclusive {"
            } else {
                "one_of {"
            };
            self.line(indent + 2, head);
            let mut vs: Vec<&crate::plan::Variant> = o.variants.iter().collect();
            vs.sort_by(|a, b| a.name.text.cmp(&b.name.text));
            for v in vs {
                self.variant(v, indent + 4);
            }
            self.line(indent + 2, "}");
        }
        self.line(indent, "}");
    }

    fn scenario_item(&mut self, s: &crate::plan::Scenario, indent: usize) {
        self.comments(self.f.attachments.of(s.id), indent);
        let mut head = format!("scenario {}", s.name.written());
        if !s.realizes.is_empty() {
            let rs: Vec<String> = s
                .realizes
                .iter()
                .map(crate::ast::RefPath::written)
                .collect();
            write!(head, " satisfies {}", rs.join(", ")).ok();
        }
        if let Some(f) = &s.fails {
            let names: Vec<String> = f.iter().map(crate::ast::Ident::written).collect();
            write!(head, " fails with {{ {} }}", names.join(", ")).ok();
        }
        if let [ScMember::Chain(id, c)] = s.members.as_slice()
            && c.links.is_empty()
            && matches!(c.tail, Tail::Sorry(_))
        {
            // a lone `sorry` is the whole-body form (grmb-spec 15.3)
            self.comments(self.f.attachments.of(*id), indent);
            let mut t = String::new();
            chain_text(c, &mut t, indent, &|id, n| self.lead_comments(id, n));
            self.line(indent, &format!("{head} {t};"));
            return;
        }
        self.line(indent, &format!("{head} {{"));
        // Chains and handles keep their order; clauses print after them, sorted.
        for m in &s.members {
            match m {
                ScMember::Chain(id, c) => self.chain_stmt(c, *id, indent + 2),
                ScMember::Handle(h) => {
                    self.comments(self.f.attachments.of(h.id), indent + 2);
                    let mut body = String::new();
                    arms_text(&h.arms, &mut body, indent + 4, &|id, n| {
                        self.lead_comments(id, n)
                    });
                    self.out.push_str(&" ".repeat(indent + 2));
                    self.out.push_str("handle {\n");
                    self.out.push_str(&body);
                    self.out.push_str(&" ".repeat(indent + 2));
                    self.out.push_str("}\n");
                }
                ScMember::Clause(_) => {}
            }
        }
        let cl: Vec<PClause> = s
            .members
            .iter()
            .filter_map(|m| match m {
                ScMember::Clause(c) => Some(c.clone()),
                _ => None,
            })
            .collect();
        self.pclauses(&cl, indent + 2);
        self.line(indent, "}");
    }

    /// Prints one planning item at `indent`.
    pub(super) fn plan_item(&mut self, p: &PlanItem, indent: usize) {
        match p {
            PlanItem::System(s) => {
                self.comments(self.f.attachments.of(s.id), indent);
                if !s.braced {
                    self.line(indent, &format!("system {};", s.name.written()));
                    return;
                }
                self.line(indent, &format!("system {} {{", s.name.written()));
                self.pclauses(&s.clauses, indent + 2);
                if !s.clauses.is_empty() && !s.items.is_empty() {
                    self.out.push('\n');
                }
                let inner: Vec<&Item> = s.items.iter().collect();
                self.items(&inner, indent + 2, false);
                self.line(indent, "}");
            }
            PlanItem::Actor(a) => {
                let head = format!("actor {} : {}", a.name.written(), a.kind.written());
                self.head_body(a.id, &head, a.braced, &a.clauses, indent);
            }
            PlanItem::Goal(g) => self.goal_item(g, indent),
            PlanItem::Step(s) => {
                let head = format!("step {}{}", s.target.written(), step_facts(s));
                self.head_body(s.id, &head, s.braced, &s.clauses, indent);
            }
            PlanItem::Scenario(s) => self.scenario_item(s, indent),
            PlanItem::Impl(i) => {
                let target = match &i.target {
                    ImplTarget::Scenario(r) => r.written(),
                    ImplTarget::Any(_) => "*".to_owned(),
                };
                let head = format!("impl {} for {}", i.step.written(), target);
                if let [
                    PClause {
                        kind: PClauseKind::Sorry(d),
                        ..
                    },
                ] = i.clauses.as_slice()
                {
                    self.comments(self.f.attachments.of(i.id), indent);
                    self.line(indent, &format!("{head} {};", debt_text(d)));
                    return;
                }
                self.head_body(i.id, &head, true, &i.clauses, indent);
            }
            PlanItem::NeverUses(n) => {
                self.comments(self.f.attachments.of(n.id), indent);
                let line = format!(
                    "never {} uses {};",
                    n.actor.written(),
                    ref_list_text(&n.steps)
                );
                self.line(indent, &line);
            }
            PlanItem::Page(g) => {
                let head = format!("page {}", g.name.written());
                if let [
                    PClause {
                        kind: PClauseKind::Sorry(d),
                        ..
                    },
                ] = g.clauses.as_slice()
                {
                    self.comments(self.f.attachments.of(g.id), indent);
                    self.line(indent, &format!("{head} {};", debt_text(d)));
                    return;
                }
                self.head_body(g.id, &head, g.braced, &g.clauses, indent);
            }
        }
    }
}
