//! The Python scanner: import and alias resolution over the tree-sitter-python tree.

// frob:ticket 01M5XMR67K19SFAWNTDJKKJPTT
// frob:ticket 01M65FKM97K956PQS8M509EQA2

use std::collections::BTreeMap;

use gob_languages::{Language, ParseLimits, ParseResult, parse};
use tree_sitter::Node;

use super::catalogue::{ArgInfo, Args};
use super::engine::{Binding, FileScan, Lit, State, SymPath, kids, too_deep};

/// Roots whose `getattr(<root>, <non-literal>)` is reported as an unresolved dynamic form.
const DYNAMIC_ROOTS: &[&str] = &["sys", "builtins", "os", "subprocess"];

/// How many `exec`/`eval` layers of constant source are followed before reporting unresolved.
const MAX_EVAL_DEPTH: u8 = 4;

/// Scan one parsed Python module.
pub fn scan(mut st: State<'_>, root: Node<'_>) -> FileScan {
    stmts(&mut st, root);
    st.finish()
}

/// Visit the statements under `parent` as one scope, running deferred function bodies last.
fn stmts(st: &mut State<'_>, parent: Node<'_>) {
    let mut deferred = Vec::new();
    for c in kids(parent) {
        visit(st, c, &mut deferred);
    }
    for f in deferred {
        run_function(st, f);
    }
}

fn run_function(st: &mut State<'_>, f: Node<'_>) {
    st.push();
    if let Some(params) = f.child_by_field_name("parameters") {
        for p in kids(params) {
            bind_param(st, p);
        }
    }
    if let Some(body) = f.child_by_field_name("body") {
        stmts(st, body);
    }
    st.pop();
}

fn bind_param(st: &mut State<'_>, p: Node<'_>) {
    match p.kind() {
        "identifier" => {
            let name = st.name(p).into_owned();
            st.bind(&name, Binding::Opaque);
        }
        "default_parameter" | "typed_default_parameter" => {
            if let Some(n) = p.child_by_field_name("name") {
                bind_param(st, n);
            }
        }
        _ => {
            if let Some(first) = kids(p).into_iter().next() {
                bind_param(st, first);
            }
        }
    }
}

/// Bind every identifier of an assignment/loop/with target as a local value.
fn bind_targets(st: &mut State<'_>, n: Node<'_>) {
    match n.kind() {
        "identifier" => {
            let name = st.name(n).into_owned();
            st.bind(&name, Binding::Opaque);
        }
        "attribute" | "subscript" => {}
        _ => {
            for c in kids(n) {
                bind_targets(st, c);
            }
        }
    }
}

