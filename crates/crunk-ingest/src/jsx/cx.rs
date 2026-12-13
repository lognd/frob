//! The view of one folded source the extractors share: the model, the text and line numbers.

// frob:ticket 01M43ARYFVG86PAGGM78JGRZY3

use gob_ir::{Location, Model, NodeId, Operator, Universal};

/// A folded source and its text.
pub(super) struct Cx<'a> {
    /// The folded file.
    pub model: &'a Model,
    /// The file text the model's ranges address.
    pub src: &'a str,
    /// Line starts of `src`.
    pub lines: gob_text::LineIndex,
}

impl<'a> Cx<'a> {
    /// A view over `model` and `src`.
    // frob:ticket 01M9Q0TXB7JSX7T2YJN19JZKYP
    pub(super) fn new(model: &'a Model, src: &'a str) -> Self {
        Self {
            model,
            src,
            lines: gob_text::LineIndex::new(src).unwrap_or_default(),
        }
    }

    /// The byte range of `id` in the source, when it has a text location.
    pub(super) fn range(&self, id: NodeId) -> Option<(usize, usize)> {
        match self.model.term().node(id).location() {
            Location::Text { range, .. } => {
                let (s, e) = (
                    usize::try_from(u32::from(range.start())).ok()?,
                    usize::try_from(u32::from(range.end())).ok()?,
                );
                (s <= e && e <= self.src.len()).then_some((s, e))
            }
            _ => None,
        }
    }

    /// The 1-based line `id` starts on (1 without a location).
    // frob:ticket 01M9Q0TXB7JSX7T2YJN19JZKYP
    pub(super) fn line(&self, id: NodeId) -> u32 {
        self.range(id).map_or(1, |(s, _)| self.lines.line_at(s))
    }

    /// The children of `id`.
    pub(super) fn kids(&self, id: NodeId) -> &'a [NodeId] {
        self.model.term().node(id).children()
    }

    /// The operator of `id`.
    pub(super) fn op(&self, id: NodeId) -> &'a Operator {
        self.model.term().node(id).op()
    }

    /// `(kind, lexeme)` when `id` is a `lit`.
    pub(super) fn lit(&self, id: NodeId) -> Option<(&'a str, &'a str)> {
        match self.op(id) {
            Operator::Universal(Universal::Lit { kind, lexeme }) => Some((kind, lexeme)),
            _ => None,
        }
    }

    /// The name when `id` is a `ref`.
    pub(super) fn reference(&self, id: NodeId) -> Option<&'a str> {
        match self.op(id) {
            Operator::Universal(Universal::Ref { name }) => Some(name),
            _ => None,
        }
    }

    /// True when `id` is `apply(op)` whose head is the `lit(op, lexeme)` operator `lexeme`.
    pub(super) fn is_op(&self, id: NodeId, lexeme: &str) -> bool {
        matches!(self.op(id), Operator::Universal(Universal::Apply { kind }) if kind == "op")
            && self
                .kids(id)
                .first()
                .and_then(|&h| self.lit(h))
                .is_some_and(|(kind, lex)| kind == "op" && lex == lexeme)
    }

    /// True when `id` is the adapter node `typescript.<name>` (a syntax shape the folder kept).
    pub(super) fn is_adapter(&self, id: NodeId, name: &str) -> bool {
        matches!(self.op(id), Operator::Adapter(a) if a.name == name)
    }
}
