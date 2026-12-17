//! Statically known call arguments of Rust, Python, TypeScript and Go call sites (and Java, for
//! the database driver calls [`sql_call_args`] reads).
//!
//! The capability rules (`grimble-bind` CAP001) judge a use against the `may` grant arguments
//! of its atom, so they need the argument a call passes when the source states it. [`call_args`]
//! parses one file and returns, per call, each argument it can fold to a value: a string
//! literal, an f-string or format without interpolation, a `+` concatenation of literals, a
//! tuple, list or array of those, a path or string conversion wrapped around one, and a name
//! bound exactly once to such a value (a Rust `const` / `static`, a Python module-level
//! assignment no other statement rebinds). Everything else is `None`: the caller must treat an
//! argument it cannot fold as unknown, never as a pass.

// frob:ticket 01M5XNNH61Z437EDDB05X9CAQE
// frob:ticket 01M973TBQ47WR8DP3H46BD2TMV

use std::collections::BTreeMap;

use gob_languages::{Language, ParseLimits, ParseResult, parse};
use tree_sitter::Node;

use crate::tree_text::text;

/// Deepest chain of constants and wrappers followed while folding one argument.
const MAX_DEPTH: usize = 8;

/// The folded value of one call argument.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum ArgValue {
    /// A string known in full.
    Str(String),
    /// The leading part of a string whose rest is not known (`"https://h.com/c?d=" + data`, a
    /// template or format cut at its first substitution). Never empty.
    // frob:ticket 01M9N1MDEV32K7DNK0ASHFKWNP
    Prefix(String),
    /// A tuple, list or array; an element that does not fold is `None`. Integers are kept as
    /// their decimal text so a `("host", 443)` pair reads as `["host", "443"]`.
    Seq(Vec<Option<String>>),
}

/// One call with the arguments the source states.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct CallArgs {
    /// Byte offset of the call in the file.
    pub offset: usize,
    /// One-based line of the call.
    pub line: u32,
    /// The callee as written (`os.getenv`, `std::fs::read`, `sock.connect`).
    pub callee: String,
    /// Positional arguments in order; `None` when one does not fold (or is a splat).
    pub args: Vec<Option<ArgValue>>,
    /// Keyword arguments (Python) by name.
    pub kwargs: BTreeMap<String, Option<ArgValue>>,
    /// True when the call spreads `*args` or `**kwargs`, so positional slots and keywords are not all known.
    pub splat: bool,
}

fn line(n: Node<'_>) -> u32 {
    u32::try_from(n.start_position().row + 1).unwrap_or(u32::MAX)
}

/// Every call in `source` with its foldable arguments, in source order. `language` is the
/// adapter tag (`rust`, `python` or `typescript`); other languages and unparsable files give nothing.
// frob:ticket 01M973TBQ47WR8DP3H46BD2TMV
pub fn call_args(language: &str, source: &str) -> Vec<CallArgs> {
    scan(language, source, false, false)
}

/// [`call_args`] for the calls a database driver detector reads, which also covers Java: a Java
/// call's callee is its receiver and method as written (`conn.createStatement().executeQuery`),
/// and only string literals (and `+` of them) fold. Kept apart from [`call_args`] so
/// argument-scoped grants on other Java atoms are judged as before.
// frob:ticket 01MA1314Z8KXX4PBHG5NJSE7JV
pub fn sql_call_args(language: &str, source: &str) -> Vec<CallArgs> {
    scan(language, source, false, true)
}

/// Every Python subscript `base[index]` in `source` whose single index folds, as a [`CallArgs`]
/// whose callee is the text of `base` and whose only argument is the index: `os.environ["HOME"]`
/// reads the variable the way `os.environ.get("HOME")` does. Other languages give nothing.
// frob:ticket 01M9ME7MJ1T1AR5N6G0JW1MFBM
pub fn subscript_args(language: &str, source: &str) -> Vec<CallArgs> {
    if language == "python" {
        scan(language, source, true, false)
    } else {
        Vec::new()
    }
}

// frob:ticket 01M9ME7MJ1T1AR5N6G0JW1MFBM
// frob:ticket 01M9N1MCCFGF5VAEBSX752DJ33
// frob:ticket 01MA1314Z8KXX4PBHG5NJSE7JV
fn scan(language: &str, source: &str, subscripts: bool, with_java: bool) -> Vec<CallArgs> {
    let lang = match language {
        "rust" => Language::Rust,
        "python" => Language::Python,
        "typescript" => Language::TypeScript,
        "go" => Language::Go,
        "java" if with_java => Language::Java,
        _ => return Vec::new(),
    };
    let ParseResult::Parsed(mut tree) = parse(lang, source, &ParseLimits::default()) else {
        tracing::debug!(language, "call_args: file not parsed");
        return Vec::new();
    };
    if lang == Language::TypeScript && tree.root().has_error() {
        // JSX does not parse as plain TypeScript: the `.tsx` grammar may.
        if let ParseResult::Parsed(jsx) = parse(Language::Tsx, source, &ParseLimits::default())
            && !jsx.root().has_error()
        {
            tree = jsx;
        }
    }
    let src: &str = &tree.text;
    let python = lang == Language::Python;
    let ts = lang == Language::TypeScript;
    let go = lang == Language::Go;
    let java = lang == Language::Java;
    let consts = collect_consts(src, tree.root(), python, ts, go);
    let cx = Cx { src, consts, lang };
    let mut out = Vec::new();
    let mut stack = vec![tree.root()];
    while let Some(n) = stack.pop() {
        let mut c = n.walk();
        for ch in n.children(&mut c) {
            stack.push(ch);
        }
        if subscripts {
            if n.kind() == "subscript"
                && let Some(s) = cx.subscript(n)
            {
                out.push(s);
            }
            continue;
        }
        let is_call = if python {
            n.kind() == "call"
        } else if ts {
            matches!(n.kind(), "call_expression" | "new_expression")
        } else {
            n.kind() == "call_expression"
        };
        if java {
            out.extend(cx.java_call(n));
            continue;
        }
        if !is_call {
            continue;
        }
        let (Some(f), Some(a)) = (
            n.child_by_field_name("function")
                .or_else(|| n.child_by_field_name("constructor")),
            n.child_by_field_name("arguments"),
        ) else {
            continue;
        };
        let mut call = cx.call(n, f, a);
        if go {
            go_shift_args(&mut call);
        }
        out.push(call);
    }
    out.sort_by_key(|c| c.offset);
    tracing::debug!(language, calls = out.len(), "call_args: scanned");
    out
}

struct Cx<'a> {
    src: &'a str,
    /// Foldable constants by name: `None` for a name bound more than once (ambiguous).
    consts: BTreeMap<String, Option<usize>>,
    /// The grammar the file was parsed with, which decides how an argument folds.
    lang: Language,
}

