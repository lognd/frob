//! Scene-level styling: per-element styles from the parsed scene, and the taffy tree keyed by data-id.

// frob:ticket 01M5XCWXYNXW0RW8VRDQPY31M6

use std::collections::{BTreeMap, BTreeSet};

use crunk_scene::{SceneDoc, SceneRule};
use taffy::{NodeId, Style, TaffyTree};

use super::error::{FindingKind, StyleError, StyleFinding};
use super::map::{ElementRef, ParentCtx, map_declarations};
use super::tokens::TokenMap;

/// Tags that structure the document but never take part in layout.
const NON_RENDER_TAGS: &[&str] = &[
    "html", "head", "body", "style", "script", "title", "meta", "link",
];

/// One layout-participating element with its mapped style.
#[derive(Debug, Clone)]
pub struct StyledNode {
    /// The element's `data-id`.
    pub data_id: String,
    /// 1-based line of its start tag.
    pub line: u32,
    /// Index (into [`StyledScene::nodes`]) of the nearest layout ancestor.
    pub parent: Option<usize>,
    /// The mapped taffy style.
    pub style: Style,
    /// Removed from layout by `display:none` on itself or an ancestor; the id is still reported.
    pub hidden: bool,
    /// The element has direct text (a later text ticket attaches a measure hook).
    pub has_text: bool,
    /// CSS `order`: siblings are laid out by ascending order, ties in document order.
    pub order: i32,
}

/// Every layout node of a scene, in document order (parents before children), plus findings.
#[derive(Debug, Clone, Default)]
pub struct StyledScene {
    /// The nodes.
    pub nodes: Vec<StyledNode>,
    /// Non-fatal findings from every element.
    pub findings: Vec<StyleFinding>,
}

/// Map every element of `doc` to a taffy style, resolving tokens.
///
/// Supported `<style>` rules (see [`SceneDoc::rules`]) apply to the elements they match in source
/// order, then inline `style` attributes override them. Each `<style>` holding anything not
/// applied (an unsupported selector, `@media` or another at-rule) adds a
/// [`FindingKind::StylesheetNotApplied`] finding (the solver refuses on it).
///
/// # Errors
/// Every [`StyleError`] found (one per offending element or declaration), not just the first.
// frob:ticket 01M92QZE929YDA1FRMXQ6W5ZKW
// frob:ticket 01M97379Y0P1RXB55168ZT0R4Z
// frob:ticket 01M9BV34W5QX29CN38PFP3JPKA
pub fn style_scene(
    doc: &SceneDoc,
    tokens: &TokenMap,
    viewport: ParentCtx,
) -> Result<StyledScene, Vec<StyleError>> {
    let mut out = StyledScene::default();
    let mut errors = Vec::new();
    let mut ctxs: Vec<ParentCtx> = Vec::new();
    let mut anchor: Vec<Option<usize>> = Vec::with_capacity(doc.elements.len());
    let mut seen: BTreeMap<String, u32> = BTreeMap::new();
    let table = element_decls_all(doc);
    let unapplied = unapplied_offsets(doc, &applied_decls(doc));
    let mut element_offsets: Vec<usize> = doc.elements.iter().map(|e| e.offset).collect();
    element_offsets.sort_unstable();
    for (i, el) in doc.elements.iter().enumerate() {
        let up = el.parent.filter(|p| *p < i).and_then(|p| anchor[p]);
        let line = el.line;
        if el.tag == "style" && stylesheet_has_unapplied(doc, i, &unapplied, &element_offsets) {
            tracing::info!(line, "`<style>` rules found; the solver cannot apply them");
            out.findings.push(StyleFinding {
                kind: FindingKind::StylesheetNotApplied,
                element: String::new(),
                line,
                property: String::new(),
                message: "`<style>` rules and `@media` blocks are not applied by the solver; \
                          move the declarations to inline `style` attributes"
                    .to_owned(),
            });
        }
        let Some(id) = el
            .data_id
            .as_deref()
            .filter(|_| !NON_RENDER_TAGS.contains(&el.tag.as_str()))
        else {
            if !NON_RENDER_TAGS.contains(&el.tag.as_str()) {
                out.findings.push(StyleFinding {
                    kind: FindingKind::MissingDataId,
                    element: el.tag.clone(),
                    line,
                    property: String::new(),
                    message: format!("`<{}>` has no data-id and is left out of layout", el.tag),
                });
            }
            anchor.push(up);
            continue;
        };
        if let Some(first) = seen.insert(id.to_owned(), line) {
            errors.push(StyleError::DuplicateDataId {
                element: id.to_owned(),
                line,
                first_line: first,
            });
            anchor.push(up);
            continue;
        }
        let parent_ctx = up.map_or(viewport, |p| ctxs[p]);
        match map_declarations(
            ElementRef { data_id: id, line },
            &table[i],
            tokens,
            parent_ctx,
        ) {
            Ok(m) => {
                let parent_hidden = up.is_some_and(|p| out.nodes[p].hidden);
                out.findings.extend(m.findings);
                let idx = out.nodes.len();
                out.nodes.push(StyledNode {
                    data_id: id.to_owned(),
                    line,
                    parent: up,
                    style: m.style,
                    hidden: m.hidden || parent_hidden,
                    has_text: el.text.iter().any(|t| !t.trim().is_empty()),
                    order: m.order,
                });
                ctxs.push(m.child_ctx);
                anchor.push(Some(idx));
            }
            Err(e) => {
                tracing::debug!(element = id, error = %e, "element style failed");
                errors.push(e);
                anchor.push(up);
            }
        }
    }
    if errors.is_empty() {
        tracing::debug!(
            nodes = out.nodes.len(),
            findings = out.findings.len(),
            "scene styled"
        );
        Ok(out)
    } else {
        Err(errors)
    }
}

