//! Interfaces (comptime.md 4, slice CT2): the table of `interface` items, and the conformance of every node
//! against it: I1 (DECL010), I2 (DECL013), I3 (DECL018 and MDL006), I4 (DECL016), I6 (DECL007) and I7 (DECL019).
//! I5 (a key has one declaration) is DECL014, raised by the declaration table.
//!
//! The walk only finds sites and facts. Every message is built by one small function per code and printed by
//! the load-time renderer, so a golden test pins its bytes.

// frob:ticket 01MBAK7H2PZJG9H7VS5H9TF1R7

use std::collections::{BTreeMap, BTreeSet};

use crate::ast::{AttrRange, AttrType, Clause, ClauseKind, Ident, InterfaceDecl, Item};
use crate::load_time::Label;
use crate::model::EntityRec;
use crate::plan::PlanItem;
use crate::span::Span;

use super::Checker;
use super::decl::{Decl, Origin};

/// One member of a collected interface.
#[derive(Clone, Debug)]
pub(super) struct Member {
    pub key: String,
    pub ty: AttrType,
    pub range: Option<AttrRange>,
    pub optional: bool,
}

/// One collected interface.
#[derive(Clone, Debug)]
pub(super) struct Iface {
    pub file: usize,
    pub span: Span,
    pub name_span: Span,
    pub supers: Vec<Ident>,
    pub members: Vec<Member>,
}

/// The interfaces of a model by name.
pub(super) type IfaceTable = BTreeMap<String, Iface>;

/// The type and range of a member as written: `int in 0..=8`.
fn typed(m: &Member) -> String {
    let mut t = m.ty.written();
    if let Some(r) = &m.range {
        t.push_str(" in ");
        t.push_str(&r.written());
    }
    t
}

/// A placeholder value for a `fix` line: `"..."`, `N`, `true`.
// frob:ticket 01MBAK7H2PZJG9H7VS5H9TF1R7
fn placeholder(ty: &AttrType) -> &'static str {
    match ty {
        AttrType::Str | AttrType::OneOf(_) => "\"...\"",
        AttrType::Bool => "true",
        AttrType::Date => "2026-12-31",
        AttrType::List(_) => "[...]",
        AttrType::Int | AttrType::Number | AttrType::Unit(..) | AttrType::Ref(_) => "N",
        AttrType::Flag => "",
    }
}

/// `attr crate = "...";`, or `attr infer;` for a flag.
fn set_line(m: &Member) -> String {
    match placeholder(&m.ty) {
        "" => format!("attr {};", m.key),
        p => format!("attr {} = {p};", m.key),
    }
}

/// True when `path` is a file a pack supplies (`packs/ID/...`).
// frob:ticket 01MBAK7H2PZJG9H7VS5H9TF1R7
fn is_pack_file(path: &str) -> bool {
    path.starts_with("packs/") || path.contains("/packs/")
}

/// `1 attr`, `5 attrs`.
fn attrs_of(n: usize) -> String {
    format!("{n} attr{}", if n == 1 { "" } else { "s" })
}

/// Every `interface` of `items`, descending into systems.
fn collect_items<'x>(items: &'x [Item], file: usize, out: &mut Vec<(usize, &'x InterfaceDecl)>) {
    for it in items {
        match it {
            Item::Interface(i) => out.push((file, i)),
            Item::Plan(p) => {
                if let PlanItem::System(s) = &**p {
                    collect_items(&s.items, file, out);
                }
            }
            _ => {}
        }
    }
}