/// Drop the leading arguments of a Go call that are not the host, path or program the capability
/// rules judge (the network of `net.Dial`, the context of `exec.CommandContext`), so slot 0 is the
/// judged operand. A shape this does not know is left with no known arguments: unresolved, never wrong.
// frob:ticket 01M9N1MCCFGF5VAEBSX752DJ33
fn go_shift_args(call: &mut CallArgs) {
    let last = call.callee.rsplit('.').next().unwrap_or(&call.callee);
    let drop = match (last, call.args.len()) {
        ("Dial" | "Listen" | "ListenPacket", 2)
        | ("DialTimeout" | "NewRequest" | "CommandContext", _) => 1,
        ("Dial", 3) if call.callee == "tls.Dial" => 1,
        ("Dial" | "Listen" | "ListenPacket", _) => usize::MAX,
        ("DialContext" | "NewRequestWithContext", _) => 2,
        _ => 0,
    };
    if drop >= call.args.len() && drop != 0 {
        call.args.clear();
    } else {
        call.args.drain(..drop);
    }
}

/// Folds Python expressions to gob-ir [`ConstValue`]s with the same rules `call_args` uses
/// (literals, adjacent strings, `+`, single-assigned module constants), for name lookups.
// frob:ticket 01M6422ZFEPZJYJQDDM6CV37RW
pub(crate) struct Folder<'a> {
    cx: Cx<'a>,
}

impl<'a> Folder<'a> {
    /// A folder over the Python file `root` parsed from `src`.
    // frob:ticket 01MA1314Z8KXX4PBHG5NJSE7JV
    pub(crate) fn python(src: &'a str, root: Node<'_>) -> Self {
        Self {
            cx: Cx {
                src,
                consts: collect_consts(src, root, true, false, false),
                lang: Language::Python,
            },
        }
    }

    /// The static value of `n`: a known string, a partial string (an interpolated f-string or
    /// a concatenation with an unknown part), or unknown.
    pub(crate) fn fold(&self, n: Node<'_>) -> gob_ir::const_value::ConstValue {
        use gob_ir::const_value::{ConstValue, Fragment};
        use gob_ir::name_lookup::{concat, literal};
        if let Some(ArgValue::Str(s)) = self.cx.eval(n, 0) {
            return literal(s);
        }
        match n.kind() {
            "parenthesized_expression" => n
                .named_child(0)
                .map_or(ConstValue::Unknown, |c| self.fold(c)),
            "binary_operator" => {
                let plus = n
                    .child_by_field_name("operator")
                    .is_some_and(|o| text(self.cx.src, o) == "+");
                match (
                    plus,
                    n.child_by_field_name("left"),
                    n.child_by_field_name("right"),
                ) {
                    (true, Some(l), Some(r)) => concat(&self.fold(l), &self.fold(r)),
                    _ => ConstValue::Unknown,
                }
            }
            "string" | "concatenated_string" => ConstValue::Fragments(vec![Fragment::Unknown]),
            _ => ConstValue::Unknown,
        }
    }
}

/// `(start, end)` byte ranges are not storable beside the tree, so constants keep the byte
/// offset of their value node and are re-found by `value_at`.
// frob:ticket 01M9N1MCCFGF5VAEBSX752DJ33
fn collect_consts(
    src: &str,
    root: Node<'_>,
    python: bool,
    ts: bool,
    go: bool,
) -> BTreeMap<String, Option<usize>> {
    let mut found: BTreeMap<String, Vec<usize>> = BTreeMap::new();
    let mut binds: BTreeMap<String, usize> = BTreeMap::new();
    let mut stack = vec![root];
    while let Some(n) = stack.pop() {
        let mut c = n.walk();
        for ch in n.children(&mut c) {
            stack.push(ch);
        }
        if python {
            if n.kind() == "identifier" && is_python_binding(n) {
                *binds.entry(text(src, n).to_owned()).or_default() += 1;
            }
            if n.kind() == "assignment"
                && n.parent().is_some_and(|p| {
                    p.kind() == "expression_statement"
                        && p.parent().is_some_and(|g| g.kind() == "module")
                })
                && let (Some(l), Some(r)) = (
                    n.child_by_field_name("left"),
                    n.child_by_field_name("right"),
                )
                && l.kind() == "identifier"
            {
                found
                    .entry(text(src, l).to_owned())
                    .or_default()
                    .push(r.start_byte());
            }
        } else if ts {
            if is_ts_binding(n) {
                *binds.entry(text(src, n).to_owned()).or_default() += 1;
            }
            if n.kind() == "variable_declarator"
                && is_toplevel_const(src, n)
                && let (Some(name), Some(v)) = (
                    n.child_by_field_name("name"),
                    n.child_by_field_name("value"),
                )
                && name.kind() == "identifier"
            {
                found
                    .entry(text(src, name).to_owned())
                    .or_default()
                    .push(v.start_byte());
            }
        } else if go {
            if is_go_binding(n) {
                *binds.entry(text(src, n).to_owned()).or_default() += 1;
            }
            if n.kind() == "const_spec"
                && n.parent()
                    .and_then(|d| d.parent())
                    .is_some_and(|g| g.kind() == "source_file")
                && let (Some(name), Some(v)) = (
                    n.child_by_field_name("name"),
                    n.child_by_field_name("value"),
                )
                && name.kind() == "identifier"
            {
                found
                    .entry(text(src, name).to_owned())
                    .or_default()
                    .push(v.start_byte());
            }
        } else if matches!(n.kind(), "const_item" | "static_item") {
            let mutable = {
                let mut cc = n.walk();
                n.children(&mut cc).any(|k| k.kind() == "mutable_specifier")
            };
            if let (Some(name), Some(v)) = (
                n.child_by_field_name("name"),
                n.child_by_field_name("value"),
            ) {
                let e = found.entry(text(src, name).to_owned()).or_default();
                if mutable {
                    e.push(usize::MAX);
                    e.push(usize::MAX);
                } else {
                    e.push(v.start_byte());
                }
            }
        }
    }
    found
        .into_iter()
        .map(|(name, at)| {
            let unique = at.len() == 1 && (!(python || ts || go) || binds.get(&name) == Some(&1));
            let v = if unique { Some(at[0]) } else { None };
            (name, v)
        })
        .collect()
}

/// True when `decl` is a `const` declarator written at the top level of a TypeScript module.
fn is_toplevel_const(src: &str, decl: Node<'_>) -> bool {
    let Some(list) = decl.parent().filter(|p| p.kind() == "lexical_declaration") else {
        return false;
    };
    let top = list.parent().is_some_and(|g| {
        g.kind() == "program"
            || (g.kind() == "export_statement"
                && g.parent().is_some_and(|gg| gg.kind() == "program"))
    });
    top && text(src, list).starts_with("const")
}

/// True when this node introduces or rebinds a Go name: an over-approximation (parameters,
/// declarations and the left side of `:=`, `=` and `range`), so a shadowed constant never folds.
// frob:ticket 01M9N1MCCFGF5VAEBSX752DJ33
fn is_go_binding(n: Node<'_>) -> bool {
    if n.kind() != "identifier" {
        return false;
    }
    let Some(p) = n.parent() else { return false };
    match p.kind() {
        "const_spec"
        | "var_spec"
        | "parameter_declaration"
        | "variadic_parameter_declaration"
        | "type_switch_statement" => true,
        "function_declaration" | "method_declaration" => p.child_by_field_name("name") == Some(n),
        "expression_list" => p.parent().is_some_and(|g| {
            matches!(
                g.kind(),
                "short_var_declaration" | "assignment_statement" | "range_clause"
            ) && g.child_by_field_name("left") == Some(p)
        }),
        _ => false,
    }
}