// frob:ticket 01M9M05AK33KGPJ0N1PBKQAKA1
#[allow(
    clippy::too_many_lines,
    reason = "one match over every Python node kind"
)]
fn visit<'t>(st: &mut State<'_>, n: Node<'t>, d: &mut Vec<Node<'t>>) {
    match n.kind() {
        "comment" | "global_statement" | "nonlocal_statement" | "dotted_name" | "type"
        | "pass_statement" => {}
        "string" => {
            for c in kids(n) {
                if c.kind() == "interpolation" {
                    visit(st, c, d);
                }
            }
        }
        "import_statement" => do_import(st, n),
        "import_from_statement" => do_from(st, n),
        "function_definition" => {
            if let Some(name) = n.child_by_field_name("name") {
                let name = st.name(name).into_owned();
                st.bind(&name, Binding::Opaque);
            }
            if let Some(params) = n.child_by_field_name("parameters") {
                for p in kids(params) {
                    if let Some(v) = p.child_by_field_name("value") {
                        visit(st, v, d);
                    }
                }
            }
            d.push(n);
        }
        "class_definition" => {
            if let Some(name) = n.child_by_field_name("name") {
                let name = st.name(name).into_owned();
                st.bind(&name, Binding::Opaque);
            }
            if let Some(sup) = n.child_by_field_name("superclasses") {
                visit(st, sup, d);
            }
            // Methods run after the class frame is popped: a class scope is not visible from
            // inside its methods, so `def print(self): print(..)` calls the builtin.
            st.push();
            if let Some(body) = n.child_by_field_name("body") {
                for c in kids(body) {
                    visit(st, c, d);
                }
            }
            st.pop();
        }
        "lambda" => {
            st.push();
            if let Some(params) = n.child_by_field_name("parameters") {
                for p in kids(params) {
                    bind_param(st, p);
                }
            }
            if let Some(b) = n.child_by_field_name("body") {
                visit(st, b, d);
            }
            st.pop();
        }
        "assignment" => do_assign(st, n, d),
        "augmented_assignment" => {
            if extend_dunder_all(st, n) {
                return;
            }
            if let Some(r) = n.child_by_field_name("right") {
                visit(st, r, d);
            }
            if let Some(l) = n.child_by_field_name("left") {
                bind_targets(st, l);
            }
        }
        "for_statement" => {
            if let Some(r) = n.child_by_field_name("right") {
                visit(st, r, d);
            }
            if let Some(l) = n.child_by_field_name("left") {
                bind_targets(st, l);
            }
            for f in ["body", "alternative"] {
                if let Some(b) = n.child_by_field_name(f) {
                    visit(st, b, d);
                }
            }
        }
        "with_clause" => {
            for item in kids(n) {
                let Some(v) = item.child_by_field_name("value") else {
                    continue;
                };
                if v.kind() == "as_pattern" {
                    if let Some(e) = kids(v).into_iter().next() {
                        visit(st, e, d);
                    }
                    if let Some(a) = v.child_by_field_name("alias") {
                        bind_targets(st, a);
                    }
                } else {
                    visit(st, v, d);
                }
            }
        }
        "except_clause" => {
            for c in kids(n) {
                if c.kind() == "as_pattern" {
                    if let Some(e) = kids(c).into_iter().next() {
                        visit(st, e, d);
                    }
                    if let Some(a) = c.child_by_field_name("alias") {
                        bind_targets(st, a);
                    }
                } else {
                    visit(st, c, d);
                }
            }
        }
        "list_comprehension"
        | "set_comprehension"
        | "dictionary_comprehension"
        | "generator_expression" => {
            st.push();
            for c in kids(n) {
                if c.kind() == "for_in_clause" {
                    if let Some(r) = c.child_by_field_name("right") {
                        visit(st, r, d);
                    }
                    if let Some(l) = c.child_by_field_name("left") {
                        bind_targets(st, l);
                    }
                }
            }
            for c in kids(n) {
                if c.kind() != "for_in_clause" {
                    visit(st, c, d);
                }
            }
            st.pop();
        }
        "named_expression" => {
            if let Some(v) = n.child_by_field_name("value") {
                visit(st, v, d);
            }
            if let Some(l) = n.child_by_field_name("name") {
                bind_targets(st, l);
            }
        }
        "keyword_argument" => {
            if let Some(v) = n.child_by_field_name("value") {
                visit(st, v, d);
            }
        }
        "call" => do_call(st, n, d),
        "attribute" | "subscript" => {
            if let Some((p, _)) = path_of(st, n, true)
                && st.hit_ref(n, &p)
            {
                return;
            }
            for c in member_children(n) {
                visit(st, c, d);
            }
        }
        "identifier" => {
            if let Some((p, _)) = path_of(st, n, true) {
                st.hit_ref(n, &p);
            }
        }
        _ => {
            for c in kids(n) {
                visit(st, c, d);
            }
        }
    }
}

