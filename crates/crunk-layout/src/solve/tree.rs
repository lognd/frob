//! The taffy tree of a solve, with text leaves carrying a measure context.

// frob:ticket 01M5XCWYB9M2YSJ5EGABMREX1B
// frob:ticket 01M8MM9TAQQCX1EM7S704TF8NH

use std::collections::BTreeMap;

use taffy::{NodeId, Style, TaffyTree};

use super::SolveError;
use super::prepare::{Prepared, TextCtx};

/// One output node, in preorder.
#[derive(Debug)]
pub(crate) struct Entry {
    pub id: NodeId,
    pub name: String,
    /// Index of the parent entry.
    pub parent: Option<usize>,
    pub text: Option<TextCtx>,
    pub tokens: BTreeMap<String, String>,
    pub unknown_tag: Option<String>,
    /// `position: absolute` or `fixed`.
    pub out_of_flow: bool,
    /// `overflow` other than `visible` on either axis.
    pub clips: bool,
}

/// The tree plus its output entries.
pub(crate) struct Built {
    pub tree: TaffyTree<TextCtx>,
    pub entries: Vec<Entry>,
}

fn engine(e: &taffy::TaffyError) -> SolveError {
    SolveError::Engine(e.to_string())
}

/// Per prepared node, whether a non-hidden node names it as parent: one pass, not a scan of
/// every node per node.
// frob:ticket 01MA0G56B6WESXD6NHGY64FP7G
fn parent_flags(prep: &[Prepared]) -> Vec<bool> {
    let mut parents = vec![false; prep.len()];
    for q in prep.iter().filter(|p| !p.hidden).filter_map(|p| p.parent) {
        if let Some(flag) = parents.get_mut(q) {
            *flag = true;
        }
    }
    parents
}

/// Whether node `i` has a non-hidden child, from [`parent_flags`].
// frob:ticket 01MA0G56B6WESXD6NHGY64FP7G
fn has_children(parents: &[bool], i: usize) -> bool {
    parents.get(i).copied().unwrap_or(false)
}

/// Build the tree from non-hidden nodes; a text element with children gets a synthetic text child.
// frob:ticket 01MA0G56B6WESXD6NHGY64FP7G
pub(crate) fn build(prep: &[Prepared]) -> Result<Built, SolveError> {
    let parents = parent_flags(prep);
    let mut tree: TaffyTree<TextCtx> = TaffyTree::new();
    tree.disable_rounding();
    let mut entries: Vec<Entry> = Vec::new();
    let mut slot: BTreeMap<usize, usize> = BTreeMap::new();
    for (i, p) in prep.iter().enumerate().filter(|(_, p)| !p.hidden) {
        let parent = p.parent.and_then(|q| slot.get(&q).copied());
        let leaf_ctx = p.text.clone().filter(|_| !has_children(&parents, i));
        let leaf_text = leaf_ctx.clone().filter(|t| t.control.is_none());
        let id = match &leaf_ctx {
            Some(t) => tree.new_leaf_with_context(p.style.clone(), t.clone()),
            None => tree.new_leaf(p.style.clone()),
        }
        .map_err(|e| engine(&e))?;
        if let Some(pe) = parent {
            tree.add_child(entries[pe].id, id).map_err(|e| engine(&e))?;
        }
        slot.insert(i, entries.len());
        entries.push(entry_of(p, id, parent, leaf_text));
        if let Some(t) = p
            .text
            .clone()
            .filter(|t| has_children(&parents, i) && t.control.is_none())
        {
            add_synthetic(&mut tree, &mut entries, t)?;
        }
    }
    tracing::debug!(entries = entries.len(), "solve tree built");
    Ok(Built { tree, entries })
}

fn entry_of(p: &Prepared, id: NodeId, parent: Option<usize>, text: Option<TextCtx>) -> Entry {
    Entry {
        id,
        name: p.data_id.clone(),
        parent,
        text,
        tokens: p.tokens.clone(),
        unknown_tag: p.unknown_tag.clone(),
        out_of_flow: p.out_of_flow,
        clips: p.clips,
    }
}

/// Adds `<owner>::text` as the first child of the last entry.
fn add_synthetic(
    tree: &mut TaffyTree<TextCtx>,
    entries: &mut Vec<Entry>,
    ctx: TextCtx,
) -> Result<(), SolveError> {
    let owner = entries.len() - 1;
    let id = tree
        .new_leaf_with_context(Style::default(), ctx.clone())
        .map_err(|e| engine(&e))?;
    tree.add_child(entries[owner].id, id)
        .map_err(|e| engine(&e))?;
    entries.push(Entry {
        id,
        name: format!("{}::text", entries[owner].name),
        parent: Some(owner),
        text: Some(ctx),
        tokens: BTreeMap::new(),
        unknown_tag: None,
        out_of_flow: false,
        clips: false,
    });
    Ok(())
}