/// True when this node introduces or rebinds a TypeScript name: an over-approximation, so a
/// shadowed or reassigned constant never folds (a miss would, an extra hit only leaves one unfolded).
fn is_ts_binding(n: Node<'_>) -> bool {
    if n.kind() == "shorthand_property_identifier_pattern" {
        return true;
    }
    if n.kind() != "identifier" {
        return false;
    }
    let Some(p) = n.parent() else { return false };
    match p.kind() {
        "formal_parameters"
        | "array_pattern"
        | "rest_pattern"
        | "object_assignment_pattern"
        | "import_clause"
        | "import_specifier"
        | "namespace_import"
        | "update_expression" => true,
        "variable_declarator"
        | "function_declaration"
        | "function_expression"
        | "generator_function_declaration" => p.child_by_field_name("name") == Some(n),
        "required_parameter" | "optional_parameter" | "pair_pattern" => {
            p.child_by_field_name("pattern") == Some(n) || p.child_by_field_name("value") == Some(n)
        }
        "arrow_function" | "catch_clause" => p.child_by_field_name("parameter") == Some(n),
        "assignment_expression"
        | "augmented_assignment_expression"
        | "assignment_pattern"
        | "for_in_statement" => p.child_by_field_name("left") == Some(n),
        _ => false,
    }
}

/// True when this identifier node introduces or rebinds a name (an over-approximation: a miss
/// would let a shadowed constant fold, an extra hit only leaves one unfolded).
fn is_python_binding(n: Node<'_>) -> bool {
    let Some(p) = n.parent() else { return false };
    match p.kind() {
        "parameters"
        | "lambda_parameters"
        | "typed_parameter"
        | "pattern_list"
        | "tuple_pattern"
        | "list_pattern"
        | "as_pattern_target"
        | "global_statement"
        | "nonlocal_statement"
        | "dotted_name"
        | "aliased_import"
        | "list_splat_pattern"
        | "dictionary_splat_pattern" => true,
        "default_parameter"
        | "typed_default_parameter"
        | "function_definition"
        | "class_definition"
        | "named_expression" => p.child_by_field_name("name") == Some(n),
        "assignment" | "augmented_assignment" | "for_statement" | "for_in_clause" => {
            p.child_by_field_name("left") == Some(n)
        }
        _ => false,
    }
}