/// The children of an `attribute` or `subscript` that are expressions to visit: an attribute's
/// member name (`obj.print`) is a field name, not a reference to the builtin of that name.
// frob:ticket 01M9M05AK33KGPJ0N1PBKQAKA1
fn member_children(n: Node<'_>) -> Vec<Node<'_>> {
    if n.kind() == "attribute" {
        return n.child_by_field_name("object").into_iter().collect();
    }
    kids(n)
}

fn do_assign<'t>(st: &mut State<'_>, n: Node<'t>, d: &mut Vec<Node<'t>>) {
    let left = n.child_by_field_name("left");
    let right = n.child_by_field_name("right");
    match (left, right) {
        (Some(lhs), Some(rhs)) if lhs.kind() == "identifier" => {
            let name = st.name(lhs).into_owned();
            if name == DUNDER_ALL && record_dunder_all(st, rhs, false) {
                return;
            }
            if let Some(text) = const_str(st, rhs) {
                st.bind(&name, Binding::Lit(Lit::Str(text)));
                return;
            }
            match path_of(st, rhs, false) {
                Some((p, explicit)) if explicit || st.group.any_atom(&p) => {
                    st.bind(&name, Binding::Alias(p));
                }
                _ => {
                    visit(st, rhs, d);
                    st.bind(&name, Binding::Opaque);
                }
            }
        }
        (lhs, rhs) => {
            if let Some(rhs) = rhs {
                visit(st, rhs, d);
            }
            if let Some(lhs) = lhs {
                if matches!(lhs.kind(), "attribute" | "subscript") {
                    visit(st, lhs, d);
                } else {
                    bind_targets(st, lhs);
                }
            }
        }
    }
}

/// The export-table key under which a module's literal `__all__` names are recorded.
const DUNDER_ALL: &str = "__all__";

/// The string-literal names of a list or tuple `__all__` value, or `None` when it is not a plain literal.
fn all_names(st: &State<'_>, rhs: Node<'_>) -> Option<Vec<String>> {
    if !matches!(rhs.kind(), "list" | "tuple") {
        return None;
    }
    kids(rhs).into_iter().map(|c| string_lit(st, c)).collect()
}

/// Record a module-level literal `__all__` (or append to it when `append`); false when not recordable.
///
/// The names ride in the module frame under [`DUNDER_ALL`] so they reach the file's exports.
fn record_dunder_all(st: &mut State<'_>, rhs: Node<'_>, append: bool) -> bool {
    if st.frames.len() != 1 {
        return false;
    }
    let Some(mut names) = all_names(st, rhs) else {
        return false;
    };
    if append {
        match st.frames[0].get(DUNDER_ALL) {
            Some(Binding::Alias(prev)) => {
                let mut all = prev.clone();
                all.append(&mut names);
                names = all;
            }
            _ => return false,
        }
    }
    tracing::debug!(names = names.len(), "recorded module __all__");
    st.frames[0].insert(DUNDER_ALL.to_owned(), Binding::Alias(names));
    true
}

/// Handle `__all__ += [..]` at module level; true when it was consumed as an `__all__` extension.
fn extend_dunder_all(st: &mut State<'_>, n: Node<'_>) -> bool {
    let (Some(l), Some(r)) = (
        n.child_by_field_name("left"),
        n.child_by_field_name("right"),
    ) else {
        return false;
    };
    l.kind() == "identifier"
        && st.name(l) == DUNDER_ALL
        && st.txt(n).contains("+=")
        && record_dunder_all(st, r, true)
}

fn do_call<'t>(st: &mut State<'_>, n: Node<'t>, d: &mut Vec<Node<'t>>) {
    let Some(f) = n.child_by_field_name("function") else {
        return;
    };
    let arg_node = n.child_by_field_name("arguments");
    let cp = path_of(st, f, true).map(|(p, _)| p);
    if let (Some(p), Some(a)) = (&cp, arg_node) {
        flag_dynamic(st, n, p, a);
    }
    if let (Some(p), Some(a)) = (&cp, arg_node)
        && matches!(p.join(".").as_str(), "builtins.exec" | "builtins.eval")
    {
        eval_source(st, n, a);
    }
    let args = arg_node.map_or_else(Args::default, |a| args_of(st, a));
    let outer_hits = cp
        .as_ref()
        .is_some_and(|p| st.group.first_match(p, &args).is_some());
    let recv_hit = !outer_hits && receiver_ctor_hit(st, f);
    let hit = recv_hit || cp.as_ref().is_some_and(|p| st.hit_call(n, p, &args));
    if !hit
        && !st.in_chain
        && cp
            .as_ref()
            .is_some_and(|p| st.group.mode_unresolved(p, &args))
    {
        st.unres(n, "open with a mode that is not a known constant");
    }
    st.scoped_flags(|st| {
        if hit {
            st.in_chain = true;
            visit(st, f, d);
            st.suppress = true;
        } else {
            visit(st, f, d);
        }
        st.in_chain = false;
        if let Some(a) = arg_node {
            for c in kids(a) {
                visit(st, c, d);
            }
        }
    });
}

