//! A parsed scene: its elements (tags, `data-id`, nesting) and every CSS declaration, read from the
//! gob HTML adapter's term.

// frob:ticket 01M4CXRDTCFVJ4VPZKAJ22BXS0

use std::collections::{BTreeMap, HashMap};

use gob_ir::{Location, Model, NodeId, const_value::Value, markup, style};
use gob_symbols::{ParseStatus, fold_file};
use gob_walk::{Digest, FileEntry, LanguageHint};

use crate::dialect::KNOWN_TAGS;
use crate::rules::{ElementIndex, match_selector};

/// The attribute that gives an element its stable identity.
const DATA_ID: &str = "data-id";

/// Why a scene could not be read at all (never bad markup: that parses partially).
#[derive(Debug, thiserror::Error, PartialEq, Eq)]
pub enum SceneError {
    /// The bytes are not UTF-8.
    #[error("scene is not valid UTF-8 (first bad byte at offset {offset})")]
    NotUtf8 {
        /// Offset of the first invalid byte.
        offset: usize,
    },
    /// The HTML reader produced no tree at all (the text is over its parse size limit, past its
    /// time budget, or otherwise unreadable), so nothing about the scene is known.
    #[error("cannot read the scene: {reason}")]
    Unparsed {
        /// Why the reader gave up, in its own words.
        reason: String,
    },
    /// The HTML adapter built an ill-formed term (an adapter bug).
    #[error("cannot fold the scene: {0}")]
    Fold(String),
}

/// What kind of tag an element is.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ElementKind {
    /// A lowercase tag of [`KNOWN_TAGS`].
    Html,
    /// A capitalised tag: a component instance such as `<Button variant="primary">`.
    Component,
    /// A lowercase tag outside the dialect (`<blink>`, `<my-widget>`).
    Unknown,
}

/// One element of the scene.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SceneElement {
    /// The tag as written (a component keeps its capitals).
    pub tag: String,
    /// Whether the tag is HTML, a component or unknown.
    pub kind: ElementKind,
    /// The `data-id` value, when the element has a plain one.
    pub data_id: Option<String>,
    /// Attributes other than `data-id`, names lowercase, in source order; a bare attribute is `true`.
    pub attributes: Vec<(String, String)>,
    /// Index into [`SceneDoc::elements`] of the parent element; `None` for a top-level element.
    pub parent: Option<usize>,
    // frob:ticket 01M4CXR96GDDX460SZZVAAWD0R
    /// The element's own text runs (direct text children, whitespace-collapsed and non-empty); a
    /// `<style>` or `<script>` body is not copy and is left out.
    pub text: Vec<String>,
    /// Byte offset of the start tag.
    pub offset: usize,
    /// 1-based line of the start tag.
    pub line: u32,
}

/// One CSS declaration of a `<style>` body or an inline `style` attribute.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SceneDecl {
    /// The property as written, trimmed (case kept so a finding quotes the source).
    pub property: String,
    /// The value text.
    pub value: String,
    /// The enclosing at-rule's name (`media`, `keyframes`), when there is one.
    pub at_rule: Option<String>,
    /// Byte offset of the declaration.
    pub offset: usize,
    /// 1-based line of the declaration.
    pub line: u32,
}

// frob:ticket 01M5H30AQNZSC77EY70P28KM3V
/// One at-rule use of a stylesheet, with where it starts.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SceneAtRule {
    /// The at-rule name without `@`, as the adapter reports it.
    pub name: String,
    /// The prelude text (`(min-width: 600px)` for a `@media`), empty when none.
    pub prelude: String,
    /// Byte offset of the at-rule.
    pub offset: usize,
    /// 1-based line of the at-rule.
    pub line: u32,
}

