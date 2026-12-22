//! Field values and three-valued comparison (docs/design/shared/grl-spec.md section 6 and 7.2).
//!
//! A field read answers a [`Datum`]: a known scalar, one of several candidates (a `const_value`
//! that may be either of two things), absent (the node has no such field) or unknown (a dynamic
//! value, a spread, a missing source). A comparison over data is Kleene: unknown data never
//! decides, a candidate set decides only when every candidate agrees.

use std::cmp::Ordering;

use gob_ir::const_value::{ConstValue, Value};
use gob_ir::markup;
use gob_ir::style;
use gob_ir::{AttrValue, Model, NodeId, Operator, Truth, Universal};
use gob_text::SourceText;

use super::kind::{
    BUCKET_ATTR, COMPONENT_ATTR, PATH_ATTR, directive_name, is_canonical_unit, is_key, key_path,
    key_scalar, self_and_ancestors,
};
use crate::plan::CmpOp;

/// A known scalar.
#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum Scalar {
    /// Text.
    Str(String),
    /// A whole number.
    Int(i64),
    /// A boolean.
    Bool(bool),
}

/// What a field read or a literal operand yields.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Datum {
    /// Exactly this value.
    Known(Scalar),
    /// One of these values; the executor cannot tell which.
    OneOf(Vec<Scalar>),
    /// A node itself (compared by identity).
    Node(NodeId),
    /// The node has no such field.
    Absent,
    /// The value exists but cannot be read statically.
    Unknown,
}

impl Datum {
    pub(crate) fn text(s: impl Into<String>) -> Self {
        Self::Known(Scalar::Str(s.into()))
    }

    pub(crate) fn int(i: impl TryInto<i64>) -> Self {
        i.try_into()
            .map_or(Self::Unknown, |i| Self::Known(Scalar::Int(i)))
    }
}

fn scalar_of(v: &Value) -> Option<Scalar> {
    match v {
        Value::Str(s) => Some(Scalar::Str(s.clone())),
        Value::Int(i) => Some(Scalar::Int(*i)),
        Value::Bool(b) => Some(Scalar::Bool(*b)),
        Value::Null | Value::Array(_) | Value::Object(_) => None,
    }
}

/// A `const_value` as a datum: a structured value is not a scalar, so it is unknown.
pub(crate) fn datum_of_const(c: &ConstValue) -> Datum {
    match c {
        ConstValue::Known(v) => scalar_of(v).map_or(Datum::Unknown, Datum::Known),
        ConstValue::OneOf(vs) => {
            let all: Option<Vec<Scalar>> = vs.iter().map(scalar_of).collect();
            all.map_or(Datum::Unknown, Datum::OneOf)
        }
        ConstValue::Fragments(_) | ConstValue::Unknown => Datum::Unknown,
    }
}

fn order_holds(op: CmpOp, ord: Ordering) -> bool {
    match op {
        CmpOp::Eq => ord == Ordering::Equal,
        CmpOp::Ne => ord != Ordering::Equal,
        CmpOp::Lt => ord == Ordering::Less,
        CmpOp::Le => ord != Ordering::Greater,
        CmpOp::Gt => ord == Ordering::Greater,
        CmpOp::Ge => ord != Ordering::Less,
    }
}

/// Text against text under `op`, as [`compare`] decides two known strings.
pub(crate) fn str_holds(op: CmpOp, a: &str, b: &str) -> bool {
    order_holds(op, a.cmp(b))
}

/// One scalar against one scalar; mismatched types are equal never, and unordered.
fn scalar_cmp(op: CmpOp, a: &Scalar, b: &Scalar) -> Truth {
    match (a, b) {
        (Scalar::Str(x), Scalar::Str(y)) => Truth::from_bool(order_holds(op, x.cmp(y))),
        (Scalar::Int(x), Scalar::Int(y)) => Truth::from_bool(order_holds(op, x.cmp(y))),
        (Scalar::Bool(x), Scalar::Bool(y)) => Truth::from_bool(order_holds(op, x.cmp(y))),
        _ => match op {
            CmpOp::Eq => Truth::No,
            CmpOp::Ne => Truth::Yes,
            CmpOp::Lt | CmpOp::Le | CmpOp::Gt | CmpOp::Ge => Truth::Unknown,
        },
    }
}