/// Record the receiver constructor of a chained method call (`Path('/dev/stderr').write_text(..)`)
/// when its own arguments name a std stream; true when a hit was recorded at the receiver.
///
/// The method's arguments never carry the path, so without this the chain would be cleared as an
/// advisory file write and the std-stream destination would go unreported.
fn receiver_ctor_hit(st: &mut State<'_>, f: Node<'_>) -> bool {
    if st.in_chain {
        return false;
    }
    let mut cur = f;
    while cur.kind() == "attribute" {
        let Some(recv) = cur
            .child_by_field_name("object")
            .filter(|o| o.kind() == "call")
        else {
            return false;
        };
        let Some(ctor) = recv.child_by_field_name("function") else {
            return false;
        };
        if let Some((p, _)) = path_of(st, ctor, true) {
            let args = recv
                .child_by_field_name("arguments")
                .map_or_else(Args::default, |a| args_of(st, a));
            if st.group.first_match(&p, &args).is_some() {
                tracing::debug!(path = %p.join("."), "chained receiver constructor names a std stream");
                return st.hit_call(recv, &p, &args);
            }
        }
        cur = ctor;
    }
    false
}

/// The constant text of a string expression: literals, implicit and `+` concatenation, and
/// names bound once to such a constant. `None` for f-strings and anything computed.
fn const_str(st: &State<'_>, n: Node<'_>) -> Option<String> {
    match n.kind() {
        "string" => {
            let raw = string_lit(st, n)?;
            let prefix: String = st
                .txt(n)
                .chars()
                .take_while(char::is_ascii_alphabetic)
                .collect();
            if prefix.to_ascii_lowercase().contains('r') {
                Some(raw)
            } else {
                unescape(&raw)
            }
        }
        "concatenated_string" => kids(n).into_iter().map(|c| const_str(st, c)).collect(),
        "parenthesized_expression" => const_str(st, kids(n).into_iter().next()?),
        "binary_operator" => {
            if n.child_by_field_name("operator").map(|o| st.txt(o)) != Some("+") {
                return None;
            }
            let l = const_str(st, n.child_by_field_name("left")?)?;
            let r = const_str(st, n.child_by_field_name("right")?)?;
            Some(l + &r)
        }
        "identifier" => match st.lookup(&st.name(n)) {
            Some(Binding::Lit(Lit::Str(t))) => Some(t.clone()),
            _ => None,
        },
        _ => None,
    }
}

/// Decode the simple escapes of a Python string body; `None` for an escape it cannot decode.
fn unescape(raw: &str) -> Option<String> {
    let mut out = String::new();
    let mut it = raw.chars();
    while let Some(c) = it.next() {
        if c != '\\' {
            out.push(c);
            continue;
        }
        match it.next()? {
            'n' => out.push('\n'),
            't' => out.push('\t'),
            'r' => out.push('\r'),
            '\\' => out.push('\\'),
            '\'' => out.push('\''),
            '"' => out.push('"'),
            '\n' => {}
            _ => return None,
        }
    }
    Some(out)
}

/// The source an `exec`/`eval` argument denotes: a constant string or `compile(<constant>, ..)`.
fn eval_arg_source(st: &mut State<'_>, arg: Node<'_>) -> Option<String> {
    if let Some(t) = const_str(st, arg) {
        return Some(t);
    }
    if arg.kind() != "call" {
        return None;
    }
    let (p, _) = path_of(st, arg.child_by_field_name("function")?, true)?;
    if p != ["builtins", "compile"] {
        return None;
    }
    const_str(st, *kids(arg.child_by_field_name("arguments")?).first()?)
}

