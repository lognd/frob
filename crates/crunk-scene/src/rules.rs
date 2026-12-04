//! Style-rule association: which scene elements each `<style>` rule selector matches, and which
//! `@media` at-rule a rule sits in. Supported selectors are the minimal subset type, class, id and
//! the descendant combinator (whitespace), plus selector lists (`a, b`) and `*`. Everything else
//! (child/sibling combinators, attribute selectors, pseudo-classes and pseudo-elements) is
//! unsupported: such a rule is exposed with `supported == false` and matches nothing.

// frob:ticket 01M5XDN67KE9HCKFSX3CDS3X1G

use std::collections::HashMap;

use crate::doc::SceneElement;

/// One compound selector: an optional type (`None` for `*` or absent), an optional id and classes.
#[derive(Debug, Default, PartialEq, Eq)]
struct Compound {
    tag: Option<String>,
    id: Option<String>,
    classes: Vec<String>,
}

/// Parse one compound such as `div.card#main`; `None` when it uses anything unsupported.
fn parse_compound(text: &str) -> Option<Compound> {
    let mut out = Compound::default();
    let mut rest = text;
    if !rest.starts_with(['.', '#']) {
        let end = rest.find(['.', '#']).unwrap_or(rest.len());
        let (tag, tail) = rest.split_at(end);
        if tag != "*" {
            if !is_ident(tag) {
                return None;
            }
            out.tag = Some(tag.to_owned());
        }
        rest = tail;
    }
    while let Some(sigil) = rest.chars().next() {
        let body = &rest[1..];
        let end = body.find(['.', '#']).unwrap_or(body.len());
        let (name, tail) = body.split_at(end);
        if !is_ident(name) {
            return None;
        }
        match sigil {
            '.' => out.classes.push(name.to_owned()),
            '#' if out.id.is_none() => out.id = Some(name.to_owned()),
            _ => return None,
        }
        rest = tail;
    }
    Some(out)
}

/// Whether `s` is a plain CSS identifier (letters, digits, `-`, `_`; not empty).
fn is_ident(s: &str) -> bool {
    !s.is_empty()
        && s.chars()
            .all(|c| c.is_ascii_alphanumeric() || matches!(c, '-' | '_'))
}

/// Parse a descendant chain (`ul li.item`), outermost first; `None` when unsupported.
fn parse_chain(text: &str) -> Option<Vec<Compound>> {
    let chain: Option<Vec<Compound>> = text.split_whitespace().map(parse_compound).collect();
    chain.filter(|c| !c.is_empty())
}

/// An element's attribute value by name.
fn attr<'a>(el: &'a SceneElement, name: &str) -> Option<&'a str> {
    el.attributes
        .iter()
        .find(|(n, _)| n == name)
        .map(|(_, v)| v.as_str())
}

/// Whether `el` satisfies one compound.
fn compound_matches(el: &SceneElement, c: &Compound) -> bool {
    c.tag
        .as_deref()
        .is_none_or(|t| el.tag.eq_ignore_ascii_case(t))
        && c.id.as_deref().is_none_or(|i| attr(el, "id") == Some(i))
        && c.classes
            .iter()
            .all(|k| attr(el, "class").is_some_and(|v| v.split_whitespace().any(|w| w == k)))
}

/// Whether `elements[at]` matches the descendant chain (last compound on the element itself).
fn chain_matches(elements: &[SceneElement], at: usize, chain: &[Compound]) -> bool {
    let Some((last, outer)) = chain.split_last() else {
        return true;
    };
    if !compound_matches(&elements[at], last) {
        return false;
    }
    let mut need = outer.iter().rev();
    let mut want = need.next();
    let mut up = elements[at].parent;
    while let (Some(w), Some(p)) = (want, up) {
        if compound_matches(&elements[p], w) {
            want = need.next();
        }
        up = elements[p].parent;
    }
    want.is_none()
}

// frob:ticket 01M91GG2ZZ5BQ5WM8P9273V98G
/// Element indices grouped by lowercase tag, id and class, built once per document so each rule
/// looks up candidates for its rightmost compound instead of scanning every element.
pub(crate) struct ElementIndex<'a> {
    elements: &'a [SceneElement],
    by_tag: HashMap<String, Vec<usize>>,
    by_id: HashMap<&'a str, Vec<usize>>,
    by_class: HashMap<&'a str, Vec<usize>>,
}

impl<'a> ElementIndex<'a> {
    /// Index `elements` (each list ascending, as the elements are walked in order).
    pub(crate) fn new(elements: &'a [SceneElement]) -> Self {
        let mut index = Self {
            elements,
            by_tag: HashMap::new(),
            by_id: HashMap::new(),
            by_class: HashMap::new(),
        };
        for (i, el) in elements.iter().enumerate() {
            index
                .by_tag
                .entry(el.tag.to_ascii_lowercase())
                .or_default()
                .push(i);
            if let Some(id) = attr(el, "id") {
                index.by_id.entry(id).or_default().push(i);
            }
            if let Some(classes) = attr(el, "class") {
                let mut words: Vec<&str> = classes.split_whitespace().collect();
                words.sort_unstable();
                words.dedup();
                for w in words {
                    index.by_class.entry(w).or_default().push(i);
                }
            }
        }
        index
    }

    /// The narrowest index list that must contain every match of `c`; `None` when `c` is `*`.
    fn candidates(&self, c: &Compound) -> Option<&[usize]> {
        const NONE: &[usize] = &[];
        let lists =
            c.id.iter()
                .map(|i| self.by_id.get(i.as_str()))
                .chain(c.classes.iter().map(|k| self.by_class.get(k.as_str())))
                .chain(
                    c.tag
                        .iter()
                        .map(|t| self.by_tag.get(&t.to_ascii_lowercase())),
                );
        lists
            .map(|l| l.map_or(NONE, Vec::as_slice))
            .min_by_key(|l| l.len())
    }

    /// Ascending indices whose element matches `chain`.
    fn chain_hits(&self, chain: &[Compound]) -> Vec<usize> {
        let Some(last) = chain.last() else {
            return Vec::new();
        };
        match self.candidates(last) {
            Some(pool) => pool
                .iter()
                .copied()
                .filter(|&i| chain_matches(self.elements, i, chain))
                .collect(),
            None => (0..self.elements.len())
                .filter(|&i| chain_matches(self.elements, i, chain))
                .collect(),
        }
    }
}

// frob:ticket 01M91GG2ZZ5BQ5WM8P9273V98G
/// The element indices a selector list matches, ascending; `None` when any selector in the list
/// is outside the supported subset.
pub(crate) fn match_selector(index: &ElementIndex<'_>, selector: &str) -> Option<Vec<usize>> {
    let chains: Option<Vec<Vec<Compound>>> =
        selector.split(',').map(|s| parse_chain(s.trim())).collect();
    let mut hits: Vec<usize> = chains?.iter().flat_map(|c| index.chain_hits(c)).collect();
    hits.sort_unstable();
    hits.dedup();
    Some(hits)
}
