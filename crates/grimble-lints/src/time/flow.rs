//! `TIME001` and `TIME002`: clock reads and naive/aware datetime mixes, by name-based def-use.
//!
//! One pass per function (or the module for scripts) classifies each datetime-valued binding as
//! naive (and in which zone) or aware, from the per-language callee vocabulary below, and reports
//! a local-zone or zone-less clock read whose value escapes display (`TIME001`) and a comparison
//! or subtraction between a naive and an aware value, or between naive values of two zones
//! (`TIME002`). Imports are resolved first, so `from datetime import datetime as dt` still reads
//! as `datetime.datetime`. Function scopes come from the universal model. A language without these roles is Unresolved in the caller.
//!
//! Known limits: Rust macro arguments are unparsed token trees, so a read written inside a macro
//! other than a display macro is not seen; a binding is classified by its last assignment in
//! source order, not by control flow.

// frob:ticket 01M44R5W4WJEXFM000S8KVQQN5

use std::collections::BTreeMap;

use tree_sitter::Node;

use super::Kind;
use crate::syntax::{Lang, children, idents, text};

/// A site before it is bound to a range.
#[derive(Debug, Clone, Copy)]
pub(super) struct Raw<'t> {
    pub kind: Kind,
    pub node: Node<'t>,
}

/// The zone a naive datetime was read in.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Zone {
    Utc,
    Local,
    Unknown,
}

/// What a datetime-valued expression is.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Class {
    Naive(Zone),
    Aware,
}

/// True when mixing `a` and `b` is a `TIME002` site.
fn mixes(a: Class, b: Class) -> bool {
    match (a, b) {
        (Class::Aware, Class::Naive(_)) | (Class::Naive(_), Class::Aware) => true,
        (Class::Naive(x), Class::Naive(y)) => x != y && x != Zone::Unknown && y != Zone::Unknown,
        (Class::Aware, Class::Aware) => false,
    }
}

fn is_function(lang: Lang, n: Node<'_>) -> bool {
    match lang {
        Lang::Rust => n.kind() == "function_item",
        Lang::Python => n.kind() == "function_definition",
    }
}

/// The function node of `root` that the model unit spanning `start..end` stands for, if any.
///
/// A decorated Python function's unit starts at its decorator, so the function node is searched
/// among the descendants that end where the unit ends.
fn function_node(lang: Lang, root: Node<'_>, start: usize, end: usize) -> Option<Node<'_>> {
    let mut stack = vec![root.descendant_for_byte_range(start, end)?];
    while let Some(n) = stack.pop() {
        if is_function(lang, n) && n.end_byte() == end {
            return Some(n);
        }
        stack.extend(children(n).into_iter().filter(|c| c.end_byte() == end));
    }
    None
}

/// Every site in `root`, one scope at a time; `fns` are the model's function unit spans.
pub(super) fn scan_time<'t>(
    lang: Lang,
    root: Node<'t>,
    src: &str,
    fns: &[(usize, usize)],
) -> Vec<Raw<'t>> {
    let aliases = collect_aliases(lang, root, src);
    let mut scopes = vec![root];
    for &(start, end) in fns {
        if let Some(n) = function_node(lang, root, start, end) {
            scopes.push(n);
        } else {
            tracing::trace!(start, end, "time: model unit is not a bodied function");
        }
    }
    scopes.dedup_by_key(|n| n.id());
    let mut out = Vec::new();
    for scope in scopes {
        let mut f = Flow {
            lang,
            src,
            scope,
            aliases: &aliases,
            classes: BTreeMap::new(),
            uses: std::cell::OnceCell::new(),
            out: Vec::new(),
        };
        f.visit_time(scope);
        tracing::trace!(kind = scope.kind(), sites = f.out.len(), "time flow scope");
        out.extend(f.out);
    }
    out
}

/// The import aliases of a file: local name to the dotted (or `::`) path it stands for.
fn collect_aliases(lang: Lang, root: Node<'_>, src: &str) -> BTreeMap<String, String> {
    let mut map = BTreeMap::new();
    let mut stack = vec![root];
    while let Some(n) = stack.pop() {
        match (lang, n.kind()) {
            (Lang::Rust, "use_as_clause") => {
                if let (Some(p), Some(a)) = (
                    n.child_by_field_name("path"),
                    n.child_by_field_name("alias"),
                ) {
                    map.insert(text(a, src).to_owned(), text(p, src).to_owned());
                }
            }
            (Lang::Python, "import_statement") => {
                for c in children(n)
                    .into_iter()
                    .filter(|c| c.kind() == "aliased_import")
                {
                    py_alias(c, "", src, &mut map);
                }
            }
            (Lang::Python, "import_from_statement") => {
                let module = n
                    .child_by_field_name("module_name")
                    .map_or("", |m| text(m, src));
                let mut cur = n.walk();
                for c in n.children_by_field_name("name", &mut cur) {
                    py_alias(c, module, src, &mut map);
                }
            }
            _ => {}
        }
        stack.extend(children(n));
    }
    map
}

