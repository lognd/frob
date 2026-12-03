//! Geometry findings read from a solved document: a child that spills out of its parent
//! (LAYOUT001), siblings whose rectangles collide (LAYOUT002) and a root wider than the viewport
//! (RESP001). The crunk-rules LAYOUT rules and
//! the solver corpus test both call these, so there is one definition of "overflows" and "overlaps".

// frob:ticket 01M6Z15WBQCQDYSHC0HSXJJYWH

use std::collections::{BTreeMap, HashMap};

use crate::output::{LayoutSolve, SolvedNode};

/// The tolerance in pixels: touching edges and sub-pixel slivers are neither overflow nor overlap.
pub const EPSILON: f32 = 0.5;

/// The rectangle `(left, top, right, bottom)` of a solved node.
pub fn rect(n: &SolvedNode) -> (f32, f32, f32, f32) {
    (n.x, n.y, n.x + n.width, n.y + n.height)
}

/// A node whose rectangle extends beyond its parent's.
#[derive(Debug, Clone, Copy)]
pub struct ChildOverflow<'a> {
    /// The overflowing child.
    pub node: &'a SolvedNode,
    /// Its parent.
    pub parent: &'a SolvedNode,
}

/// Two siblings whose rectangles intersect with positive area.
#[derive(Debug, Clone, Copy)]
pub struct SiblingOverlap<'a> {
    /// The earlier sibling in document order.
    pub a: &'a SolvedNode,
    /// The later sibling in document order.
    pub b: &'a SolvedNode,
    /// Width of the intersection in pixels.
    pub across: f32,
    /// Height of the intersection in pixels.
    pub down: f32,
}

/// Indices of the nodes by id (the first node wins on a duplicate id), so a parent is one lookup.
fn index_by_id(doc: &LayoutSolve) -> HashMap<&str, usize> {
    let mut by_id = HashMap::with_capacity(doc.nodes.len());
    for (i, n) in doc.nodes.iter().enumerate() {
        by_id.entry(n.id.as_str()).or_insert(i);
    }
    by_id
}

/// Every in-flow node of `doc` that extends more than [`EPSILON`] beyond its parent, in document
/// order. An absolutely positioned or fixed node is out of flow (an overlay, a badge, a tooltip)
/// and is skipped, and so is any child of a parent that clips (`overflow` other than `visible`),
/// where the spill is scrolled or hidden on purpose.
// frob:ticket 01M8MRGYTJ0JHBV77Q08FDAC8Q
pub fn child_overflows(doc: &LayoutSolve) -> Vec<ChildOverflow<'_>> {
    let by_id = index_by_id(doc);
    doc.nodes
        .iter()
        .filter_map(|node| {
            if node.out_of_flow {
                return None;
            }
            let parent_id = node.parent.as_deref()?;
            let parent = &doc.nodes[*by_id.get(parent_id)?];
            if parent.clips {
                return None;
            }
            let (l, t, r, b) = rect(node);
            let (pl, pt, pr, pb) = rect(parent);
            let spills =
                l < pl - EPSILON || t < pt - EPSILON || r > pr + EPSILON || b > pb + EPSILON;
            spills.then_some(ChildOverflow { node, parent })
        })
        .collect()
}

/// Every root of `doc` whose right edge lies more than [`EPSILON`] beyond the viewport width
/// (RESP001), in document order.
pub fn roots_wider_than_viewport(doc: &LayoutSolve) -> Vec<&SolvedNode> {
    doc.nodes
        .iter()
        .filter(|n| n.parent.is_none() && rect(n).2 > doc.viewport_width + EPSILON)
        .collect()
}

// frob:ticket 01M8MRHBRBN718TS73CWDWDRSK
/// Every node of `doc` whose rectangle lies more than [`EPSILON`] outside the viewport (LAYOUT003),
/// in document order. A node inside a clipping ancestor (`overflow` other than `visible`) is
/// skipped: it scrolls or is cut by that ancestor on purpose, and the ancestor itself is judged.
pub fn clipped_by_viewport(doc: &LayoutSolve) -> Vec<&SolvedNode> {
    let by_id = index_by_id(doc);
    doc.nodes
        .iter()
        .filter(|node| {
            let (l, t, r, b) = rect(node);
            let outside = l < -EPSILON
                || t < -EPSILON
                || r > doc.viewport_width + EPSILON
                || b > doc.viewport_height + EPSILON;
            outside && !under_clip(doc, &by_id, node)
        })
        .collect()
}

