//! An order-preserving YAML tree and the re-emitters the structural rewrites use: the same document
//! written as flow (JSON), as block with the keys reversed, re-indented, anchored or aliased.

// frob:ticket 01M9B40HM7ND7CBTSJA8WM1QCV

use std::fmt;

use serde::de::{Deserialize, Deserializer, MapAccess, SeqAccess, Visitor};

/// A parsed YAML value that keeps mapping order and writes scalars back verbatim.
#[derive(Debug, Clone, PartialEq)]
pub enum Node {
    /// `null`.
    Null,
    /// A boolean.
    Bool(bool),
    /// A number, as the text it prints with.
    Num(String),
    /// A string.
    Str(String),
    /// A sequence.
    Seq(Vec<Node>),
    /// A mapping, in document order.
    Map(Vec<(String, Node)>),
}

/// How [`to_block`] writes a tree.
#[derive(Debug, Clone, Copy)]
pub struct Style {
    /// Emit every mapping's keys in reverse document order.
    pub reverse: bool,
    /// Spaces per nesting level.
    pub indent: usize,
    /// Put an anchor on every mapping and sequence nobody refers to.
    pub anchors: bool,
    /// Write every step of a `steps:` list twice, the second time as an alias of the first.
    pub alias_steps: bool,
}

/// Collects a [`Node`] from any serde data model value.
struct NodeVisitor;

impl<'de> Visitor<'de> for NodeVisitor {
    type Value = Node;

    fn expecting(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("any YAML value")
    }

    fn visit_unit<E>(self) -> Result<Node, E> {
        Ok(Node::Null)
    }

    fn visit_none<E>(self) -> Result<Node, E> {
        Ok(Node::Null)
    }

    fn visit_some<D: Deserializer<'de>>(self, d: D) -> Result<Node, D::Error> {
        Node::deserialize(d)
    }

    fn visit_bool<E>(self, v: bool) -> Result<Node, E> {
        Ok(Node::Bool(v))
    }

    fn visit_i64<E>(self, v: i64) -> Result<Node, E> {
        Ok(Node::Num(v.to_string()))
    }

    fn visit_u64<E>(self, v: u64) -> Result<Node, E> {
        Ok(Node::Num(v.to_string()))
    }

    fn visit_f64<E>(self, v: f64) -> Result<Node, E> {
        Ok(Node::Num(v.to_string()))
    }

    fn visit_str<E>(self, v: &str) -> Result<Node, E> {
        Ok(Node::Str(v.to_owned()))
    }

    fn visit_seq<A: SeqAccess<'de>>(self, mut seq: A) -> Result<Node, A::Error> {
        let mut items = Vec::new();
        while let Some(item) = seq.next_element::<Node>()? {
            items.push(item);
        }
        Ok(Node::Seq(items))
    }

    fn visit_map<A: MapAccess<'de>>(self, mut map: A) -> Result<Node, A::Error> {
        let mut entries = Vec::new();
        while let Some((k, v)) = map.next_entry::<Node, Node>()? {
            entries.push((key_text(&k), v));
        }
        Ok(Node::Map(entries))
    }
}

impl<'de> Deserialize<'de> for Node {
    fn deserialize<D: Deserializer<'de>>(d: D) -> Result<Self, D::Error> {
        d.deserialize_any(NodeVisitor)
    }
}

/// The text of a mapping key; a YAML 1.1 boolean key is the workflow trigger key `on`, written back as such.
fn key_text(k: &Node) -> String {
    match k {
        Node::Str(s) | Node::Num(s) => s.clone(),
        Node::Bool(true) => "on".to_owned(),
        Node::Bool(false) => "off".to_owned(),
        Node::Null | Node::Seq(_) | Node::Map(_) => String::new(),
    }
}

/// Parse `text` as one YAML document whose root is a mapping; `None` otherwise.
pub fn parse(text: &str) -> Option<Node> {
    match serde_saphyr::from_str::<Node>(text) {
        Ok(n @ Node::Map(_)) => Some(n),
        _ => None,
    }
}

/// A scalar or an empty collection as one flow token; `None` for a non-empty collection.
fn leaf(node: &Node) -> Option<String> {
    match node {
        Node::Null => Some("null".to_owned()),
        Node::Bool(b) => Some(b.to_string()),
        Node::Num(n) => Some(n.clone()),
        Node::Str(s) => Some(quoted(s)),
        Node::Seq(items) if items.is_empty() => Some("[]".to_owned()),
        Node::Map(entries) if entries.is_empty() => Some("{}".to_owned()),
        Node::Seq(_) | Node::Map(_) => None,
    }
}