impl Checker<'_> {
    /// The `file:line:column` of `span` in `file`.
    pub(super) fn at(&mut self, file: usize, span: Span) -> String {
        let (l, c) = self.place(file, span.start);
        format!("{}:{l}:{c}", self.root.files[file].parsed.path)
    }

    /// The interface nearest to `name` within two edits.
    // frob:ticket 01MBAK7H2PZJG9H7VS5H9TF1R7
    fn nearest_interface(&self, name: &str) -> Option<String> {
        self.ifaces
            .keys()
            .map(|k| (crate::units::edit_distance(k, name), k))
            .filter(|(n, _)| *n <= 2)
            .min_by_key(|(n, _)| *n)
            .map(|(_, k)| k.clone())
    }

    /// Every interface `name` extends, directly or not; a cycle does not loop.
    // frob:ticket 01MBAK7H2PZJG9H7VS5H9TF1R7
    pub(super) fn ancestors(&self, name: &str) -> BTreeSet<String> {
        let mut seen = BTreeSet::new();
        let mut todo = vec![name.to_owned()];
        while let Some(n) = todo.pop() {
            let Some(i) = self.ifaces.get(&n) else {
                continue;
            };
            for s in &i.supers {
                if seen.insert(s.text.clone()) {
                    todo.push(s.text.clone());
                }
            }
        }
        seen
    }

    /// Collects every `interface` into the table and its members into the declarations; a name or a key
    /// declared a second time is DECL014. Then checks the supers (MDL006, DECL007).
    // frob:ticket 01MBAK7H2PZJG9H7VS5H9TF1R7
    pub(super) fn collect_interfaces(&mut self) {
        let root = self.root;
        let mut found = Vec::new();
        for (fi, f) in root.files.iter().enumerate() {
            collect_items(&f.parsed.items, fi, &mut found);
        }
        for (file, i) in found {
            let name = i.name.text.clone();
            if let Some(first) = self.ifaces.get(&name).cloned() {
                self.interface_twice(file, i, &first);
                continue;
            }
            let members = i
                .members
                .iter()
                .map(|m| Member {
                    key: m.key.text.clone(),
                    ty: m.ty.clone(),
                    range: m.range.clone(),
                    optional: m.optional,
                })
                .collect();
            self.ifaces.insert(
                name.clone(),
                Iface {
                    file,
                    span: i.span,
                    name_span: i.name.span,
                    supers: i.supers.clone(),
                    members,
                },
            );
            for m in &i.members {
                let decl = Decl {
                    key: m.key.text.clone(),
                    ty: m.ty.clone(),
                    range: m.range.clone(),
                    origin: Origin::Interface {
                        name: name.clone(),
                        file,
                        span: m.span,
                        optional: m.optional,
                    },
                    metric: None,
                };
                self.declare_bounds(file, &m.key.text, &m.ty, m.range.as_ref());
                self.quantity_type(file, &m.key.text, (&m.ty, m.repr.as_ref()), m.span);
                self.declare_key(
                    file,
                    &m.key.text,
                    m.span,
                    decl,
                    &format!("interface/{name}"),
                );
            }
        }
        self.check_supers();
    }

    /// DECL014 at a second `interface NAME`.
    // frob:ticket 01MBAK7H2PZJG9H7VS5H9TF1R7
    fn interface_twice(&mut self, file: usize, i: &InterfaceDecl, first: &Iface) {
        let name = &i.name.text;
        let at = self.at(first.file, first.span);
        let e = self
            .load_error(
                "DECL014",
                file,
                i.name.span,
                &format!("interface `{name}` is declared twice"),
            )
            .map(|e| self.quote(e, file, i.name.span))
            .map(|e| {
                e.with(Label::First, &format!("{at}: interface {name}"))
                    .with(
                        Label::Fix,
                        &format!(
                            "rename this interface, or merge its members into the first `{name}`"
                        ),
                    )
            });
        self.raise_load(e, file, i.name.span, &format!("interface/{name}"));
    }

    /// MDL006 for a super that is no interface, and DECL007 once per cycle.
    // frob:ticket 01MBAK7H2PZJG9H7VS5H9TF1R7
    fn check_supers(&mut self) {
        let all: Vec<(String, Iface)> = self
            .ifaces
            .iter()
            .map(|(k, v)| (k.clone(), v.clone()))
            .collect();
        for (name, i) in &all {
            for s in &i.supers {
                if !self.ifaces.contains_key(&s.text) {
                    let says = format!(
                        "interface `{name}` extends `{}`, which is not an interface",
                        s.text
                    );
                    self.unknown_interface(i.file, s, &says, &format!("interface/{name}"));
                }
            }
        }
        let mut cycles: BTreeSet<Vec<String>> = BTreeSet::new();
        for (name, _) in &all {
            self.find_cycle(name, &mut vec![name.clone()], &mut cycles);
        }
        for cycle in cycles {
            self.cycle_error(&cycle);
        }
    }

    /// Walks the supers of `at` (path so far in `stack`), recording each cycle once, rotated to its least name.
    // frob:ticket 01MBAK7H2PZJG9H7VS5H9TF1R7
    fn find_cycle(&self, at: &str, stack: &mut Vec<String>, out: &mut BTreeSet<Vec<String>>) {
        let Some(i) = self.ifaces.get(at) else {
            return;
        };
        for s in &i.supers {
            if let Some(pos) = stack.iter().position(|n| *n == s.text) {
                let mut cycle = stack[pos..].to_vec();
                let least = (0..cycle.len())
                    .min_by_key(|k| cycle[*k].clone())
                    .unwrap_or(0);
                cycle.rotate_left(least);
                out.insert(cycle);
            } else if self.ifaces.contains_key(&s.text) && stack.len() < 64 {
                stack.push(s.text.clone());
                self.find_cycle(&s.text, stack, out);
                stack.pop();
            }
        }
    }

    /// DECL007 for one cycle of interfaces, at the head of its least-named interface.
    // frob:ticket 01MBAK7H2PZJG9H7VS5H9TF1R7
    fn cycle_error(&mut self, cycle: &[String]) {
        let first = &cycle[0];
        let Some(i) = self.ifaces.get(first).cloned() else {
            return;
        };
        let next = cycle.get(1).unwrap_or(first);
        let path = cycle
            .iter()
            .chain(std::iter::once(first))
            .cloned()
            .collect::<Vec<_>>()
            .join(" -> ");
        let says = if cycle.len() == 1 {
            format!("interface `{first}` extends itself")
        } else {
            format!("interfaces extend each other in a cycle: {path}")
        };
        let e = self
            .load_error("DECL007", i.file, i.name_span, &says)
            .map(|e| self.quote(e, i.file, i.name_span))
            .map(|e| {
                e.with(Label::Why, "a super has to be complete before the interface that extends it, so a cycle has no meaning")
                    .with(
                        Label::Fix,
                        &format!("remove `{next}` from the supers of `{first}`, or break the cycle at the edge you did not mean"),
                    )
            });
        self.raise_load(e, i.file, i.name_span, &format!("interface/{first}"));
    }

    /// MDL006 for a name that is no interface, with the nearest interface.
    // frob:ticket 01MBAK7H2PZJG9H7VS5H9TF1R7
    pub(super) fn unknown_interface(
        &mut self,
        file: usize,
        name: &Ident,
        says: &str,
        anchor: &str,
    ) {
        let close = self.nearest_interface(&name.text);
        let mut e = self
            .load_error("MDL006", file, name.span, says)
            .map(|e| self.quote(e, file, name.span));
        if let (Some(c), Some(x)) = (close.clone(), if close.is_some() { e.take() } else { None }) {
            let i = self.ifaces[&c].clone();
            let at = self.at(i.file, i.span);
            e = Some(
                x.with(
                    Label::Closest,
                    &format!("`{c}` (interface declared at {at})"),
                )
                .with(Label::Fix, &format!("write `{c}`"))
                .with(
                    Label::Or,
                    &format!(
                        "for a new interface, declare it: `interface {} {{ attr KEY: TYPE; }}`",
                        name.text
                    ),
                ),
            );
        } else if let Some(x) = e.take() {
            e = Some(x.with(
                Label::Fix,
                &format!(
                    "declare it: `interface {} {{ attr KEY: TYPE; }}`",
                    name.text
                ),
            ));
        }
        self.raise_load(e, file, name.span, anchor);
    }
}

