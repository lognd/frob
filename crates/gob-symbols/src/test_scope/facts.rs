//! What one Rust file says about test scope: its test-gated item ranges and its module edges.
//!
//! An item's presence predicate is the conjunction of its enclosing items' predicates and its own
//! `cfg`, `cfg_attr(P, cfg(Q))` (`not(P) or Q`) and test attributes (`#[test]`, `#[bench]` and the
//! caller's pinned test attribute macros, each absent outside a test build). The module edges are
//! `mod x;` (with `#[path]` and every `cfg_attr(.., path = ..)` alternative) and `include!`, each
//! with the predicate under which it is compiled. A file with syntax errors keeps no gated range
//! and every edge is compiled unconditionally (fail closed).

// frob:ticket 01MA0G55APP2PBADSJV1707WNY

use std::ops::Range;

use gob_languages::{Language, ParseLimits, ParseResult, is_rust_test_attribute, parse};
use tree_sitter::Node;

use super::cfg::{Cfg, Meta, all_of, cfg_of, is_test_gated, parse_meta_list};

/// The path a module edge names.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) enum PathSpec {
    /// No `#[path]`: the default module file.
    Default,
    /// A plain string literal path, as written.
    Literal(String),
    /// A path that is not a plain literal (`concat!`, `env!`, an escape).
    Computed,
}

/// One inline module (`mod m { .. }`) enclosing an edge.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) enum InlineSeg {
    /// `mod m { .. }`.
    Name(String),
    /// `#[path = ".."] mod m { .. }`, or a computed or conditional path.
    Path(PathSpec),
}

/// What a module edge points at.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) enum EdgeTarget {
    /// `mod name;`.
    Mod { name: String, path: PathSpec },
    /// `include!(..)`.
    Include(PathSpec),
}

/// One module edge and the predicate under which it is compiled.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct Edge {
    pub target: EdgeTarget,
    pub cond: Cfg,
    pub inline: Vec<InlineSeg>,
}

/// Why part of a file could not be decided (it stays `prod`).
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) enum NoteKind {
    /// An attribute that looks like a test attribute but is not a known one.
    TestAttrLookalike(String),
    /// A `cfg` or `cfg_attr` whose predicate is not understood.
    CfgNotUnderstood,
}

/// The test-scope facts of one Rust file.
#[derive(Debug, Clone, Default)]
pub(crate) struct FileFacts {
    /// Byte ranges of the outermost test-gated items (attributes included).
    pub gated: Vec<Range<usize>>,
    pub edges: Vec<Edge>,
    /// The file did not parse cleanly.
    pub degraded: bool,
    /// A macro body or invocation holds a `mod` or `include` token, which may expand to an edge.
    pub macro_edges: bool,
    pub notes: Vec<(usize, NoteKind)>,
}

/// The effects of an item's outer attributes.
#[derive(Debug, Default)]
struct Effects {
    conds: Vec<Cfg>,
    /// `cfg_attr(P, path = ..)` alternatives: the condition and the path.
    paths: Vec<(Cfg, PathSpec)>,
    /// A plain `#[path = ..]`.
    path: Option<PathSpec>,
}

/// Walk state over one file.
struct Scan<'a> {
    text: &'a str,
    known: &'a [String],
    facts: FileFacts,
    unknowns: usize,
}

/// The facts of Rust source `text`; `known` lists the attribute macro paths pinned as expanding to `#[test]`.
// frob:ticket 01MA0G55APP2PBADSJV1707WNY
pub(crate) fn file_facts(text: &str, known: &[String]) -> FileFacts {
    let ParseResult::Parsed(tree) = parse(Language::Rust, text, &ParseLimits::default()) else {
        return FileFacts {
            degraded: true,
            ..FileFacts::default()
        };
    };
    let mut scan = Scan {
        text,
        known,
        facts: FileFacts::default(),
        unknowns: 0,
    };
    scan.container(tree.root(), &Cfg::Const(true), &[], false);
    let mut facts = scan.facts;
    if tree.has_errors() {
        facts.degraded = true;
        facts.gated.clear();
        for e in &mut facts.edges {
            e.cond = Cfg::Const(true);
        }
    }
    facts
}

/// The text of `node`.
fn text_of<'t>(node: Node<'_>, text: &'t str) -> &'t str {
    text.get(node.byte_range()).unwrap_or_default()
}

/// `s` with whitespace removed.
fn squeeze(s: &str) -> String {
    s.chars().filter(|c| !c.is_whitespace()).collect()
}