/// Record one `name` or `name as alias` import under `module`.
fn py_alias(node: Node<'_>, module: &str, src: &str, map: &mut BTreeMap<String, String>) {
    let (name, alias) = if node.kind() == "aliased_import" {
        let Some(name) = node.child_by_field_name("name") else {
            return;
        };
        (
            text(name, src),
            node.child_by_field_name("alias").map(|a| text(a, src)),
        )
    } else {
        (text(node, src), None)
    };
    let full = if module.is_empty() {
        name.to_owned()
    } else {
        format!("{module}.{name}")
    };
    map.insert(alias.unwrap_or(name).to_owned(), full);
}

struct Flow<'t, 's, 'a> {
    lang: Lang,
    src: &'s str,
    scope: Node<'t>,
    aliases: &'a BTreeMap<String, String>,
    classes: BTreeMap<String, Class>,
    uses: std::cell::OnceCell<std::collections::HashMap<String, Vec<Node<'t>>>>,
    out: Vec<Raw<'t>>,
}

impl<'t> Flow<'t, '_, '_> {
    // frob:accept DUP004 because="per-family scope walk: the same descent skeleton dispatches to a family-specific at_* visitor"
    fn visit_time(&mut self, node: Node<'t>) {
        if node != self.scope && is_function(self.lang, node) {
            return;
        }
        self.at_time(node);
        for c in children(node) {
            self.visit_time(c);
        }
    }

    fn flag_time(&mut self, kind: Kind, node: Node<'t>) {
        self.out.push(Raw { kind, node });
    }

    fn at_time(&mut self, node: Node<'t>) {
        match (self.lang, node.kind()) {
            (Lang::Rust, "let_declaration") => self.bind_time(node, "pattern", "value"),
            (Lang::Python, "assignment") => self.bind_time(node, "left", "right"),
            (Lang::Python, "typed_parameter" | "typed_default_parameter")
            | (Lang::Rust, "parameter") => self.param_time(node),
            (Lang::Rust, "call_expression") | (Lang::Python, "call") => self.read(node),
            (Lang::Rust, "binary_expression") | (Lang::Python, "binary_operator") => {
                let op = node
                    .child_by_field_name("operator")
                    .map_or("", |o| text(o, self.src));
                if matches!(op, "-" | "<" | ">" | "<=" | ">=" | "==" | "!=") {
                    self.mix(node, &Self::operands(node));
                }
            }
            (Lang::Python, "comparison_operator") => self.mix(node, &Self::operands(node)),
            _ => {}
        }
    }

    fn operands(node: Node<'t>) -> Vec<Node<'t>> {
        match node.kind() {
            "comparison_operator" => {
                let mut cur = node.walk();
                node.named_children(&mut cur)
                    .filter(|c| c.kind() != "comment")
                    .collect()
            }
            _ => [
                node.child_by_field_name("left"),
                node.child_by_field_name("right"),
            ]
            .into_iter()
            .flatten()
            .collect(),
        }
    }

    /// Flag the first adjacent operand pair that mixes naive and aware.
    fn mix(&mut self, node: Node<'t>, operands: &[Node<'t>]) {
        let classes: Vec<Option<Class>> = operands.iter().map(|o| self.class_of(*o)).collect();
        if classes
            .windows(2)
            .any(|w| matches!((w[0], w[1]), (Some(a), Some(b)) if mixes(a, b)))
        {
            tracing::trace!(line = node.start_position().row + 1, "naive/aware mix");
            self.flag_time(Kind::NaiveAwareMix, node);
        }
    }

    /// Record the class of the names bound by `pattern = value`, or forget them.
    fn bind_time(&mut self, node: Node<'t>, pat: &str, val: &str) {
        let (Some(p), Some(v)) = (node.child_by_field_name(pat), node.child_by_field_name(val))
        else {
            return;
        };
        let mut names = Vec::new();
        idents(p, self.src, &mut names);
        let class = self.class_of(v).or_else(|| {
            node.child_by_field_name("type")
                .and_then(|t| self.annotation(text(t, self.src)))
        });
        for n in names {
            match class {
                Some(c) => self.classes.insert(n, c),
                None => self.classes.remove(&n),
            };
        }
    }

    /// A parameter annotated with a datetime type that names its awareness.
    fn param_time(&mut self, node: Node<'t>) {
        let ty = node
            .child_by_field_name("type")
            .map(|t| text(t, self.src).to_owned());
        let Some(class) = ty.and_then(|t| self.annotation(&t)) else {
            return;
        };
        let mut names = Vec::new();
        if let Some(pat) = node.child_by_field_name("pattern") {
            idents(pat, self.src, &mut names);
        } else {
            idents(node, self.src, &mut names);
        }
        if let Some(first) = names.first() {
            self.classes.insert(first.clone(), class);
        }
    }
}

mod classify;
mod escape;
mod vocab;