/// One `implements I;` written on a node, with where.
#[derive(Clone)]
struct Implemented {
    name: String,
    file: usize,
    clause: Span,
}

/// What a walk of one node collected: the interfaces it implements, and the keys it sets.
#[derive(Default)]
struct NodeFacts {
    implemented: Vec<Implemented>,
    keys: BTreeSet<String>,
}

impl Checker<'_> {
    /// Conformance of every item that writes `implements` or an interface's key (I1 to I4, I7).
    // frob:ticket 01MBAK7H2PZJG9H7VS5H9TF1R7
    pub(super) fn check_implements(&mut self) {
        let recs: Vec<EntityRec<'_>> = self
            .idx
            .entities
            .iter()
            .chain(self.idx.extensions.iter())
            .cloned()
            .collect();
        let mut groups: BTreeMap<String, Vec<EntityRec<'_>>> = BTreeMap::new();
        for r in recs {
            groups.entry(r.full.clone()).or_default().push(r);
        }
        for (full, recs) in groups {
            let facts = self.node_facts(&full, &recs);
            self.conformance(&full, &facts);
            for r in &recs {
                let set: BTreeSet<String> =
                    facts.implemented.iter().map(|i| i.name.clone()).collect();
                let owner = format!("{} `{full}`", r.entity.kind.keyword());
                let anchor = format!("{}/{}", r.entity.kind.keyword(), r.full);
                for c in &r.entity.clauses {
                    if let ClauseKind::Attr { key, .. } = &c.kind {
                        self.outside_interface(r.file, &owner, key, c, &facts.keys, &set, &anchor);
                    }
                }
            }
        }
    }

    /// The interfaces a node implements (DECL018, DECL019 and MDL006 on the way) and the keys it sets.
    // frob:ticket 01MBAK7H2PZJG9H7VS5H9TF1R7
    fn node_facts(&mut self, full: &str, recs: &[EntityRec<'_>]) -> NodeFacts {
        let mut facts = NodeFacts::default();
        let mut seen: BTreeMap<String, (usize, Span)> = BTreeMap::new();
        for r in recs {
            let kind = r.entity.kind.keyword();
            for c in &r.entity.clauses {
                match &c.kind {
                    ClauseKind::Attr { key, .. } => {
                        facts.keys.insert(key.text.clone());
                    }
                    ClauseKind::Implements(i) => {
                        let anchor = format!("{kind}/{full}");
                        if is_pack_file(&self.root.files[r.file].parsed.path) {
                            self.implements_foreign(r.file, full, i, c.span, &anchor);
                        }
                        if !self.ifaces.contains_key(&i.text) {
                            let says = format!(
                                "{kind} `{full}` implements `{}`, which is not an interface",
                                i.text
                            );
                            self.unknown_interface(r.file, i, &says, &anchor);
                            continue;
                        }
                        if let Some((f0, s0)) = seen.get(&i.text).copied() {
                            self.implements_twice(r.file, full, i, c.span, (f0, s0), &anchor);
                            continue;
                        }
                        seen.insert(i.text.clone(), (r.file, c.span));
                        facts.implemented.push(Implemented {
                            name: i.text.clone(),
                            file: r.file,
                            clause: c.span,
                        });
                    }
                    _ => {}
                }
            }
        }
        facts
    }

    /// DECL016 and DECL010 for each interface a node lists.
    // frob:ticket 01MBAK7H2PZJG9H7VS5H9TF1R7
    fn conformance(&mut self, full: &str, facts: &NodeFacts) {
        let listed: BTreeSet<&str> = facts.implemented.iter().map(|i| i.name.as_str()).collect();
        for imp in &facts.implemented {
            for sup in self.ancestors(&imp.name) {
                if !listed.contains(sup.as_str()) {
                    self.super_unlisted(full, imp, &sup);
                }
            }
            self.member_missing(full, imp, &facts.keys);
        }
    }

    /// DECL010: every non-optional member the node does not set, all at once.
    // frob:ticket 01MBAK7H2PZJG9H7VS5H9TF1R7
    fn member_missing(&mut self, full: &str, imp: &Implemented, keys: &BTreeSet<String>) {
        let Some(iface) = self.ifaces.get(&imp.name).cloned() else {
            return;
        };
        let name = &imp.name;
        let missing: Vec<&Member> = iface
            .members
            .iter()
            .filter(|m| !m.optional && !keys.contains(&m.key))
            .collect();
        if missing.is_empty() {
            return;
        }
        let has: Vec<String> = iface
            .members
            .iter()
            .filter(|m| keys.contains(&m.key))
            .map(|m| format!("attr {}", m.key))
            .collect();
        let at = self.at(iface.file, iface.span);
        let says = format!(
            "node `{full}` implements {name} but is missing {} of its {}",
            missing.len(),
            attrs_of(iface.members.len())
        );
        let lines: Vec<String> = missing
            .iter()
            .map(|m| format!("attr {}: {}", m.key, typed(m)))
            .collect();
        let sets: Vec<String> = missing.iter().map(|m| set_line(m)).collect();
        let blocked = self.claims_reading(
            &imp.name,
            &missing.iter().map(|m| m.key.as_str()).collect::<Vec<_>>(),
        );
        let e = self
            .load_error("DECL010", imp.file, imp.clause, &says)
            .map(|e| self.quote(e, imp.file, imp.clause))
            .map(|e| {
                let e = e.with(
                    Label::Missing,
                    &format!("{}   (interface {name}, {at})", lines.join("; ")),
                );
                let e = if has.is_empty() {
                    e
                } else {
                    e.with(Label::Has, &has.join(", "))
                };
                e.with(
                    Label::Note,
                    "nothing is assumed for a missing attr: it is never read as 0, \"\" or skipped",
                )
                .with(Label::Fix, &format!("add to {full}:  {}", sets.join("  ")))
            })
            .map(|e| blocked.iter().fold(e, |e, b| e.with(Label::Blocks, b)));
        self.raise_load(e, imp.file, imp.clause, &format!("node/{full}"));
    }

    /// The `where` claims that read one of `keys` over the interface `name` (or one it extends, or `node`): what a node
    /// missing the key leaves unchecked. One `claim NAME (file:line:col)` each.
    // frob:ticket 01MBAN9Y16ACZ2FBHZC3BQ6FT5
    fn claims_reading(&mut self, name: &str, keys: &[&str]) -> Vec<String> {
        let mut binds: BTreeSet<String> = self.ancestors(name);
        binds.insert(name.to_owned());
        binds.insert("node".to_owned());
        let mut found: Vec<(usize, Span, String)> = Vec::new();
        for rec in self.idx.entities.iter().chain(self.idx.extensions.iter()) {
            for c in &rec.entity.clauses {
                let ClauseKind::What(crate::ast::ClaimWhat::Where {
                    key,
                    subject_iface,
                    object_iface,
                    expr,
                    ..
                }) = &c.kind
                else {
                    continue;
                };
                let reads = [subject_iface, object_iface]
                    .into_iter()
                    .flatten()
                    .any(|i| binds.contains(&i.text));
                let touches = expr.as_ref().map_or_else(
                    || keys.contains(&key.text.as_str()),
                    |e| e.keys().iter().any(|k| keys.contains(&k.as_str())),
                );
                if reads && touches {
                    found.push((rec.file, c.span, rec.full.clone()));
                }
            }
        }
        found
            .into_iter()
            .map(|(file, span, full)| format!("claim {full} ({})", self.at(file, span)))
            .collect()
    }

    /// DECL016: a node lists an interface but not one of its supers.
    // frob:ticket 01MBAK7H2PZJG9H7VS5H9TF1R7
    fn super_unlisted(&mut self, full: &str, imp: &Implemented, sup: &str) {
        let name = &imp.name;
        let says = format!(
            "node `{full}` implements {name}, which extends {sup}, but does not say `implements {sup};`"
        );
        let e = self
            .load_error("DECL016", imp.file, imp.clause, &says)
            .map(|e| self.quote(e, imp.file, imp.clause))
            .map(|e| {
                e.with(
                    Label::Why,
                    &format!("every interface a node implements is written on the node, so searching for `implements {sup}` finds all of them"),
                )
                .with(Label::Fix, &format!("add `implements {sup};` to {full}"))
            });
        self.raise_load(e, imp.file, imp.clause, &format!("node/{full}"));
    }

    /// DECL018: the same interface listed a second time.
    // frob:ticket 01MBAK7H2PZJG9H7VS5H9TF1R7
    fn implements_twice(
        &mut self,
        file: usize,
        full: &str,
        i: &Ident,
        clause: Span,
        first: (usize, Span),
        anchor: &str,
    ) {
        let at = self.at(first.0, first.1);
        let says = format!("node `{full}` says `implements {};` twice", i.text);
        let e = self
            .load_error("DECL018", file, clause, &says)
            .map(|e| self.quote(e, file, clause))
            .map(|e| {
                e.with(Label::First, &format!("{at}: implements {};", i.text))
                    .with(Label::Fix, "delete this line")
            });
        self.raise_load(e, file, clause, anchor);
    }

    /// DECL019: `implements` written in a file a pack supplies.
    // frob:ticket 01MBAK7H2PZJG9H7VS5H9TF1R7
    fn implements_foreign(
        &mut self,
        file: usize,
        full: &str,
        i: &Ident,
        clause: Span,
        anchor: &str,
    ) {
        let path = self.root.files[file].parsed.path.clone();
        let says = format!(
            "`implements {};` for node `{full}` is written in the pack file {path}, not by the model that owns the node",
            i.text
        );
        let e = self
            .load_error("DECL019", file, clause, &says)
            .map(|e| self.quote(e, file, clause))
            .map(|e| {
                e.with(
                    Label::Why,
                    "a pack that made nodes implement interfaces could move them into or out of any claim over the interface",
                )
                .with(
                    Label::Fix,
                    &format!("write `implements {};` in the node (or an `extend node`) of the model that owns {full}", i.text),
                )
            });
        self.raise_load(e, file, clause, anchor);
    }

    /// DECL013 for a key of an interface, set by an item that does not implement it (I2).
    // frob:ticket 01MBAK7H2PZJG9H7VS5H9TF1R7
    #[allow(clippy::too_many_arguments, reason = "one site of one error")]
    pub(super) fn outside_interface(
        &mut self,
        file: usize,
        owner: &str,
        key: &Ident,
        clause: &Clause,
        keys: &BTreeSet<String>,
        implemented: &BTreeSet<String>,
        anchor: &str,
    ) {
        let Some(Origin::Interface { name, .. }) =
            self.decls.get(&key.text).map(|d| d.origin.clone())
        else {
            return;
        };
        let covered = implemented.contains(&name)
            || implemented
                .iter()
                .any(|j| self.ancestors(j).contains(&name));
        if covered {
            return;
        }
        let Some(iface) = self.ifaces.get(&name).cloned() else {
            return;
        };
        let at = self.at(iface.file, iface.span);
        let written = format!("{};", crate::text::clause_text(&clause.kind));
        let short = owner
            .rsplit(['.', '`'])
            .find(|s| !s.is_empty())
            .unwrap_or(owner)
            .to_owned();
        let rest: Vec<String> = iface
            .members
            .iter()
            .filter(|m| !m.optional && m.key != key.text && !keys.contains(&m.key))
            .map(|m| format!("attr {}", m.key))
            .collect();
        let is_node = owner.starts_with("node ");
        let says = format!(
            "{owner} sets `attr {}`, but only nodes that implement {name} may",
            key.text
        );
        let and_rest = if rest.is_empty() {
            String::new()
        } else {
            format!(" and also set {} (the rest of {name})", rest.join(" and "))
        };
        let e = self
            .load_error("DECL013", file, clause.span, &says)
            .map(|e| self.quote(e, file, clause.span))
            .map(|e| {
                let e = e.with(
                    Label::Why,
                    &format!("attr {} is declared in interface {name} ({at}); an item outside it would silently fall outside every claim over {name}", key.text),
                );
                if is_node {
                    e.with(
                        Label::Fix,
                        &format!("if {short} should implement {name}: add `implements {name};`{and_rest}"),
                    )
                    .with(Label::Or, &format!("if it should not: delete `{written}`"))
                } else {
                    e.with(
                        Label::Fix,
                        &format!("only a node can implement {name}: delete `{written}`, or move the value to a node that implements {name}"),
                    )
                }
            });
        self.raise_load(e, file, clause.span, anchor);
    }
}