/// The contents of a string literal node with no escape; `None` for any other expression.
// frob:ticket 01MA0G55APP2PBADSJV1707WNY
fn literal_of(node: Node<'_>, text: &str) -> Option<String> {
    let raw = text_of(node, text);
    match node.kind() {
        "string_literal" => {
            let body = raw.strip_prefix('"')?.strip_suffix('"')?;
            (!body.contains('\\')).then(|| body.to_owned())
        }
        "raw_string_literal" => {
            let hashes = raw.strip_prefix('r')?;
            let n = hashes.len() - hashes.trim_start_matches('#').len();
            let body = hashes.get(n + 1..hashes.len().checked_sub(n + 1)?)?;
            Some(body.to_owned())
        }
        _ => None,
    }
}

/// The meta item one `attribute_item` or `inner_attribute_item` spells; `None` when its arguments are not a meta list.
// frob:ticket 01MA0G55APP2PBADSJV1707WNY
fn attribute_meta(item: Node<'_>, text: &str) -> Option<Meta> {
    let mut cursor = item.walk();
    let attr = item
        .children(&mut cursor)
        .find(|c| c.kind() == "attribute")?;
    let args = attr.child_by_field_name("arguments");
    let value = attr.child_by_field_name("value");
    let path_end = args.or(value).map_or(attr.end_byte(), |n| n.start_byte());
    let path = squeeze(text.get(attr.start_byte()..path_end)?)
        .trim_end_matches('=')
        .to_owned();
    if let Some(v) = value {
        return Some(Meta::KeyValue(path, literal_of(v, text)));
    }
    match args {
        Some(a) => Some(Meta::List(path, parse_meta_list(text_of(a, text))?)),
        None => Some(Meta::Word(path)),
    }
}

/// The path of a meta item.
fn meta_path(m: &Meta) -> &str {
    match m {
        Meta::Word(p) | Meta::KeyValue(p, _) | Meta::List(p, _) => p,
    }
}

