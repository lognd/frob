//! A11Y001: an interactive element in a scene document has no accessible name (no text, `aria-label`, `aria-labelledby`, `title`, image `alt`, button `value` or `<label for>`). Off when the project has no scene documents.

// frob:ticket 01M8MRHBRBN718TS73CWDWDRSK

use std::collections::{HashMap, HashSet};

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
    version = 2,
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

/// Fold `named` up the tree: children come after their parent, so one reverse pass lets each
/// named element name every ancestor.
fn fold_up(doc: &SceneDoc, named: &mut [bool]) {
    for index in (0..doc.elements.len()).rev() {
        if let Some(parent) = doc.elements[index].parent.filter(|p| *p < index)
            && named[index]
        {
            named[parent] = true;
        }
    }
}

// frob:ticket 01M9A2G4P5R7MVPKV8W4DX4JW2
/// Per element: whether it or anything under it supplies a name.
///
/// An `aria-labelledby` counts only when one of the ids it lists is the `id` of an element in the
/// document that is itself named (by text, `aria-label`, `title` or `alt`); a dangling reference
/// or one to an empty element names nothing.
// frob:ticket 01MA0G56B6WESXD6NHGY64FP7G
fn subtree_named(doc: &SceneDoc) -> Vec<bool> {
    let mut named: Vec<bool> = doc.elements.iter().map(names_itself).collect();
    fold_up(doc, &mut named);
    let resolved = labelled_by_named(doc, &named);
    if !resolved.is_empty() {
        for index in resolved {
            named[index] = true;
        }
        fold_up(doc, &mut named);
    }
    named
}

/// The first element carrying each `id`.
// frob:ticket 01MA0G56B6WESXD6NHGY64FP7G
fn element_by_id(doc: &SceneDoc) -> HashMap<&str, usize> {
    let mut by_id: HashMap<&str, usize> = HashMap::new();
    for (index, el) in doc.elements.iter().enumerate() {
        if let Some(id) = attr(el, "id") {
            by_id.entry(id).or_insert(index);
        }
    }
    by_id
}

/// The elements whose `aria-labelledby` lists the `id` of an element `named` marks as named.
// frob:ticket 01MA0G56B6WESXD6NHGY64FP7G
fn labelled_by_named(doc: &SceneDoc, named: &[bool]) -> Vec<usize> {
    let by_id = element_by_id(doc);
    doc.elements
        .iter()
        .enumerate()
        .filter(|(_, el)| {
            attr(el, "aria-labelledby").is_some_and(|ids| {
                ids.split_ascii_whitespace()
                    .any(|id| by_id.get(id).is_some_and(|target| named[*target]))
            })
        })
        .map(|(index, _)| index)
        .collect()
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

/// Per element: whether it or an ancestor is `aria-hidden="true"` (nothing under it is announced),
/// and whether an ancestor is a `<label>` with a name of its own. A parent always precedes its
/// children, so one forward pass hands each fact down instead of walking up from every control.
// frob:ticket 01M92R3V3NYSTX8AHXJ3D5PC1P
fn ancestor_facts(doc: &SceneDoc, named: &[bool]) -> Vec<(bool, bool)> {
    let mut facts: Vec<(bool, bool)> = Vec::with_capacity(doc.elements.len());
    for (index, el) in doc.elements.iter().enumerate() {
        let (up_hidden, up_label) = el
            .parent
            .filter(|p| *p < index)
            .map_or((false, false), |p| {
                let wraps = doc.elements[p].tag.eq_ignore_ascii_case("label") && named[p];
                (facts[p].0, facts[p].1 || wraps)
            });
        facts.push((
            up_hidden || attr(el, "aria-hidden") == Some("true"),
            up_label,
        ));
    }
    facts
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
            let facts = ancestor_facts(doc, &named);
            for (index, el) in doc.elements.iter().enumerate() {
                if !needs_name(el) || named[index] || facts[index].0 {
                    continue;
                }
                if attr(el, "id").is_some_and(|id| labelled.contains(id)) {
                    continue;
                }
                if facts[index].1 {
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