impl Checker<'_> {
    /// The interfaces that declare `key` themselves or through a super, sorted.
    // frob:ticket 01MBAN9Y16ACZ2FBHZC3BQ6FT5
    fn interfaces_with_key(&self, key: &str) -> Vec<String> {
        self.ifaces
            .keys()
            .filter(|n| {
                std::iter::once((*n).clone())
                    .chain(self.ancestors(n))
                    .any(|m| {
                        self.ifaces
                            .get(&m)
                            .is_some_and(|i| i.members.iter().any(|x| x.key == key))
                    })
            })
            .cloned()
            .collect()
    }

    /// DECL015: the bound interface does not declare the key the claim compares.
    // frob:ticket 01MBASPG0AG43JNHT831WKPCW3
    fn key_not_declared(
        &mut self,
        file: usize,
        claim: &str,
        (var, i): (&Ident, &Ident),
        (key, with_key): (&str, &[String]),
        anchor: &str,
    ) {
        let says = format!(
            "claim `{claim}` binds `{}` to {}, which does not declare `attr {}`",
            var.text, i.text, key
        );
        let e = self
            .load_error("DECL015", file, i.span, &says)
            .map(|e| self.quote(e, file, i.span))
            .map(|e| {
                e.with(
                    Label::Why,
                    &format!(
                        "a node of {} that has no `attr {}` could only be an undecided member",
                        i.text, key
                    ),
                )
                .with(
                    Label::Fix,
                    &format!(
                        "bind `{}` to an interface that declares it: {}",
                        var.text,
                        with_key.join(", ")
                    ),
                )
            });
        self.raise_load(e, file, i.span, anchor);
    }

    /// DECL015 and MDL006 for the variables of a `where` claim: a variable not bound to an interface, a bound name that is no
    /// interface, and a bound interface that does not declare the key (comptime.md 4, M16).
    // frob:ticket 01MBAN9Y16ACZ2FBHZC3BQ6FT5
    pub(super) fn claim_binding(
        &mut self,
        file: usize,
        claim: &str,
        w: &crate::ast::ClaimWhat,
        span: Span,
        anchor: &str,
    ) {
        let crate::ast::ClaimWhat::Where {
            depends,
            subject,
            object,
            key,
            cmp,
            lhs,
            rhs,
            subject_iface,
            object_iface,
            expr,
        } = w
        else {
            return;
        };
        let read_keys: Vec<String> = expr
            .as_ref()
            .map(|e| e.keys().into_iter().collect())
            .unwrap_or_default();
        let key = &crate::ast::Ident {
            text: expr.as_ref().map_or_else(
                || key.text.clone(),
                |_| read_keys.first().cloned().unwrap_or_default(),
            ),
            ..key.clone()
        };
        let read_vars = expr.as_ref().map(|e| e.read_variables());
        let with_key = self.interfaces_with_key(&key.text);
        let guess = with_key
            .first()
            .cloned()
            .unwrap_or_else(|| "node".to_owned());
        let sentence = |a: &str, b: &str| {
            let cond = expr.as_ref().map_or_else(
                || {
                    format!(
                        "attr {} of {} {} attr {} of {}",
                        key.text,
                        lhs.text,
                        cmp.text(),
                        key.text,
                        rhs.text
                    )
                },
                |e| e.written(),
            );
            format!(
                "never {}: {a} {} {}: {b} where {cond}",
                subject.text,
                if *depends { "depends on" } else { "flows to" },
                object.text,
            )
        };
        let fixed =
            |i: &Option<Ident>| i.as_ref().map_or_else(|| guess.clone(), |i| i.text.clone());
        let rewritten = sentence(&fixed(subject_iface), &fixed(object_iface));
        let mut unbound: Vec<&str> = Vec::new();
        for (var, iface) in [(subject, subject_iface), (object, object_iface)] {
            match iface {
                None => {
                    if read_vars.as_ref().is_none_or(|r| r.contains(&var.text)) {
                        unbound.push(&var.text);
                    }
                }
                Some(i) if i.text == "node" => {}
                Some(i) if !self.ifaces.contains_key(&i.text) => {
                    let says = format!(
                        "claim `{claim}` binds `{}` to `{}`, which is not an interface",
                        var.text, i.text
                    );
                    self.unknown_interface(file, i, &says, anchor);
                }
                Some(i) => {
                    if expr.is_some() || with_key.contains(&i.text) || with_key.is_empty() {
                        continue;
                    }
                    self.key_not_declared(file, claim, (var, i), (&key.text, &with_key), anchor);
                }
            }
        }
        if unbound.is_empty() {
            return;
        }
        let at = (file, span, anchor);
        self.unbound_variables(
            at,
            &unbound,
            (&key.text, &with_key),
            &format!("claim {claim} {{ {rewritten}; }}"),
        );
    }

    /// The DECL015 for variables with no interface: what each may be, and the rewritten claim as the fix.
    // frob:ticket 01MBAN9Y16ACZ2FBHZC3BQ6FT5
    fn unbound_variables(
        &mut self,
        (file, span, anchor): (usize, Span, &str),
        unbound: &[&str],
        (key, with_key): (&str, &[String]),
        fix: &str,
    ) {
        let vars = unbound.iter().map(|v| format!("`{v}`")).collect::<Vec<_>>();
        let says = format!(
            "{} can be any node, but `attr {}` exists only on nodes that implement {}",
            vars.join(" and "),
            key,
            if with_key.is_empty() {
                "an interface that declares it".to_owned()
            } else {
                with_key.join(" or ")
            }
        );
        let e = self
            .load_error("DECL015", file, span, &says)
            .map(|e| self.quote(e, file, span))
            .map(|e| {
                e.with(
                    Label::Why,
                    "without an interface, nodes with no such attr would silently drop out of the claim",
                )
                .with(Label::Fix, fix)
            });
        self.raise_load(e, file, span, anchor);
    }
}