/// Kleene comparison `lhs op rhs`.
///
/// A candidate set is `Yes` only when every candidate satisfies the comparison, `No` only when
/// none does. An absent side satisfies only `!=` (there is nothing to equal).
pub fn compare(op: CmpOp, lhs: &Datum, rhs: &Datum) -> Truth {
    use Datum::{Absent, Known, Node, OneOf, Unknown};
    match (lhs, rhs) {
        (Unknown, _) | (_, Unknown) => Truth::Unknown,
        (Absent, Absent) => Truth::from_bool(matches!(op, CmpOp::Eq | CmpOp::Le | CmpOp::Ge)),
        (Node(a), Node(b)) => match op {
            CmpOp::Eq => Truth::from_bool(a == b),
            CmpOp::Ne => Truth::from_bool(a != b),
            _ => Truth::Unknown,
        },
        // An absent field, or a node against a scalar, equals nothing.
        (Absent | Node(_), _) | (_, Absent | Node(_)) => Truth::from_bool(op == CmpOp::Ne),
        (Known(a), Known(b)) => scalar_cmp(op, a, b),
        (OneOf(vs), Known(b)) => fold_candidates(vs.iter().map(|a| scalar_cmp(op, a, b))),
        (Known(a), OneOf(vs)) => fold_candidates(vs.iter().map(|b| scalar_cmp(op, a, b))),
        (OneOf(xs), OneOf(ys)) => fold_candidates(
            xs.iter()
                .flat_map(|a| ys.iter().map(move |b| scalar_cmp(op, a, b))),
        ),
    }
}

/// `Yes` when every candidate is `Yes`, `No` when every one is `No`, else `Unknown`.
fn fold_candidates(items: impl Iterator<Item = Truth>) -> Truth {
    let (mut yes, mut no) = (false, false);
    for t in items {
        match t {
            Truth::Yes => yes = true,
            Truth::No => no = true,
            Truth::Unknown => return Truth::Unknown,
        }
    }
    match (yes, no) {
        (true, false) => Truth::Yes,
        (false, true) => Truth::No,
        _ => Truth::Unknown,
    }
}

/// Where field reads get their information: the model and, when supplied, the file's text.
#[derive(Clone, Copy)]
pub(crate) struct Reader<'a> {
    pub(crate) model: &'a Model,
    pub(crate) source: Option<&'a SourceText>,
}

/// Which name a file path yields: the directory it sits in or its file stem.
#[derive(Debug, Clone, Copy)]
enum PathPart {
    /// The name of the immediate parent directory (`components` of `css/components/card.css`).
    Bucket,
    /// The file stem (`card` of `css/components/card.css`).
    Component,
}

impl PathPart {
    /// The attribute a host stamps to state this part itself.
    fn attr(self) -> &'static str {
        match self {
            Self::Bucket => BUCKET_ATTR,
            Self::Component => COMPONENT_ATTR,
        }
    }

    /// The part of the slash-separated `path`, `None` when the path has no such part.
    fn of(self, path: &str) -> Option<String> {
        let mut parts = path.rsplit('/');
        let file = parts.next()?;
        let name = match self {
            Self::Bucket => parts.next()?,
            Self::Component => file.rsplit_once('.').map_or(file, |(stem, _)| stem),
        };
        (!name.is_empty()).then(|| name.to_owned())
    }
}

