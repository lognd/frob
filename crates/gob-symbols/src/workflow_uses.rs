//! The `uses:` sites of a workflow, read from its YAML syntax tree (tree-sitter-yaml).
//!
//! Only [`workflow_uses_sites`] is public: it returns plain strings and byte offsets, no tree-sitter
//! type, so a caller never walks the grammar. Quoted keys, flow style, anchors and aliases, merge
//! keys, folded and block scalars are the grammar's business, resolved here.

// frob:ticket 01M9YER257T6GNWB7ZJ6ZTFTTJ

use std::collections::HashMap;

use gob_languages::{Language, ParseLimits, ParseResult, ParsedTree, UnresolvedReason, parse};
use tree_sitter::Node;

/// How many alias, merge and nesting hops one lookup follows before giving up (a cyclic alias).
const HOPS: usize = 32;

/// One `key: value` pair of a mapping.
struct Entry<'t> {
    /// The key, as the scalar it spells.
    key: String,
    /// The value node, if the pair has one.
    value: Option<Node<'t>>,
    /// The pair node (its start is where the pair sits in the text).
    pair: Node<'t>,
}

/// The syntax tree of one document with its anchors and comments indexed.
struct Doc<'t> {
    /// The text the tree was parsed from.
    src: &'t str,
    /// The tree.
    tree: &'t ParsedTree,
    /// The node that carries each `&anchor`, by name.
    anchors: HashMap<&'t str, Node<'t>>,
    /// Every comment, in source order.
    comments: Vec<Node<'t>>,
}

// frob:ticket 01M9YER257T6GNWB7ZJ6ZTFTTJ
/// Parse `text` as YAML; the error is the grammar's typed reason for no tree (too large, too deep,
/// timed out, grammar unavailable).
fn parse_yaml(text: &str) -> Result<ParsedTree, UnresolvedReason> {
    match parse(Language::Yaml, text, &ParseLimits::default()) {
        ParseResult::Parsed(tree) => Ok(tree),
        ParseResult::Unresolved(u) => Err(u.reason),
    }
}

/// One `uses:` value of a workflow with where it sits and the comment beside it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct UsesSite {
    /// The value, as the scalar it spells.
    pub value: String,
    /// The trailing comment text (after `#`, trimmed), if there is one.
    pub comment: Option<String>,
    /// The byte offset of the pair, which orders sites and tells an aliased one from its copy.
    pub at: usize,
    /// The byte range of the line holding the pair.
    pub line: (usize, usize),
}

// frob:ticket 01M9YER257T6GNWB7ZJ6ZTFTTJ
/// The `uses:` of the mapping at `map` (a job or a step); `None` when it has none or it is no scalar.
fn site_of<'t>(doc: &Doc<'t>, map: Node<'t>) -> Option<UsesSite> {
    let entry = doc.entry(map, "uses")?;
    let value = entry.value?;
    let at = entry.pair.start_byte();
    Some(UsesSite {
        value: doc.scalar(value)?,
        comment: doc.trailing_comment(value).map(str::to_owned),
        at,
        line: doc.line_at(at),
    })
}

// frob:ticket 01M9YER257T6GNWB7ZJ6ZTFTTJ
/// Every `uses:` of `jobs.<id>` (a reusable-workflow call) and `jobs.<id>.steps[]`, in source
/// order. Fails closed: when the grammar cannot build the tree the typed reason is returned, never
/// an empty list.
///
/// # Errors
///
/// The grammar's typed reason when `text` yields no syntax tree (too large, too deep, timed out,
/// grammar unavailable).
pub fn workflow_uses_sites(text: &str) -> Result<Vec<UsesSite>, UnresolvedReason> {
    let tree = parse_yaml(text)?;
    let doc = Doc::new(text, &tree);
    let mut found = Vec::new();
    let jobs = doc
        .root()
        .and_then(|root| doc.entry(root, "jobs"))
        .and_then(|e| e.value)
        .and_then(|v| doc.content(v));
    let Some(jobs) = jobs else {
        return Ok(found);
    };
    for job in doc.entries(jobs) {
        let Some(job) = job.value.and_then(|v| doc.content(v)) else {
            continue;
        };
        found.extend(site_of(&doc, job));
        let steps = doc
            .entry(job, "steps")
            .and_then(|e| e.value)
            .and_then(|v| doc.content(v));
        for step in steps.map(Doc::items).unwrap_or_default() {
            found.extend(doc.content(step).and_then(|m| site_of(&doc, m)));
        }
    }
    found.sort_by_key(|s| s.at);
    found.dedup_by_key(|s| s.at);
    Ok(found)
}