// frob:ticket 01M9124N08SQ64ZYKJS0SWB849
/// Resolve `exec`/`eval` of constant source by scanning that source as Python in the current
/// scope; hits land on the call, and a non-constant or unparsable source is reported unresolved.
fn eval_source(st: &mut State<'_>, call: Node<'_>, args: Node<'_>) {
    let Some(first) = kids(args).into_iter().next() else {
        return;
    };
    let Some(text) = eval_arg_source(st, first) else {
        st.unres(
            call,
            "exec or eval of a source that is not a constant string",
        );
        return;
    };
    if st.eval_depth >= MAX_EVAL_DEPTH {
        st.unres(call, "exec or eval nested too deeply to follow");
        return;
    }
    let parsed = parse(Language::Python, &text, &ParseLimits::default());
    let ParseResult::Parsed(tree) = parsed else {
        st.unres(call, "exec or eval of constant source that does not parse");
        return;
    };
    if tree.root().has_error() {
        st.unres(call, "exec or eval of constant source that does not parse");
        return;
    }
    if too_deep(tree.root()) {
        st.unres(
            call,
            "exec or eval of constant source that nests too deeply",
        );
        return;
    }
    tracing::debug!(file = %st.ctx.path, depth = st.eval_depth, "following exec/eval constant source");
    let mut inner = State::new(st.group, st.ctx, &text);
    let kept = if let Some(ns) = explicit_namespace(st, args) {
        inner.frames = vec![ns];
        None
    } else {
        // Lend the caller scope instead of cloning it, so many exec calls do not each copy
        // every binding; the source's own bindings land in an extra frame that is dropped.
        let depth = (st.frames.len(), st.globs.len());
        inner.frames = std::mem::take(&mut st.frames);
        inner.push();
        inner.globs = std::mem::take(&mut st.globs);
        Some(depth)
    };
    inner.eval_depth = st.eval_depth + 1;
    stmts(&mut inner, tree.root());
    if let Some(depth) = kept {
        st.frames = std::mem::take(&mut inner.frames);
        st.frames.truncate(depth.0);
        st.globs = std::mem::take(&mut inner.globs);
        st.globs.truncate(depth.1);
    }
    let scan = inner.finish_nested();
    st.logging_seen |= scan.logging_seen;
    for h in scan.hits {
        st.hits.push(super::engine::Hit {
            start: call.start_byte(),
            end: call.end_byte(),
            ..h
        });
    }
    for u in scan.unresolved {
        st.unres(call, &u.what);
    }
}

/// The namespace an `exec`/`eval` call gives its source when `globals` is a dict literal with
/// literal string keys (and no `locals` argument): the caller scope does not leak in, only the
/// listed names, each bound to what its value denotes there. `None` for any other form
/// (`globals()`, a variable, `**` splats), which keeps the caller scope as an over-approximation.
fn explicit_namespace(st: &mut State<'_>, args: Node<'_>) -> Option<BTreeMap<String, Binding>> {
    let all = kids(args);
    let mut globals = None;
    let mut positional = 0;
    for a in &all {
        if a.kind() == "keyword_argument" {
            let name = st.name(a.child_by_field_name("name")?).into_owned();
            match name.as_str() {
                "globals" => globals = a.child_by_field_name("value"),
                "locals" => return None,
                _ => {}
            }
        } else {
            positional += 1;
            match positional {
                2 => globals = Some(*a),
                3 => return None,
                _ => {}
            }
        }
    }
    let dict = globals.filter(|d| d.kind() == "dictionary")?;
    let mut ns = BTreeMap::new();
    for pair in kids(dict) {
        if pair.kind() != "pair" {
            return None;
        }
        let key = string_lit(st, pair.child_by_field_name("key")?)?;
        let binding = match path_of(st, pair.child_by_field_name("value")?, false) {
            Some((p, true)) => Binding::Alias(p),
            _ => Binding::Opaque,
        };
        ns.insert(key, binding);
    }
    Some(ns)
}

/// Report `getattr(<sys|builtins|os|subprocess>, <non-literal>)` as an unresolved dynamic form.
fn flag_dynamic(st: &mut State<'_>, n: Node<'_>, callee: &[String], args: Node<'_>) {
    if callee != ["builtins", "getattr"] {
        return;
    }
    let a = kids(args);
    if a.len() < 2 || a[1].kind() == "string" {
        return;
    }
    if let Some((p, _)) = path_of(st, a[0], true)
        && p.len() == 1
        && DYNAMIC_ROOTS.contains(&p[0].as_str())
    {
        st.unres(n, "getattr on an output module with a non-literal name");
    }
}

