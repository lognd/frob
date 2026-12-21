//! Names a file binds only to function literals (ticket 01MA0FFNWXTWX4HR2Q4D11N3R9).
//!
//! A call through a local value (`f()` where `f` is a parameter, a `let` or a closure parameter)
//! has no target in the call graph (`GapReason::LocalValue`). When the value is a closure, lambda
//! or arrow function written in the same file, its body is analysed where it is written, so the
//! call adds nothing unknown. The same holds for an alias of a name that is not a local value
//! (`let f = std::fs::remove_file;`, `w = os.system`, `o = open`): the import resolution and the
//! function-value edges already follow it. [`literal_function_names`] lists the names for which
//! that holds for every binding of the name in the file: each binding is a `let` / assignment /
//! declarator whose value is a function literal, or a name or path whose root is itself such a
//! name or no local value at all. A name also bound by a parameter, a pattern, a loop variable or
//! an assignment of any other value is not listed, so a call through it stays unknown. The test is
//! by name over the whole file: shadowing can only drop a name from the list, never add one.
//! [`literal_functions`] is the scoped form: a call is judged by the bindings of its own function,
//! closure or lambda scopes, so a parameter `f` elsewhere in the file does not undecide a local `f`.
//! [`LiteralFunctions::decides_in_crate`] also decides a parameter of a private Rust function whose
//! every call in the file passes a closure literal or a path (see `private_params`).
//! Languages other than Rust, Python and the TypeScript family list nothing.

// frob:ticket 01MA0FFNWXTWX4HR2Q4D11N3R9

use std::collections::{BTreeMap, BTreeSet};

use gob_languages::{Language, ParseLimits, ParseResult, parse};
use tree_sitter::Node;

use crate::tree_text::text;

/// What the bindings of one name seen so far hold.
#[derive(Default)]
pub(crate) struct Seen {
    /// Some binding is a parameter, a pattern or a value that is neither a literal nor an alias.
    pub(crate) opaque: bool,
    /// Some binding is a plain function parameter (`f` of `fn a(f: F)`); decided only by the
    /// parameter rule, never by the whole-file answer.
    pub(crate) param: bool,
    /// The root names of the paths some binding aliases (`g` of `let f = g;`, `std` of
    /// `let f = std::fs::remove_file;`).
    pub(crate) aliases: BTreeSet<String>,
    /// How many bindings (other than a plain parameter) the scope makes of the name.
    pub(crate) events: usize,
    /// The 1-based line span of the value of the last `let` of the name.
    pub(crate) init: Option<(usize, usize)>,
}

impl Seen {
    /// Whether `line` reads the name inside the value of its only binding in the scope (`let f =
    /// f();`): a `let` binds after its value, so the name there is the outer one.
    // frob:ticket 01MAD2C92MF34K12STQ9ZB3NXB
    pub(crate) fn reads_outer_at(&self, line: usize) -> bool {
        self.events == 1
            && !self.param
            && self.aliases.is_empty()
            && self.init.is_some_and(|(a, b)| a <= line && line <= b)
    }
}

/// The bindings of every name of the file.
pub(crate) type Bindings = BTreeMap<String, Seen>;

/// What a binding's value is.
enum Value {
    /// A closure, lambda or arrow function: its body is in the file.
    Literal,
    /// A name or path, by its root name: decided when the root is not itself a local value.
    Alias(String),
    /// Anything else.
    Opaque,
}

/// The value node kinds of a language: function literals and name or path expressions.
struct Kinds {
    literal: &'static [&'static str],
    alias: &'static [&'static str],
    /// Assignment targets that read names instead of binding them.
    place: &'static [&'static str],
}

const RUST: Kinds = Kinds {
    literal: &["closure_expression"],
    alias: &["identifier", "scoped_identifier"],
    place: &["index_expression", "field_expression"],
};
const PYTHON: Kinds = Kinds {
    literal: &["lambda"],
    alias: &["identifier", "attribute"],
    place: &["attribute", "subscript"],
};
const SCRIPT: Kinds = Kinds {
    literal: &["arrow_function", "function_expression", "function"],
    alias: &["identifier", "member_expression"],
    place: &["member_expression", "subscript_expression"],
};

/// The names `source` binds only to function literals, or to aliases of names that are not local
/// values (an item, an import, a builtin); empty when the language is not read or the file does
/// not parse.
// frob:ticket 01MA0FFNWXTWX4HR2Q4D11N3R9
#[must_use]
pub fn literal_function_names(language: &str, source: &str) -> BTreeSet<String> {
    let Some(lang) = parser_language(language) else {
        return BTreeSet::new();
    };
    let ParseResult::Parsed(tree) = parse(lang, source, &ParseLimits::default()) else {
        return BTreeSet::new();
    };
    let mut seen = Bindings::new();
    let mut stack = vec![tree.root()];
    while let Some(n) = stack.pop() {
        bindings_at(lang, &tree.text, n, &mut seen);
        let mut c = n.walk();
        stack.extend(n.children(&mut c));
    }
    seen.keys()
        .filter(|name| decided(&seen, name, &mut BTreeSet::new()))
        .cloned()
        .collect()
}

