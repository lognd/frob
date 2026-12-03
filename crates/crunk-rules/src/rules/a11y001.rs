//! A11Y001: an interactive element in a scene document has no accessible name (no text, `aria-label`, `aria-labelledby`, `title`, image `alt`, button `value` or `<label for>`). Off when the project has no scene documents.

// frob:ticket 01M8MRHBRBN718TS73CWDWDRSK

use std::collections::HashSet;

use crunk_scene::{ElementKind, SceneDoc, SceneElement};
use gob_rules::{Measured, Out, RepoRule, rule};

use crate::host::{CrunkHost, missing_scene_doc_inputs, scene_doc_subjects};

/// A control a screen reader announces by name but that has none.
#[derive(Debug, Clone, Copy, Default)]
#[rule(
    id = "A11Y001",
    slug = "interactive-element-unnamed",
    severity = Error,
    polarity = Pplus,
    must_measure = true,
    scope = Repo,
    fix = Manual,
    applies = universal(needs = [Style], min_fidelity = F1),
    host = CrunkHost,
    version = 1,
    since = "0.532.0",
)]
pub struct A11y001;

/// The value of attribute `name` on `el`, when present.
fn attr<'a>(el: &'a SceneElement, name: &str) -> Option<&'a str> {
    el.attributes
        .iter()
        .find(|(n, _)| n == name)
        .map(|(_, v)| v.as_str())
}

/// True when attribute `name` is present with a non-blank value.
fn has_text_attr(el: &SceneElement, name: &str) -> bool {
    attr(el, name).is_some_and(|v| !v.trim().is_empty() && v != "true")
}

/// Whether `el` is a control that must have a name: a native control, or an element with a
/// control `role`. Hidden inputs and `aria-hidden` elements are not announced.
fn needs_name(el: &SceneElement) -> bool {
    if el.kind != ElementKind::Html || attr(el, "aria-hidden") == Some("true") {
        return false;
    }
    let role = attr(el, "role").map(str::to_ascii_lowercase);
    if role.as_deref().is_some_and(|r| {
        matches!(
            r,
            "button" | "link" | "checkbox" | "radio" | "switch" | "tab" | "menuitem" | "textbox"
        )
    }) {
        return true;
    }
    match el.tag.to_ascii_lowercase().as_str() {
        "button" | "select" | "textarea" | "summary" => true,
        "a" => attr(el, "href").is_some(),
        "input" => attr(el, "type").is_none_or(|t| !t.eq_ignore_ascii_case("hidden")),
        _ => false,
    }
}

/// Whether `el` names itself, without looking at its children or labels.
fn names_itself(el: &SceneElement) -> bool {
    if !el.text.is_empty()
        || has_text_attr(el, "aria-label")
        || has_text_attr(el, "aria-labelledby")
        || has_text_attr(el, "title")
        || has_text_attr(el, "data-copy")
    {
        return true;
    }
    match el.tag.to_ascii_lowercase().as_str() {
        "img" => has_text_attr(el, "alt"),
        "input" => {
            let kind = attr(el, "type").map(str::to_ascii_lowercase);
            match kind.as_deref() {
                Some("submit" | "reset" | "button") => has_text_attr(el, "value"),
                Some("image") => has_text_attr(el, "alt") || has_text_attr(el, "value"),
                _ => false,
            }
        }
        _ => false,
    }
}

/// Per element: whether it or anything under it supplies a name. Children come after their parent,
/// so one reverse pass folds each subtree into its parent.
fn subtree_named(doc: &SceneDoc) -> Vec<bool> {
    let mut named: Vec<bool> = doc.elements.iter().map(names_itself).collect();
    for index in (0..doc.elements.len()).rev() {
        if let Some(parent) = doc.elements[index].parent.filter(|p| *p < index)
            && named[index]
        {
            named[parent] = true;
        }
    }
    named
}

/// The `id`s some `<label for>` with a name of its own points at; an empty label names nothing.
fn labelled_ids<'a>(doc: &'a SceneDoc, named: &[bool]) -> HashSet<&'a str> {
    doc.elements
        .iter()
        .enumerate()
        .filter(|(index, e)| e.tag.eq_ignore_ascii_case("label") && named[*index])
        .filter_map(|(_, e)| attr(e, "for"))
        .collect()
}

/// Whether `el` or an ancestor is `aria-hidden="true"`: nothing under it is announced.
fn inside_hidden(doc: &SceneDoc, index: usize) -> bool {
    let mut at = Some(index);
    let mut steps = 0usize;
    while let Some(i) = at.filter(|i| *i <= index) {
        if attr(&doc.elements[i], "aria-hidden") == Some("true") {
            return true;
        }
        steps += 1;
        if steps > doc.elements.len() {
            break;
        }
        at = doc.elements[i].parent;
    }
    false
}

/// Whether some ancestor of element `index` is a `<label>` that names it.
fn inside_named_label(doc: &SceneDoc, index: usize, named: &[bool]) -> bool {
    let mut at = doc.elements[index].parent;
    let mut steps = 0usize;
    while let Some(p) = at.filter(|p| *p < index) {
        if doc.elements[p].tag.eq_ignore_ascii_case("label") && named[p] {
            return true;
        }
        steps += 1;
        if steps > doc.elements.len() {
            break;
        }
        at = doc.elements[p].parent;
    }
    false
}

impl<P: ?Sized + CrunkHost> RepoRule<P> for A11y001 {
    fn check(&self, host: &P, out: &mut Out<'_, Self>) {
        let Some(facts) = host.scene_docs() else {
            return;
        };
        for file in &facts.files {
            let doc = &file.doc;
            let named = subtree_named(doc);
            let labelled = labelled_ids(doc, &named);
            for (index, el) in doc.elements.iter().enumerate() {
                if !needs_name(el) || named[index] || inside_hidden(doc, index) {
                    continue;
                }
                if attr(el, "id").is_some_and(|id| labelled.contains(id)) {
                    continue;
                }
                if inside_named_label(doc, index, &named) {
                    continue;
                }
                tracing::debug!(path = %file.path, tag = %el.tag, "A11Y001: no accessible name");
                out.fire_in(
                    &file.path,
                    el.offset,
                    format!(
                        "{} (line {}) is a <{}> with no accessible name; give it text, an aria-label, a title or a <label for>",
                        file.element_label(el.offset),
                        el.line,
                        el.tag,
                    ),
                );
            }
        }
    }

    fn inapplicable(&self, host: &P) -> Option<String> {
        missing_scene_doc_inputs(host)
    }
}

impl<P: ?Sized + CrunkHost> Measured<P> for A11y001 {
    fn subjects(&self, host: &P) -> usize {
        scene_doc_subjects(host)
    }
}