fn args_of(st: &mut State<'_>, a: Node<'_>) -> Args {
    let mut out = Args::default();
    for c in kids(a) {
        match c.kind() {
            "keyword_argument" => {
                if let (Some(k), Some(v)) = (
                    c.child_by_field_name("name"),
                    c.child_by_field_name("value"),
                ) {
                    let key = st.name(k).into_owned();
                    let info = arg_info(st, v);
                    out.kw.push((key, info));
                }
            }
            "list_splat" | "dictionary_splat" | "comment" => {}
            _ => {
                let info = arg_info(st, c);
                out.pos.push(info);
            }
        }
    }
    out
}

fn arg_info(st: &mut State<'_>, n: Node<'_>) -> ArgInfo {
    ArgInfo {
        int: (n.kind() == "integer")
            .then(|| st.txt(n).replace('_', "").parse::<i64>().ok())
            .flatten(),
        text: const_str(st, n),
        path: path_of(st, n, true).map(|(p, _)| p),
        truthy: n.kind() == "true",
    }
}

/// The text of a plain (non-interpolated) string literal.
fn string_lit(st: &State<'_>, n: Node<'_>) -> Option<String> {
    if n.kind() != "string" {
        return None;
    }
    let mut out = String::new();
    for c in kids(n) {
        match c.kind() {
            "string_content" => out.push_str(st.txt(c)),
            "interpolation" => return None,
            _ => {}
        }
    }
    Some(out)
}

fn do_import(st: &mut State<'_>, n: Node<'_>) {
    for c in kids(n) {
        match c.kind() {
            "dotted_name" => {
                let segs: SymPath = st.name(c).split('.').map(str::to_owned).collect();
                let head = segs[0].clone();
                st.bind(&head, Binding::Alias(vec![head.clone()]));
                st.note(&segs);
            }
            "aliased_import" => {
                if let (Some(name), Some(alias)) = (
                    c.child_by_field_name("name"),
                    c.child_by_field_name("alias"),
                ) {
                    let segs: SymPath = st.name(name).split('.').map(str::to_owned).collect();
                    let alias = st.name(alias).into_owned();
                    let linked = st.ctx.project.link(segs);
                    st.bind(&alias, Binding::Alias(linked));
                }
            }
            _ => {}
        }
    }
}

/// The module package directory segments of the current file (`src/pkg/util.py` gives `src.pkg`).
fn package_of(path: &str) -> Vec<String> {
    let mut parts: Vec<String> = path.split('/').map(str::to_owned).collect();
    parts.pop();
    parts
}

fn do_from(st: &mut State<'_>, n: Node<'_>) {
    let Some(m) = n.child_by_field_name("module_name") else {
        return;
    };
    let mut module: SymPath = Vec::new();
    if m.kind() == "relative_import" {
        let mut dots = 0usize;
        let mut rest = String::new();
        for c in kids(m) {
            match c.kind() {
                "import_prefix" => dots = st.txt(c).len(),
                "dotted_name" => rest = st.name(c).into_owned(),
                _ => {}
            }
        }
        let mut pkg = package_of(st.ctx.path);
        for _ in 1..dots {
            pkg.pop();
        }
        module = pkg;
        module.extend(rest.split('.').filter(|s| !s.is_empty()).map(str::to_owned));
    } else {
        module.extend(st.name(m).split('.').map(str::to_owned));
    }
    st.note(&module);
    let mut names = Vec::new();
    for c in kids(n) {
        if c.id() == m.id() {
            continue;
        }
        match c.kind() {
            "dotted_name" => names.push((st.name(c).into_owned(), st.name(c).into_owned())),
            "aliased_import" => {
                if let (Some(a), Some(b)) = (
                    c.child_by_field_name("name"),
                    c.child_by_field_name("alias"),
                ) {
                    names.push((st.name(a).into_owned(), st.name(b).into_owned()));
                }
            }
            "wildcard_import" => star_import(st, &module),
            _ => {}
        }
    }
    for (name, local) in names {
        let mut p = module.clone();
        p.push(name);
        let linked = st.ctx.project.link(p);
        st.bind(&local, Binding::Alias(linked));
    }
}