impl Cx<'_> {
    fn call(&self, call: Node<'_>, f: Node<'_>, args: Node<'_>) -> CallArgs {
        let mut positional = Vec::new();
        let mut kwargs = BTreeMap::new();
        let mut splat = false;
        let mut c = args.walk();
        for a in args.named_children(&mut c) {
            match a.kind() {
                "comment" => {}
                "keyword_argument" => {
                    let name = a
                        .child_by_field_name("name")
                        .map(|n| text(self.src, n).to_owned())
                        .unwrap_or_default();
                    let v = a.child_by_field_name("value").and_then(|v| self.eval(v, 0));
                    kwargs.insert(name, v);
                }
                "list_splat" | "dictionary_splat" | "spread_element" => {
                    splat = true;
                    positional.push(None);
                }
                _ => positional.push(self.eval(a, 0)),
            }
        }
        CallArgs {
            offset: call.start_byte(),
            line: line(call),
            callee: text(self.src, f).to_owned(),
            args: positional,
            kwargs,
            splat,
        }
    }

    /// The `base[index]` subscript `n` as a one-argument call record, when its single index folds.
    // frob:ticket 01M9ME7MJ1T1AR5N6G0JW1MFBM
    fn subscript(&self, n: Node<'_>) -> Option<CallArgs> {
        let base = n.child_by_field_name("value")?;
        let mut c = n.walk();
        let mut indexes = n.children_by_field_name("subscript", &mut c);
        let (index, None) = (indexes.next()?, indexes.next()) else {
            return None;
        };
        let value = self.eval(index, 0)?;
        Some(CallArgs {
            offset: n.start_byte(),
            line: line(n),
            callee: text(self.src, base).to_owned(),
            args: vec![Some(value)],
            kwargs: BTreeMap::new(),
            splat: false,
        })
    }

    fn eval_str(&self, n: Node<'_>, depth: usize) -> Option<String> {
        match self.eval(n, depth)? {
            ArgValue::Str(s) => Some(s),
            ArgValue::Prefix(_) | ArgValue::Seq(_) => None,
        }
    }

    /// `left + right`: a string when both fold, else the known leading text of the left side.
    // frob:ticket 01M9N1MDEV32K7DNK0ASHFKWNP
    fn concat(&self, n: Node<'_>, d: usize) -> Option<ArgValue> {
        let op = n.child_by_field_name("operator")?;
        if text(self.src, op) != "+" {
            return None;
        }
        let known = match self.eval(n.child_by_field_name("left")?, d)? {
            ArgValue::Str(a) => {
                match n.child_by_field_name("right").and_then(|r| self.eval(r, d)) {
                    Some(ArgValue::Str(b)) => return Some(ArgValue::Str(a + &b)),
                    Some(ArgValue::Prefix(p)) => a + &p,
                    _ => a,
                }
            }
            ArgValue::Prefix(p) => p,
            ArgValue::Seq(_) => return None,
        };
        (!known.is_empty()).then_some(ArgValue::Prefix(known))
    }

    // frob:ticket 01M9N1MCCFGF5VAEBSX752DJ33
    // frob:ticket 01MA1314Z8KXX4PBHG5NJSE7JV
    fn eval(&self, n: Node<'_>, depth: usize) -> Option<ArgValue> {
        if depth > MAX_DEPTH {
            return None;
        }
        let d = depth + 1;
        match self.lang {
            Language::Python => self.eval_python(n, d),
            Language::TypeScript => self.eval_ts(n, d),
            Language::Go => self.eval_go(n, d),
            Language::Java => self.eval_java(n, d),
            _ => self.eval_rust(n, d),
        }
    }

    fn constant(&self, name: &str, depth: usize, root: Node<'_>) -> Option<ArgValue> {
        let at = (*self.consts.get(name)?)?;
        let mut node = root.descendant_for_byte_range(at, at)?;
        // widen to the whole value expression that starts at `at`
        while let Some(p) = node.parent() {
            if p.start_byte() == at && p.end_byte() > node.end_byte() && p.kind() != "module" {
                match p.kind() {
                    "assignment"
                    | "const_item"
                    | "static_item"
                    | "expression_statement"
                    | "program"
                    | "source_file" => break,
                    _ => node = p,
                }
            } else {
                break;
            }
        }
        self.eval(node, depth)
    }

    fn eval_python(&self, n: Node<'_>, d: usize) -> Option<ArgValue> {
        match n.kind() {
            "string" => py_string(self.src, n)
                .map(ArgValue::Str)
                .or_else(|| py_prefix(self.src, n).map(ArgValue::Prefix)),
            "concatenated_string" => {
                let mut s = String::new();
                let mut c = n.walk();
                for part in n.named_children(&mut c) {
                    s.push_str(&py_string(self.src, part)?);
                }
                Some(ArgValue::Str(s))
            }
            "parenthesized_expression" => self.eval(n.named_child(0)?, d),
            "integer" => Some(ArgValue::Str(text(self.src, n).to_owned())),
            "identifier" => self.constant(text(self.src, n), d, root_of(n)),
            "binary_operator" => self.concat(n, d),
            "tuple" | "list" => Some(ArgValue::Seq(self.elements(n, d))),
            "call" => {
                let f = text(self.src, n.child_by_field_name("function")?);
                let args = n.child_by_field_name("arguments")?;
                let mut cursor = args.walk();
                let parts: Vec<Node<'_>> = args.named_children(&mut cursor).collect();
                match f {
                    "Path" | "PurePath" | "PosixPath" | "pathlib.Path" | "pathlib.PurePath"
                    | "str" | "os.fspath" | "os.path.normpath" | "bytes.decode" => {
                        if parts.len() == 1 {
                            self.eval(parts[0], d)
                        } else {
                            None
                        }
                    }
                    "os.path.join" | "posixpath.join" => {
                        let mut out = String::new();
                        for (i, part) in parts.iter().enumerate() {
                            let s = self.eval_str(*part, d)?;
                            if i > 0 {
                                // an absolute later part would discard the earlier ones
                                if s.starts_with('/') {
                                    return None;
                                }
                                if !out.ends_with('/') {
                                    out.push('/');
                                }
                            }
                            out.push_str(&s);
                        }
                        Some(ArgValue::Str(out))
                    }
                    _ => None,
                }
            }
            _ => None,
        }
    }

    fn eval_ts(&self, n: Node<'_>, d: usize) -> Option<ArgValue> {
        match n.kind() {
            "string" | "template_string" => ts_string(self.src, n)
                .map(ArgValue::Str)
                .or_else(|| ts_prefix(self.src, n).map(ArgValue::Prefix)),
            "number" => Some(ArgValue::Str(text(self.src, n).to_owned())),
            "parenthesized_expression"
            | "as_expression"
            | "satisfies_expression"
            | "non_null_expression" => self.eval(n.named_child(0)?, d),
            "identifier" => self.constant(text(self.src, n), d, root_of(n)),
            "binary_expression" => self.concat(n, d),
            "array" => Some(ArgValue::Seq(self.elements(n, d))),
            // `new URL("https://h/x")` keeps the literal: the host is read from it
            "new_expression" => {
                let ctor = text(self.src, n.child_by_field_name("constructor")?);
                let args = n.child_by_field_name("arguments")?;
                let mut cursor = args.walk();
                let parts: Vec<Node<'_>> = args
                    .named_children(&mut cursor)
                    .filter(|k| k.kind() != "comment")
                    .collect();
                if ctor == "URL" && parts.len() == 1 {
                    self.eval(parts[0], d)
                } else {
                    None
                }
            }
            _ => None,
        }
    }

    /// A Java `method_invocation` as a call record whose callee is the receiver and method as
    /// written; any other node is `None`.
    // frob:ticket 01MA1314Z8KXX4PBHG5NJSE7JV
    fn java_call(&self, n: Node<'_>) -> Option<CallArgs> {
        if n.kind() != "method_invocation" {
            return None;
        }
        let name = n.child_by_field_name("name")?;
        let args = n.child_by_field_name("arguments")?;
        let mut call = self.call(n, name, args);
        self.src
            .get(n.start_byte()..name.end_byte())?
            .clone_into(&mut call.callee);
        Some(call)
    }

    /// A Java string literal with no escape sequence, a `+` of such literals, or a parenthesised
    /// one; a text block, a name or anything else does not fold.
    // frob:ticket 01MA1314Z8KXX4PBHG5NJSE7JV
    fn eval_java(&self, n: Node<'_>, d: usize) -> Option<ArgValue> {
        match n.kind() {
            "string_literal" => java_string(self.src, n).map(ArgValue::Str),
            "parenthesized_expression" => self.eval(n.named_child(0)?, d),
            "binary_expression" => self.concat(n, d),
            _ => None,
        }
    }

    // frob:ticket 01M9N1MCCFGF5VAEBSX752DJ33
    fn eval_go(&self, n: Node<'_>, d: usize) -> Option<ArgValue> {
        match n.kind() {
            "interpreted_string_literal" => {
                let body = text(self.src, n).strip_prefix('"')?.strip_suffix('"')?;
                (!body.contains('\\')).then(|| ArgValue::Str(body.to_owned()))
            }
            "raw_string_literal" => {
                let body = text(self.src, n).strip_prefix('`')?.strip_suffix('`')?;
                Some(ArgValue::Str(body.to_owned()))
            }
            "int_literal" => Some(ArgValue::Str(text(self.src, n).to_owned())),
            "parenthesized_expression" => self.eval(n.named_child(0)?, d),
            "expression_list" if n.named_child_count() == 1 => self.eval(n.named_child(0)?, d),
            "identifier" => self.constant(text(self.src, n), d, root_of(n)),
            "binary_expression" => self.concat(n, d),
            "call_expression" => {
                let f = text(self.src, n.child_by_field_name("function")?);
                let args = n.child_by_field_name("arguments")?;
                let mut c = args.walk();
                let parts: Vec<Node<'_>> = args.named_children(&mut c).collect();
                let format = self.eval_str(*parts.first()?, d)?;
                if f != "fmt.Sprintf" {
                    return None;
                }
                match format.find('%') {
                    None if parts.len() == 1 => Some(ArgValue::Str(format)),
                    None | Some(0) => None,
                    Some(at) => Some(ArgValue::Prefix(format[..at].to_owned())),
                }
            }
            _ => None,
        }
    }

    fn eval_rust(&self, n: Node<'_>, d: usize) -> Option<ArgValue> {
        match n.kind() {
            "string_literal" => rust_string(self.src, n).map(ArgValue::Str),
            "raw_string_literal" => {
                let t = text(self.src, n).strip_prefix('r')?;
                let hashes = t.chars().take_while(|c| *c == '#').count();
                let body = t.get(hashes + 1..t.len().checked_sub(hashes + 1)?)?;
                Some(ArgValue::Str(body.to_owned()))
            }
            "integer_literal" => {
                let t = text(self.src, n);
                let digits: String = t.chars().take_while(char::is_ascii_digit).collect();
                (!digits.is_empty() && digits.len() == t.len().min(digits.len()))
                    .then_some(ArgValue::Str(digits))
            }
            "parenthesized_expression" | "reference_expression" => self.eval(
                n.child_by_field_name("value")
                    .or_else(|| n.named_child(0))?,
                d,
            ),
            // frob:ticket 01M9ZPGD46DPXDW15RC0DZAK5N
            "identifier" | "scoped_identifier" => self.eval(rust_const_item(self.src, n)?, d),
            "tuple_expression" | "array_expression" => Some(ArgValue::Seq(self.elements(n, d))),
            "call_expression" => {
                let f = n.child_by_field_name("function")?;
                let ft = text(self.src, f);
                let args = n.child_by_field_name("arguments")?;
                let mut cursor = args.walk();
                let parts: Vec<Node<'_>> = args.named_children(&mut cursor).collect();
                let wrapper = [
                    "Path::new",
                    "PathBuf::from",
                    "String::from",
                    "OsString::from",
                    "OsStr::new",
                    "Cow::Borrowed",
                    "Some",
                ]
                .iter()
                .any(|w| ft == *w || ft.ends_with(&format!("::{w}")));
                if wrapper && parts.len() == 1 {
                    return self.eval(parts[0], d);
                }
                // `x.as_str()`, `x.to_string()` and friends keep the value
                if f.kind() == "field_expression"
                    && parts.is_empty()
                    && f.child_by_field_name("field").is_some_and(|m| {
                        matches!(
                            text(self.src, m),
                            "as_str" | "to_string" | "to_owned" | "into" | "as_ref" | "as_path"
                        )
                    })
                {
                    return self.eval(f.child_by_field_name("value")?, d);
                }
                None
            }
            _ => None,
        }
    }

    fn elements(&self, n: Node<'_>, d: usize) -> Vec<Option<String>> {
        let mut c = n.walk();
        n.named_children(&mut c)
            .filter(|k| k.kind() != "comment")
            .map(|k| self.eval_str(k, d))
            .collect()
    }
}