/// The page of `explain interface [NAME]`: with no name, every interface with its supers and how many nodes
/// implement it; with a name, its members, its implementers and the nodes that set one of its keys without
/// implementing it (comptime.md 4.4).
// frob:ticket 01MBAK7H2PZJG9H7VS5H9TF1R7
#[must_use]
pub fn interface_page(files: &crate::model::ModelFiles, name: Option<&str>) -> Vec<String> {
    let roots = crate::model::load_roots(files);
    let mut ids = super::file_table(files);
    let mut out = Vec::new();
    for root in &roots {
        let mut ck = Checker::new(files, root, &mut ids);
        ck.collect_declarations();
        let impls = ck.implementers();
        match name {
            None => out.extend(ck.interface_list(&impls)),
            Some(n) => out.extend(ck.interface_detail(n, &impls)),
        }
    }
    if out.is_empty() {
        out.push(match name {
            Some(n) => format!("no interface `{n}` in this model; `grimble explain interface` lists them"),
            None => "no interface in this model; declare one with `interface NAME {{ attr KEY: TYPE; }}`".replace("{{", "{").replace("}}", "}"),
        });
    }
    out.push("next: a node joins an interface with `implements NAME;`; each error has its own page, `grimble explain DECL010`".to_owned());
    out
}

impl Checker<'_> {
    /// Every node with the interfaces it lists and the keys it sets, by full name.
    // frob:ticket 01MBAK7H2PZJG9H7VS5H9TF1R7
    fn implementers(&mut self) -> BTreeMap<String, NodeFacts> {
        let recs: Vec<EntityRec<'_>> = self
            .idx
            .entities
            .iter()
            .chain(self.idx.extensions.iter())
            .cloned()
            .collect();
        let mut out: BTreeMap<String, NodeFacts> = BTreeMap::new();
        for r in recs {
            let f = out.entry(r.full.clone()).or_default();
            for c in &r.entity.clauses {
                match &c.kind {
                    ClauseKind::Attr { key, .. } => {
                        f.keys.insert(key.text.clone());
                    }
                    ClauseKind::Implements(i) => f.implemented.push(Implemented {
                        name: i.text.clone(),
                        file: r.file,
                        clause: c.span,
                    }),
                    _ => {}
                }
            }
        }
        out
    }

    /// One line per interface.
    // frob:ticket 01MBAK7H2PZJG9H7VS5H9TF1R7
    fn interface_list(&mut self, impls: &BTreeMap<String, NodeFacts>) -> Vec<String> {
        let all: Vec<(String, Iface)> = self
            .ifaces
            .iter()
            .map(|(k, v)| (k.clone(), v.clone()))
            .collect();
        let mut out = vec![format!("interfaces ({}):", all.len())];
        for (n, i) in &all {
            let count = impls
                .values()
                .filter(|f| f.implemented.iter().any(|x| x.name == *n))
                .count();
            let sup = if i.supers.is_empty() {
                String::new()
            } else {
                format!(
                    " : {}",
                    i.supers
                        .iter()
                        .map(|s| s.text.as_str())
                        .collect::<Vec<_>>()
                        .join(", ")
                )
            };
            let at = self.at(i.file, i.span);
            out.push(format!(
                "  {n}{sup}   {}, {} implemented   {at}",
                attrs_of(i.members.len()),
                count
            ));
        }
        out
    }

    /// The members, implementers and offenders of one interface.
    // frob:ticket 01MBAK7H2PZJG9H7VS5H9TF1R7
    fn interface_detail(&mut self, name: &str, impls: &BTreeMap<String, NodeFacts>) -> Vec<String> {
        let Some(i) = self.ifaces.get(name).cloned() else {
            return Vec::new();
        };
        let at = self.at(i.file, i.span);
        let sup = if i.supers.is_empty() {
            String::new()
        } else {
            format!(
                " : {}",
                i.supers
                    .iter()
                    .map(|s| s.text.as_str())
                    .collect::<Vec<_>>()
                    .join(", ")
            )
        };
        let mut out = vec![format!("interface {name}{sup}   {at}")];
        out.push(format!("members ({}):", i.members.len()));
        for m in &i.members {
            let opt = if m.optional { "optional " } else { "" };
            out.push(format!("  {opt}attr {}: {}", m.key, typed(m)));
        }
        let listed: Vec<&String> = impls
            .iter()
            .filter(|(_, f)| f.implemented.iter().any(|x| x.name == name))
            .map(|(k, _)| k)
            .collect();
        out.push(format!("implemented by ({}):", listed.len()));
        for k in listed {
            out.push(format!("  {k}"));
        }
        let keys: BTreeSet<&str> = i.members.iter().map(|m| m.key.as_str()).collect();
        let outside: Vec<String> = impls
            .iter()
            .filter(|(_, f)| !f.implemented.iter().any(|x| x.name == name))
            .filter(|(_, f)| f.keys.iter().any(|k| keys.contains(k.as_str())))
            .map(|(k, f)| {
                let set: Vec<&str> = f
                    .keys
                    .iter()
                    .map(String::as_str)
                    .filter(|k| keys.contains(k))
                    .collect();
                format!("  {k}   sets {} (DECL013)", set.join(", "))
            })
            .collect();
        if !outside.is_empty() {
            out.push(format!(
                "set an attr of {name} without implementing it ({}):",
                outside.len()
            ));
            out.extend(outside);
        }
        out
    }
}