/// The function-like scopes of a file and what each binds: a call through `f` at a line is decided
/// by the bindings of `f` in the scopes that hold the line, not by every `f` of the file.
// frob:ticket 01MA3XCEY692ZD9GCT9QWTAZKM
#[derive(Default)]
pub struct LiteralFunctions {
    /// Every binding of the file, the whole-file answer of [`literal_function_names`].
    file: Bindings,
    /// Each function, method, closure or lambda: its 1-based line span and its own bindings
    /// (those of a nested scope belong to the nested one).
    scopes: Vec<(usize, usize, Bindings)>,
    /// A parameter of a private Rust function every call of which passes a closure literal or a
    /// path: keyed by the function's 1-based line span and the parameter name, holding the
    /// function's name; `None` when some caller defeats the rule.
    params: BTreeMap<(usize, usize, String), Option<String>>,
    /// The functions a caller analysis may judge, by 1-based line span.
    sigs: Vec<((usize, usize), crate::arg_flow::FnSig)>,
}

impl LiteralFunctions {
    /// The scopes holding 1-based `line` that bind `name`, with their spans and bindings.
    pub(crate) fn scopes_binding<'a>(
        &'a self,
        name: &'a str,
        line: usize,
    ) -> impl Iterator<Item = (usize, usize, &'a Bindings)> + 'a {
        self.scopes
            .iter()
            .filter(move |(from, to, b)| *from <= line && line <= *to && b.contains_key(name))
            .map(|(from, to, b)| (*from, *to, b))
    }

    /// The functions a caller analysis may judge.
    pub(crate) fn sigs(&self) -> &[((usize, usize), crate::arg_flow::FnSig)] {
        &self.sigs
    }

    /// Whether a call through `name` on 1-based `line` is decided: in the scopes holding the line
    /// that bind `name`, every binding is a literal or an alias of a decided name; with none of
    /// them binding it, the whole-file answer.
    // frob:ticket 01MA3XCEY692ZD9GCT9QWTAZKM
    #[must_use]
    pub fn decides(&self, name: &str, line: usize) -> bool {
        self.decides_at(name, line, &|_| true, &mut BTreeSet::new())
    }

    /// Like [`Self::decides`], and a parameter of a private function is decided too when every
    /// call of the function in this file passes a closure literal or a path (a fn item), the
    /// function is named nowhere else in the file (no value reference, no macro, one definition)
    /// and `escapes(function name)` is false: no module below this file names it.
    // frob:ticket 01MA45A8MS3CMK5RSMFZ087QGP
    #[must_use]
    pub fn decides_in_crate(
        &self,
        name: &str,
        line: usize,
        escapes: &dyn Fn(&str) -> bool,
    ) -> bool {
        self.decides_at(name, line, escapes, &mut BTreeSet::new())
    }

    // frob:ticket 01MAD2C92MF34K12STQ9ZB3NXB
    fn decides_at<'a>(
        &'a self,
        name: &'a str,
        line: usize,
        escapes: &dyn Fn(&str) -> bool,
        visiting: &mut BTreeSet<&'a str>,
    ) -> bool {
        let mut bound = false;
        for (from, to, b) in self
            .scopes
            .iter()
            .filter(|(from, to, b)| *from <= line && line <= *to && b.contains_key(name))
        {
            let s = &b[name];
            if s.reads_outer_at(line) {
                continue;
            }
            bound = true;
            if s.opaque || !visiting.insert(name) {
                return false;
            }
            let by_callers = self
                .params
                .get(&(*from, *to, name.to_owned()))
                .and_then(Option::as_deref)
                .is_some_and(|f| !escapes(f));
            if s.param && !by_callers {
                visiting.remove(name);
                return false;
            }
            let all = s
                .aliases
                .iter()
                .all(|root| self.decides_at(root.as_str(), line, escapes, visiting));
            visiting.remove(name);
            if !all {
                return false;
            }
        }
        bound || decided(&self.file, name, &mut BTreeSet::new())
    }
}

