//! The canonical top-down order of declarations (docs/design/grimble/fmt-canonical.md).

// frob:ticket 01MA2F1V97T4VZ1C1FVV57PKD3

use std::collections::BTreeMap;

use crate::ast::{ClauseKind, Entity, EntityKind, Header, Item, LinkKind};
use crate::plan::PlanItem;
use crate::text::{canonical_level, exception_text};

/// Section numbers along the V: needs, specs, use cases, design, grants, verification, holes.
mod sec {
    pub const INCLUDE: u8 = 0;
    pub const PACK: u8 = 1;
    pub const UNIT: u8 = 3;
    pub const DECLARE: u8 = 4;
    pub const INTERFACE: u8 = 5;
    pub const FN: u8 = 6;
    pub const FAIL: u8 = 7;
    pub const NEED: u8 = 10;
    pub const REQ_SPEC: u8 = 11;
    pub const SYS_SPEC: u8 = 12;
    pub const SYSTEM: u8 = 20;
    pub const ACTOR: u8 = 21;
    pub const GOAL: u8 = 22;
    pub const SCENARIO: u8 = 23;
    pub const STEP: u8 = 24;
    pub const PAGE: u8 = 25;
    pub const NEVER: u8 = 26;
    pub const DECISION: u8 = 30;
    pub const SYS_DESIGN: u8 = 31;
    pub const COMP_DESIGN: u8 = 32;
    pub const NODE: u8 = 33;
    pub const FLOW: u8 = 34;
    pub const CONTRACT: u8 = 35;
    pub const CLAIM: u8 = 36;
    pub const BOUNDARY: u8 = 37;
    pub const TEMPLATE: u8 = 38;
    pub const POLICY: u8 = 40;
    pub const DOUBLE: u8 = 39;
    pub const EXCEPTION: u8 = 41;
    pub const LINK: u8 = 48;
    pub const CEILING: u8 = 42;
    pub const IMPL: u8 = 50;
    pub const UNIT_TEST: u8 = 51;
    pub const SUB_TEST: u8 = 52;
    pub const SYS_TEST: u8 = 53;
    pub const PLAN_TEST: u8 = 54;
    pub const ACCEPT_TEST: u8 = 55;
    pub const OTHER_LEVEL: u8 = 56;
    pub const HOLE: u8 = 90;
}

/// A total sort key: section, derived tree position, alpha (kinds without depth), then source order.
#[derive(Clone, PartialEq, Eq, PartialOrd, Ord, Debug)]
pub(super) struct Key {
    section: u8,
    tree: Vec<usize>,
    alpha: String,
    ext: bool,
    tie: String,
    idx: usize,
}

/// What an item is ordered by inside its section.
enum Shape {
    /// No natural depth: name, then a tie text.
    Alpha(String, String),
    /// A dotted or derived path whose prefixes are parents.
    Path(Vec<String>),
    /// A flow: positioned after its source node.
    Flow(String, String),
    /// A scenario: positioned after the first goal it realizes.
    Scenario(Option<String>, String),
    /// An impl: positioned after its step.
    Impl(String, String),
}

/// The order keys of `items` (one per item, in the slice's order).
// frob:ticket 01MA2F1V97T4VZ1C1FVV57PKD3
pub(super) fn keys(items: &[&Item]) -> Vec<Key> {
    let arts = artifact_chains(items);
    let placed: Vec<(u8, Shape, bool)> = items
        .iter()
        .enumerate()
        .map(|(n, i)| place(i, arts.get(&n)))
        .collect();
    let trees = path_trees(&placed);
    let node_pos = positions(&placed, &trees, sec::NODE);
    let goal_pos = positions(&placed, &trees, sec::GOAL);
    let step_pos = positions(&placed, &trees, sec::STEP);
    placed
        .into_iter()
        .enumerate()
        .map(|(idx, (section, shape, ext))| {
            let (tree, alpha, tie) = match shape {
                Shape::Alpha(a, t) => (Vec::new(), a, t),
                Shape::Path(_) => (
                    trees.get(&idx).cloned().unwrap_or_default(),
                    String::new(),
                    String::new(),
                ),
                Shape::Flow(from, name) => (vec![lookup(&node_pos, &from)], name, String::new()),
                Shape::Scenario(goal, name) => (
                    vec![goal.map_or(usize::MAX, |g| lookup(&goal_pos, &g))],
                    name,
                    String::new(),
                ),
                Shape::Impl(step, target) => {
                    (vec![lookup(&step_pos, &step)], target, String::new())
                }
            };
            Key {
                section,
                tree,
                alpha,
                ext,
                tie,
                idx,
            }
        })
        .collect()
}

fn lookup(pos: &BTreeMap<String, usize>, name: &str) -> usize {
    pos.get(name).copied().unwrap_or(usize::MAX)
}