// frob:ticket 01M5XDN67KE9HCKFSX3CDS3X1G
/// One style rule of a `<style>` body, associated with the elements its selector matches.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SceneRule {
    /// The selector text as written, trimmed.
    pub selector: String,
    /// Whether every selector of the list is in the supported subset (type, class, id, descendant).
    pub supported: bool,
    /// Indices into [`SceneDoc::elements`] the selector matches, ascending; empty when unsupported.
    pub matches: Vec<usize>,
    /// Index into [`SceneDoc::at_rule_sites`] of the nearest enclosing at-rule (`@media`), if any.
    pub at_rule: Option<usize>,
    /// Byte offset of the rule.
    pub offset: usize,
    /// 1-based line of the rule.
    pub line: u32,
}

/// A parsed scene.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct SceneDoc {
    /// Every element in source order.
    pub elements: Vec<SceneElement>,
    /// Every non-custom-property declaration in source order.
    pub declarations: Vec<SceneDecl>,
    /// The names of the at-rules the stylesheets use, in source order (`media`, `font-face`).
    pub at_rules: Vec<String>,
    // frob:ticket 01M5H30AQNZSC77EY70P28KM3V
    /// The same at-rules with their positions, in source order (nested ones included).
    pub at_rule_sites: Vec<SceneAtRule>,
    // frob:ticket 01M5XDN67KE9HCKFSX3CDS3X1G
    /// Every style rule with the elements it matches, in source order.
    pub rules: Vec<SceneRule>,
}

impl SceneDoc {
    /// The `data-id` values used by more than one element, sorted, each once.
    pub fn duplicate_data_ids(&self) -> Vec<&str> {
        let mut seen: BTreeMap<&str, usize> = BTreeMap::new();
        for id in self.elements.iter().filter_map(|e| e.data_id.as_deref()) {
            *seen.entry(id).or_default() += 1;
        }
        seen.into_iter()
            .filter_map(|(id, n)| (n > 1).then_some(id))
            .collect()
    }

    /// The elements that are components, in source order.
    pub fn components(&self) -> impl Iterator<Item = &SceneElement> {
        self.elements
            .iter()
            .filter(|e| e.kind == ElementKind::Component)
    }
}

/// Parse a scene from raw bytes; the bytes must be UTF-8.
///
/// # Errors
///
/// [`SceneError::NotUtf8`] for invalid UTF-8, [`SceneError::Fold`] for an adapter bug.
pub fn parse_scene_bytes(bytes: &[u8]) -> Result<SceneDoc, SceneError> {
    match std::str::from_utf8(bytes) {
        Ok(text) => parse_scene_html(text),
        Err(err) => {
            tracing::warn!(offset = err.valid_up_to(), "scene is not UTF-8");
            Err(SceneError::NotUtf8 {
                offset: err.valid_up_to(),
            })
        }
    }
}

/// Refuse a file the reader produced no tree for, so it is not mistaken for an empty scene.
fn refuse_failed_parse(status: &ParseStatus) -> Result<(), SceneError> {
    if let ParseStatus::Failed { reason } = status {
        tracing::warn!(%reason, "scene could not be parsed");
        return Err(SceneError::Unparsed {
            reason: reason.clone(),
        });
    }
    Ok(())
}