/// Whether any ancestor of `node` clips its content. The walk is capped so a cyclic hand-written
/// document ends.
fn under_clip(doc: &LayoutSolve, by_id: &HashMap<&str, usize>, node: &SolvedNode) -> bool {
    let mut cur = node.parent.as_deref();
    for _ in 0..doc.nodes.len() {
        let Some(parent) = cur.and_then(|id| by_id.get(id)).map(|i| &doc.nodes[*i]) else {
            return false;
        };
        if parent.clips {
            return true;
        }
        cur = parent.parent.as_deref();
    }
    false
}

/// The region visible through every clipping ancestor of the node at `start` (itself included),
/// or `None` when nothing clips. The walk is capped so a cyclic hand-written document ends.
fn clip_region(
    doc: &LayoutSolve,
    by_id: &HashMap<&str, usize>,
    start: usize,
) -> Option<(f32, f32, f32, f32)> {
    let mut region: Option<(f32, f32, f32, f32)> = None;
    let mut at = Some(start);
    let mut steps = 0usize;
    while let Some(i) = at {
        let n = &doc.nodes[i];
        if n.clips {
            let r = rect(n);
            region = Some(region.map_or(r, |c| {
                (c.0.max(r.0), c.1.max(r.1), c.2.min(r.2), c.3.min(r.3))
            }));
        }
        steps += 1;
        if steps > doc.nodes.len() {
            break;
        }
        at = n.parent.as_deref().and_then(|p| by_id.get(p).copied());
    }
    region
}

/// The most sibling pairs [`sibling_overlaps`] examines before it stops.
pub const MAX_PAIR_CHECKS: usize = 20_000_000;

/// The most overlaps [`sibling_overlaps`] reports before it stops.
pub const MAX_OVERLAPS: usize = 100_000;

/// Every pair of in-flow siblings (same non-root parent) of `doc` that overlap by more than
/// [`EPSILON`] in both directions, in document order. Absolutely positioned and fixed nodes are
/// skipped, and the overlap is measured only where a clipping ancestor leaves it visible.
///
/// Siblings are swept in left-edge order per parent, so a wide flat list is not quadratic. A
/// page of tens of thousands of siblings stacked in one column still pairs up in the sweep, so the
/// sweep stops after [`MAX_PAIR_CHECKS`] pairs or [`MAX_OVERLAPS`] findings; what it has found by
/// then is returned.
// frob:ticket 01M8MRGYTJ0JHBV77Q08FDAC8Q
pub fn sibling_overlaps(doc: &LayoutSolve) -> Vec<SiblingOverlap<'_>> {
    let by_id = index_by_id(doc);
    let mut groups: BTreeMap<&str, Vec<usize>> = BTreeMap::new();
    for (i, n) in doc.nodes.iter().enumerate() {
        if let (Some(p), false) = (n.parent.as_deref(), n.out_of_flow) {
            groups.entry(p).or_default().push(i);
        }
    }
    let mut found: Vec<(usize, usize, f32, f32)> = Vec::new();
    let mut checks = 0_usize;
    'groups: for (parent, mut members) in groups {
        members.sort_by(|&a, &b| rect(&doc.nodes[a]).0.total_cmp(&rect(&doc.nodes[b]).0));
        let clip = by_id.get(parent).and_then(|&p| clip_region(doc, &by_id, p));
        for (k, &ia) in members.iter().enumerate() {
            let (al, at, ar, ab) = rect(&doc.nodes[ia]);
            for &ib in &members[k + 1..] {
                let (bl, bt, br, bb) = rect(&doc.nodes[ib]);
                if bl >= ar - EPSILON {
                    break;
                }
                checks += 1;
                if checks > MAX_PAIR_CHECKS || found.len() >= MAX_OVERLAPS {
                    break 'groups;
                }
                let mut left = al.max(bl);
                let mut top = at.max(bt);
                let mut right = ar.min(br);
                let mut bottom = ab.min(bb);
                if let Some(c) = clip {
                    left = left.max(c.0);
                    top = top.max(c.1);
                    right = right.min(c.2);
                    bottom = bottom.min(c.3);
                }
                let (across, down) = (right - left, bottom - top);
                if across > EPSILON && down > EPSILON {
                    found.push((ia.min(ib), ia.max(ib), across, down));
                }
            }
        }
    }
    found.sort_by_key(|f| (f.0, f.1));
    found
        .into_iter()
        .map(|(a, b, across, down)| SiblingOverlap {
            a: &doc.nodes[a],
            b: &doc.nodes[b],
            across,
            down,
        })
        .collect()
}