/// Bind the exports a project `module` lists in `__all__` (every public one without it) for
/// `from module import *`, and keep the module
/// as a glob prefix so unknown names still resolve against symbol modules like `sys`.
fn star_import(st: &mut State<'_>, module: &SymPath) {
    st.globs.push(module.clone());
    let Some(exports) = st.ctx.project.exports_of(module) else {
        return;
    };
    let listed = exports.get(DUNDER_ALL);
    let public: Vec<(String, SymPath)> = exports
        .iter()
        .filter(|(k, _)| match listed {
            Some(all) => k.as_str() != DUNDER_ALL && all.contains(k),
            None => !k.starts_with('_'),
        })
        .map(|(k, v)| (k.clone(), v.clone()))
        .collect();
    tracing::debug!(module = %module.join("."), names = public.len(), "star import of a project module");
    for (name, target) in public {
        let linked = st.ctx.project.link(target);
        st.bind(&name, Binding::Alias(linked));
    }
}

/// The symbol path an expression denotes, and whether its head was explicitly bound.
///
/// `value_calls` lets a call stand for its callee path (`subprocess.Popen(..).wait`).
fn path_of(st: &mut State<'_>, n: Node<'_>, value_calls: bool) -> Option<(SymPath, bool)> {
    match n.kind() {
        "identifier" => {
            let name = st.name(n).into_owned();
            match st.lookup(&name) {
                Some(Binding::Alias(p)) => return Some((p.clone(), true)),
                Some(Binding::Opaque | Binding::Lit(_)) => return None,
                None => {}
            }
            if name == "__builtins__" {
                return Some((vec!["builtins".to_owned()], false));
            }
            for g in &st.globs {
                let mut cand = g.clone();
                cand.push(name.clone());
                if st.group.any_atom(&cand) {
                    return Some((cand, true));
                }
            }
            Some((vec!["builtins".to_owned(), name.clone()], false))
        }
        "attribute" => {
            let obj = n.child_by_field_name("object")?;
            let attr = st.name(n.child_by_field_name("attribute")?).into_owned();
            let (mut p, e) = path_of(st, obj, value_calls)?;
            if attr != "__dict__" {
                p.push(attr);
            }
            Some((st.ctx.project.link(p), e))
        }
        "subscript" => {
            let obj = n.child_by_field_name("value")?;
            let key = string_lit(st, n.child_by_field_name("subscript")?)?;
            let (mut p, e) = path_of(st, obj, value_calls)?;
            p.push(key);
            Some((p, e))
        }
        "parenthesized_expression" => path_of(st, kids(n).into_iter().next()?, value_calls),
        "call" => {
            let f = n.child_by_field_name("function")?;
            let (cp, e) = path_of(st, f, value_calls)?;
            let args = kids(n.child_by_field_name("arguments")?);
            match cp.join(".").as_str() {
                "builtins.getattr" if args.len() >= 2 => {
                    let key = string_lit(st, args[1])?;
                    let (mut p, e) = path_of(st, args[0], value_calls)?;
                    p.push(key);
                    return Some((p, e));
                }
                "builtins.vars" if args.len() == 1 => {
                    return path_of(st, args[0], value_calls);
                }
                "importlib.import_module" | "builtins.__import__" => {
                    let name = string_lit(st, *args.first()?)?;
                    let segs: SymPath = if cp[0] == "builtins" {
                        vec![name.split('.').next()?.to_owned()]
                    } else {
                        name.split('.').map(str::to_owned).collect()
                    };
                    return Some((segs, true));
                }
                "functools.partial" if !args.is_empty() => {
                    return path_of(st, args[0], value_calls);
                }
                _ => {}
            }
            value_calls.then_some((cp, e))
        }
        _ => None,
    }
}