/// Parse a scene's text. Malformed markup or CSS never fails: the adapter keeps the partial parse.
///
/// # Errors
///
/// [`SceneError::Unparsed`] when the reader produces no tree, [`SceneError::Fold`] when the HTML
/// adapter builds an ill-formed term (an adapter bug).
// frob:ticket 01M91B1F2DWV8TJ1AFYQMKKCAJ
// frob:ticket 01M9Q0TXB7JSX7T2YJN19JZKYP
pub fn parse_scene_html(text: &str) -> Result<SceneDoc, SceneError> {
    if text.trim().is_empty() {
        tracing::debug!("scene is empty");
        return Ok(SceneDoc::default());
    }
    let entry = FileEntry {
        path: "scene.html".to_owned(),
        size: text.len() as u64,
        digest: Digest::of(text.as_bytes()),
        language: LanguageHint::from_path("scene.html"),
    };
    let folded = fold_file(&entry, text).map_err(|e| SceneError::Fold(e.to_string()))?;
    refuse_failed_parse(&folded.file.parse_status)?;
    let model = Model::new(folded.term, folded.scopes);
    let lines = gob_text::LineIndex::new(text).map_err(|e| SceneError::Fold(e.to_string()))?;

    let raw_elements = markup::elements(&model);
    let mut parents: HashMap<NodeId, usize> = HashMap::new();
    for (i, el) in raw_elements.iter().enumerate() {
        for child in &el.children {
            if let markup::Child::Element(c) = child {
                parents.insert(*c, i);
            }
        }
    }
    let mut elements: Vec<SceneElement> = raw_elements
        .iter()
        .map(|el| {
            let offset = start_of(&model, el.node).unwrap_or(0);
            let tag = written_tag(text, offset)
                .or_else(|| el.tag.clone())
                .unwrap_or_default();
            let kind = classify(&tag);
            let mut data_id = None;
            let mut attributes = Vec::new();
            for attr in &el.attributes {
                let Some(name) = attr.name.as_deref() else {
                    continue;
                };
                let value = match markup::attribute_value(&model, attr).known() {
                    Some(Value::Str(s)) => s.clone(),
                    Some(Value::Bool(true)) | None => "true".to_owned(),
                    Some(other) => format!("{other:?}"),
                };
                if name == DATA_ID {
                    data_id = Some(value);
                } else {
                    attributes.push((name.to_owned(), value));
                }
            }
            let text = own_text(&tag, &el.children);
            SceneElement {
                tag,
                kind,
                data_id,
                attributes,
                text,
                parent: parents.get(&el.node).copied(),
                offset,
                line: lines.line_at(offset),
            }
        })
        .collect();
    sort_source_order(&mut elements);

    let at_rule_names: HashMap<NodeId, String> = style::at_rules(&model)
        .into_iter()
        .map(|a| (a.node, a.name))
        .collect();
    let declarations = style::declarations(&model)
        .into_iter()
        .filter(|d| !d.property.starts_with("--"))
        .map(|d| {
            let offset = start_of(&model, d.node).unwrap_or(0);
            SceneDecl {
                property: d.property.trim().to_owned(),
                value: d.raw.trim().to_owned(),
                at_rule: d.owner.and_then(|o| at_rule_names.get(&o).cloned()),
                offset,
                line: lines.line_at(offset),
            }
        })
        .collect();
    let at_rule_sites = at_rule_sites_of(&model, &lines);
    let at_rules = at_rule_sites.iter().map(|a| a.name.clone()).collect();
    let rules = rules_of(&model, &lines, &elements);
    let doc = SceneDoc {
        elements,
        declarations,
        at_rules,
        at_rule_sites,
        rules,
    };
    tracing::debug!(
        elements = doc.elements.len(),
        declarations = doc.declarations.len(),
        "scene parsed"
    );
    Ok(doc)
}

// frob:ticket 01M9Q0TXB7JSX7T2YJN19JZKYP
/// Every at-rule of the model with its position, in node order.
fn at_rule_sites_of(model: &Model, lines: &gob_text::LineIndex) -> Vec<SceneAtRule> {
    style::at_rules(model)
        .into_iter()
        .map(|a| {
            let offset = start_of(model, a.node).unwrap_or(0);
            SceneAtRule {
                name: a.name,
                prelude: a.prelude.trim().to_owned(),
                offset,
                line: lines.line_at(offset),
            }
        })
        .collect()
}