/// Reads the scoped bindings of `source`; empty (nothing decided beyond the whole-file answer,
/// which is empty too) when the language is not read or the file does not parse.
// frob:ticket 01MA3XCEY692ZD9GCT9QWTAZKM
#[must_use]
pub fn literal_functions(language: &str, source: &str) -> LiteralFunctions {
    let Some(lang) = parser_language(language) else {
        return LiteralFunctions::default();
    };
    let ParseResult::Parsed(tree) = parse(lang, source, &ParseLimits::default()) else {
        return LiteralFunctions::default();
    };
    let mut out = LiteralFunctions::default();
    // (node, true when leaving it); `open` indexes the scopes the walk is inside of
    let mut stack = vec![(tree.root(), false)];
    let mut open: Vec<usize> = Vec::new();
    while let Some((n, leaving)) = stack.pop() {
        if leaving {
            open.pop();
            continue;
        }
        let scope = is_scope(lang, n.kind());
        if scope {
            out.scopes.push((
                n.start_position().row + 1,
                n.end_position().row + 1,
                Bindings::new(),
            ));
            open.push(out.scopes.len() - 1);
            stack.push((n, true));
        }
        // the bindings a node introduces belong to the innermost scope holding it
        bindings_at(lang, &tree.text, n, &mut out.file);
        if let Some(&i) = open.last() {
            bindings_at(lang, &tree.text, n, &mut out.scopes[i].2);
        }
        let mut c = n.walk();
        stack.extend(n.children(&mut c).map(|k| (k, false)));
    }
    if lang == Language::Rust {
        out.params = private_params(&tree.text, tree.root(), &out);
        out.sigs = crate::arg_flow::fn_sigs(&tree.text, tree.root());
    }
    out
}

/// The node kinds that open a scope no outer binding of a name reaches into.
fn is_scope(lang: Language, kind: &str) -> bool {
    match lang {
        Language::Rust => matches!(kind, "function_item" | "closure_expression"),
        Language::Python => matches!(kind, "function_definition" | "lambda"),
        _ => matches!(
            kind,
            "function_declaration"
                | "function_expression"
                | "function"
                | "arrow_function"
                | "method_definition"
                | "generator_function_declaration"
                | "generator_function"
        ),
    }
}

/// Whether every binding of `name` is a literal or an alias of a decided name; a name with no
/// binding in the file is decided (an item, an import, a builtin). A cycle is not decided.
fn decided<'a>(seen: &'a Bindings, name: &'a str, visiting: &mut BTreeSet<&'a str>) -> bool {
    let Some(s) = seen.get(name) else {
        return true;
    };
    if s.opaque || s.param || !visiting.insert(name) {
        return false;
    }
    let all = s
        .aliases
        .iter()
        .all(|root| decided(seen, root.as_str(), visiting));
    visiting.remove(name);
    all
}

/// The parser for an adapter language tag this module reads.
fn parser_language(language: &str) -> Option<Language> {
    Some(match language {
        "rust" => Language::Rust,
        "python" => Language::Python,
        "typescript" => Language::TypeScript,
        "tsx" => Language::Tsx,
        "javascript" => Language::JavaScript,
        "jsx" => Language::Jsx,
        _ => return None,
    })
}

/// Records the bindings node `n` introduces, by language.
fn bindings_at(lang: Language, src: &str, n: Node<'_>, seen: &mut Bindings) {
    match lang {
        Language::Rust => rust_bindings(src, n, seen),
        Language::Python => python_bindings(src, n, seen),
        _ => script_bindings(src, n, seen),
    }
}

/// Records one binding of `name` to `value`.
// frob:ticket 01MAD2C92MF34K12STQ9ZB3NXB
fn bind(seen: &mut Bindings, name: &str, value: Value) {
    let e = seen.entry(name.to_owned()).or_default();
    e.events += 1;
    match value {
        Value::Literal => {}
        Value::Alias(root) => {
            e.aliases.insert(root);
        }
        Value::Opaque => e.opaque = true,
    }
}

/// Records every identifier under `n` as an opaque binding (a parameter or a pattern).
fn bind_all_opaque(src: &str, n: Node<'_>, seen: &mut Bindings) {
    let mut stack = vec![n];
    while let Some(x) = stack.pop() {
        if is_path_position(x) {
            continue;
        }
        if x.kind() == "identifier" {
            bind(seen, text(src, x), Value::Opaque);
        }
        let mut c = x.walk();
        stack.extend(x.children(&mut c));
    }
}

/// Whether `x` names a path or a variant inside a pattern, so it reads a name instead of binding
/// one: a `scoped_identifier` (`Operator::Hole`) or the type of a tuple-struct or struct pattern
/// (`Some` of `Some(v)`). Only the identifiers inside the parentheses or braces bind.
// frob:ticket 01MA3WD0MYGQ7GS70DPXHY6MP9
fn is_path_position(x: Node<'_>) -> bool {
    x.kind() == "scoped_identifier"
        || x.parent().is_some_and(|p| {
            matches!(p.kind(), "tuple_struct_pattern" | "struct_pattern")
                && p.child_by_field_name("type") == Some(x)
        })
}

