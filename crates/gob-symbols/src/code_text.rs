//! The tokens of a syntax node as one normalized line, for rules that match on call and function
//! shape.
//!
//! A rule that matches a regex over a node's source text is escaped by any layout change: a space
//! around a dot, a line break inside the parentheses, a comment between two tokens, a backslash
//! continuation. [`code_of`] reads the syntax tree instead: it visits the leaf tokens of a node
//! in order, leaves out comments, line continuations and whatever else the adapter marks as
//! skipped (a docstring), keeps one string literal as one token, and joins the tokens with a
//! single space only where two words would otherwise run together. Two spellings of the same
//! tokens give the same text.

// frob:ticket 01M9B4YF6VX3T222FS27WVNT4P

use tree_sitter::Node;

/// What an adapter decides about a node while its tokens are read.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Token {
    /// The node is read through its children (or is a leaf token).
    Walk,
    /// The whole node is one token (a string literal), kept as written.
    Atom,
    /// The node and everything under it is left out (a comment, a docstring).
    Skip,
}

/// Whether a character belongs to a word-like token end, where two tokens need a space between.
// frob:ticket 01M9B4YF6VX3T222FS27WVNT4P
fn word_char(c: char) -> bool {
    c.is_alphanumeric() || matches!(c, '_' | '"' | '\'' | '`' | '$')
}

/// Appends `tok` to `out`, after a space when both sides are word-like.
// frob:ticket 01M9B4YF6VX3T222FS27WVNT4P
fn push_token(out: &mut String, tok: &str) {
    let (Some(last), Some(first)) = (out.chars().next_back(), tok.chars().next()) else {
        out.push_str(tok);
        return;
    };
    if word_char(last) && word_char(first) {
        out.push(' ');
    }
    out.push_str(tok);
}

/// The normalized token text of `n` in `text`; `classify` says how each node is read.
// frob:ticket 01M9B4YF6VX3T222FS27WVNT4P
pub(crate) fn code_of(text: &str, n: Node<'_>, classify: impl Fn(Node<'_>) -> Token) -> String {
    let mut out = String::new();
    let mut stack = vec![n];
    while let Some(x) = stack.pop() {
        match classify(x) {
            Token::Skip => {}
            Token::Atom => push_token(&mut out, &text[x.start_byte()..x.end_byte()]),
            Token::Walk if x.child_count() == 0 => {
                push_token(&mut out, &text[x.start_byte()..x.end_byte()]);
            }
            Token::Walk => {
                let mut c = x.walk();
                let kids: Vec<Node<'_>> = x.children(&mut c).collect();
                stack.extend(kids.into_iter().rev());
            }
        }
    }
    out
}