/// Position of each path-ordered item of `section` among its section, by written path.
fn positions(
    placed: &[(u8, Shape, bool)],
    trees: &BTreeMap<usize, Vec<usize>>,
    section: u8,
) -> BTreeMap<String, usize> {
    let mut rows: Vec<(&Vec<usize>, usize, String)> = placed
        .iter()
        .enumerate()
        .filter(|(_, (s, _, _))| *s == section)
        .filter_map(|(i, (_, shape, _))| match (shape, trees.get(&i)) {
            (Shape::Path(p), Some(t)) => Some((t, i, p.join("."))),
            _ => None,
        })
        .collect();
    rows.sort();
    let mut out = BTreeMap::new();
    for (n, (_, _, name)) in rows.into_iter().enumerate() {
        out.entry(name).or_insert(n);
    }
    out
}

// frob:ticket 01MB716PMHJH28XXGH4MS1X3NA
/// The first slot that mentions each (section, path prefix).
fn first_slots(placed: &[(u8, Shape, bool)]) -> BTreeMap<(u8, Vec<&str>), usize> {
    let mut first: BTreeMap<(u8, Vec<&str>), usize> = BTreeMap::new();
    for (slot, (s, shape, _)) in placed.iter().enumerate() {
        if let Shape::Path(p) = shape {
            for k in 1..=p.len() {
                let pre: Vec<&str> = p[..k].iter().map(String::as_str).collect();
                first.entry((*s, pre)).or_insert(slot);
            }
        }
    }
    first
}

// frob:ticket 01MB716PMHJH28XXGH4MS1X3NA
/// Tree keys: each path prefix is keyed by the first slot that mentions it, so a parent sorts
/// before its children and subtrees sit together in order of first appearance.
fn path_trees(placed: &[(u8, Shape, bool)]) -> BTreeMap<usize, Vec<usize>> {
    let first = first_slots(placed);
    let mut out = BTreeMap::new();
    for (slot, (s, shape, _)) in placed.iter().enumerate() {
        if let Shape::Path(p) = shape {
            let key = (1..=p.len())
                .map(|k| {
                    let pre: Vec<&str> = p[..k].iter().map(String::as_str).collect();
                    first[&(*s, pre)]
                })
                .collect();
            out.insert(slot, key);
        }
    }
    out
}

// frob:ticket 01MB716PMHJH28XXGH4MS1X3NA
/// Each artifact's written name with its slot and canonical level.
fn artifacts_by_name(items: &[&Item]) -> BTreeMap<String, (usize, String)> {
    let mut by_name: BTreeMap<String, (usize, String)> = BTreeMap::new();
    for (n, i) in items.iter().enumerate() {
        if let Item::Entity(e) = i
            && !e.extension
            && let Header::Artifact { level } = &e.header
        {
            by_name.insert(
                e.target.written(),
                (n, canonical_level(&level.text).to_owned()),
            );
        }
    }
    by_name
}

// frob:ticket 01MB716PMHJH28XXGH4MS1X3NA
/// For each same-level artifact slot, the chain of names from its root through same-level
/// `satisfies` (a same-kind `satisfies` reads as nesting, vmodel-v2.md 2.2).
fn artifact_chains(items: &[&Item]) -> BTreeMap<usize, Vec<String>> {
    let by_name = artifacts_by_name(items);
    let parent_of = |e: &Entity, level: &str| -> Option<String> {
        e.clauses.iter().find_map(|c| match &c.kind {
            ClauseKind::Link(l) if l.kind == LinkKind::Satisfies => {
                let t = l.target.written();
                by_name.get(&t).filter(|(_, lv)| lv == level).map(|_| t)
            }
            _ => None,
        })
    };
    let parents: BTreeMap<String, String> = items
        .iter()
        .filter_map(|i| match i {
            Item::Entity(e) if !e.extension => match &e.header {
                Header::Artifact { level } => {
                    parent_of(e, canonical_level(&level.text)).map(|p| (e.target.written(), p))
                }
                _ => None,
            },
            _ => None,
        })
        .collect();
    let mut out = BTreeMap::new();
    for (n, i) in items.iter().enumerate() {
        if let Item::Entity(e) = i
            && matches!(e.header, Header::Artifact { .. })
        {
            let mut chain = vec![e.target.written()];
            while let Some(p) = parents.get(&chain[0]) {
                if chain.contains(p) {
                    break;
                }
                chain.insert(0, p.clone());
            }
            out.insert(n, chain);
        }
    }
    out
}