/// The value node of the non-mutable `const` or `static` that the Rust path `n` provably names,
/// or `None` when the path is ambiguous, qualified through a module this file cannot prove, or
/// names nothing declared in this file. A bare name resolves through the enclosing scopes of the
/// use (items do not leak out of their module); `self::`, `super::`, `Self::` and an inline
/// `m::` path resolve against the declaring scope. `crate::` paths are never folded: which module
/// this file is cannot be proven here, so a same-named local constant must not stand in for them.
// frob:ticket 01M9ZPGD46DPXDW15RC0DZAK5N
fn rust_const_item<'t>(src: &str, n: Node<'t>) -> Option<Node<'t>> {
    let t = text(src, n);
    let segs: Vec<&str> = t.split("::").collect();
    if segs
        .iter()
        .any(|s| s.is_empty() || !s.chars().all(|c| c.is_alphanumeric() || c == '_'))
    {
        return None;
    }
    let (name, prefix) = segs.split_last()?;
    let item = if let Some((first, rest)) = prefix.split_first() {
        let mut rest = rest;
        let mut scope = match *first {
            // which module this file is cannot be proven
            "crate" => return None,
            "self" => rust_module_scope(n)?,
            "super" => {
                let mut scope = rust_module_scope(rust_module_scope(n)?.parent()?)?;
                while let Some((&"super", tail)) = rest.split_first() {
                    scope = rust_module_scope(scope.parent()?)?;
                    rest = tail;
                }
                scope
            }
            "Self" if rest.is_empty() => {
                let mut cur = n.parent();
                while let Some(p) = cur.filter(|p| p.kind() != "impl_item") {
                    cur = p.parent();
                }
                cur?.child_by_field_name("body")?
            }
            _ => rust_visible(src, n, first, true)?.child_by_field_name("body")?,
        };
        for seg in rest {
            scope = rust_single(src, scope, seg, true)?.child_by_field_name("body")?;
        }
        rust_single(src, scope, name, false)?
    } else {
        rust_visible(src, n, name, false)?
    };
    let mut c = item.walk();
    if item
        .children(&mut c)
        .any(|k| k.kind() == "mutable_specifier")
    {
        return None;
    }
    item.child_by_field_name("value")
}

/// The one `const`/`static` (or, when `module`, `mod`) item called `name` directly inside `scope`.
fn rust_single<'t>(src: &str, scope: Node<'t>, name: &str, module: bool) -> Option<Node<'t>> {
    let mut c = scope.walk();
    let mut hits = scope.named_children(&mut c).filter(|k| {
        let ok = if module {
            k.kind() == "mod_item"
        } else {
            matches!(k.kind(), "const_item" | "static_item")
        };
        ok && k
            .child_by_field_name("name")
            .is_some_and(|nm| text(src, nm) == name)
    });
    let one = hits.next()?;
    hits.next().is_none().then_some(one)
}

/// The innermost item named `name` visible from `from`: nearest block or module scope first,
/// stopping at the enclosing module boundary. An impl or trait body is not a scope for bare names.
fn rust_visible<'t>(src: &str, from: Node<'t>, name: &str, module: bool) -> Option<Node<'t>> {
    let mut cur = from.parent();
    while let Some(n) = cur {
        let is_mod_body =
            n.kind() == "declaration_list" && n.parent().is_some_and(|p| p.kind() == "mod_item");
        if matches!(n.kind(), "block" | "source_file") || is_mod_body {
            let mut c = n.walk();
            let declared = n.named_children(&mut c).any(|k| {
                matches!(k.kind(), "const_item" | "static_item" | "mod_item")
                    && k.child_by_field_name("name")
                        .is_some_and(|nm| text(src, nm) == name)
            });
            if declared {
                return rust_single(src, n, name, module);
            }
            if is_mod_body {
                return None;
            }
        }
        cur = n.parent();
    }
    None
}