/// What `value` is under the language's `kinds`; a path's root is its leftmost identifier.
fn classify(src: &str, value: Option<Node<'_>>, kinds: &Kinds) -> Value {
    let Some(v) = value else {
        return Value::Opaque;
    };
    if kinds.literal.contains(&v.kind()) {
        return Value::Literal;
    }
    if !kinds.alias.contains(&v.kind()) {
        return Value::Opaque;
    }
    let mut root = v;
    while root.kind() != "identifier" {
        match root.named_child(0) {
            Some(c) => root = c,
            // `crate::x`, `self.f`: rooted in no local value
            None => return Value::Alias(String::new()),
        }
    }
    Value::Alias(text(src, root).to_owned())
}

/// A binding of `target` to `value`: a single identifier is classified, a pattern is opaque. An
/// assignment to an element or a field (`v[at(i)] = x`, `s.f = x`) binds no name: the names in its
/// target are read, not introduced.
fn bind_target(
    src: &str,
    target: Node<'_>,
    value: Option<Node<'_>>,
    kinds: &Kinds,
    seen: &mut Bindings,
) {
    if target.kind() == "identifier" {
        bind(seen, text(src, target), classify(src, value, kinds));
    } else if !kinds.place.contains(&target.kind()) {
        bind_all_opaque(src, target, seen);
    }
}

/// Rust: `let f = |..| ..;` is literal and `let f = g;` an alias; parameters, closure parameters,
/// patterns of `for` / `if let` / `match`, and any other value are opaque.
// frob:ticket 01MAD2C92MF34K12STQ9ZB3NXB
fn rust_bindings(src: &str, n: Node<'_>, seen: &mut Bindings) {
    match n.kind() {
        "let_declaration" => {
            if let Some(p) = n.child_by_field_name("pattern") {
                let value = n.child_by_field_name("value");
                bind_target(src, p, value, &RUST, seen);
                let alone = n
                    .prev_sibling()
                    .is_none_or(|x| x.end_position().row < n.start_position().row)
                    && n.next_sibling()
                        .is_none_or(|x| x.start_position().row > n.end_position().row);
                if let (Some(v), "identifier", true) = (value, p.kind(), alone) {
                    let span = (v.start_position().row + 1, v.end_position().row + 1);
                    if let Some(e) = seen.get_mut(text(src, p)) {
                        e.init = Some(span);
                    }
                }
            }
        }
        "assignment_expression" => {
            if let Some(l) = n.child_by_field_name("left") {
                bind_target(src, l, n.child_by_field_name("right"), &RUST, seen);
            }
        }
        "closure_parameters" => bind_all_opaque(src, n, seen),
        "parameter" => {
            if let Some(p) = n.child_by_field_name("pattern") {
                match param_name(src, p) {
                    Some(name) => seen.entry(name.to_owned()).or_default().param = true,
                    None => bind_all_opaque(src, p, seen),
                }
            }
        }
        _ => {
            if let Some(p) = n.child_by_field_name("pattern") {
                bind_all_opaque(src, p, seen);
            }
        }
    }
}

/// The name a function parameter's pattern binds when it binds exactly one (`f`, `mut f`).
pub(crate) fn param_name<'s>(src: &'s str, p: Node<'_>) -> Option<&'s str> {
    match p.kind() {
        "identifier" => Some(text(src, p)),
        "mut_pattern" => {
            let mut c = p.walk();
            let mut ids = p
                .named_children(&mut c)
                .filter(|k| k.kind() == "identifier");
            let one = ids.next()?;
            ids.next().is_none().then(|| text(src, one))
        }
        _ => None,
    }
}

/// Attribute text prefixes a function may carry and still be decided by its callers: anything else
/// (`cfg`, `test`, `no_mangle`, `export_name`, macros) could add callers or definitions the file
/// does not show.
pub(crate) const PLAIN_ATTRIBUTES: &[&str] = &[
    "#[inline",
    "#[must_use",
    "#[allow",
    "#[expect",
    "#[warn",
    "#[deny",
    "#[track_caller",
    "#[cold",
    "#[doc",
];