impl Scan<'_> {
    /// A fresh atom that no other predicate names: a condition we could not read, true or false.
    // frob:ticket 01MA0G55APP2PBADSJV1707WNY
    fn unknown(&mut self, at: usize) -> Cfg {
        self.unknowns += 1;
        self.facts.notes.push((at, NoteKind::CfgNotUnderstood));
        Cfg::Atom(format!("?unknown{}", self.unknowns))
    }

    /// Adds the effect of meta item `m`, applied when `when` holds, to `eff`.
    // frob:ticket 01MA0G55APP2PBADSJV1707WNY
    fn effect(&mut self, m: &Meta, when: &Cfg, at: usize, eff: &mut Effects) {
        let path = meta_path(m);
        let absent_when = || Cfg::Not(Box::new(when.clone()));
        match m {
            Meta::Word(p) if p == "test" || p == "bench" => eff.conds.push(absent_when()),
            _ if self.known.iter().any(|k| k == path) => eff.conds.push(absent_when()),
            Meta::List(p, items) if p == "cfg" => {
                let q = match items.as_slice() {
                    [one] => cfg_of(one),
                    _ => None,
                };
                let q = q.unwrap_or_else(|| self.unknown(at));
                eff.conds.push(Cfg::Any(vec![absent_when(), q]));
            }
            Meta::List(p, items) if p == "cfg_attr" => self.cfg_attr(items, when, at, eff),
            Meta::KeyValue(p, lit) if p == "path" => {
                let spec = lit.clone().map_or(PathSpec::Computed, PathSpec::Literal);
                if *when == Cfg::Const(true) {
                    eff.path = Some(spec);
                } else {
                    eff.paths.push((when.clone(), spec));
                }
            }
            _ => self.lookalike(m, at),
        }
    }

    /// The effects of `cfg_attr(P, attrs..)` applied when `when` holds.
    // frob:ticket 01MA0G55APP2PBADSJV1707WNY
    fn cfg_attr(&mut self, items: &[Meta], when: &Cfg, at: usize, eff: &mut Effects) {
        let Some((first, rest)) = items.split_first() else {
            return;
        };
        let p = cfg_of(first).unwrap_or_else(|| self.unknown(at));
        let inner = all_of(vec![when.clone(), p]);
        for m in rest {
            self.effect(m, &inner, at, eff);
        }
    }

    /// Notes an attribute that looks like a test attribute but is none we know.
    // frob:ticket 01MA0G55APP2PBADSJV1707WNY
    fn lookalike(&mut self, m: &Meta, at: usize) {
        let path = meta_path(m);
        if path != "cfg" && is_rust_test_attribute(path, &[]) {
            self.facts
                .notes
                .push((at, NoteKind::TestAttrLookalike(path.to_owned())));
        }
    }

    /// The effects of the attribute items `attrs` (outer or inner).
    // frob:ticket 01MA0G55APP2PBADSJV1707WNY
    fn effects(&mut self, attrs: &[Node<'_>]) -> Effects {
        let mut eff = Effects::default();
        for a in attrs {
            let at = a.start_byte();
            match attribute_meta(*a, self.text) {
                Some(m) => self.effect(&m, &Cfg::Const(true), at, &mut eff),
                None => self.unreadable(*a, &mut eff),
            }
        }
        eff
    }

    /// An attribute whose arguments are not a meta list: a `cfg` or `cfg_attr` becomes an unknown
    /// condition (and a `cfg_attr` may also set a path, so a computed one is assumed).
    // frob:ticket 01MA0G55APP2PBADSJV1707WNY
    fn unreadable(&mut self, a: Node<'_>, eff: &mut Effects) {
        let body = squeeze(text_of(a, self.text));
        let at = a.start_byte();
        if body.starts_with("#[cfg(") || body.starts_with("#![cfg(") {
            let u = self.unknown(at);
            eff.conds.push(u);
        } else if body.starts_with("#[cfg_attr(") || body.starts_with("#![cfg_attr(") {
            let u = self.unknown(at);
            eff.paths.push((u, PathSpec::Computed));
        }
    }

    /// Walks the children of `node` under presence predicate `outer`; `gated` is true inside a recorded gated range.
    // frob:ticket 01MA0G55APP2PBADSJV1707WNY
    fn container(&mut self, node: Node<'_>, outer: &Cfg, inline: &[InlineSeg], gated: bool) {
        let mut cursor = node.walk();
        let kids: Vec<Node<'_>> = node.children(&mut cursor).collect();
        let inner: Vec<Node<'_>> = kids
            .iter()
            .copied()
            .filter(|k| k.kind() == "inner_attribute_item")
            .collect();
        let eff = self.effects(&inner);
        let cond = all_of(std::iter::once(outer.clone()).chain(eff.conds).collect());
        let gated = self.record(node.byte_range(), &cond, gated);
        let mut pending: Vec<Node<'_>> = Vec::new();
        for kid in kids {
            match kid.kind() {
                "attribute_item" => pending.push(kid),
                "inner_attribute_item" | "line_comment" | "block_comment" => {}
                _ if !kid.is_named() => {}
                _ => {
                    self.item(kid, &pending, &cond, inline, gated);
                    pending.clear();
                }
            }
        }
    }

    /// Records `range` as gated when `cond` gates it and no enclosing range already does; the new `gated` state.
    // frob:ticket 01MA0G55APP2PBADSJV1707WNY
    fn record(&mut self, range: Range<usize>, cond: &Cfg, gated: bool) -> bool {
        if gated {
            return true;
        }
        if is_test_gated(cond) {
            self.facts.gated.push(range);
            return true;
        }
        false
    }

    /// One item `node` with its outer attributes `attrs`.
    // frob:ticket 01MA0G55APP2PBADSJV1707WNY
    fn item(
        &mut self,
        node: Node<'_>,
        attrs: &[Node<'_>],
        outer: &Cfg,
        inline: &[InlineSeg],
        gated: bool,
    ) {
        let eff = self.effects(attrs);
        let cond = all_of(
            std::iter::once(outer.clone())
                .chain(eff.conds.iter().cloned())
                .collect(),
        );
        let start = attrs.first().map_or(node.start_byte(), Node::start_byte);
        let gated = self.record(start..node.end_byte(), &cond, gated);
        match node.kind() {
            "mod_item" => self.module(node, &eff, &cond, inline, gated),
            "macro_invocation" => self.macro_call(node, &cond, inline),
            "macro_definition" => self.scan_tokens(node),
            _ => self.container(node, &cond, inline, gated),
        }
    }

    /// A `mod` item: an inline body is walked, a `mod x;` becomes one edge per path alternative.
    // frob:ticket 01MA0G55APP2PBADSJV1707WNY
    fn module(
        &mut self,
        node: Node<'_>,
        eff: &Effects,
        cond: &Cfg,
        inline: &[InlineSeg],
        gated: bool,
    ) {
        let name = node
            .child_by_field_name("name")
            .map(|n| text_of(n, self.text).to_owned())
            .unwrap_or_default();
        if let Some(body) = node.child_by_field_name("body") {
            let seg = match (&eff.path, eff.paths.is_empty()) {
                (_, false) => InlineSeg::Path(PathSpec::Computed),
                (Some(p), true) => InlineSeg::Path(p.clone()),
                (None, true) => InlineSeg::Name(name),
            };
            let mut nested = inline.to_vec();
            nested.push(seg);
            self.container(body, cond, &nested, gated);
            return;
        }
        let not_any: Vec<Cfg> = eff
            .paths
            .iter()
            .map(|(w, _)| Cfg::Not(Box::new(w.clone())))
            .collect();
        let default_cond = all_of(std::iter::once(cond.clone()).chain(not_any).collect());
        let default_path = eff.path.clone().unwrap_or(PathSpec::Default);
        let mut alts = vec![(default_cond, default_path)];
        for (w, spec) in &eff.paths {
            alts.push((all_of(vec![cond.clone(), w.clone()]), spec.clone()));
        }
        for (c, path) in alts {
            self.facts.edges.push(Edge {
                target: EdgeTarget::Mod {
                    name: name.clone(),
                    path,
                },
                cond: c,
                inline: inline.to_vec(),
            });
        }
    }

    /// A macro call: `include!` becomes an edge; any other call is scanned for edge tokens.
    // frob:ticket 01MA0G55APP2PBADSJV1707WNY
    fn macro_call(&mut self, node: Node<'_>, cond: &Cfg, inline: &[InlineSeg]) {
        let name = node
            .child_by_field_name("macro")
            .map(|n| squeeze(text_of(n, self.text)))
            .unwrap_or_default();
        let is_include = name == "include" || name.ends_with("::include");
        if !is_include {
            self.scan_tokens(node);
            return;
        }
        let mut cursor = node.walk();
        let args = node
            .children(&mut cursor)
            .find(|c| c.kind() == "token_tree");
        let spec = args
            .and_then(|t| sole_literal(t, self.text))
            .map_or(PathSpec::Computed, PathSpec::Literal);
        self.facts.edges.push(Edge {
            target: EdgeTarget::Include(spec),
            cond: cond.clone(),
            inline: inline.to_vec(),
        });
    }

    /// Sets `macro_edges` when a leaf token under `node` (outside literals and comments) is `mod` or `include`.
    // frob:ticket 01MA0G55APP2PBADSJV1707WNY
    fn scan_tokens(&mut self, node: Node<'_>) {
        let mut stack = vec![node];
        while let Some(n) = stack.pop() {
            match n.kind() {
                "string_literal" | "raw_string_literal" | "char_literal" | "line_comment"
                | "block_comment" => continue,
                _ => {}
            }
            if n.child_count() == 0 && matches!(text_of(n, self.text), "mod" | "include") {
                self.facts.macro_edges = true;
                return;
            }
            let mut cursor = n.walk();
            stack.extend(n.children(&mut cursor));
        }
    }
}

/// The literal of a token tree that holds exactly one plain string literal (`("a.rs")`, a trailing comma allowed).
// frob:ticket 01MA0G55APP2PBADSJV1707WNY
fn sole_literal(tree: Node<'_>, text: &str) -> Option<String> {
    let mut cursor = tree.walk();
    let inner: Vec<Node<'_>> = tree
        .children(&mut cursor)
        .filter(|c| !matches!(c.kind(), "(" | ")" | "," | "line_comment" | "block_comment"))
        .collect();
    match inner.as_slice() {
        [one] => literal_of(*one, text),
        _ => None,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn facts(text: &str) -> FileFacts {
        file_facts(text, &["tokio::test".to_owned()])
    }

    fn gated_texts(text: &str) -> Vec<String> {
        facts(text)
            .gated
            .iter()
            .map(|r| {
                text[r.clone()]
                    .lines()
                    .last()
                    .unwrap_or_default()
                    .to_owned()
            })
            .collect()
    }

    // frob:tests crates/gob-symbols/src/test_scope/facts.rs::file_facts
    #[test]
    fn cfg_test_items_and_test_fns_are_gated_and_leaky_gates_are_not() {
        let text = "pub fn a() {}\n#[cfg(test)]\nmod tests {\n    #[test]\n    fn t() {}\n}\n#[cfg(any(test, feature = \"x\"))]\npub fn leaky() {}\n#[test]\nfn top() {}\n#[cfg(all(test, unix))]\nfn u() {}\n#[cfg(not(not(test)))]\nfn n() {}\n#[cfg_attr(unix, cfg(test))]\nfn c() {}\n#[tokio::test]\nasync fn tk() {}\n";
        assert_eq!(
            gated_texts(text),
            [
                "}",
                "fn top() {}",
                "fn u() {}",
                "fn n() {}",
                "async fn tk() {}"
            ]
        );
    }

    // frob:tests crates/gob-symbols/src/test_scope/facts.rs::file_facts
    #[test]
    fn an_inner_cfg_test_gates_the_whole_file() {
        let text = "#![cfg(test)]\nfn a() {}\nmod m;\n";
        let f = facts(text);
        let whole: Vec<(usize, usize)> = f.gated.iter().map(|r| (r.start, r.end)).collect();
        assert_eq!(whole, [(0, text.len())]);
        assert!(is_test_gated(&f.edges[0].cond));
    }

    // frob:tests crates/gob-symbols/src/test_scope/facts.rs::file_facts
    #[test]
    fn a_lookalike_test_attribute_is_noted_and_not_gated() {
        let f = facts("#[test_case]\nfn a() {}\n#[my::test]\nfn b() {}\n");
        assert!(f.gated.is_empty(), "{:?}", f.gated);
        let kinds: Vec<_> = f.notes.iter().map(|(_, k)| k.clone()).collect();
        assert_eq!(
            kinds,
            [
                NoteKind::TestAttrLookalike("test_case".into()),
                NoteKind::TestAttrLookalike("my::test".into())
            ]
        );
    }

    // frob:tests crates/gob-symbols/src/test_scope/facts.rs::file_facts
    #[test]
    fn mod_edges_carry_path_alternatives_and_their_conditions() {
        let text = "mod a;\n#[path = \"../tests/h.rs\"]\nmod h;\n#[cfg(test)]\nmod t;\n#[cfg_attr(test, path = \"fake.rs\")]\nmod clock;\nmod inl {\n    mod deep;\n}\n";
        let f = facts(text);
        let got: Vec<(EdgeTarget, bool)> = f
            .edges
            .iter()
            .map(|e| (e.target.clone(), is_test_gated(&e.cond)))
            .collect();
        let m = |n: &str, p: PathSpec| EdgeTarget::Mod {
            name: n.into(),
            path: p,
        };
        assert_eq!(
            got,
            [
                (m("a", PathSpec::Default), false),
                (m("h", PathSpec::Literal("../tests/h.rs".into())), false),
                (m("t", PathSpec::Default), true),
                (m("clock", PathSpec::Default), false),
                (m("clock", PathSpec::Literal("fake.rs".into())), true),
                (m("deep", PathSpec::Default), false),
            ]
        );
        assert_eq!(f.edges[5].inline, [InlineSeg::Name("inl".into())]);
    }

    // frob:tests crates/gob-symbols/src/test_scope/facts.rs::file_facts
    #[test]
    fn includes_are_literal_or_computed_and_macro_bodies_are_flagged() {
        let f = facts(
            "include!(\"gen.rs\");\nfn f() { include!(concat!(env!(\"OUT_DIR\"), \"/x.rs\")); }\nfn g() { println!(\"mod include\"); }\n",
        );
        let targets: Vec<_> = f.edges.iter().map(|e| e.target.clone()).collect();
        assert_eq!(
            targets,
            [
                EdgeTarget::Include(PathSpec::Literal("gen.rs".into())),
                EdgeTarget::Include(PathSpec::Computed)
            ]
        );
        assert!(!f.macro_edges, "a string is not a token");
        assert!(facts("macro_rules! m { () => { mod x; } }\n").macro_edges);
        assert!(facts("m!(include!(\"y.rs\"));\n").macro_edges);
    }

    // frob:tests crates/gob-symbols/src/test_scope/facts.rs::file_facts
    #[test]
    fn a_file_with_syntax_errors_keeps_no_gate_and_compiles_every_edge() {
        let f = facts("#[cfg(test)]\nmod t;\nfn broken( {\n");
        assert!(f.degraded);
        assert!(f.gated.is_empty());
        assert!(f.edges.iter().all(|e| e.cond == Cfg::Const(true)));
    }

    // frob:tests crates/gob-symbols/src/test_scope/facts.rs::file_facts
    #[test]
    fn an_unreadable_cfg_is_an_unknown_condition() {
        let f = facts("#[cfg(test, unix)]\nfn a() {}\n");
        assert!(f.gated.is_empty());
        assert_eq!(f.notes.len(), 1);
    }
}