/// Section, shape and extension flag of one item.
// frob:ticket 01MAN76VDAR02EM75NCR67PVHD
// frob:ticket 01MBAK7H2PZJG9H7VS5H9TF1R7
fn place(item: &Item, chain: Option<&Vec<String>>) -> (u8, Shape, bool) {
    let alpha = |a: String, t: String| Shape::Alpha(a, t);
    match item {
        Item::Include(inc) => (
            sec::INCLUDE,
            alpha(
                inc.path.value.clone(),
                inc.mount
                    .as_ref()
                    .map(crate::ast::RefPath::written)
                    .unwrap_or_default(),
            ),
            false,
        ),
        Item::Interface(i) => (sec::INTERFACE, alpha(i.name.text.clone(), i.head()), false),
        Item::Declare(d) => (sec::DECLARE, alpha(d.key.text.clone(), d.written()), false),
        Item::Fail(f) => (sec::FAIL, alpha(f.message_written(), f.written()), false),
        Item::Fn(f) => (sec::FN, alpha(f.name.text.clone(), f.written()), false),
        Item::Unit(u) => (sec::UNIT, alpha(u.name.text.clone(), u.written()), false),
        Item::Entity(e) => entity_place(e, chain),
        Item::Exception(t) => (
            sec::EXCEPTION,
            alpha(t.exception.rule.text.clone(), exception_text(&t.exception)),
            false,
        ),
        Item::Ceiling(c) => (
            sec::CEILING,
            alpha(c.level.text.clone(), super::ceiling_text(c)),
            false,
        ),
        Item::Plan(p) => plan_place(p),
        Item::Hole { .. } => (sec::HOLE, alpha(String::new(), String::new()), false),
    }
}

fn entity_place(e: &Entity, chain: Option<&Vec<String>>) -> (u8, Shape, bool) {
    let name = e.target.written();
    let path = || Shape::Path(e.target.segments.clone());
    let plain = || Shape::Alpha(name.clone(), String::new());
    let (s, shape) = match (&e.header, e.kind) {
        (Header::Artifact { level }, _) => {
            let s = match canonical_level(&level.text) {
                "requirements" => sec::NEED,
                "requirement_spec" => sec::REQ_SPEC,
                "system_spec" => sec::SYS_SPEC,
                "system_design" => sec::SYS_DESIGN,
                "component_design" => sec::COMP_DESIGN,
                "component_unit_test" => sec::UNIT_TEST,
                "subsystem_integration_test_plan" => sec::SUB_TEST,
                "system_integration_test_plan" => sec::SYS_TEST,
                "customer_test_plan" => sec::PLAN_TEST,
                "customer_test" => sec::ACCEPT_TEST,
                _ => sec::OTHER_LEVEL,
            };
            (
                s,
                Shape::Path(chain.cloned().unwrap_or_else(|| vec![name.clone()])),
            )
        }
        (Header::Decision, _) => (sec::DECISION, plain()),
        (_, EntityKind::Pack) => (sec::PACK, plain()),
        (_, EntityKind::Node) => (sec::NODE, path()),
        (Header::Flow { from, .. }, _) => (sec::FLOW, Shape::Flow(from.written(), name.clone())),
        (_, EntityKind::Flow) => (sec::FLOW, plain()),
        (_, EntityKind::Contract) => (sec::CONTRACT, plain()),
        (_, EntityKind::Claim) => (sec::CLAIM, plain()),
        (_, EntityKind::Boundary) => (sec::BOUNDARY, plain()),
        (_, EntityKind::Template) => (sec::TEMPLATE, plain()),
        (_, EntityKind::Policy) => (sec::POLICY, plain()),
        (_, EntityKind::Double) => (sec::DOUBLE, plain()),
        (_, EntityKind::Link) => (sec::LINK, plain()),
        (_, EntityKind::Vmodel) => (sec::OTHER_LEVEL, plain()),
    };
    (s, shape, e.extension)
}

fn plan_place(p: &PlanItem) -> (u8, Shape, bool) {
    match p {
        PlanItem::System(x) => (
            sec::SYSTEM,
            Shape::Alpha(x.name.text.clone(), String::new()),
            false,
        ),
        PlanItem::Actor(x) => (
            sec::ACTOR,
            Shape::Alpha(x.name.text.clone(), String::new()),
            false,
        ),
        PlanItem::Page(x) => (
            sec::PAGE,
            Shape::Alpha(x.name.text.clone(), String::new()),
            false,
        ),
        PlanItem::Goal(x) => (sec::GOAL, Shape::Path(x.path.segments.clone()), false),
        PlanItem::Step(x) => (sec::STEP, Shape::Path(x.target.segments.clone()), false),
        PlanItem::Scenario(x) => (
            sec::SCENARIO,
            Shape::Scenario(
                x.realizes.first().map(crate::ast::RefPath::dotted),
                x.name.text.clone(),
            ),
            false,
        ),
        PlanItem::NeverUses(x) => (
            sec::NEVER,
            Shape::Alpha(
                x.actor.dotted(),
                x.steps
                    .first()
                    .map(crate::ast::RefPath::dotted)
                    .unwrap_or_default(),
            ),
            false,
        ),
        PlanItem::Impl(x) => (
            sec::IMPL,
            Shape::Impl(
                x.step.dotted(),
                match &x.target {
                    crate::plan::ImplTarget::Scenario(r) => r.written(),
                    crate::plan::ImplTarget::Any(_) => "*".to_owned(),
                },
            ),
            false,
        ),
    }
}