// frob:ticket 01M5XDN67KE9HCKFSX3CDS3X1G
// frob:ticket 01M91ABYD2ZGW4PXQA9YEABRRT
// frob:ticket 01M9Q0TXB7JSX7T2YJN19JZKYP
// frob:ticket 01MA0G56B6WESXD6NHGY64FP7G
/// Every style rule of the model with its matched elements and enclosing at-rule, in source order.
fn rules_of(
    model: &Model,
    lines: &gob_text::LineIndex,
    elements: &[SceneElement],
) -> Vec<SceneRule> {
    let at_nodes = at_rule_positions(model);
    let index = ElementIndex::new(elements);
    let mut rules: Vec<SceneRule> = style::style_rules(model)
        .into_iter()
        .map(|r| {
            let selector = r.selector.trim().to_owned();
            let found = match_selector(&index, &selector);
            if found.is_none() {
                tracing::debug!(%selector, "selector outside the supported subset");
            }
            let at_rule = model
                .term()
                .ancestors(r.node)
                .into_iter()
                .find_map(|a| at_nodes.get(&a).copied());
            let offset = start_of(model, r.node).unwrap_or(0);
            SceneRule {
                supported: found.is_some(),
                matches: found.unwrap_or_default(),
                selector,
                at_rule,
                offset,
                line: lines.line_at(offset),
            }
        })
        .collect();
    rules.sort_by_key(|r| r.offset);
    rules
}

/// Each at-rule node of the model with its position in the at-rule list.
// frob:ticket 01MA0G56B6WESXD6NHGY64FP7G
fn at_rule_positions(model: &Model) -> HashMap<NodeId, usize> {
    // First occurrence wins, as a front-to-back search of the at-rule list would.
    let mut at_nodes: HashMap<NodeId, usize> = HashMap::new();
    for (i, a) in style::at_rules(model).into_iter().enumerate() {
        at_nodes.entry(a.node).or_insert(i);
    }
    at_nodes
}

/// Byte offset where `node` starts, when it has a text location.
fn start_of(model: &Model, node: NodeId) -> Option<usize> {
    match model.term().node(node).location() {
        Location::Text { range, .. } => Some(u32::from(range.start()) as usize),
        _ => None,
    }
}

/// The tag name written at `offset` (`<Button ...` gives `Button`); the adapter lowercases tags, so
/// the source is the only place a component's capitals survive.
fn written_tag(text: &str, offset: usize) -> Option<String> {
    let rest = text.get(offset..)?.strip_prefix('<')?;
    let name: String = rest
        .chars()
        .take_while(|c| c.is_ascii_alphanumeric() || matches!(c, '-' | '_' | '.' | ':'))
        .collect();
    (!name.is_empty()).then_some(name)
}

/// Classify a written tag.
fn classify(tag: &str) -> ElementKind {
    if tag.chars().next().is_some_and(|c| c.is_ascii_uppercase()) {
        ElementKind::Component
    } else if KNOWN_TAGS.contains(&tag.to_ascii_lowercase().as_str()) {
        ElementKind::Html
    } else {
        ElementKind::Unknown
    }
}

/// Reorder `elements` by start offset and remap each `parent` index (the adapter lists children
/// before parents).
fn sort_source_order(elements: &mut Vec<SceneElement>) {
    let mut order: Vec<usize> = (0..elements.len()).collect();
    order.sort_by_key(|&i| elements[i].offset);
    let mut new_index = vec![0; elements.len()];
    for (new, &old) in order.iter().enumerate() {
        new_index[old] = new;
    }
    let mut sorted: Vec<SceneElement> = order.iter().map(|&i| elements[i].clone()).collect();
    for el in &mut sorted {
        el.parent = el.parent.map(|p| new_index[p]);
    }
    *elements = sorted;
}

// frob:ticket 01M4CXR96GDDX460SZZVAAWD0R
/// The trimmed, non-empty direct text runs of an element; none for a `style` or `script` body.
fn own_text(tag: &str, children: &[markup::Child]) -> Vec<String> {
    if matches!(tag.to_ascii_lowercase().as_str(), "style" | "script") {
        return Vec::new();
    }
    children
        .iter()
        .filter_map(|child| match child {
            markup::Child::Text(t) => Some(t.trim().to_owned()),
            _ => None,
        })
        .filter(|t| !t.is_empty())
        .collect()
}