impl<'t> Doc<'t> {
    // frob:ticket 01M9YER257T6GNWB7ZJ6ZTFTTJ
    /// Index the anchors and comments of `tree`, which was parsed from `src`.
    fn new(src: &'t str, tree: &'t ParsedTree) -> Self {
        let mut doc = Self {
            src,
            tree,
            anchors: HashMap::new(),
            comments: Vec::new(),
        };
        doc.index(tree.root());
        doc
    }

    /// Record `node` if it is a comment or carries an anchor, then its children.
    fn index(&mut self, node: Node<'t>) {
        if node.kind() == "comment" {
            self.comments.push(node);
        }
        let mut cursor = node.walk();
        for child in node.children(&mut cursor) {
            if child.kind() == "anchor" {
                let name = self.text(child).trim_start_matches('&');
                self.anchors.insert(name, node);
            }
            self.index(child);
        }
    }

    /// The source text of `node`.
    fn text(&self, node: Node<'_>) -> &'t str {
        self.src.get(node.byte_range()).unwrap_or_default()
    }

    // frob:ticket 01M9YER257T6GNWB7ZJ6ZTFTTJ
    /// The content node under a `block_node` or `flow_node` wrapper (anchor and tag skipped, an
    /// alias followed to the node it names); a node that is not a wrapper is its own content.
    fn content(&self, node: Node<'t>) -> Option<Node<'t>> {
        let mut here = node;
        for _ in 0..HOPS {
            if !matches!(here.kind(), "block_node" | "flow_node") {
                return Some(here);
            }
            let mut cursor = here.walk();
            let inner = here
                .named_children(&mut cursor)
                .find(|c| !matches!(c.kind(), "anchor" | "tag" | "comment"))?;
            if inner.kind() == "alias" {
                let name = self.text(inner).trim_start_matches('*');
                here = *self.anchors.get(name)?;
            } else {
                return Some(inner);
            }
        }
        None
    }

    // frob:ticket 01M9YER257T6GNWB7ZJ6ZTFTTJ
    /// The content of the first document.
    fn root(&self) -> Option<Node<'t>> {
        let root = self.tree.root();
        let mut cursor = root.walk();
        let document = root
            .named_children(&mut cursor)
            .find(|c| c.kind() == "document")?;
        let mut inner = document.walk();
        let body = document
            .named_children(&mut inner)
            .find(|c| matches!(c.kind(), "block_node" | "flow_node"))?;
        self.content(body)
    }

    // frob:ticket 01M9YER257T6GNWB7ZJ6ZTFTTJ
    /// The pairs of the mapping at `node` (block or flow), merge keys (`<<`) expanded; empty for any
    /// other node.
    fn entries(&self, node: Node<'t>) -> Vec<Entry<'t>> {
        let mut out = self.own_entries(node);
        let merged: Vec<Node<'t>> = out
            .iter()
            .filter(|e| e.key == "<<")
            .filter_map(|e| e.value)
            .collect();
        out.retain(|e| e.key != "<<");
        for source in merged {
            for from in self.merge_sources(source) {
                for e in self.own_entries(from) {
                    if out.iter().all(|have| have.key != e.key) {
                        out.push(e);
                    }
                }
            }
        }
        out
    }

    /// The mappings a merge key's value names: one mapping, or each mapping of a sequence.
    fn merge_sources(&self, value: Node<'t>) -> Vec<Node<'t>> {
        match self.content(value) {
            Some(n) if n.kind().ends_with("sequence") => Self::items(n)
                .into_iter()
                .filter_map(|i| self.content(i))
                .collect(),
            Some(n) => vec![n],
            None => Vec::new(),
        }
    }

    /// The pairs written directly in the mapping at `node`.
    fn own_entries(&self, node: Node<'t>) -> Vec<Entry<'t>> {
        if !matches!(node.kind(), "block_mapping" | "flow_mapping") {
            return Vec::new();
        }
        let mut cursor = node.walk();
        node.named_children(&mut cursor)
            .filter(|p| matches!(p.kind(), "block_mapping_pair" | "flow_pair"))
            .filter_map(|pair| {
                let key = self.scalar(pair.child_by_field_name("key")?)?;
                Some(Entry {
                    key,
                    value: pair.child_by_field_name("value"),
                    pair,
                })
            })
            .collect()
    }

    /// The entry of the mapping at `node` named `key`.
    fn entry(&self, node: Node<'t>, key: &str) -> Option<Entry<'t>> {
        self.entries(node).into_iter().find(|e| e.key == key)
    }

    /// The item nodes (wrappers) of the sequence at `node`, block or flow; empty for any other node.
    fn items(node: Node<'t>) -> Vec<Node<'t>> {
        let mut cursor = node.walk();
        match node.kind() {
            "block_sequence" => node
                .named_children(&mut cursor)
                .filter(|i| i.kind() == "block_sequence_item")
                .filter_map(|i| {
                    let mut inner = i.walk();
                    i.named_children(&mut inner)
                        .find(|c| matches!(c.kind(), "block_node" | "flow_node"))
                })
                .collect(),
            "flow_sequence" => node
                .named_children(&mut cursor)
                .filter(|i| i.kind() == "flow_node")
                .collect(),
            _ => Vec::new(),
        }
    }

    // frob:ticket 01M9YER257T6GNWB7ZJ6ZTFTTJ
    /// The string a scalar node spells (plain, quoted or block), lines folded to single spaces;
    /// `None` for a mapping, a sequence or an unresolved alias.
    fn scalar(&self, node: Node<'t>) -> Option<String> {
        let node = self.content(node)?;
        let text = self.text(node);
        match node.kind() {
            "plain_scalar" => Some(fold(text)),
            "double_quote_scalar" => Some(unescape(&fold(inside_quotes(text)))),
            "single_quote_scalar" => Some(fold(inside_quotes(text)).replace("''", "'")),
            "block_scalar" => Some(fold(text.split_once('\n').map_or("", |(_, body)| body))),
            _ => None,
        }
    }

    // frob:ticket 01M9YER257T6GNWB7ZJ6ZTFTTJ
    /// The comment that trails `node` on the line where it ends: only whitespace and the closing
    /// punctuation of a flow collection may lie between them. The text after `#`, trimmed.
    fn trailing_comment(&self, node: Node<'t>) -> Option<&'t str> {
        let end = node.end_byte();
        let row = node.end_position().row;
        let comment = self
            .comments
            .iter()
            .find(|c| c.start_position().row == row && c.start_byte() >= end)?;
        let between = self.src.get(end..comment.start_byte())?;
        between
            .chars()
            .all(|c| c.is_whitespace() || matches!(c, ',' | '}' | ']'))
            .then(|| self.text(*comment).trim_start_matches('#').trim())
    }

    /// The byte range of the source line holding byte `at`, without its terminator.
    fn line_at(&self, at: usize) -> (usize, usize) {
        let head = self.src.get(..at).unwrap_or_default();
        let start = head.rfind('\n').map_or(0, |i| i + 1);
        let tail = self.src.get(start..).unwrap_or_default();
        let len = tail.find('\n').unwrap_or(tail.len());
        let line = tail.get(..len).unwrap_or_default();
        (start, start + line.trim_end_matches('\r').len())
    }
}

/// `text` with each line trimmed and the lines joined by one space.
fn fold(text: &str) -> String {
    text.split_whitespace().collect::<Vec<_>>().join(" ")
}

/// `text` without its first and last character (the quotes of a quoted scalar).
fn inside_quotes(text: &str) -> &str {
    let mut chars = text.chars();
    chars.next();
    chars.next_back();
    chars.as_str()
}

/// A double-quoted scalar's escapes resolved; an unknown escape is kept as written.
fn unescape(text: &str) -> String {
    let mut out = String::new();
    let mut chars = text.chars();
    while let Some(c) = chars.next() {
        if c != '\\' {
            out.push(c);
            continue;
        }
        match chars.next() {
            Some(e @ ('"' | '\\' | '/')) => out.push(e),
            Some(e @ ('x' | 'u' | 'U')) => {
                let width = match e {
                    'x' => 2,
                    'u' => 4,
                    _ => 8,
                };
                let hex: String = chars.by_ref().take(width).collect();
                if let Some(ch) = u32::from_str_radix(&hex, 16).ok().and_then(char::from_u32) {
                    out.push(ch);
                } else {
                    out.push('\\');
                    out.push(e);
                    out.push_str(&hex);
                }
            }
            Some(other) => {
                out.push('\\');
                out.push(other);
            }
            None => out.push('\\'),
        }
    }
    out
}