/// A parameter of a private Rust function whose every call in the file passes a closure literal
/// (or a reference to one) or a name or path no local value binds: its function's name, else
/// `None`. Fails closed: a function that is `pub` (any visibility), a trait item, defined twice, or
/// attributed beyond [`PLAIN_ATTRIBUTES`]; any occurrence of its name that is not the callee of
/// a call (a value reference, a macro token, a re-export); a method called without its receiver
/// shape; an argument that is not a literal or a path.
// frob:ticket 01MA45A8MS3CMK5RSMFZ087QGP
fn private_params(
    src: &str,
    root: Node<'_>,
    file: &LiteralFunctions,
) -> BTreeMap<(usize, usize, String), Option<String>> {
    let mut fns: Vec<Node<'_>> = Vec::new();
    let mut spelled: BTreeMap<&str, Vec<Node<'_>>> = BTreeMap::new();
    let mut stack = vec![root];
    while let Some(n) = stack.pop() {
        match n.kind() {
            "function_item" => fns.push(n),
            "identifier" | "field_identifier" if names_something_else(src, n, file) => {}
            "identifier" | "field_identifier" => spelled.entry(text(src, n)).or_default().push(n),
            _ => {}
        }
        let mut c = n.walk();
        stack.extend(n.children(&mut c));
    }
    let mut out: BTreeMap<(usize, usize, String), Option<String>> = BTreeMap::new();
    for f in &fns {
        let Some(name) = f.child_by_field_name("name").map(|n| text(src, n)) else {
            continue;
        };
        let defs = fns
            .iter()
            .filter(|g| g.child_by_field_name("name").map(|n| text(src, n)) == Some(name))
            .count();
        let calls = if defs == 1 && is_private_item(src, *f) {
            callers(
                src,
                *f,
                spelled.get(name).map_or(&[][..], Vec::as_slice),
                file,
            )
        } else {
            None
        };
        let span = (f.start_position().row + 1, f.end_position().row + 1);
        for (param, ok) in calls.unwrap_or_default() {
            let verdict = ok.then(|| name.to_owned());
            let key = (span.0, span.1, param);
            match out.get(&key) {
                Some(Some(_)) if verdict.is_none() => {
                    out.insert(key, None);
                }
                Some(_) => {}
                None => {
                    out.insert(key, verdict);
                }
            }
        }
    }
    out
}

/// Whether the attributes above `f` are all plain ones (comments are skipped).
// frob:ticket 01MA4EWRTV2GTTP7PZETJVKM2E
pub(crate) fn has_plain_attributes(src: &str, f: Node<'_>) -> bool {
    let mut prev = f.prev_named_sibling();
    while let Some(p) = prev {
        match p.kind() {
            "attribute_item" if !PLAIN_ATTRIBUTES.iter().any(|a| text(src, p).starts_with(a)) => {
                return false;
            }
            "attribute_item" | "line_comment" | "block_comment" => {}
            _ => break,
        }
        prev = p.prev_named_sibling();
    }
    true
}

/// Whether `f` sits where a free function, an inherent method or a nested function does.
// frob:ticket 01MA4EWRTV2GTTP7PZETJVKM2E
pub(crate) fn in_plain_scope(f: Node<'_>) -> bool {
    let Some(parent) = f.parent() else {
        return false;
    };
    match parent.kind() {
        "source_file" | "block" => true,
        "declaration_list" => parent.parent().is_some_and(|g| match g.kind() {
            "mod_item" => true,
            "impl_item" => g.child_by_field_name("trait").is_none(),
            _ => false,
        }),
        _ => false,
    }
}

/// Whether `f` carries a visibility modifier.
// frob:ticket 01MA4EWRTV2GTTP7PZETJVKM2E
fn has_visibility_modifier(f: Node<'_>) -> bool {
    let mut c = f.walk();
    f.children(&mut c)
        .any(|k| k.kind() == "visibility_modifier")
}

/// A free function, an inherent method or a function nested in a block, with no visibility
/// modifier and only plain attributes.
// frob:ticket 01MA4EWRTV2GTTP7PZETJVKM2E
fn is_private_item(src: &str, f: Node<'_>) -> bool {
    !has_visibility_modifier(f) && has_plain_attributes(src, f) && in_plain_scope(f)
}