/// A double-quoted YAML (and JSON) string.
fn quoted(s: &str) -> String {
    serde_json::to_string(s).unwrap_or_else(|_| "\"\"".to_owned())
}

/// The entries of a mapping in the order the style asks for.
fn ordered(entries: &[(String, Node)], reverse: bool) -> Vec<&(String, Node)> {
    let mut all: Vec<&(String, Node)> = entries.iter().collect();
    if reverse {
        all.reverse();
    }
    all
}

/// The whole tree as one line of flow syntax (JSON).
pub fn to_flow(node: &Node) -> String {
    if let Some(l) = leaf(node) {
        return l;
    }
    match node {
        Node::Seq(items) => format!(
            "[{}]",
            items.iter().map(to_flow).collect::<Vec<_>>().join(", ")
        ),
        Node::Map(entries) => format!(
            "{{{}}}",
            entries
                .iter()
                .map(|(k, v)| format!("{}: {}", quoted(k), to_flow(v)))
                .collect::<Vec<_>>()
                .join(", ")
        ),
        Node::Null | Node::Bool(_) | Node::Num(_) | Node::Str(_) => String::new(),
    }
}

/// Writer state of one [`to_block`] call.
struct Block<'a> {
    /// The requested style.
    style: &'a Style,
    /// The output so far.
    out: String,
    /// The next anchor number.
    next: usize,
}

impl Block<'_> {
    /// The leading spaces of nesting level `depth`.
    fn pad(&self, depth: usize) -> String {
        " ".repeat(self.style.indent * depth)
    }

    /// The anchor property (with its leading space) for the next collection, if the style asks.
    fn anchor(&mut self) -> String {
        if !self.style.anchors {
            return String::new();
        }
        self.next += 1;
        format!(" &a{}", self.next)
    }

    /// Write a mapping at `depth`.
    fn map(&mut self, entries: &[(String, Node)], depth: usize) {
        for (k, v) in ordered(entries, self.style.reverse) {
            let pad = self.pad(depth);
            if self.style.alias_steps && k == "steps" && matches!(v, Node::Seq(i) if !i.is_empty())
            {
                self.out.push_str(&format!("{pad}{}:\n", quoted(k)));
                self.steps(v, depth + 1);
            } else if let Some(l) = leaf(v) {
                self.out.push_str(&format!("{pad}{}: {l}\n", quoted(k)));
            } else {
                let a = self.anchor();
                self.out.push_str(&format!("{pad}{}:{a}\n", quoted(k)));
                self.node(v, depth + 1);
            }
        }
    }

    /// Write a sequence at `depth`.
    fn seq(&mut self, items: &[Node], depth: usize) {
        for item in items {
            let pad = self.pad(depth);
            if let Some(l) = leaf(item) {
                self.out.push_str(&format!("{pad}- {l}\n"));
            } else {
                let a = self.anchor();
                self.out.push_str(&format!("{pad}-{a}\n"));
                self.node(item, depth + 1);
            }
        }
    }

    /// Write a `steps:` sequence at `depth`, every step followed by an alias of itself.
    fn steps(&mut self, steps: &Node, depth: usize) {
        let Node::Seq(items) = steps else { return };
        for (i, item) in items.iter().enumerate() {
            let pad = self.pad(depth);
            if let Some(l) = leaf(item) {
                self.out.push_str(&format!("{pad}- {l}\n"));
                continue;
            }
            self.out.push_str(&format!("{pad}- &s{i}\n"));
            self.node(item, depth + 1);
            self.out.push_str(&format!("{pad}- *s{i}\n"));
        }
    }

    /// Write a collection at `depth`.
    fn node(&mut self, node: &Node, depth: usize) {
        match node {
            Node::Map(entries) => self.map(entries, depth),
            Node::Seq(items) => self.seq(items, depth),
            Node::Null | Node::Bool(_) | Node::Num(_) | Node::Str(_) => {}
        }
    }
}

/// The tree as block YAML, every key and string double-quoted, written in `style`.
pub fn to_block(node: &Node, style: &Style) -> String {
    let mut w = Block {
        style,
        out: String::new(),
        next: 0,
    };
    w.node(node, 0);
    w.out
}
