//! The shape of the first argument of a Python call: the parsed argument, not its source text.
//!
//! A rule that asks "is this SQL built from an f-string" must not grep the call text: the query is
//! often bound to a name first (`q = f"..."; cur.execute(q)`), and the string prefix may be
//! `F`, `rf` or `Rb`. [`arg_shape`] parses the file, finds the call by its byte range, and
//! classifies its first positional argument, following a bare name through the one assignment that
//! binds it in the enclosing function.

// frob:ticket 01M9R5PJ9Y40SNB0SEHK8D5ETZ

use std::cell::RefCell;

use gob_languages::{Language, ParseLimits, ParseResult, ParsedTree, parse};
use tree_sitter::Node;

use crate::tree_text::text;

/// Deepest chain of names and wrappers followed while classifying one argument.
const MAX_DEPTH: usize = 6;

thread_local! {
    /// The last file parsed on this thread: a rule asks about many calls of one file in a row.
    static LAST: RefCell<Option<ParsedTree>> = const { RefCell::new(None) };
}

/// The shape of the first positional argument of the Python call spanning bytes `start..end` of
/// `source`: `fstring` (an f-string with a substitution, any prefix case), `percent` (`"..." % x`),
/// `format` (`"...".format(x)`), `concat` (`"..." + x`), `literal` (a plain string) or `other`.
/// `None` when the file is not Python, does not parse, or no call spans exactly those bytes.
// frob:ticket 01M9R5PJ9Y40SNB0SEHK8D5ETZ
pub fn arg_shape(language: &str, source: &str, start: usize, end: usize) -> Option<&'static str> {
    if language != "python" {
        return None;
    }
    LAST.with(|cell| {
        let mut slot = cell.borrow_mut();
        if slot.as_ref().is_none_or(|t| &*t.text != source) {
            *slot = match parse(Language::Python, source, &ParseLimits::default()) {
                ParseResult::Parsed(t) => Some(t),
                ParseResult::Unresolved(_) => None,
            };
        }
        let tree = slot.as_ref()?;
        let call = find_call(tree.root(), start, end)?;
        let args = call.child_by_field_name("arguments")?;
        let mut c = args.walk();
        let first = args
            .named_children(&mut c)
            .find(|a| !matches!(a.kind(), "keyword_argument" | "comment"))?;
        Some(shape(&tree.text, first, 0))
    })
}