/// Split an inline `style` attribute into `(property, value)` pairs, skipping custom properties.
fn inline_decls(attr: Option<&str>) -> Vec<(String, String)> {
    let Some(attr) = attr else { return Vec::new() };
    let mut parts = Vec::new();
    let (mut depth, mut start) = (0usize, 0usize);
    for (i, c) in attr.char_indices() {
        match c {
            '(' => depth += 1,
            ')' => depth = depth.saturating_sub(1),
            ';' if depth == 0 => {
                parts.push(&attr[start..i]);
                start = i + 1;
            }
            _ => {}
        }
    }
    parts.push(&attr[start..]);
    parts
        .into_iter()
        .filter_map(|p| p.split_once(':'))
        .map(|(k, v)| (k.trim().to_owned(), v.trim().to_owned()))
        .filter(|(k, _)| !k.is_empty() && !k.starts_with("--"))
        .collect()
}

/// The taffy tree for a styled scene, keyed by data-id.
#[derive(Debug)]
pub struct LayoutTree {
    /// The tree; leaves have no measure hook yet.
    pub tree: TaffyTree<()>,
    /// Layout nodes by data-id (hidden elements are absent).
    pub ids: BTreeMap<String, NodeId>,
    /// Root nodes (no layout ancestor), in document order.
    pub roots: Vec<NodeId>,
    /// data-ids removed from layout by `display:none`, in document order.
    pub hidden: Vec<String>,
}

/// Build the taffy tree from the non-hidden nodes of `scene`.
///
/// # Errors
/// [`StyleError::Engine`] when taffy rejects the tree (an internal inconsistency).
pub fn build_taffy(scene: &StyledScene) -> Result<LayoutTree, StyleError> {
    let engine = |e: taffy::TaffyError| StyleError::Engine(e.to_string());
    let mut tree: TaffyTree<()> = TaffyTree::new();
    let mut ids = BTreeMap::new();
    let mut by_index: BTreeMap<usize, NodeId> = BTreeMap::new();
    let (mut roots, mut hidden) = (Vec::new(), Vec::new());
    let mut kids: BTreeMap<usize, Vec<(i32, NodeId)>> = BTreeMap::new();
    for (i, n) in scene.nodes.iter().enumerate() {
        if n.hidden {
            hidden.push(n.data_id.clone());
            continue;
        }
        let id = tree.new_leaf(n.style.clone()).map_err(engine)?;
        match n.parent.filter(|p| by_index.contains_key(p)) {
            Some(parent) => kids.entry(parent).or_default().push((n.order, id)),
            None => roots.push(id),
        }
        by_index.insert(i, id);
        ids.insert(n.data_id.clone(), id);
    }
    for (parent, mut children) in kids {
        children.sort_by_key(|(order, _)| *order);
        for (_, child) in children {
            tree.add_child(by_index[&parent], child).map_err(engine)?;
        }
    }
    tracing::debug!(
        laid_out = ids.len(),
        hidden = hidden.len(),
        "taffy tree built"
    );
    Ok(LayoutTree {
        tree,
        ids,
        roots,
        hidden,
    })
}