impl<'a> Reader<'a> {
    /// The 1-based line of `node`'s start, when the text is known.
    pub(crate) fn line_of(&self, node: NodeId) -> Option<u32> {
        let range = match self.model.term().node(node).location() {
            gob_ir::Location::Text { range, .. } => *range,
            _ => return None,
        };
        let lc = self.source?.line_col(range.start())?;
        Some(lc.line)
    }

    /// The text of `node` as written, when the text is known.
    fn slice(&self, node: NodeId) -> Option<&str> {
        let range = match self.model.term().node(node).location() {
            gob_ir::Location::Text { range, .. } => *range,
            _ => return None,
        };
        self.source?.slice(range)
    }

    /// Reads the field `name` of `node`.
    ///
    /// Dotted names read through a node-valued field: `callee.name`, `file.path`.
    // frob:ticket 01MADZH3TCG0QAF5F5XWQ19VRM
    pub(crate) fn field(&self, node: NodeId, name: &str) -> Datum {
        if let Some((head, rest)) = name.split_once('.') {
            return self.dotted(node, head, rest);
        }
        match name {
            "path" if is_key(self.model, node) => Datum::text(key_path(self.model, node)),
            "path" | "file" => Datum::text(self.file_path(node)),
            "line" => self.line_of(node).map_or(Datum::Unknown, Datum::int),
            "bucket" => self.path_part(node, PathPart::Bucket),
            "component" => self.path_part(node, PathPart::Component),
            "kind" => self.kind(node),
            "role" => match self.model.term().node(node).op() {
                Operator::Universal(Universal::Unit { role, .. }) => Datum::text(role.clone()),
                _ => Datum::Absent,
            },
            "name" => self.name(node),
            "text" => self.text(node),
            "code" => self.code(node),
            "public" | "exported" => self.visibility(node),
            "value" if is_key(self.model, node) => self
                .slice(node)
                .and_then(key_scalar)
                .map_or(Datum::Absent, Datum::text),
            "value" => match self.style(node, name) {
                Datum::Absent => self.markup(node, name),
                declared => declared,
            },
            "tag" | "spread" => self.markup(node, name),
            "selector" | "prelude" | "property" | "important" | "raw" => self.style(node, name),
            "callee" => self.callee(node).map_or(Datum::Absent, Datum::text),
            "target" => self.target(node),
            "slug" => self.slug(node),
            "unit" => self.unit(node),
            _ => Datum::Unknown,
        }
    }