/// The module body (`source_file` or a `mod` `declaration_list`) that contains `n`.
fn rust_module_scope(n: Node<'_>) -> Option<Node<'_>> {
    let mut cur = n.parent();
    while let Some(p) = cur {
        if p.kind() == "source_file"
            || (p.kind() == "declaration_list"
                && p.parent().is_some_and(|g| g.kind() == "mod_item"))
        {
            return Some(p);
        }
        cur = p.parent();
    }
    None
}

/// The text of a Java `"..."` literal, `None` when it holds an escape sequence or is a text block.
// frob:ticket 01MA1314Z8KXX4PBHG5NJSE7JV
fn java_string(src: &str, n: Node<'_>) -> Option<String> {
    let body = text(src, n).strip_prefix('"')?.strip_suffix('"')?;
    if body.starts_with('"') || body.contains('\\') {
        return None;
    }
    Some(body.to_owned())
}

fn root_of(n: Node<'_>) -> Node<'_> {
    let mut cur = n;
    while let Some(p) = cur.parent() {
        cur = p;
    }
    cur
}

/// The contents of a Python `string` node, or `None` for bytes, an f-string with interpolation
/// or any escape sequence.
fn py_string(src: &str, n: Node<'_>) -> Option<String> {
    if n.kind() != "string" {
        return None;
    }
    let mut out = String::new();
    let mut c = n.walk();
    for ch in n.children(&mut c) {
        match ch.kind() {
            "string_start" => {
                let prefix = text(src, ch).to_ascii_lowercase();
                if prefix.contains('b') {
                    return None;
                }
            }
            "string_content" => out.push_str(text(src, ch)),
            "string_end" => {}
            _ => return None,
        }
    }
    (!out.contains('\\')).then_some(out)
}

/// The literal text a Python f-string holds before its first interpolation or escape, or `None`
/// when that is empty, the string is bytes, or it is not an f-string with an interpolation.
// frob:ticket 01M9N1MDEV32K7DNK0ASHFKWNP
fn py_prefix(src: &str, n: Node<'_>) -> Option<String> {
    let mut out = String::new();
    let mut c = n.walk();
    for ch in n.children(&mut c) {
        match ch.kind() {
            "string_start" => {
                let prefix = text(src, ch).to_ascii_lowercase();
                if prefix.contains('b') || !prefix.contains('f') {
                    return None;
                }
            }
            "string_content" => {
                let t = text(src, ch);
                out.push_str(t.split(['\\', '{', '}']).next().unwrap_or_default());
                if t.contains(['\\', '{', '}']) {
                    break;
                }
            }
            _ => break,
        }
    }
    (!out.is_empty()).then_some(out)
}

/// The literal text of a TypeScript template string before its first substitution or escape, or
/// `None` when that is empty or the node is a plain string.
// frob:ticket 01M9N1MDEV32K7DNK0ASHFKWNP
fn ts_prefix(src: &str, n: Node<'_>) -> Option<String> {
    if n.kind() != "template_string" {
        return None;
    }
    let mut out = String::new();
    let mut c = n.walk();
    for ch in n.children(&mut c) {
        match ch.kind() {
            "string_fragment" => out.push_str(text(src, ch)),
            "`" => {}
            _ => break,
        }
    }
    (!out.is_empty()).then_some(out)
}

/// The contents of a TypeScript `string` or substitution-free `template_string`, or `None` when
/// it holds an escape sequence or an interpolation.
fn ts_string(src: &str, n: Node<'_>) -> Option<String> {
    let mut out = String::new();
    let mut c = n.walk();
    for ch in n.children(&mut c) {
        match ch.kind() {
            "string_fragment" => out.push_str(text(src, ch)),
            "\"" | "'" | "`" => {}
            _ => return None,
        }
    }
    Some(out)
}

/// The contents of a Rust `string_literal`, or `None` when it holds an escape.
fn rust_string(src: &str, n: Node<'_>) -> Option<String> {
    let t = text(src, n);
    let body = t.strip_prefix('"')?.strip_suffix('"')?;
    (!body.contains('\\')).then(|| body.to_owned())
}

#[cfg(test)]
mod tests {
    use super::*;

    // frob:ticket 01M9ME7MJ1T1AR5N6G0JW1MFBM
    // frob:tests crates/gob-symbols/src/call_args.rs::subscript_args
    /// A literal subscript folds to its index; a computed or sliced one is left out.
    #[test]
    fn a_literal_subscript_folds_and_a_computed_one_does_not() {
        let src = "import os\na = os.environ[\"HOME\"]\nb = os.environ[k]\nc = xs[1:2]\n";
        let found = subscript_args("python", src);
        assert_eq!(found.len(), 1, "{found:?}");
        assert_eq!(found[0].callee, "os.environ");
        assert_eq!(found[0].args, vec![s("HOME")]);
    }

    fn first(lang: &str, src: &str, callee: &str) -> CallArgs {
        call_args(lang, src)
            .into_iter()
            .find(|c| c.callee == callee)
            .unwrap_or_else(|| panic!("no call {callee}"))
    }

    #[allow(clippy::unnecessary_wraps)] // the expected vectors mix Some and None
    fn s(v: &str) -> Option<ArgValue> {
        Some(ArgValue::Str(v.to_owned()))
    }

    // frob:tests crates/gob-symbols/src/call_args.rs::call_args
    #[test]
    fn python_literals_constants_and_tuples_fold() {
        let src = "import os, socket\nBASE = 'config'\nHOST = 'a.com'\nopen('x.txt')\nos.getenv('HOME')\nopen(BASE + '/app.toml')\nsocket.create_connection((HOST, 443))\nopen(os.path.join(BASE, 'k'))\nopen(f'{BASE}/x')\nopen(name)\n";
        assert_eq!(first("python", src, "os.getenv").args, vec![s("HOME")]);
        assert_eq!(
            call_args("python", src)
                .into_iter()
                .filter(|c| c.callee == "open")
                .map(|c| c.args[0].clone())
                .collect::<Vec<_>>(),
            vec![s("x.txt"), s("config/app.toml"), s("config/k"), None, None]
        );
        assert_eq!(
            first("python", src, "socket.create_connection").args,
            vec![Some(ArgValue::Seq(vec![
                Some("a.com".into()),
                Some("443".into())
            ]))]
        );
    }

    // frob:tests crates/gob-symbols/src/call_args.rs::call_args
    #[test]
    fn python_rebound_constants_do_not_fold() {
        let src = "P = 'a'\ndef f(P):\n    open(P)\nQ = 'a'\nQ = 'b'\nopen(Q)\nR = 'r'\ndef g():\n    global R\n    R = input()\nopen(R)\n";
        let got: Vec<_> = call_args("python", src)
            .into_iter()
            .filter(|c| c.callee == "open")
            .map(|c| c.args[0].clone())
            .collect();
        assert_eq!(got, vec![None, None, None]);
    }

    // frob:tests crates/gob-symbols/src/call_args.rs::call_args
    #[test]
    fn python_keyword_and_splat_arguments_are_recorded() {
        let src = "open(file='x', mode='r')\nrun(*a)\n";
        assert_eq!(first("python", src, "open").kwargs["file"], s("x"));
        assert_eq!(first("python", src, "run").args, vec![None]);
    }

    // frob:tests crates/gob-symbols/src/call_args.rs::call_args
    #[test]
    fn rust_literals_consts_and_wrappers_fold() {
        let src = "const DIR: &str = \"config\";\nfn f() {\n  std::fs::read(\"a.txt\");\n  std::fs::read(Path::new(DIR));\n  std::env::var(\"HOME\");\n  TcpStream::connect((\"h.com\", 80));\n  Command::new(\"git\");\n  std::fs::read(&name);\n  std::fs::read(\"a\\\\b\");\n  std::fs::read(DIR.to_string());\n}\n";
        let reads: Vec<_> = call_args("rust", src)
            .into_iter()
            .filter(|c| c.callee == "std::fs::read")
            .map(|c| c.args[0].clone())
            .collect();
        assert_eq!(
            reads,
            vec![s("a.txt"), s("config"), None, None, s("config")]
        );
        assert_eq!(first("rust", src, "std::env::var").args, vec![s("HOME")]);
        assert_eq!(first("rust", src, "Command::new").args, vec![s("git")]);
        assert_eq!(
            first("rust", src, "TcpStream::connect").args,
            vec![Some(ArgValue::Seq(vec![
                Some("h.com".into()),
                Some("80".into())
            ]))]
        );
    }

    /// The folded first argument of every `probe(..)` call in `src`, in source order.
    fn probes(lang: &str, src: &str) -> Vec<Option<ArgValue>> {
        call_args(lang, src)
            .into_iter()
            .filter(|c| c.callee == "probe")
            .map(|c| c.args.first().cloned().flatten())
            .collect()
    }

    // frob:ticket 01M9ZPGD46DPXDW15RC0DZAK5N
    // frob:tests crates/gob-symbols/src/call_args.rs::rust_const_item
    /// A qualified path never folds to a same-named local constant: only the same definition folds.
    #[test]
    #[allow(clippy::too_many_lines)] // a flat table of call-site shapes
    fn rust_qualified_path_never_folds_to_a_same_named_local_constant() {
        let local = "const K: &str = \"HOME\";\n";
        let other = "mod other { pub const K: &str = \"SECRET\"; pub mod deep { pub const K: &str = \"DEEP\"; } }\n";
        let sec = "mod other { pub const K: &str = \"SECRET\"; }\n";
        // (shape, source, expected fold of the single `probe(..)` argument)
        let cases: Vec<(&str, String, Option<&str>)> = vec![
            (
                "bare K",
                format!("{local}fn f() {{ probe(K); }}"),
                Some("HOME"),
            ),
            (
                "&K",
                format!("{local}fn f() {{ probe(&K); }}"),
                Some("HOME"),
            ),
            (
                "self::K",
                format!("{local}fn f() {{ probe(self::K); }}"),
                Some("HOME"),
            ),
            (
                "crate::other::K",
                format!("{local}{other}fn f() {{ probe(crate::other::K); }}"),
                None,
            ),
            (
                "crate::K",
                format!("{local}fn f() {{ probe(crate::K); }}"),
                None,
            ),
            (
                "other::K inline mod",
                format!("{local}{other}fn f() {{ probe(other::K); }}"),
                Some("SECRET"),
            ),
            (
                "other::deep::K inline mods",
                format!("{local}{other}fn f() {{ probe(other::deep::K); }}"),
                Some("DEEP"),
            ),
            (
                "other::K, mod not in file",
                format!("{local}fn f() {{ probe(other::K); }}"),
                None,
            ),
            (
                "super::K at file root",
                format!("{local}fn f() {{ probe(super::K); }}"),
                None,
            ),
            (
                "super::K from a mod",
                format!("{local}mod m {{ fn f() {{ probe(super::K); }} }}"),
                Some("HOME"),
            ),
            (
                "bare K does not leak into a mod",
                format!("{local}mod m {{ fn f() {{ probe(K); }} }}"),
                None,
            ),
            (
                "self::K in a mod ignores root K",
                format!("{local}mod m {{ fn f() {{ probe(self::K); }} }}"),
                None,
            ),
            (
                "const inside another module, bare",
                format!("{sec}fn f() {{ probe(K); }}"),
                None,
            ),
            (
                "Self::K from impl",
                "struct T;\nimpl T { const K: &str = \"A\"; fn f() { probe(Self::K); } }"
                    .to_owned(),
                Some("A"),
            ),
            (
                "Self::K does not take a root K",
                format!("{local}struct T;\nimpl T {{ fn f() {{ probe(Self::K); }} }}"),
                None,
            ),
            (
                "T::K assoc, not folded",
                "struct T;\nimpl T { const K: &str = \"A\"; }\nfn f() { probe(T::K); }".to_owned(),
                None,
            ),
            (
                "alias use ext::K as Y",
                format!("{local}use ext::K as Y;\nfn f() {{ probe(Y); }}"),
                None,
            ),
            (
                "imported K, no local",
                "use ext::K;\nfn f() { probe(K); }".to_owned(),
                None,
            ),
            (
                "ext::K to an external crate",
                format!("{local}fn f() {{ probe(ext::K); }}"),
                None,
            ),
            (
                "block-shadowed K",
                format!("{local}fn f() {{ const K: &str = \"SHADOW\"; probe(K); }}"),
                Some("SHADOW"),
            ),
            (
                "K declared in a sibling fn",
                "fn g() { const K: &str = \"G\"; }\nfn f() { probe(K); }".to_owned(),
                None,
            ),
            (
                "static",
                "static S: &str = \"ST\";\nfn f() { probe(S); }".to_owned(),
                Some("ST"),
            ),
            (
                "static, qualified other",
                "static S: &str = \"ST\";\nfn f() { probe(other::S); }".to_owned(),
                None,
            ),
            (
                "static mut",
                "static mut S: &str = \"ST\";\nfn f() { probe(S); }".to_owned(),
                None,
            ),
            (
                "duplicate K at root",
                "const K: &str = \"1\";\nconst K: &str = \"2\";\nfn f() { probe(K); }".to_owned(),
                None,
            ),
            (
                "generic path",
                format!("{local}fn f() {{ probe(<T>::K); }}"),
                None,
            ),
        ];
        let mut bad = Vec::new();
        for (label, src, want) in &cases {
            let got = probes("rust", src);
            let want = vec![want.map(|w| ArgValue::Str(w.to_owned()))];
            if got != want {
                bad.push(format!("{label}: got {got:?}, want {want:?}"));
            }
        }
        assert!(bad.is_empty(), "{}", bad.join("\n"));
    }

    // frob:ticket 01M9ZPGD46DPXDW15RC0DZAK5N
    // frob:tests crates/gob-symbols/src/call_args.rs::call_args
    /// The same-name collision holds for every callee a narrowing atom reads: the fold is
    /// callee-independent, so each atom's judged argument fails closed on a qualified constant.
    #[test]
    fn qualified_constant_does_not_fold_for_any_narrowed_callee() {
        for callee in [
            "std::env::var",
            "std::env::set_var",
            "TcpStream::connect",
            "TcpListener::bind",
            "std::fs::read",
            "std::fs::write",
            "Command::new",
        ] {
            let src = format!(
                "const K: &str = \"HOME\";\nfn f() {{ {callee}(crate::other::K); {callee}(other::K); {callee}(K); }}"
            );
            let got: Vec<_> = call_args("rust", &src)
                .into_iter()
                .filter(|c| c.callee == callee)
                .map(|c| c.args[0].clone())
                .collect();
            assert_eq!(got, vec![None, None, s("HOME")], "{callee}");
        }
    }

    // frob:ticket 01M9ZPGD46DPXDW15RC0DZAK5N
    // frob:tests crates/gob-symbols/src/call_args.rs::call_args
    /// Python, TypeScript and Go do not fold a qualified name at all: `other.K` is never `K`.
    #[test]
    fn a_qualified_name_does_not_fold_in_python() {
        let py = "import other\nK = 'HOME'\nprobe(other.K)\nprobe(K)\n";
        assert_eq!(probes("python", py), vec![None, s("HOME")]);
    }

    // frob:ticket 01M9ZPGD46DPXDW15RC0DZAK5N
    // frob:tests crates/gob-symbols/src/call_args.rs::call_args
    /// TypeScript does not fold a qualified name: `other.K` is never `K`.
    #[test]
    fn a_qualified_name_does_not_fold_in_typescript() {
        let ts = "import * as other from './o';\nconst K = 'HOME';\nprobe(other.K);\nprobe(K);\n";
        assert_eq!(probes("typescript", ts), vec![None, s("HOME")]);
    }

    // frob:ticket 01M9ZPGD46DPXDW15RC0DZAK5N
    // frob:tests crates/gob-symbols/src/call_args.rs::call_args
    /// Go does not fold a qualified name: `other.K` is never `K`.
    #[test]
    fn a_qualified_name_does_not_fold_in_go() {
        let go = "package p\nconst K = \"HOME\"\nfunc f() { probe(other.K); probe(K) }\n";
        assert_eq!(probes("go", go), vec![None, s("HOME")]);
    }

    // frob:tests crates/gob-symbols/src/call_args.rs::call_args
    #[test]
    fn rust_duplicate_and_mutable_statics_do_not_fold() {
        let src = "mod a { const X: &str = \"1\"; }\nmod b { const X: &str = \"2\"; }\nstatic mut M: &str = \"m\";\nfn f() { g(X); g(M); }\n";
        let got: Vec<_> = call_args("rust", src)
            .into_iter()
            .filter(|c| c.callee == "g")
            .map(|c| c.args[0].clone())
            .collect();
        assert_eq!(got, vec![None, None]);
    }

    // frob:ticket 01M973TBQ47WR8DP3H46BD2TMV
    // frob:tests crates/gob-symbols/src/call_args.rs::call_args
    #[test]
    fn typescript_literals_templates_and_constants_fold() {
        let src = "const BASE = \"https://shop.example.com\";\nfetch(\"https://a.com/x\");\nfetch(`https://b.com/y`);\nfetch(BASE + \"/orders\");\nfetch(new URL(\"https://c.com/z\"));\nfetch(`https://${host}/q`);\nfetch(url);\n";
        let got: Vec<_> = call_args("typescript", src)
            .into_iter()
            .filter(|c| c.callee == "fetch")
            .map(|c| c.args[0].clone())
            .collect();
        assert_eq!(
            got,
            vec![
                s("https://a.com/x"),
                s("https://b.com/y"),
                s("https://shop.example.com/orders"),
                s("https://c.com/z"),
                Some(ArgValue::Prefix("https://".into())),
                None
            ]
        );
    }

    // frob:ticket 01M973TBQ47WR8DP3H46BD2TMV
    // frob:tests crates/gob-symbols/src/call_args.rs::call_args
    #[test]
    fn typescript_shadowed_and_escaped_values_do_not_fold() {
        let src = "const U = \"https://a.com\";\nfunction f(U: string) { fetch(U); }\nconst V = \"https://b.com\";\nfunction g() { const V = other(); fetch(V); }\nfetch(\"x\\ny\");\n";
        let got: Vec<_> = call_args("typescript", src)
            .into_iter()
            .filter(|c| c.callee == "fetch")
            .map(|c| c.args[0].clone())
            .collect();
        assert_eq!(got, vec![None, None, None]);
    }

    /// The first argument of the first call to `name` in `calls`.
    // frob:ticket 01MA0G56B6WESXD6NHGY64FP7G
    fn first_arg_of<'a>(calls: &'a [CallArgs], name: &str) -> Option<&'a Option<ArgValue>> {
        calls.iter().find(|c| c.callee == name).map(|c| &c.args[0])
    }

    // frob:ticket 01M973TBQ47WR8DP3H46BD2TMV
    // frob:ticket 01MA0G56B6WESXD6NHGY64FP7G
    // frob:tests crates/gob-symbols/src/call_args.rs::call_args
    #[test]
    fn typescript_constructors_and_jsx_files_are_scanned() {
        let src = "const ws = new WebSocket(\"wss://h.com/s\");\nconst el = <div onClick={() => fetch(\"https://j.com\")} />;\n";
        let calls = call_args("typescript", src);
        assert_eq!(first_arg_of(&calls, "WebSocket"), Some(&s("wss://h.com/s")));
        assert_eq!(first_arg_of(&calls, "fetch"), Some(&s("https://j.com")));
    }

    // frob:tests crates/gob-symbols/src/call_args.rs::call_args
    #[test]
    fn other_languages_give_nothing() {
        assert!(call_args("c", "f(1);").is_empty());
    }

    // frob:ticket 01M9N1MCCFGF5VAEBSX752DJ33
    // frob:tests crates/gob-symbols/src/call_args.rs::call_args
    #[test]
    fn go_literals_constants_and_concatenations_fold() {
        let src = "package p\nconst Base = \"https://shop.example.com\"\nfunc f() {\n\thttp.Get(\"https://a.com/x\")\n\thttp.Get(`https://b.com/y`)\n\thttp.Get(Base + \"/orders\")\n\thttp.Get(url)\n\thttp.Get(\"x\\ny\")\n\tos.Getenv(\"HOME\")\n}\n";
        let got: Vec<_> = call_args("go", src)
            .into_iter()
            .filter(|c| c.callee == "http.Get")
            .map(|c| c.args[0].clone())
            .collect();
        assert_eq!(
            got,
            vec![
                s("https://a.com/x"),
                s("https://b.com/y"),
                s("https://shop.example.com/orders"),
                None,
                None
            ]
        );
        assert_eq!(first("go", src, "os.Getenv").args, vec![s("HOME")]);
    }

    // frob:ticket 01M9N1MCCFGF5VAEBSX752DJ33
    // frob:tests crates/gob-symbols/src/call_args.rs::is_go_binding
    #[test]
    fn go_shadowed_and_rebound_constants_do_not_fold() {
        let src = "package p\nconst U = \"https://a.com\"\nfunc f(U string) { http.Get(U) }\nconst V = \"https://b.com\"\nfunc g() { V := other(); http.Get(V) }\n";
        let got: Vec<_> = call_args("go", src)
            .into_iter()
            .filter(|c| c.callee == "http.Get")
            .map(|c| c.args[0].clone())
            .collect();
        assert_eq!(got, vec![None, None]);
    }

    // frob:ticket 01M9N1MDEV32K7DNK0ASHFKWNP
    // frob:tests crates/gob-symbols/src/call_args.rs::call_args
    #[test]
    fn a_literal_prefix_before_an_unknown_part_is_kept() {
        let p = |v: &str| Some(ArgValue::Prefix(v.to_owned()));
        let go = "package p\nfunc f() {\n\thttp.Get(\"https://a.com/c?d=\" + d)\n\thttp.Get(fmt.Sprintf(\"https://b.com/%s\", d))\n\thttp.Get(d + \"/x\")\n}\n";
        let got: Vec<_> = call_args("go", go)
            .into_iter()
            .filter(|c| c.callee == "http.Get")
            .map(|c| c.args[0].clone())
            .collect();
        assert_eq!(
            got,
            vec![p("https://a.com/c?d="), p("https://b.com/"), None]
        );
        let ts = "fetch(\"https://c.com/c?d=\" + d);\nfetch(`https://e.com/${d}`);\n";
        let got: Vec<_> = call_args("typescript", ts)
            .into_iter()
            .map(|c| c.args[0].clone())
            .collect();
        assert_eq!(got, vec![p("https://c.com/c?d="), p("https://e.com/")]);
        let py = "requests.get(f'https://f.com/{d}')\nrequests.get('https://g.com/' + d)\n";
        let got: Vec<_> = call_args("python", py)
            .into_iter()
            .map(|c| c.args[0].clone())
            .collect();
        assert_eq!(got, vec![p("https://f.com/"), p("https://g.com/")]);
    }

    // frob:ticket 01M9N1MCCFGF5VAEBSX752DJ33
    // frob:tests crates/gob-symbols/src/call_args.rs::go_shift_args
    #[test]
    fn go_leading_network_and_context_arguments_are_skipped() {
        let src = "package p\nfunc f() {\n\tnet.Dial(\"tcp\", \"h.com:80\")\n\tnet.DialTimeout(\"tcp\", \"i.com:80\", t)\n\texec.CommandContext(ctx, \"git\")\n\thttp.NewRequest(\"GET\", \"https://j.com\", nil)\n\thttp.NewRequestWithContext(ctx, \"GET\", \"https://k.com\", nil)\n\tl.Listen(ctx, \"tcp\", \":80\")\n}\n";
        assert_eq!(first("go", src, "net.Dial").args, vec![s("h.com:80")]);
        assert_eq!(first("go", src, "net.DialTimeout").args[0], s("i.com:80"));
        assert_eq!(first("go", src, "exec.CommandContext").args, vec![s("git")]);
        assert_eq!(
            first("go", src, "http.NewRequest").args[0],
            s("https://j.com")
        );
        assert_eq!(
            first("go", src, "http.NewRequestWithContext").args[0],
            s("https://k.com")
        );
        assert!(first("go", src, "l.Listen").args.is_empty());
    }
}