/// The `(property, value)` pairs that style each element of `doc` (indexed like
/// [`SceneDoc::elements`]): matching supported rules in source order, then the inline `style`
/// attribute (so inline wins). Built in one pass over the rules, so the cost is the size of the
/// matches, not rules times elements times declarations.
// frob:ticket 01M8MRHBRBN718TS73CWDWDRSK
pub fn element_decls_all(doc: &SceneDoc) -> Vec<Vec<(String, String)>> {
    let by_rule = rule_decls(doc);
    let mut out: Vec<Vec<(String, String)>> = vec![Vec::new(); doc.elements.len()];
    for rule in applied_rules(doc) {
        let Some(decls) = by_rule.get(&rule.offset) else {
            continue;
        };
        let owned: Vec<(String, String)> = decls
            .iter()
            .map(|&d| {
                (
                    doc.declarations[d].property.clone(),
                    doc.declarations[d].value.clone(),
                )
            })
            .collect();
        for &el in &rule.matches {
            if let Some(slot) = out.get_mut(el) {
                slot.extend(owned.iter().cloned());
            }
        }
    }
    for (slot, el) in out.iter_mut().zip(&doc.elements) {
        let inline = el
            .attributes
            .iter()
            .find(|(k, _)| k == "style")
            .map(|(_, v)| v.as_str());
        slot.extend(inline_decls(inline));
    }
    out
}

/// The rules the solver applies: supported selector, not inside an at-rule.
fn applied_rules(doc: &SceneDoc) -> impl Iterator<Item = &SceneRule> {
    doc.rules
        .iter()
        .filter(|r| r.supported && r.at_rule.is_none())
}

/// Indices into `doc.declarations` of the plain declarations each rule owns, keyed by the rule's
/// byte offset: those from the rule's start up to the next rule, at-rule or element start.
fn rule_decls(doc: &SceneDoc) -> BTreeMap<usize, Vec<usize>> {
    let mut cuts: Vec<usize> = doc
        .rules
        .iter()
        .map(|r| r.offset)
        .chain(doc.at_rule_sites.iter().map(|a| a.offset))
        .chain(doc.elements.iter().map(|e| e.offset))
        .collect();
    cuts.sort_unstable();
    let mut out: BTreeMap<usize, Vec<usize>> = BTreeMap::new();
    for (i, d) in doc.declarations.iter().enumerate() {
        if d.at_rule.is_some() {
            continue;
        }
        let below = cuts.partition_point(|c| *c <= d.offset);
        if let Some(cut) = below.checked_sub(1).map(|k| cuts[k]) {
            out.entry(cut).or_default().push(i);
        }
    }
    out
}

/// Sorted byte offsets of everything the solver does not apply: at-rules, and declarations outside
/// every applied rule.
// frob:ticket 01M92QZE929YDA1FRMXQ6W5ZKW
fn unapplied_offsets(doc: &SceneDoc, applied: &BTreeSet<usize>) -> Vec<usize> {
    let mut out: Vec<usize> = doc.at_rule_sites.iter().map(|a| a.offset).collect();
    out.extend(
        doc.declarations
            .iter()
            .enumerate()
            .filter(|(i, _)| !applied.contains(i))
            .map(|(_, d)| d.offset),
    );
    out.sort_unstable();
    out
}

/// Whether the `<style>` element at `idx` holds anything the solver does not apply: an at-rule, or
/// a declaration outside every applied rule (an unsupported selector's body, a bare declaration).
/// `unapplied` and `element_offsets` are sorted, so each element costs two binary searches.
// frob:ticket 01M92QZE929YDA1FRMXQ6W5ZKW
fn stylesheet_has_unapplied(
    doc: &SceneDoc,
    idx: usize,
    unapplied: &[usize],
    element_offsets: &[usize],
) -> bool {
    let start = doc.elements[idx].offset;
    let end = element_offsets
        .get(element_offsets.partition_point(|o| *o <= start))
        .copied()
        .unwrap_or(usize::MAX);
    unapplied
        .get(unapplied.partition_point(|o| *o <= start))
        .is_some_and(|o| *o < end)
}

/// Every declaration index some applied rule owns.
fn applied_decls(doc: &SceneDoc) -> BTreeSet<usize> {
    let by_rule = rule_decls(doc);
    applied_rules(doc)
        .filter_map(|r| by_rule.get(&r.offset))
        .flatten()
        .copied()
        .collect()
}