    /// The field `name` of `node` as text borrowed from the model, for the string fields that need
    /// no copy: `None` means "not borrowable, use [`Reader::field`]", `Some(None)` means absent.
    ///
    /// frob:ticket 01M4PTYYJ0Z968WHGQ0PYM5S6B
    #[allow(
        clippy::option_option,
        reason = "three states: not borrowable, absent, present"
    )]
    pub(crate) fn borrowed(&self, node: NodeId, name: &str) -> Option<Option<&'a str>> {
        match name {
            "path" | "file" | "file.path" => {
                (!is_key(self.model, node)).then(|| Some(self.file_path_str(node)))
            }
            "target" => self.link_dest_str(node).map(Some),
            "target.path" | "target.anchor" => {
                let Some(dest) = self.link_dest_str(node) else {
                    return Some(None);
                };
                let (path, anchor) = dest
                    .split_once('#')
                    .map_or((dest, None), |(p, a)| (p, Some(a)));
                Some(if name == "target.path" {
                    Some(path)
                } else {
                    anchor
                })
            }
            _ => None,
        }
    }

    /// [`Reader::file_path`] borrowed from the model.
    fn file_path_str(&self, node: NodeId) -> &'a str {
        let term = self.model.term();
        self_and_ancestors(term, node)
            .find_map(|n| term.node(n).attrs().get_str(PATH_ATTR))
            .unwrap_or_else(|| term.locator())
    }

    /// The path of the file `node` is in: the nearest grafted file root of a multi-file example,
    /// else the artifact's locator.
    fn file_path(&self, node: NodeId) -> String {
        let term = self.model.term();
        self_and_ancestors(term, node)
            .find_map(|n| term.node(n).attrs().get_str(PATH_ATTR))
            .map_or_else(|| term.locator().to_owned(), str::to_owned)
    }

    /// A path-derived name of the file `node` is in: its bucket or component (see [`PathPart`]).
    // frob:ticket 01M555G0ADS5XD148DWTK6F9FS
    // frob:ticket 01M5ETSE6D7CPPAVBD4KEM6AX5
    fn path_part(&self, node: NodeId, part: PathPart) -> Datum {
        if let Some(stamped) = self.stamped(node, part) {
            tracing::trace!(?part, %stamped, "path part stamped by the host");
            return if stamped.is_empty() {
                Datum::Absent
            } else {
                Datum::text(stamped)
            };
        }
        let path = self.file_path(node);
        let found = part.of(&path);
        tracing::trace!(%path, ?part, ?found, "path part");
        found.map_or(Datum::Absent, Datum::text)
    }

    /// The value the host stamped for `part` on `node` or its nearest stamped ancestor.
    fn stamped(&self, node: NodeId, part: PathPart) -> Option<String> {
        let term = self.model.term();
        self_and_ancestors(term, node)
            .find_map(|n| term.node(n).attrs().get_str(part.attr()))
            .map(str::to_owned)
    }

    /// The nearest enclosing canonical unit of `node` (itself when it is one), else absent.
    // frob:ticket 01M5GE4YWPW8XRWCP5N1A69KMM
    fn unit(&self, node: NodeId) -> Datum {
        let model = self.model;
        self_and_ancestors(model.term(), node)
            .find(|&n| is_canonical_unit(model, n))
            .map_or(Datum::Absent, Datum::Node)
    }

    /// The destination of a markdown link as written, else the module an import names.
    fn target(&self, node: NodeId) -> Datum {
        match self.link_dest(node) {
            Some(dest) => Datum::text(dest),
            None => self.import_target(node),
        }
    }

    /// The destination of a markdown `link` node: the spelled name of its head `ref`.
    fn link_dest(&self, node: NodeId) -> Option<String> {
        self.link_dest_str(node).map(str::to_owned)
    }

    /// [`Reader::link_dest`] borrowed from the model.
    fn link_dest_str(&self, node: NodeId) -> Option<&'a str> {
        let term = self.model.term();
        let n = term.node(node);
        if !matches!(n.op(), Operator::Universal(Universal::Apply { kind }) if kind == "link") {
            return None;
        }
        match term.node(*n.children().first()?).op() {
            Operator::Universal(Universal::Ref { name }) => Some(name),
            _ => None,
        }
    }

    /// The anchor slug of a markdown heading (its section unit's name).
    fn slug(&self, node: NodeId) -> Datum {
        let n = self.model.term().node(node);
        match (n.op(), n.name()) {
            (Operator::Universal(Universal::Unit { kind, .. }), Some(s)) if kind == "section" => {
                Datum::text(s)
            }
            _ => Datum::Absent,
        }
    }

    /// The module an import statement names, read from its token children: `import a.b`,
    /// `from a.b import c` and `import x from "a/b"` all yield `a.b` or `a/b`. Absent off imports.
    fn import_target(&self, node: NodeId) -> Datum {
        let term = self.model.term();
        let is_import = matches!(term.node(node).op(),
            Operator::Adapter(a) if matches!(a.name.as_str(), "import" | "use"));
        if !is_import {
            return Datum::Absent;
        }
        let lexemes: Vec<String> = term
            .node(node)
            .children()
            .iter()
            .filter_map(|&c| match term.node(c).op() {
                Operator::Universal(Universal::Lit { lexeme, .. }) => Some(lexeme.clone()),
                _ => None,
            })
            .collect();
        let quoted = |s: &String| s.trim_matches(['"', '\'', '`']).to_owned();
        let target = match lexemes.first().map(String::as_str) {
            Some("from") => lexemes[1..]
                .iter()
                .take_while(|l| *l != "import")
                .cloned()
                .collect(),
            Some("import") => {
                let rest = &lexemes[1..];
                match rest.iter().position(|l| l == "from") {
                    Some(i) => rest.get(i + 1).map(quoted).unwrap_or_default(),
                    None => rest
                        .iter()
                        .take_while(|l| *l != "as" && *l != ",")
                        .cloned()
                        .collect(),
                }
            }
            _ => return Datum::Unknown,
        };
        tracing::trace!(%target, "import target");
        Datum::text(target)
    }

    // frob:ticket 01M9R5PJ9Y40SNB0SEHK8D5ETZ
    fn dotted(&self, node: NodeId, head: &str, rest: &str) -> Datum {
        match (head, rest) {
            ("callee", "name") => self.callee(node).map_or(Datum::Absent, |c| {
                Datum::text(c.rsplit(['.', ':']).next().unwrap_or(&c))
            }),
            ("arg0", "shape") => self.arg0_shape(node),
            ("arg0", "text") => self.arg0_text(node),
            ("kw", name) => self.kwarg(node, name),
            ("file", "path") => self.field(node, "path"),
            ("file", "bucket" | "component") => self.field(node, rest),
            ("target", "path" | "anchor") => match self.link_dest(node) {
                Some(dest) => {
                    let (path, anchor) = dest
                        .split_once('#')
                        .map_or((&*dest, None), |(p, a)| (p, Some(a)));
                    match (rest, anchor) {
                        ("path", _) => Datum::text(path),
                        (_, Some(a)) => Datum::text(a),
                        _ => Datum::Absent,
                    }
                }
                None => Datum::Absent,
            },
            _ => Datum::Unknown,
        }
    }

    /// The parsed shape of the first argument of a Python call (`fstring`, `percent`, `format`,
    /// `concat`, `literal`, `other`), following a name through its one assignment. Unknown when
    /// the file is not Python or its text is not at hand.
    ///
    /// frob:ticket 01M9R5PJ9Y40SNB0SEHK8D5ETZ
    fn arg0_shape(&self, node: NodeId) -> Datum {
        let Some((source, start, end)) = self.python_call(node) else {
            return Datum::Unknown;
        };
        gob_symbols::arg_shape("python", source, start, end).map_or(Datum::Unknown, Datum::text)
    }

    /// The text of a Python call's first argument up to its first substitution (`arg0.text`).
    ///
    /// frob:ticket 01M9RCNYRGQP0YKKTZQ57WC7ND
    fn arg0_text(&self, node: NodeId) -> Datum {
        let Some((source, start, end)) = self.python_call(node) else {
            return Datum::Unknown;
        };
        gob_symbols::arg_text("python", source, start, end).map_or(Datum::Unknown, Datum::text)
    }

    /// The source text of keyword argument `name` of a Python call (`kw.<name>`); absent when the
    /// call does not pass it.
    ///
    /// frob:ticket 01M9RCNYRGQP0YKKTZQ57WC7ND
    fn kwarg(&self, node: NodeId, name: &str) -> Datum {
        let Some((source, start, end)) = self.python_call(node) else {
            return Datum::Unknown;
        };
        match gob_symbols::kwarg_text("python", source, start, end, name) {
            None => Datum::Unknown,
            Some(None) => Datum::Absent,
            Some(Some(v)) => Datum::text(v),
        }
    }

    /// The file text and byte range of a call node in a Python file; `None` otherwise.
    ///
    /// frob:ticket 01M9RCNYRGQP0YKKTZQ57WC7ND
    fn python_call(&self, node: NodeId) -> Option<(&str, usize, usize)> {
        let gob_ir::Location::Text { range, .. } = self.model.term().node(node).location() else {
            return None;
        };
        let source = self.source?;
        if !gob_symbols::is_python_path(self.file_path_str(node)) {
            return None;
        }
        let r = range.to_usize_range();
        Some((source.as_str(), r.start, r.end))
    }

    fn kind(&self, node: NodeId) -> Datum {
        if let Some(e) = markup::element(self.model, node) {
            return Datum::text(match e.kind {
                markup::TagKind::Intrinsic => "intrinsic",
                markup::TagKind::Component => "component",
                markup::TagKind::Unknown => "unknown",
            });
        }
        match self.model.term().node(node).op() {
            Operator::Universal(
                Universal::Unit { kind, .. }
                | Universal::Anon { kind }
                | Universal::Apply { kind }
                | Universal::Bind { kind, .. }
                | Universal::Lit { kind, .. }
                | Universal::Region { kind }
                | Universal::Phase { kind }
                | Universal::Hole { kind },
            ) => Datum::text(kind.clone()),
            Operator::Universal(u) => Datum::text(u.tag()),
            Operator::Adapter(a) => Datum::text(a.name.clone()),
        }
    }

    fn name(&self, node: NodeId) -> Datum {
        let n = self.model.term().node(node);
        if matches!(n.op(), Operator::Adapter(a) if a.lang == markup::LANG && a.name == "spread") {
            return Datum::Unknown;
        }
        match (n.name(), n.op()) {
            (Some(s), _) => Datum::text(s),
            // frob:ticket 01M4XJMM949EHC6X13TYJPYE5V
            (None, Operator::Universal(Universal::Comment { text })) => {
                directive_name(text).map_or(Datum::Absent, Datum::text)
            }
            (None, Operator::Universal(Universal::Ref { name })) => Datum::text(name.clone()),
            (None, _) => Datum::Absent,
        }
    }

    /// The `text` of a literal, comment or reference, borrowed from the model without a copy.
    ///
    /// frob:ticket 01M5C7AA29V08HTNZM0BA2A6ST
    pub(crate) fn text_str(&self, node: NodeId) -> Option<&'a str> {
        match self.model.term().node(node).op() {
            Operator::Universal(
                Universal::Lit { lexeme: s, .. }
                | Universal::Comment { text: s }
                | Universal::Ref { name: s },
            ) => Some(s),
            _ => None,
        }
    }

    /// The node's tokens as the adapter read them from the syntax tree (comments and docstrings
    /// left out, layout normalized); the text as written for a node the adapter did not stamp.
    // frob:ticket 01M9B4YF6VX3T222FS27WVNT4P
    fn code(&self, node: NodeId) -> Datum {
        match self
            .model
            .term()
            .node(node)
            .attrs()
            .get_str(gob_ir::CODE_ATTR)
        {
            Some(code) => Datum::text(code),
            None => self.text(node),
        }
    }

    fn text(&self, node: NodeId) -> Datum {
        match self.model.term().node(node).op() {
            Operator::Universal(Universal::Lit { lexeme, .. }) => Datum::text(lexeme.clone()),
            Operator::Universal(Universal::Comment { text }) => Datum::text(text.clone()),
            Operator::Universal(Universal::Ref { name }) => Datum::text(name.clone()),
            Operator::Universal(Universal::Unit { kind, .. }) if kind == "section" => {
                self.heading_text(node)
            }
            _ => self.slice(node).map_or(Datum::Unknown, Datum::text),
        }
    }

    /// The heading text of a markdown `section` unit: the literal inside its `sig` facet.
    fn heading_text(&self, node: NodeId) -> Datum {
        let term = self.model.term();
        let lit = term.node(node).children().iter().find_map(|&c| {
            let sig = term.node(c);
            if sig.attrs().get_str(gob_ir::reserved::FACET) != Some("sig") {
                return None;
            }
            sig.children()
                .iter()
                .find_map(|&l| match term.node(l).op() {
                    Operator::Universal(Universal::Lit { lexeme, .. }) => Some(lexeme.clone()),
                    _ => None,
                })
        });
        lit.map_or(Datum::Unknown, Datum::text)
    }

    /// `public` and `exported` read the `visibility` attribute; an adapter that does not provide
    /// attributes completely (`ir.attrs_provided = false`) cannot say "not public".
    fn visibility(&self, node: NodeId) -> Datum {
        let term = self.model.term();
        match term.node(node).attrs().get_str("visibility") {
            Some(v) => Datum::Known(Scalar::Bool(v == "public")),
            None => match term
                .node(term.root())
                .attrs()
                .get(gob_ir::reserved::ATTRS_PROVIDED)
            {
                Some(AttrValue::Bool(false)) => Datum::Unknown,
                _ => Datum::Known(Scalar::Bool(false)),
            },
        }
    }

    fn markup(&self, node: NodeId, field: &str) -> Datum {
        if let Some(e) = markup::element(self.model, node) {
            return match field {
                "tag" => e.tag.map_or(Datum::Unknown, Datum::text),
                _ => Datum::Absent,
            };
        }
        let term = self.model.term();
        let is_spread = match term.node(node).op() {
            Operator::Adapter(a) if a.lang == markup::LANG && a.name == "attribute" => false,
            Operator::Adapter(a) if a.lang == markup::LANG && a.name == "spread" => true,
            _ => return Datum::Absent,
        };
        match field {
            "spread" => Datum::Known(Scalar::Bool(is_spread)),
            "value" => {
                let attr = markup::Attribute {
                    node,
                    name: term.node(node).name().map(str::to_owned),
                    value: term.node(node).children().first().copied(),
                    status: if is_spread {
                        gob_ir::Status::May
                    } else {
                        gob_ir::Status::Must
                    },
                };
                datum_of_const(&markup::attribute_value(self.model, &attr))
            }
            _ => Datum::Absent,
        }
    }

    // frob:ticket 01M70SK0DAGN0D4YF323K1AD1Y
    /// Style fields; a declaration's `value` is its raw value text (`z-index: 77` reads `77`).
    fn style(&self, node: NodeId, field: &str) -> Datum {
        let n = self.model.term().node(node);
        match (field, n.op()) {
            ("selector", Operator::Universal(Universal::Unit { kind, .. }))
                if kind == style::STYLE_RULE =>
            {
                n.name().map_or(Datum::Unknown, Datum::text)
            }
            ("prelude", Operator::Universal(Universal::Unit { kind, .. }))
                if kind == style::AT_RULE =>
            {
                Datum::text(n.attrs().get_str(style::PRELUDE).unwrap_or_default())
            }
            ("property", Operator::Adapter(a)) if a.lang == style::LANG => {
                n.name().map_or(Datum::Unknown, Datum::text)
            }
            ("important", Operator::Adapter(a)) if a.lang == style::LANG => {
                Datum::Known(Scalar::Bool(matches!(
                    n.attrs().get(style::IMPORTANT),
                    Some(AttrValue::Bool(true))
                )))
            }
            ("value", Operator::Adapter(a)) if a.lang == style::LANG && a.name == "declaration" => {
                n.attrs()
                    .get_str(style::RAW)
                    .map_or(Datum::Absent, Datum::text)
            }
            ("raw", _) => n
                .attrs()
                .get_str(style::RAW)
                .map_or(Datum::Absent, Datum::text),
            _ => Datum::Absent,
        }
    }

    /// The callee of a call as written: the spelled name of the head `ref`.
    fn callee(&self, node: NodeId) -> Option<String> {
        let term = self.model.term();
        let n = term.node(node);
        if !matches!(n.op(), Operator::Universal(Universal::Apply { kind }) if matches!(kind.as_str(), "call" | "method"))
        {
            return None;
        }
        let head = *n.children().first()?;
        match term.node(head).op() {
            Operator::Universal(Universal::Ref { name }) => Some(name.clone()),
            _ => None,
        }
    }
}
