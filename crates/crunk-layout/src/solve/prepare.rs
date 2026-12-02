//! Per-node inputs of the solve: taffy style, inherited text, token bindings.

// frob:ticket 01M5XCWYB9M2YSJ5EGABMREX1B
// frob:ticket 01M8MM9TAQQCX1EM7S704TF8NH

use std::collections::BTreeMap;

use crunk_scene::{ElementKind, SceneDoc, SceneElement};

use super::SolveError;
use super::textstyle::{root_text_style, text_style_for};
use super::tokens::token_bindings;
use crate::style::{ElementRef, StyledNode, StyledScene, TokenMap, element_decls_all};
use crate::text::TextStyle;

/// The text a leaf measures and the style it measures under.
#[derive(Debug, Clone)]
pub(crate) struct TextCtx {
    /// The text content (runs joined by a space).
    pub text: String,
    /// The inherited text style.
    pub style: TextStyle,
    /// The browser-default content size of a form control (width, height), when the node is one;
    /// `text` is then empty and the node solves as a box.
    pub control: Option<(f32, f32)>,
}

/// Everything the tree builder needs about one layout node.
#[derive(Debug)]
pub(crate) struct Prepared {
    pub data_id: String,
    /// Index (into the prepared list) of the nearest layout ancestor.
    pub parent: Option<usize>,
    pub style: taffy::Style,
    pub hidden: bool,
    pub text: Option<TextCtx>,
    pub tokens: BTreeMap<String, String>,
    /// The tag when it is unknown or a component the solver cannot lay out.
    pub unknown_tag: Option<String>,
    /// `position: absolute` or `fixed`.
    pub out_of_flow: bool,
    /// `overflow` other than `visible` on either axis.
    pub clips: bool,
}

/// Prepare every styled node, inheriting text styles down the tree.
pub(crate) fn prepare(
    doc: &SceneDoc,
    styled: &StyledScene,
    tokens: &TokenMap,
) -> Result<Vec<Prepared>, SolveError> {
    let by_id: BTreeMap<&str, usize> = doc
        .elements
        .iter()
        .enumerate()
        .filter_map(|(i, e)| e.data_id.as_deref().map(|id| (id, i)))
        .collect();
    let table = element_decls_all(doc);
    let mut text_styles: Vec<TextStyle> = Vec::with_capacity(styled.nodes.len());
    let mut out = Vec::with_capacity(styled.nodes.len());
    for node in &styled.nodes {
        let idx = by_id[node.data_id.as_str()];
        let parent_style = node
            .parent
            .map_or_else(root_text_style, |p| text_styles[p].clone());
        let p = prepare_one(&doc.elements[idx], &table[idx], node, tokens, &parent_style)?;
        text_styles.push(p.1);
        out.push(p.0);
    }
    tracing::debug!(nodes = out.len(), "solve inputs prepared");
    Ok(out)
}

fn prepare_one(
    el: &SceneElement,
    decls: &[(String, String)],
    node: &StyledNode,
    tokens: &TokenMap,
    parent_style: &TextStyle,
) -> Result<(Prepared, TextStyle), SolveError> {
    let eref = ElementRef {
        data_id: &node.data_id,
        line: node.line,
    };
    let style = text_style_for(eref, decls, tokens, parent_style)?;
    let unknown = el.kind != ElementKind::Html;
    let control = (!unknown).then(|| control_size(el, &style)).flatten();
    let text = control
        .map(|_| String::new())
        .or_else(|| own_text(el).filter(|_| !unknown))
        .map(|text| TextCtx {
            text,
            style: style.clone(),
            control,
        });
    let prepared = Prepared {
        data_id: node.data_id.clone(),
        parent: node.parent,
        style: node.style.clone(),
        hidden: node.hidden,
        text,
        tokens: token_bindings(decls),
        unknown_tag: unknown.then(|| el.tag.clone()),
        out_of_flow: node.style.position == taffy::Position::Absolute || is_fixed(decls),
        clips: clips(decls),
    };
    Ok((prepared, style))
}

/// The last declared value of `property` in `decls`, trimmed and lowercased.
fn last_value(decls: &[(String, String)], property: &str) -> Option<String> {
    decls
        .iter()
        .rev()
        .find(|(p, _)| p.trim().eq_ignore_ascii_case(property))
        .map(|(_, v)| v.trim().to_ascii_lowercase())
}

/// Whether `position: fixed` is declared (the style mapper solves it as absolute).
fn is_fixed(decls: &[(String, String)]) -> bool {
    last_value(decls, "position").is_some_and(|v| v == "fixed")
}

/// Whether an `overflow` shorthand or longhand names anything other than `visible`.
fn clips(decls: &[(String, String)]) -> bool {
    ["overflow", "overflow-x", "overflow-y"]
        .iter()
        .any(|p| last_value(decls, p).is_some_and(|v| v.split_whitespace().any(|w| w != "visible")))
}

/// The element's direct text runs joined by a space, when non-empty.
fn own_text(el: &SceneElement) -> Option<String> {
    let text = el.text.join(" ");
    (!text.trim().is_empty()).then_some(text)
}

/// Em width of a text-like control's content box: Chrome's default `size=20` input is about
/// 153px wide at its 13.33px default font (11.5em), so a control with no `width` is that wide.
const CONTROL_WIDTH_EM: f32 = 11.5;
/// Side of a checkbox or radio, px (the browser default).
const CHECK_SIDE_PX: f32 = 13.0;
/// Content size of a range input, px (the browser default).
const RANGE_SIZE_PX: (f32, f32) = (129.0, 16.0);

/// The browser-default content size (width, height) of a form control with an `auto` size: a
/// text-like `<input>`, `<select>` or `<textarea>` is [`CONTROL_WIDTH_EM`] wide and one text line
/// tall (a textarea two lines); checkboxes, radios and ranges have fixed sizes; `type=hidden` has
/// none. Explicit `width`/`height` still win because taffy ignores the measure for known sizes.
fn control_size(el: &SceneElement, style: &TextStyle) -> Option<(f32, f32)> {
    let line = style.size_px * style.line_height;
    let ty = el
        .attributes
        .iter()
        .find(|(n, _)| n == "type")
        .map(|(_, v)| v.trim().to_ascii_lowercase());
    match el.tag.to_ascii_lowercase().as_str() {
        "input" => match ty.as_deref() {
            Some("hidden") => None,
            Some("checkbox" | "radio") => Some((CHECK_SIDE_PX, CHECK_SIDE_PX)),
            Some("range") => Some(RANGE_SIZE_PX),
            _ => Some((style.size_px * CONTROL_WIDTH_EM, line)),
        },
        "select" => Some((style.size_px * CONTROL_WIDTH_EM, line)),
        "textarea" => Some((style.size_px * CONTROL_WIDTH_EM, line * 2.0)),
        _ => None,
    }
}