/// For each plain parameter of `f`: whether every call of `f` among `uses` (the identifiers
/// spelling its name) passes a literal or path there. `None` when some use is not a call.
fn callers(
    src: &str,
    f: Node<'_>,
    uses: &[Node<'_>],
    file: &LiteralFunctions,
) -> Option<Vec<(String, bool)>> {
    let name_id = f.child_by_field_name("name")?.id();
    let params = f.child_by_field_name("parameters")?;
    let mut has_self = false;
    let mut named: Vec<(String, usize)> = Vec::new();
    let mut c = params.walk();
    for p in params.named_children(&mut c) {
        match p.kind() {
            "self_parameter" => has_self = true,
            "parameter" => {
                let at = named.len();
                if let Some(n) = p
                    .child_by_field_name("pattern")
                    .and_then(|n| param_name(src, n))
                {
                    named.push((n.to_owned(), at));
                } else {
                    named.push((String::new(), at));
                }
            }
            _ => {}
        }
    }
    let mut ok = vec![true; named.len()];
    for u in uses.iter().filter(|u| u.id() != name_id) {
        let (args, method) = call_of(*u)?;
        if method && !has_self {
            return None;
        }
        let shift = usize::from(has_self && !method);
        let mut ac = args.walk();
        let given: Vec<Node<'_>> = args
            .named_children(&mut ac)
            .filter(|k| !matches!(k.kind(), "line_comment" | "block_comment"))
            .collect();
        for (i, (_, at)) in named.iter().enumerate() {
            let passes = given
                .get(at + shift)
                .is_some_and(|a| is_literal_or_path(src, *a, file));
            ok[i] &= passes;
        }
    }
    Some(
        named
            .into_iter()
            .zip(ok)
            .filter(|((n, _), _)| !n.is_empty())
            .map(|((n, _), ok)| (n, ok))
            .collect(),
    )
}

/// Whether the identifier `n` spells its text without naming a function item: a module or path
/// qualifier (`bind::Binding`), a field declaration or initializer, or a name some scope holding
/// the line binds (a local, parameter or pattern variable that merely shares the function's name).
/// Such a spelling can neither call the function nor hand it on.
// frob:ticket 01MA3WD0MYGQ7GS70DPXHY6MP9
pub(crate) fn names_something_else(src: &str, n: Node<'_>, file: &LiteralFunctions) -> bool {
    let Some(p) = n.parent() else {
        return false;
    };
    match p.kind() {
        "mod_item" => p.child_by_field_name("name") == Some(n),
        "field_declaration" | "field_initializer" => n.kind() == "field_identifier",
        "scoped_identifier" | "scoped_type_identifier" | "scoped_use_list" => {
            p.child_by_field_name("path") == Some(n)
        }
        _ => {
            n.kind() == "identifier"
                && file
                    .scopes_binding(text(src, n), n.start_position().row + 1)
                    .next()
                    .is_some()
        }
    }
}

/// The argument list of the call whose callee is the name node `u`, and whether it is a method
/// call (`x.f(..)`); `None` when `u` is anything else.
// frob:ticket 01MA45A9AK7Y48T6X7KBT9JMYR
pub(crate) fn call_of(u: Node<'_>) -> Option<(Node<'_>, bool)> {
    let mut callee = u;
    let mut method = false;
    let parent = callee.parent()?;
    match parent.kind() {
        "field_expression" if parent.child_by_field_name("field") == Some(callee) => {
            callee = parent;
            method = true;
        }
        "scoped_identifier" if parent.child_by_field_name("name") == Some(callee) => {
            callee = parent;
        }
        "call_expression" => {}
        "generic_function" if parent.child_by_field_name("function") == Some(callee) => {}
        _ => return None,
    }
    let mut up = callee.parent()?;
    if up.kind() == "generic_function" && up.child_by_field_name("function") == Some(callee) {
        callee = up;
        up = callee.parent()?;
    }
    (up.kind() == "call_expression" && up.child_by_field_name("function") == Some(callee))
        .then(|| up.child_by_field_name("arguments").map(|a| (a, method)))
        .flatten()
}

/// Whether argument `a` is a closure literal, a name or path (or a reference to either) rooted in no
/// local value (or one the scopes holding the argument decide without the parameter rule, so a
/// forwarded parameter is not).
pub(crate) fn is_literal_or_path(src: &str, a: Node<'_>, file: &LiteralFunctions) -> bool {
    match a.kind() {
        "closure_expression" => true,
        "reference_expression" => a
            .child_by_field_name("value")
            .is_some_and(|v| is_literal_or_path(src, v, file)),
        "identifier" | "scoped_identifier" => match classify(src, Some(a), &RUST) {
            Value::Alias(root) => file.decides(&root, a.start_position().row + 1),
            _ => false,
        },
        _ => false,
    }
}

/// Python: `f = lambda ..: ..` is literal and `f = os.system` an alias; parameters, loop and
/// `with` targets and any other value are opaque.
fn python_bindings(src: &str, n: Node<'_>, seen: &mut Bindings) {
    match n.kind() {
        "assignment" => {
            if let Some(l) = n.child_by_field_name("left") {
                bind_target(src, l, n.child_by_field_name("right"), &PYTHON, seen);
            }
        }
        "named_expression" => {
            if let Some(l) = n.child_by_field_name("name") {
                bind_target(src, l, n.child_by_field_name("value"), &PYTHON, seen);
            }
        }
        "parameters" | "lambda_parameters" | "as_pattern_target" => bind_all_opaque(src, n, seen),
        "for_statement" | "for_in_clause" => {
            if let Some(l) = n.child_by_field_name("left") {
                bind_all_opaque(src, l, seen);
            }
        }
        _ => {}
    }
}

/// TypeScript and JavaScript: `const f = () => ..` or `= function ..` is literal and `= g` an
/// alias; parameters, catch and loop variables and any other value are opaque.
fn script_bindings(src: &str, n: Node<'_>, seen: &mut Bindings) {
    match n.kind() {
        "variable_declarator" => {
            if let Some(name) = n.child_by_field_name("name") {
                bind_target(src, name, n.child_by_field_name("value"), &SCRIPT, seen);
            }
        }
        "assignment_expression" => {
            if let Some(l) = n.child_by_field_name("left") {
                bind_target(src, l, n.child_by_field_name("right"), &SCRIPT, seen);
            }
        }
        "formal_parameters" => bind_all_opaque(src, n, seen),
        "arrow_function" | "catch_clause" => {
            if let Some(p) = n.child_by_field_name("parameter") {
                bind_all_opaque(src, p, seen);
            }
        }
        "for_in_statement" => {
            if let Some(l) = n.child_by_field_name("left") {
                bind_all_opaque(src, l, seen);
            }
        }
        _ => {}
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn names(lang: &str, src: &str) -> Vec<String> {
        literal_function_names(lang, src).into_iter().collect()
    }

    #[test]
    fn a_rust_closure_binding_is_literal_and_a_parameter_is_not() {
        let src = "fn a(g: fn()) { let f = |x: u8| x + 1; f(1); g(); }\n";
        assert_eq!(names("rust", src), ["f"]);
    }

    #[test]
    fn a_rust_name_also_bound_otherwise_is_not_literal() {
        let src = "fn a(f: fn()) { f(); }\nfn b() { let f = || 1; f(); }\nfn c(h: fn()) { let k = h; k(); }\n";
        assert!(names("rust", src).is_empty(), "{:?}", names("rust", src));
    }

    #[test]
    fn rust_closure_parameters_and_patterns_are_not_literal() {
        let src = "fn a() { let g = |f: fn()| f(); for h in v { h(); } }\n";
        assert_eq!(names("rust", src), ["g"]);
    }

    #[test]
    fn a_python_lambda_is_literal_and_a_parameter_is_not() {
        let src = "def a(g):\n    f = lambda: 1\n    f()\n    g()\n";
        assert_eq!(names("python", src), ["f"]);
        let src = "def a(f):\n    f()\ndef b():\n    f = lambda: 1\n";
        assert!(names("python", src).is_empty());
    }

    #[test]
    fn a_typescript_arrow_is_literal_and_a_parameter_is_not() {
        let src = "function a(g) { const f = () => 1; f(); g(); }\n";
        assert_eq!(names("typescript", src), ["f"]);
    }

    // frob:ticket 01MA0G56B6WESXD6NHGY64FP7G
    #[test]
    fn an_alias_of_an_item_is_decided_and_an_alias_of_a_parameter_is_not() {
        let src = "fn a(h: fn()) {\n    let f = std::fs::remove_file;\n    let g = helper;\n    let k = h;\n    let m = g;\n}\n";
        assert_eq!(names("rust", src), ["f", "g", "m"]);
    }

    // frob:ticket 01MA0G56B6WESXD6NHGY64FP7G
    #[test]
    fn a_python_alias_of_an_import_or_builtin_is_decided_and_of_a_parameter_is_not() {
        let src = "import os\ndef a(c, p):\n    w = os.system\n    o = open\n    q = p.run\n";
        assert_eq!(names("python", src), ["o", "w"]);
    }

    // frob:ticket 01MA3XCEY692ZD9GCT9QWTAZKM
    #[test]
    fn a_name_is_judged_by_the_scopes_holding_the_call() {
        let src = "fn a(f: fn()) {\n    f();\n}\nfn b() {\n    let f = || 1;\n    f();\n}\nfn c() {\n    let g = |f: fn()| {\n        f();\n    };\n    g(|| ());\n}\n";
        let l = literal_functions("rust", src);
        assert!(!l.decides("f", 2), "a parameter");
        assert!(l.decides("f", 6), "a closure literal in its own function");
        assert!(!l.decides("f", 10), "a closure parameter");
        assert!(l.decides("g", 12));
    }

    // frob:ticket 01MA3XCEY692ZD9GCT9QWTAZKM
    #[test]
    fn an_alias_of_a_parameter_in_the_same_scope_is_not_decided() {
        let src = "fn a(h: fn()) {\n    let k = h;\n    k();\n}\nfn b() {\n    let k = || 1;\n    k();\n}\n";
        let l = literal_functions("rust", src);
        assert!(!l.decides("k", 3));
        assert!(l.decides("k", 7));
    }

    fn param_decided(src: &str, name: &str, line: usize) -> bool {
        literal_functions("rust", src).decides_in_crate(name, line, &|_| false)
    }

    // frob:ticket 01MA45A8MS3CMK5RSMFZ087QGP
    #[test]
    fn a_parameter_of_a_private_function_called_with_literals_is_decided() {
        let src = "fn run(f: fn(u8) -> u8) -> u8 {\n    f(1)\n}\nfn helper(x: u8) -> u8 { x }\nfn a() { run(|x| x + 1); run(&|x| x); run(helper); run(std::convert::identity); }\n";
        assert!(param_decided(src, "f", 2));
        assert!(
            !literal_functions("rust", src).decides("f", 2),
            "the plain rule never decides a parameter"
        );
        let escaped = literal_functions("rust", src).decides_in_crate("f", 2, &|n| n == "run");
        assert!(!escaped, "a module below names the function");
    }

    // frob:ticket 01MA45A8MS3CMK5RSMFZ087QGP
    #[test]
    fn a_method_parameter_is_decided_by_method_and_path_calls() {
        let src = "struct S;\nimpl S {\n    fn each(&self, f: fn()) {\n        f();\n    }\n}\nfn a(s: S) { s.each(|| ()); S::each(&s, || ()); }\n";
        assert!(param_decided(src, "f", 4));
        let bad = "struct S;\nimpl S {\n    fn each(&self, f: fn()) {\n        f();\n    }\n}\nfn a(s: S, g: fn()) { s.each(|| ()); S::each(&s, g); }\n";
        assert!(!param_decided(bad, "f", 4));
    }

    // frob:ticket 01MA45A8MS3CMK5RSMFZ087QGP
    #[test]
    fn a_forwarded_parameter_stays_unresolved() {
        let src = "fn run(f: fn()) {\n    f();\n}\nfn outer(g: fn()) {\n    run(g);\n}\nfn a() { outer(|| ()); }\n";
        assert!(!param_decided(src, "f", 2), "run is passed a parameter");
        let src = "fn run(f: fn()) {\n    f();\n}\nfn a(h: fn()) { let k = h; run(k); }\n";
        assert!(!param_decided(src, "f", 2), "an alias of a parameter");
        let src = "fn run(f: fn()) {\n    f();\n}\nfn a() { run(make()); run(Box::new(|| ())); }\n";
        assert!(!param_decided(src, "f", 2), "a computed argument");
    }

    // frob:ticket 01MA45A8MS3CMK5RSMFZ087QGP
    #[test]
    fn a_pub_function_stays_unresolved() {
        for vis in ["pub ", "pub(crate) ", "pub(super) "] {
            let src = format!("{vis}fn run(f: fn()) {{\n    f();\n}}\nfn a() {{ run(|| ()); }}\n");
            assert!(!param_decided(&src, "f", 2), "{vis}");
        }
    }

    // frob:ticket 01MA45A8MS3CMK5RSMFZ087QGP
    #[test]
    fn a_function_used_as_a_value_stays_unresolved() {
        for tail in [
            "let p = run;",
            "let p: fn(fn()) = run;",
            "table(&[run]);",
            "go!(run);",
            "x.map(run);",
        ] {
            let src =
                format!("fn run(f: fn()) {{\n    f();\n}}\nfn a() {{ run(|| ()); {tail} }}\n");
            assert!(!param_decided(&src, "f", 2), "{tail}");
        }
    }

    // frob:ticket 01MA45A8MS3CMK5RSMFZ087QGP
    #[test]
    fn a_split_or_attributed_or_trait_function_stays_unresolved() {
        let cfg = "#[cfg(unix)]\nfn run(f: fn()) {\n    f();\n}\n#[cfg(not(unix))]\nfn run(f: fn()) {\n    f();\n}\nfn a() { run(|| ()); }\n";
        assert!(!param_decided(cfg, "f", 3));
        let attr = "#[cfg(test)]\nfn run(f: fn()) {\n    f();\n}\nfn a() { run(|| ()); }\n";
        assert!(!param_decided(attr, "f", 3));
        let tr = "struct S;\ntrait T { fn run(&self, f: fn()); }\nimpl T for S {\n    fn run(&self, f: fn()) {\n        f();\n    }\n}\nfn a(s: S) { s.run(|| ()); }\n";
        assert!(!param_decided(tr, "f", 5));
    }

    // frob:ticket 01MA45A8MS3CMK5RSMFZ087QGP
    #[test]
    fn assigning_to_an_element_or_field_binds_no_name() {
        let src = "fn a(v: &mut [u8], s: &mut S) {\n    let at = |i: usize| i + 1;\n    v[at(1)] = 0;\n    s.f = at(2);\n}\n";
        assert!(literal_functions("rust", src).decides("at", 3));
        let src = "fn a(v: &mut [fn()], i: usize) {\n    let at = |i: usize| i;\n    (at, i) = (|i: usize| i, 1);\n    at(0);\n}\n";
        assert!(
            !literal_functions("rust", src).decides("at", 4),
            "a destructuring assignment"
        );
    }

    // frob:ticket 01MA45A8MS3CMK5RSMFZ087QGP
    #[test]
    fn a_local_closure_passed_by_name_is_a_literal_even_when_another_function_has_a_parameter_of_that_name()
     {
        let src = "fn run(f: fn()) {\n    f();\n}\nfn other(keep: fn()) { keep(); }\nfn a() { let keep = || (); run(keep); other(|| ()); }\n";
        assert!(param_decided(src, "f", 2));
        let fwd = "fn run(f: fn()) {\n    f();\n}\nfn other(keep: fn()) { run(keep); }\nfn a() { other(|| ()); }\n";
        assert!(!param_decided(fwd, "f", 2));
    }

    #[test]
    fn an_unread_language_lists_nothing() {
        assert!(
            names(
                "csharp",
                "class A { void M() { Action f = () => {}; f(); } }"
            )
            .is_empty()
        );
    }
}