/// The `call` node spanning exactly `start..end`.
fn find_call(root: Node<'_>, start: usize, end: usize) -> Option<Node<'_>> {
    let mut n = root.descendant_for_byte_range(start, end)?;
    loop {
        if n.kind() == "call" && n.start_byte() == start && n.end_byte() == end {
            return Some(n);
        }
        n = n.parent()?;
        if n.start_byte() > start || n.end_byte() < end {
            return None;
        }
    }
}

fn shape(src: &str, n: Node<'_>, depth: usize) -> &'static str {
    if depth > MAX_DEPTH {
        return "other";
    }
    match n.kind() {
        "parenthesized_expression" => n
            .named_child(0)
            .map_or("other", |c| shape(src, c, depth + 1)),
        "string" | "concatenated_string" => string_shape(n),
        "binary_operator" => binary_shape(src, n, depth),
        "call" => {
            let is_format = n.child_by_field_name("function").is_some_and(|f| {
                f.kind() == "attribute"
                    && f.child_by_field_name("attribute")
                        .is_some_and(|a| text(src, a) == "format")
                    && f.child_by_field_name("object").is_some_and(is_string)
            });
            if is_format { "format" } else { "other" }
        }
        "identifier" => bound_shape(src, n, depth),
        _ => "other",
    }
}

fn is_string(n: Node<'_>) -> bool {
    matches!(n.kind(), "string" | "concatenated_string")
}

/// `fstring` when any part of the string has a substitution (whatever the prefix case), else `literal`.
fn string_shape(n: Node<'_>) -> &'static str {
    let mut stack = vec![n];
    while let Some(s) = stack.pop() {
        let mut c = s.walk();
        for ch in s.children(&mut c) {
            match ch.kind() {
                "interpolation" => return "fstring",
                "string" => stack.push(ch),
                _ => {}
            }
        }
    }
    "literal"
}

fn binary_shape(src: &str, n: Node<'_>, depth: usize) -> &'static str {
    let Some(op) = n.child_by_field_name("operator") else {
        return "other";
    };
    let (Some(l), Some(r)) = (
        n.child_by_field_name("left"),
        n.child_by_field_name("right"),
    ) else {
        return "other";
    };
    match text(src, op) {
        "%" if string_like(src, l, depth) => "percent",
        "+" => {
            let (ls, rs) = (operand(src, l, depth), operand(src, r, depth));
            match (ls, rs) {
                ("literal", "literal") => "literal",
                ("literal" | "fstring" | "concat", _) | (_, "literal" | "fstring" | "concat") => {
                    "concat"
                }
                _ => "other",
            }
        }
        _ => "other",
    }
}

/// The shape of a `+` operand: a string, a nested concatenation, or `other`.
fn operand(src: &str, n: Node<'_>, depth: usize) -> &'static str {
    shape(src, n, depth + 1)
}

fn string_like(src: &str, n: Node<'_>, depth: usize) -> bool {
    matches!(
        shape(src, n, depth + 1),
        "literal" | "fstring" | "concat" | "format"
    )
}

/// The shape of a name through the one assignment that binds it in its function (or module).
/// Two plain assignments, or a binding that is not an assignment (a parameter, a loop variable),
/// give `other`; a `+=` onto a string-built name gives `concat`.
fn bound_shape(src: &str, name: Node<'_>, depth: usize) -> &'static str {
    let ident = text(src, name);
    let mut scope = name.parent();
    while let Some(s) = scope {
        if matches!(s.kind(), "function_definition" | "module") {
            break;
        }
        scope = s.parent();
    }
    let Some(scope) = scope else {
        return "other";
    };
    let mut plain: Vec<Node<'_>> = Vec::new();
    let mut augmented = false;
    let mut opaque = false;
    let mut stack = vec![scope];
    while let Some(n) = stack.pop() {
        let mut c = n.walk();
        for ch in n.children(&mut c) {
            match ch.kind() {
                // A nested scope binds its own names.
                "function_definition" | "class_definition" | "lambda" => {}
                "assignment" => {
                    let left = ch.child_by_field_name("left");
                    if left.is_some_and(|l| l.kind() == "identifier" && text(src, l) == ident) {
                        match ch.child_by_field_name("right") {
                            Some(r) => plain.push(r),
                            None => opaque = true,
                        }
                    } else if left.is_some_and(|l| binds(src, l, ident)) {
                        opaque = true;
                    }
                    stack.push(ch);
                }
                "augmented_assignment" => {
                    let left = ch.child_by_field_name("left");
                    if left.is_some_and(|l| l.kind() == "identifier" && text(src, l) == ident) {
                        augmented = true;
                    }
                    stack.push(ch);
                }
                "for_statement" | "with_item" | "named_expression" | "as_pattern" => {
                    if binds_in(src, ch, ident) {
                        opaque = true;
                    }
                    stack.push(ch);
                }
                _ => stack.push(ch),
            }
        }
    }
    if scope.kind() == "function_definition" && is_parameter(src, scope, ident) {
        return "other";
    }
    match (plain.len(), augmented, opaque) {
        (1, true, false) => {
            let base = shape(src, plain[0], depth + 1);
            if matches!(
                base,
                "literal" | "fstring" | "concat" | "format" | "percent"
            ) {
                "concat"
            } else {
                "other"
            }
        }
        (1, false, false) => shape(src, plain[0], depth + 1),
        _ => "other",
    }
}

/// True when the assignment target `l` (a tuple or list pattern) binds `ident`.
fn binds(src: &str, l: Node<'_>, ident: &str) -> bool {
    let mut stack = vec![l];
    while let Some(n) = stack.pop() {
        if n.kind() == "identifier" && text(src, n) == ident {
            return true;
        }
        let mut c = n.walk();
        stack.extend(n.named_children(&mut c));
    }
    false
}

fn binds_in(src: &str, n: Node<'_>, ident: &str) -> bool {
    n.child_by_field_name("left")
        .or_else(|| n.child_by_field_name("name"))
        .or_else(|| n.child_by_field_name("alias"))
        .is_some_and(|l| binds(src, l, ident))
}

fn is_parameter(src: &str, func: Node<'_>, ident: &str) -> bool {
    func.child_by_field_name("parameters")
        .is_some_and(|p| binds(src, p, ident))
}

#[cfg(test)]
mod tests {
    use super::arg_shape;

    // frob:ticket 01M9R5PJ9Y40SNB0SEHK8D5ETZ
    // frob:tests crates/gob-symbols/src/arg_shape.rs::arg_shape
    fn shape_of(src: &str, needle: &str) -> Option<&'static str> {
        let start = src.find(needle).expect("needle");
        arg_shape("python", src, start, start + needle.len())
    }

    // frob:ticket 01M9R5PJ9Y40SNB0SEHK8D5ETZ
    // frob:tests crates/gob-symbols/src/arg_shape.rs::arg_shape
    #[test]
    fn inline_arguments_are_classified_by_their_parse() {
        let cases = [
            ("cur.execute(f\"select {x}\")", "fstring"),
            ("cur.execute(F'select {x}')", "fstring"),
            ("cur.execute(rf\"select {x}\")", "fstring"),
            ("cur.execute(f\"select 1\")", "literal"),
            ("cur.execute(\"select %s\" % x)", "percent"),
            ("cur.execute(\"select {}\".format(x))", "format"),
            ("cur.execute(\"select \" + x)", "concat"),
            ("cur.execute(\"select %s\", (x,))", "literal"),
            ("cur.execute(build(x))", "other"),
        ];
        for (call, want) in cases {
            assert_eq!(shape_of(call, call), Some(want), "{call}");
        }
    }

    // frob:ticket 01M9R5PJ9Y40SNB0SEHK8D5ETZ
    // frob:tests crates/gob-symbols/src/arg_shape.rs::arg_shape
    #[test]
    fn a_name_is_followed_through_its_single_assignment() {
        let src = "def f(cur, x):\n    q = f'select {x}'\n    cur.execute(q)\n";
        assert_eq!(shape_of(src, "cur.execute(q)"), Some("fstring"));
        let twice =
            "def f(cur, x):\n    q = f'select {x}'\n    q = 'select 1'\n    cur.execute(q)\n";
        assert_eq!(shape_of(twice, "cur.execute(q)"), Some("other"));
        let grown = "def f(cur, x):\n    q = 'select '\n    q += x\n    cur.execute(q)\n";
        assert_eq!(shape_of(grown, "cur.execute(q)"), Some("concat"));
        let param = "def f(cur, q):\n    cur.execute(q)\n";
        assert_eq!(shape_of(param, "cur.execute(q)"), Some("other"));
    }

    // frob:ticket 01M9R5PJ9Y40SNB0SEHK8D5ETZ
    // frob:tests crates/gob-symbols/src/arg_shape.rs::arg_shape
    #[test]
    fn other_languages_and_missing_calls_give_nothing() {
        assert_eq!(arg_shape("rust", "f(1)", 0, 4), None);
        assert_eq!(arg_shape("python", "f(1)", 0, 3), None);
    }
}
