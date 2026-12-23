//! Signature facts: the types a function names in its parameters and return, and the fields of a
//! declared type, read from the syntax tree (language-v2.md L14, flows-v2.md 5.2).
//!
//! The facts are names, not resolutions. A type is `Named` by its last path segment, or `Opaque`
//! when the syntax says nothing a reader can follow (`dyn`, `impl`, a generic parameter, `Any`, a
//! missing Python annotation). A caller resolves a name against the declarations of the whole
//! snapshot and fails closed on whatever it cannot place.
//!
//! Read: Rust, Python, TypeScript and TSX. Other languages return `None`.

// frob:ticket 01MA7BBWXF7HVW4TFX2KZ92V9R

use std::collections::BTreeSet;

use gob_languages::{Language, ParseLimits, ParseResult, parse};
use tree_sitter::Node;

use crate::tree_text::text;

/// The languages whose signatures are read.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum SigLang {
    /// Rust (`fn`, `struct`, `enum`).
    Rust,
    /// Python (`def`, `class`).
    Python,
    /// TypeScript (`function`, `class`, `interface`, `type`).
    TypeScript,
    /// TypeScript with JSX (`.tsx`).
    Tsx,
}

impl SigLang {
    /// The language of a repo path by its extension, `None` for one whose signatures are not read.
    #[must_use]
    pub fn of_path(path: &str) -> Option<Self> {
        match path.rsplit('.').next()? {
            "rs" => Some(Self::Rust),
            "py" => Some(Self::Python),
            "ts" | "mts" | "cts" => Some(Self::TypeScript),
            "tsx" => Some(Self::Tsx),
            _ => None,
        }
    }
}

/// One type a signature names.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum SigType {
    /// A type by its last path segment (`AccountRow` for `db.models.AccountRow`).
    Named(String),
    /// A type the syntax does not pin down: why (`dyn`, `generic parameter T`, `unannotated`).
    Opaque(String),
}

/// What a function returns, coarsely, for the data direction of a verb.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum RetShape {
    /// Nothing (`()`, no return type, `None`).
    Unit,
    /// A boolean.
    Bool,
    /// A result that carries no value, only an error (`Result<(), E>`, `Result<bool, E>`).
    ErrorOnly,
    /// Any other value.
    Data,
    /// Not stated (an unannotated Python function).
    Unknown,
}

/// The signature of one function.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct FnSignature {
    /// The unit qualifier within the file: `[name]` or `[Type, name]`.
    pub qual: Vec<String>,
    /// True when callers outside the file may use it (Rust `pub`, a Python name without `_`).
    pub public: bool,
    /// The types its parameters name (receivers excluded).
    pub params: Vec<SigType>,
    /// The types its return names.
    pub ret: Vec<SigType>,
    /// The coarse shape of the return.
    pub ret_shape: RetShape,
    /// The error types the body raises directly (`raise X(...)`, `raise X`), by last segment, in
    /// name order without repeats. Empty when none, when a `try` may swallow them, or when the
    /// language is not scanned.
    pub raises: Vec<String>,
    /// True when `raises` is the whole set the unit can raise: the body is scanned (Python and
    /// TypeScript and Rust), holds no bare or computed `raise`/`throw`, no `try` or `?`, and no call
    /// other than the constructor a `raise`/`throw`/`Err` names. False means more errors may escape.
    pub raises_closed: bool,
    /// True when the unit is declared `async` (Rust `async fn`, Python `async def`, a TypeScript
    /// `async` function or method).
    pub is_async: bool,
}

/// A declared type and the types of its public fields (one level).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct TypeDecl {
    /// The type's name.
    pub name: String,
    /// The types its public fields name.
    pub fields: Vec<SigType>,
    /// The named members with their type text and whether a reader must find them, or `None` for a
    /// shape with no named members (an enum, a tuple struct, a class with none).
    pub members: Option<Vec<Member>>,
}

/// One named member of a declared type.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Member {
    /// The member's name.
    pub name: String,
    /// The member's type as written, whitespace removed.
    pub ty: String,
    /// True when the member has no default and is not optional.
    pub required: bool,
}

/// The signature facts of one file.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct FileSignatures {
    /// The functions and methods.
    pub fns: Vec<FnSignature>,
    /// The declared types.
    pub types: Vec<TypeDecl>,
}

/// The signature facts of `source`, or `None` for a language not read or a file that does not parse.
#[must_use]
pub fn file_signatures(lang: SigLang, source: &str) -> Option<FileSignatures> {
    let l = match lang {
        SigLang::Rust => Language::Rust,
        SigLang::Python => Language::Python,
        SigLang::TypeScript => Language::TypeScript,
        SigLang::Tsx => Language::Tsx,
    };
    let ParseResult::Parsed(tree) = parse(l, source, &ParseLimits::default()) else {
        return None;
    };
    let mut out = FileSignatures::default();
    match lang {
        SigLang::Rust => rust_items(&tree.text, tree.root(), None, &mut out),
        SigLang::Python => python_items(&tree.text, tree.root(), None, &mut out),
        SigLang::TypeScript | SigLang::Tsx => ts_items(&tree.text, tree.root(), &mut out),
    }
    Some(out)
}

fn named_children(n: Node<'_>) -> Vec<Node<'_>> {
    let mut c = n.walk();
    n.named_children(&mut c).collect()
}

/// The last `::` or `.` segment of a path as written.
fn last_segment(path: &str) -> &str {
    path.rsplit(['.', ':']).next().unwrap_or(path)
}

// ---- Rust ----

fn rust_items(src: &str, node: Node<'_>, owner: Option<&str>, out: &mut FileSignatures) {
    for item in named_children(node) {
        match item.kind() {
            "function_item" => rust_fn(src, item, owner, false, out),
            "mod_item" => {
                if let Some(body) = item.child_by_field_name("body") {
                    rust_items(src, body, None, out);
                }
            }
            "impl_item" => {
                let owner = item
                    .child_by_field_name("type")
                    .map(|t| impl_owner(text(src, t)));
                let by_trait = item.child_by_field_name("trait").is_some();
                if let (Some(o), Some(body)) = (owner, item.child_by_field_name("body")) {
                    for f in named_children(body)
                        .into_iter()
                        .filter(|f| f.kind() == "function_item")
                    {
                        rust_fn(src, f, Some(&o), by_trait, out);
                    }
                }
            }
            "struct_item" | "enum_item" | "union_item" | "type_item" | "trait_item" => {
                rust_type(src, item, out);
                if item.kind() == "trait_item" {
                    rust_trait_methods(src, item, out);
                }
            }
            _ => {}
        }
    }
}

/// The methods a trait declares or provides, owned by the trait and public for its callers.
// frob:ticket 01MADCYBYJGABF88PJFFRECCFM
fn rust_trait_methods(src: &str, item: Node<'_>, out: &mut FileSignatures) {
    let (Some(name), Some(body)) = (
        item.child_by_field_name("name").map(|n| text(src, n)),
        item.child_by_field_name("body"),
    ) else {
        return;
    };
    for f in named_children(body)
        .into_iter()
        .filter(|f| matches!(f.kind(), "function_item" | "function_signature_item"))
    {
        rust_fn(src, f, Some(name), true, out);
    }
}

/// The type an `impl` is for, by its last path segment without generic arguments (`Lexer<'a>` is `Lexer`).
// frob:ticket 01MACYTRXHFWNC1X812Y43KZFB
fn impl_owner(ty: &str) -> String {
    let bare = ty.split('<').next().unwrap_or(ty);
    last_segment(bare.trim()).to_owned()
}

/// True when the unit carries the `async` keyword: a direct `async` token (Python, TypeScript) or
/// an `async` among the Rust function modifiers.
// frob:ticket 01MA7BBWXF7HVW4TFX2KZ92V9R
fn is_async(src: &str, f: Node<'_>) -> bool {
    let mut cur = f.walk();
    f.children(&mut cur).any(|c| {
        c.kind() == "async"
            || (c.kind() == "function_modifiers"
                && text(src, c).split_whitespace().any(|w| w == "async"))
    })
}

fn is_pub(src: &str, n: Node<'_>) -> bool {
    named_children(n)
        .into_iter()
        .any(|c| c.kind() == "visibility_modifier" && text(src, c).trim() == "pub")
}

fn generic_names(src: &str, f: Node<'_>) -> BTreeSet<String> {
    let mut names = BTreeSet::new();
    if let Some(tp) = f.child_by_field_name("type_parameters") {
        for p in named_children(tp) {
            let name = match p.kind() {
                "type_identifier" => Some(p),
                "constrained_type_parameter" => p.child_by_field_name("left"),
                "type_parameter" => p.child_by_field_name("name"),
                _ => None,
            };
            if let Some(n) = name {
                names.insert(text(src, n).to_owned());
            }
        }
    }
    names
}

fn rust_fn(src: &str, f: Node<'_>, owner: Option<&str>, by_trait: bool, out: &mut FileSignatures) {
    let Some(name) = f.child_by_field_name("name").map(|n| text(src, n)) else {
        return;
    };
    let generics = generic_names(src, f);
    let mut params = Vec::new();
    if let Some(ps) = f.child_by_field_name("parameters") {
        for p in named_children(ps)
            .into_iter()
            .filter(|p| p.kind() == "parameter")
        {
            if let Some(t) = p.child_by_field_name("type") {
                rust_types(src, t, &generics, &mut params);
            }
        }
    }
    let mut ret = Vec::new();
    let ret_node = f.child_by_field_name("return_type");
    if let Some(t) = ret_node {
        rust_types(src, t, &generics, &mut ret);
    }
    let mut qual: Vec<String> = owner.map(str::to_owned).into_iter().collect();
    qual.push(name.to_owned());
    let (raises, raises_closed) = f
        .child_by_field_name("body")
        .map_or((Vec::new(), false), |b| rust_raises(src, b));
    out.fns.push(FnSignature {
        qual,
        public: by_trait || is_pub(src, f),
        params,
        ret,
        ret_shape: ret_node.map_or(RetShape::Unit, |t| rust_ret_shape(src, t)),
        raises,
        raises_closed,
        is_async: is_async(src, f),
    });
}

/// The errors a Rust body returns directly (`Err(Kind)`, `Err(E::Kind(..))`, `Err(E { .. })`), by
/// the last path segment, and whether that is the whole set. Closures and nested items are not the
/// unit's own body and are skipped; a `?`, a macro, a call other than a constructor or a variant,
/// or an `Err` of anything but a constructor (a variable, a method call) opens the set.
// frob:ticket 01MADXQHEJQ4AMQBT10SFK80PM
fn rust_raises(src: &str, body: Node<'_>) -> (Vec<String>, bool) {
    let mut raises = Vec::new();
    let mut closed = true;
    let mut stack = vec![body];
    while let Some(n) = stack.pop() {
        match n.kind() {
            "closure_expression" | "function_item" | "impl_item" | "trait_item" => {}
            "try_expression" | "macro_invocation" => closed = false,
            "call_expression" => {
                let func = n.child_by_field_name("function");
                let args = n.child_by_field_name("arguments");
                if func.is_some_and(|c| text(src, c) == "Err") {
                    let arg = args.and_then(|a| named_children(a).into_iter().next());
                    match arg.and_then(|a| rust_ctor(src, a)) {
                        Some((nm, rest)) => {
                            if !raises.contains(&nm) {
                                raises.push(nm);
                            }
                            stack.extend(rest);
                        }
                        None => closed = false,
                    }
                } else if func.is_some_and(|c| text(src, c) == "Ok") {
                    stack.extend(args);
                } else {
                    // Any other call may return an error through this body's `Err`, or a `match`.
                    closed = false;
                    stack.extend(named_children(n));
                }
            }
            _ => stack.extend(named_children(n)),
        }
    }
    raises.sort();
    (raises, closed)
}

/// The name a constructor expression builds (an uppercase last segment) and the child nodes still
/// to scan, or `None` when the expression is not a constructor.
fn rust_ctor<'t>(src: &str, e: Node<'t>) -> Option<(String, Vec<Node<'t>>)> {
    let upper = |n: &str| n.chars().next().is_some_and(char::is_uppercase);
    let name = |n: Node<'_>| Some(last_segment(text(src, n)).to_owned()).filter(|s| upper(s));
    match e.kind() {
        "identifier" | "scoped_identifier" => name(e).map(|n| (n, Vec::new())),
        "call_expression" => {
            let f = e.child_by_field_name("function")?;
            let n = name(f)?;
            Some((n, e.child_by_field_name("arguments").into_iter().collect()))
        }
        "struct_expression" => {
            let n = name(e.child_by_field_name("name")?)?;
            Some((n, e.child_by_field_name("body").into_iter().collect()))
        }
        _ => None,
    }
}

fn rust_ret_shape(src: &str, t: Node<'_>) -> RetShape {
    match t.kind() {
        "unit_type" => RetShape::Unit,
        "primitive_type" if text(src, t) == "bool" => RetShape::Bool,
        "generic_type" => {
            let head = t
                .child_by_field_name("type")
                .map(|h| last_segment(text(src, h)));
            let first = t
                .child_by_field_name("type_arguments")
                .and_then(|a| named_children(a).into_iter().next());
            match (head, first) {
                (Some("Result"), Some(a))
                    if a.kind() == "unit_type" || (text(src, a) == "bool") =>
                {
                    RetShape::ErrorOnly
                }
                _ => RetShape::Data,
            }
        }
        _ => RetShape::Data,
    }
}

/// Every type `t` names, by last segment; opaque for `dyn`, `impl`, a function pointer and a generic.
fn rust_types(src: &str, t: Node<'_>, generics: &BTreeSet<String>, out: &mut Vec<SigType>) {
    match t.kind() {
        "type_identifier" => {
            let n = text(src, t);
            out.push(if generics.contains(n) {
                SigType::Opaque(format!("generic parameter {n}"))
            } else {
                SigType::Named(n.to_owned())
            });
        }
        "scoped_type_identifier" => {
            let n = t.child_by_field_name("name").map_or("", |n| text(src, n));
            out.push(SigType::Named(n.to_owned()));
        }
        "dynamic_type" => out.push(SigType::Opaque("dyn".to_owned())),
        "abstract_type" => impl_trait_types(src, t, generics, out),
        "function_type" => out.push(SigType::Opaque("fn pointer".to_owned())),
        "primitive_type" | "unit_type" | "never_type" | "lifetime" => {}
        _ => {
            for c in named_children(t) {
                rust_types(src, c, generics, out);
            }
        }
    }
}

/// Traits whose whole interface is the types in their arguments: what an `impl` of one of them
/// can hand over is what the arguments name (`Into<String>` gives a `String`, `Iterator<Item = &T>`
/// gives `T`s), so no hidden type is left to place.
const STD_BOUNDS: &[&str] = &[
    "Into",
    "From",
    "AsRef",
    "AsMut",
    "Borrow",
    "Iterator",
    "IntoIterator",
    "ExactSizeIterator",
    "DoubleEndedIterator",
    "ToString",
    "ToOwned",
    "Display",
    "Debug",
    "Clone",
    "Copy",
    "Send",
    "Sync",
    "Sized",
    "Unpin",
    "Default",
    "PartialEq",
    "Eq",
    "Hash",
    "Ord",
    "PartialOrd",
];

/// Whether `head` is a std trait of [`STD_BOUNDS`] (and not shadowed by a generic parameter).
fn std_bound(head: &str, generics: &BTreeSet<String>) -> bool {
    STD_BOUNDS.contains(&head) && !generics.contains(head)
}

/// The types an `impl Trait` names: the types in its arguments when every bound is a std trait
/// of [`STD_BOUNDS`], otherwise one opaque `impl` (a trait of the repo can hide any type).
// frob:ticket 01MADCYBYJGABF88PJFFRECCFM
fn impl_trait_types(src: &str, t: Node<'_>, generics: &BTreeSet<String>, out: &mut Vec<SigType>) {
    let mut named = Vec::new();
    if bound_types(src, t, generics, &mut named) {
        out.extend(named);
    } else {
        out.push(SigType::Opaque("impl".to_owned()));
    }
}

/// Collect the argument types of the bounds under `n`; `false` when a bound is not a std trait.
// frob:ticket 01MADCYBYJGABF88PJFFRECCFM
fn bound_types(
    src: &str,
    n: Node<'_>,
    generics: &BTreeSet<String>,
    out: &mut Vec<SigType>,
) -> bool {
    match n.kind() {
        "abstract_type" | "bounded_type" => named_children(n)
            .into_iter()
            .all(|c| bound_types(src, c, generics, out)),
        "type_identifier" | "scoped_type_identifier" => {
            std_bound(last_segment(text(src, n)), generics)
        }
        "generic_type" => {
            let head_ok = n
                .child_by_field_name("type")
                .is_some_and(|h| std_bound(last_segment(text(src, h)), generics));
            if let Some(args) = n.child_by_field_name("type_arguments") {
                for c in named_children(args) {
                    if c.kind() == "type_binding" {
                        // `Item = T`: the bound type is the binding's `type`.
                        if let Some(ty) = c.child_by_field_name("type") {
                            rust_types(src, ty, generics, out);
                        }
                    } else {
                        rust_types(src, c, generics, out);
                    }
                }
            }
            head_ok
        }
        "lifetime" => true,
        _ => false,
    }
}

// frob:ticket 01MACSR191X642EF234Y9MBBMW
fn rust_type(src: &str, item: Node<'_>, out: &mut FileSignatures) {
    let Some(name) = item.child_by_field_name("name").map(|n| text(src, n)) else {
        return;
    };
    let generics = generic_names(src, item);
    let mut fields = Vec::new();
    let mut members = None;
    if let Some(body) = item.child_by_field_name("body") {
        match item.kind() {
            "struct_item" | "union_item" => {
                rust_struct_fields(src, body, &generics, &mut fields);
                if body.kind() == "field_declaration_list" {
                    members = Some(rust_members(src, body));
                }
            }
            "enum_item" => {
                for v in named_children(body)
                    .into_iter()
                    .filter(|v| v.kind() == "enum_variant")
                {
                    if let Some(vb) = v.child_by_field_name("body") {
                        rust_all_types(src, vb, &generics, &mut fields);
                    }
                }
            }
            _ => {}
        }
    }
    out.types.push(TypeDecl {
        name: name.to_owned(),
        fields,
        members,
    });
}

/// The named members of a struct body; an `Option` type or a `serde(default)` attribute makes one
/// not required.
// frob:ticket 01MACSR191X642EF234Y9MBBMW
fn rust_members(src: &str, body: Node<'_>) -> Vec<Member> {
    let mut out = Vec::new();
    let mut defaulted = false;
    for c in named_children(body) {
        match c.kind() {
            "attribute_item" => {
                let t = text(src, c);
                if t.contains("serde") && t.contains("default") {
                    defaulted = true;
                }
            }
            "field_declaration" => {
                let name = c.child_by_field_name("name").map_or("", |n| text(src, n));
                let ty: String = c
                    .child_by_field_name("type")
                    .map_or("", |n| text(src, n))
                    .chars()
                    .filter(|ch| !ch.is_whitespace())
                    .collect();
                let optional = ty.starts_with("Option<") || ty.starts_with("std::option::Option<");
                out.push(Member {
                    name: name.to_owned(),
                    required: !(optional || defaulted),
                    ty,
                });
                defaulted = false;
            }
            _ => {}
        }
    }
    out
}

fn rust_all_types(src: &str, n: Node<'_>, generics: &BTreeSet<String>, out: &mut Vec<SigType>) {
    for c in named_children(n) {
        match c.kind() {
            "field_declaration" => {
                if let Some(t) = c.child_by_field_name("type") {
                    rust_types(src, t, generics, out);
                }
            }
            "visibility_modifier" | "attribute_item" => {}
            _ => rust_types(src, c, generics, out),
        }
    }
}

fn rust_struct_fields(
    src: &str,
    body: Node<'_>,
    generics: &BTreeSet<String>,
    out: &mut Vec<SigType>,
) {
    let mut pending_pub = false;
    for c in named_children(body) {
        match c.kind() {
            "field_declaration" => {
                if is_pub(src, c)
                    && let Some(t) = c.child_by_field_name("type")
                {
                    rust_types(src, t, generics, out);
                }
            }
            "visibility_modifier" => pending_pub = text(src, c).trim() == "pub",
            "attribute_item" => {}
            _ => {
                if pending_pub {
                    rust_types(src, c, generics, out);
                }
                pending_pub = false;
            }
        }
    }
}

// ---- Python ----

fn python_items(src: &str, node: Node<'_>, owner: Option<&str>, out: &mut FileSignatures) {
    for item in named_children(node) {
        let item = if item.kind() == "decorated_definition" {
            item.child_by_field_name("definition").unwrap_or(item)
        } else {
            item
        };
        match item.kind() {
            "function_definition" => python_fn(src, item, owner, out),
            "class_definition" => {
                let Some(name) = item.child_by_field_name("name").map(|n| text(src, n)) else {
                    continue;
                };
                let Some(body) = item.child_by_field_name("body") else {
                    continue;
                };
                python_class_fields(src, name, body, out);
                if owner.is_none() {
                    python_items(src, body, Some(name), out);
                }
            }
            _ => {}
        }
    }
}

// frob:ticket 01MACSR191X642EF234Y9MBBMW
fn python_class_fields(src: &str, name: &str, body: Node<'_>, out: &mut FileSignatures) {
    let mut fields = Vec::new();
    let mut members = Vec::new();
    for st in named_children(body) {
        if st.kind() != "expression_statement" {
            continue;
        }
        for a in named_children(st)
            .into_iter()
            .filter(|a| a.kind() == "assignment")
        {
            let public = a
                .child_by_field_name("left")
                .is_some_and(|l| !text(src, l).starts_with('_'));
            if public && let Some(t) = a.child_by_field_name("type") {
                python_types(src, t, &mut fields);
            }
            if let (Some(l), Some(t)) =
                (a.child_by_field_name("left"), a.child_by_field_name("type"))
                && l.kind() == "identifier"
            {
                let ty: String = text(src, t)
                    .chars()
                    .filter(|c| !c.is_whitespace())
                    .collect();
                let optional =
                    ty.starts_with("Optional[") || ty.ends_with("|None") || ty.starts_with("None|");
                members.push(Member {
                    name: text(src, l).to_owned(),
                    required: a.child_by_field_name("right").is_none() && !optional,
                    ty,
                });
            }
        }
    }
    out.types.push(TypeDecl {
        name: name.to_owned(),
        fields,
        members: (!members.is_empty()).then_some(members),
    });
}

fn python_fn(src: &str, f: Node<'_>, owner: Option<&str>, out: &mut FileSignatures) {
    let Some(name) = f.child_by_field_name("name").map(|n| text(src, n)) else {
        return;
    };
    let mut params = Vec::new();
    if let Some(ps) = f.child_by_field_name("parameters") {
        for (i, p) in named_children(ps).into_iter().enumerate() {
            match p.kind() {
                "identifier" => {
                    let n = text(src, p);
                    if !(i == 0 && owner.is_some() && matches!(n, "self" | "cls")) {
                        params.push(SigType::Opaque(format!("unannotated parameter {n}")));
                    }
                }
                "typed_parameter" | "typed_default_parameter" => {
                    if let Some(t) = p.child_by_field_name("type") {
                        python_types(src, t, &mut params);
                    }
                }
                "default_parameter" => {
                    let n = p.child_by_field_name("name").map_or("?", |n| text(src, n));
                    params.push(SigType::Opaque(format!("unannotated parameter {n}")));
                }
                _ => {}
            }
        }
    }
    let mut ret = Vec::new();
    let ret_node = f.child_by_field_name("return_type");
    match ret_node {
        Some(t) => python_types(src, t, &mut ret),
        None if name != "__init__" => ret.push(SigType::Opaque("unannotated return".to_owned())),
        None => {}
    }
    let mut qual: Vec<String> = owner.map(str::to_owned).into_iter().collect();
    qual.push(name.to_owned());
    let public = !name.starts_with('_') && !owner.is_some_and(|o| o.starts_with('_'));
    let ret_shape = match ret_node.map(|t| text(src, t).trim()) {
        None => RetShape::Unknown,
        Some("None") => RetShape::Unit,
        Some("bool") => RetShape::Bool,
        Some(_) => RetShape::Data,
    };
    let (raises, raises_closed) = f
        .child_by_field_name("body")
        .map_or((Vec::new(), false), |b| python_raises(src, b));
    out.fns.push(FnSignature {
        qual,
        public,
        params,
        ret,
        ret_shape,
        raises,
        raises_closed,
        is_async: is_async(src, f),
    });
}

/// The errors a Python body raises directly, and whether that is the whole set. Nested functions,
/// classes and lambdas are not the unit's own body and are skipped.
// frob:ticket 01MADJJ4ZGCEYC1AKH1Y2VMK8F
fn python_raises(src: &str, body: Node<'_>) -> (Vec<String>, bool) {
    let mut raises = Vec::new();
    let mut closed = true;
    let mut tried = false;
    let mut stack = vec![body];
    while let Some(n) = stack.pop() {
        match n.kind() {
            "function_definition" | "class_definition" | "lambda" => {}
            "try_statement" => tried = true,
            "raise_statement" => {
                let exc = named_children(n)
                    .into_iter()
                    .find(|c| c.kind() != "comment");
                let name = exc.and_then(|e| match e.kind() {
                    "identifier" => Some(text(src, e).to_owned()),
                    "attribute" => e
                        .child_by_field_name("attribute")
                        .map(|a| text(src, a).to_owned()),
                    "call" => e
                        .child_by_field_name("function")
                        .and_then(|f| match f.kind() {
                            "identifier" => Some(text(src, f).to_owned()),
                            "attribute" => f
                                .child_by_field_name("attribute")
                                .map(|a| text(src, a).to_owned()),
                            _ => None,
                        }),
                    _ => None,
                });
                match name {
                    Some(nm) => {
                        if !raises.contains(&nm) {
                            raises.push(nm);
                        }
                        // Calls inside the constructor's arguments may raise too.
                        if let Some(e) = exc.filter(|e| e.kind() == "call")
                            && let Some(args) = e.child_by_field_name("arguments")
                        {
                            stack.push(args);
                        }
                    }
                    None => closed = false,
                }
            }
            "call" => {
                closed = false;
                stack.extend(named_children(n));
            }
            _ => stack.extend(named_children(n)),
        }
    }
    // A `try` may swallow what its body raises, so nothing it holds is known to escape.
    if tried {
        return (Vec::new(), false);
    }
    raises.sort();
    (raises, closed)
}

/// The errors a TypeScript body throws directly (`throw new X(...)`), and whether that is the whole
/// set. Nested functions, arrows and classes are not the unit's own body and are skipped; a
/// `throw` of anything but a constructor call, a `try` or any other call or `new` opens the set.
// frob:ticket 01MADQ8QW2MNCXCMG8XHT8776P
fn ts_raises(src: &str, body: Node<'_>) -> (Vec<String>, bool) {
    let mut raises = Vec::new();
    let mut closed = true;
    let mut tried = false;
    let mut stack = vec![body];
    while let Some(n) = stack.pop() {
        match n.kind() {
            "function_expression"
            | "function_declaration"
            | "arrow_function"
            | "generator_function"
            | "generator_function_declaration"
            | "class"
            | "class_declaration"
            | "method_definition" => {}
            "try_statement" => tried = true,
            "throw_statement" => {
                let exc = named_children(n)
                    .into_iter()
                    .find(|c| c.kind() != "comment");
                match exc.filter(|e| e.kind() == "new_expression") {
                    Some(e) => {
                        let ctor = e.child_by_field_name("constructor");
                        match ctor.and_then(|c| ts_last_name(src, c)) {
                            Some(nm) => {
                                if !raises.contains(&nm) {
                                    raises.push(nm);
                                }
                            }
                            None => closed = false,
                        }
                        if let Some(args) = e.child_by_field_name("arguments") {
                            stack.push(args);
                        }
                    }
                    None => closed = false,
                }
            }
            "call_expression" | "new_expression" => {
                closed = false;
                stack.extend(named_children(n));
            }
            _ => stack.extend(named_children(n)),
        }
    }
    // A `try` may swallow what its body throws, so nothing it holds is known to escape.
    if tried {
        return (Vec::new(), false);
    }
    raises.sort();
    (raises, closed)
}

/// The last name of an identifier or a member chain (`errors.NotFound` gives `NotFound`).
// frob:ticket 01MADQ8QW2MNCXCMG8XHT8776P
fn ts_last_name(src: &str, n: Node<'_>) -> Option<String> {
    match n.kind() {
        "identifier" => Some(text(src, n).to_owned()),
        "member_expression" => n
            .child_by_field_name("property")
            .map(|p| text(src, p).to_owned()),
        _ => None,
    }
}

/// Every type an annotation names; a string annotation is split into its names.
fn python_types(src: &str, t: Node<'_>, out: &mut Vec<SigType>) {
    match t.kind() {
        "identifier" => out.push(python_name(text(src, t))),
        "attribute" => {
            let n = t
                .child_by_field_name("attribute")
                .map_or("", |n| text(src, n));
            out.push(python_name(n));
        }
        "string" => {
            let raw = text(src, t).trim_matches(['"', '\'']);
            for piece in raw.split(|c: char| !(c.is_alphanumeric() || c == '_' || c == '.')) {
                let n = piece.rsplit('.').next().unwrap_or("");
                if !n.is_empty() {
                    out.push(python_name(n));
                }
            }
        }
        "none" | "ellipsis" | "integer" | "float" | "true" | "false" | "comment" => {}
        _ => {
            for c in named_children(t) {
                python_types(src, c, out);
            }
        }
    }
}

fn python_name(n: &str) -> SigType {
    if matches!(n, "Any" | "object") {
        SigType::Opaque("Any".to_owned())
    } else {
        SigType::Named(n.to_owned())
    }
}

// ---- TypeScript ----

// frob:ticket 01MADM91Q2GGCYEGQEXXFBFSVG
fn ts_items(src: &str, node: Node<'_>, out: &mut FileSignatures) {
    for item in named_children(node) {
        if item.kind() == "export_statement" {
            if let Some(d) = item.child_by_field_name("declaration") {
                ts_decl(src, d, true, out);
            }
        } else {
            ts_decl(src, item, false, out);
        }
    }
}

// frob:ticket 01MADM91Q2GGCYEGQEXXFBFSVG
fn ts_decl(src: &str, d: Node<'_>, exported: bool, out: &mut FileSignatures) {
    match d.kind() {
        "function_declaration" | "generator_function_declaration" => {
            if let Some(name) = d.child_by_field_name("name").map(|n| text(src, n)) {
                ts_fn(src, d, vec![name.to_owned()], exported, out);
            }
        }
        "lexical_declaration" | "variable_declaration" => {
            for v in named_children(d) {
                let (Some(n), Some(f)) = (
                    v.child_by_field_name("name"),
                    v.child_by_field_name("value"),
                ) else {
                    continue;
                };
                if n.kind() == "identifier"
                    && matches!(f.kind(), "arrow_function" | "function_expression")
                {
                    ts_fn(src, f, vec![text(src, n).to_owned()], exported, out);
                }
            }
        }
        "class_declaration" | "abstract_class_declaration" => {
            let (Some(name), Some(body)) = (
                d.child_by_field_name("name").map(|n| text(src, n)),
                d.child_by_field_name("body"),
            ) else {
                return;
            };
            ts_class(src, name, body, exported, out);
        }
        "interface_declaration" => {
            let (Some(name), Some(body)) = (
                d.child_by_field_name("name").map(|n| text(src, n)),
                d.child_by_field_name("body"),
            ) else {
                return;
            };
            ts_shape(src, name, body, out);
        }
        "type_alias_declaration" => {
            let (Some(name), Some(v)) = (
                d.child_by_field_name("name").map(|n| text(src, n)),
                d.child_by_field_name("value"),
            ) else {
                return;
            };
            if v.kind() == "object_type" {
                ts_shape(src, name, v, out);
            } else {
                // A union, an alias or a mapped type has no named members to list.
                let mut fields = Vec::new();
                let generics = ts_generics(src, d);
                ts_types(src, v, &generics, &mut fields);
                out.types.push(TypeDecl {
                    name: name.to_owned(),
                    fields,
                    members: None,
                });
            }
        }
        "enum_declaration" => {
            if let Some(name) = d.child_by_field_name("name").map(|n| text(src, n)) {
                out.types.push(TypeDecl {
                    name: name.to_owned(),
                    fields: Vec::new(),
                    members: None,
                });
            }
        }
        _ => {}
    }
}

/// The names of the type parameters `n` declares.
fn ts_generics(src: &str, n: Node<'_>) -> BTreeSet<String> {
    n.child_by_field_name("type_parameters")
        .map(|tp| {
            named_children(tp)
                .into_iter()
                .filter_map(|p| {
                    p.child_by_field_name("name")
                        .map(|n| text(src, n).to_owned())
                })
                .collect()
        })
        .unwrap_or_default()
}

/// Whether a class member is hidden from outside callers (`private`, `protected`, `#name`).
fn ts_hidden(src: &str, m: Node<'_>) -> bool {
    named_children(m).into_iter().any(|c| {
        c.kind() == "private_property_identifier"
            || (c.kind() == "accessibility_modifier" && text(src, c).trim() != "public")
    })
}

// frob:ticket 01MADM91Q2GGCYEGQEXXFBFSVG
fn ts_class(src: &str, name: &str, body: Node<'_>, exported: bool, out: &mut FileSignatures) {
    let mut fields = Vec::new();
    let mut members = Vec::new();
    for m in named_children(body) {
        match m.kind() {
            "method_definition" => {
                let Some(n) = m.child_by_field_name("name").map(|n| text(src, n)) else {
                    continue;
                };
                let hidden = ts_hidden(src, m);
                let before = out.fns.len();
                ts_fn(src, m, vec![name.to_owned(), n.to_owned()], exported, out);
                if hidden && let Some(f) = out.fns.get_mut(before) {
                    f.public = false;
                }
            }
            "public_field_definition" => {
                let Some(n) = m.child_by_field_name("name") else {
                    continue;
                };
                if ts_hidden(src, m) {
                    continue;
                }
                let t = m.child_by_field_name("type");
                if let Some(t) = t {
                    ts_types(src, t, &BTreeSet::new(), &mut fields);
                }
                members.push(ts_member(
                    src,
                    n,
                    t,
                    has_token(m, "?") || m.child_by_field_name("value").is_some(),
                ));
            }
            _ => {}
        }
    }
    out.types.push(TypeDecl {
        name: name.to_owned(),
        fields,
        members: (!members.is_empty()).then_some(members),
    });
}

fn has_token(n: Node<'_>, kind: &str) -> bool {
    let mut c = n.walk();
    n.children(&mut c).any(|k| k.kind() == kind)
}

/// One member: its type text with whitespace and the leading colon removed.
fn ts_member(src: &str, name: Node<'_>, ty: Option<Node<'_>>, optional: bool) -> Member {
    let ty: String = ty
        .map_or("", |t| text(src, t))
        .trim_start_matches(':')
        .chars()
        .filter(|c| !c.is_whitespace())
        .collect();
    let nullable = ty.ends_with("|undefined") || ty.starts_with("undefined|");
    Member {
        name: text(src, name).to_owned(),
        required: !optional && !nullable,
        ty,
    }
}

// frob:ticket 01MADM91Q2GGCYEGQEXXFBFSVG
fn ts_shape(src: &str, name: &str, body: Node<'_>, out: &mut FileSignatures) {
    let mut fields = Vec::new();
    let mut members = Vec::new();
    for m in named_children(body) {
        if m.kind() != "property_signature" {
            continue;
        }
        let Some(n) = m.child_by_field_name("name") else {
            continue;
        };
        let t = m.child_by_field_name("type");
        if let Some(t) = t {
            ts_types(src, t, &BTreeSet::new(), &mut fields);
        }
        members.push(ts_member(src, n, t, has_token(m, "?")));
    }
    out.types.push(TypeDecl {
        name: name.to_owned(),
        fields,
        members: (!members.is_empty()).then_some(members),
    });
}

// frob:ticket 01MADM91Q2GGCYEGQEXXFBFSVG
// frob:ticket 01MADQ8QW2MNCXCMG8XHT8776P
fn ts_fn(src: &str, f: Node<'_>, qual: Vec<String>, public: bool, out: &mut FileSignatures) {
    let generics = ts_generics(src, f);
    let mut params = Vec::new();
    if let Some(ps) = f.child_by_field_name("parameters") {
        for p in named_children(ps) {
            if !matches!(p.kind(), "required_parameter" | "optional_parameter") {
                continue;
            }
            let pat = p.child_by_field_name("pattern");
            if pat.is_some_and(|n| n.kind() == "this") {
                continue;
            }
            if let Some(t) = p.child_by_field_name("type") {
                ts_types(src, t, &generics, &mut params);
            } else {
                let n = pat.map_or("?", |n| text(src, n));
                params.push(SigType::Opaque(format!("unannotated parameter {n}")));
            }
        }
    } else if let Some(p) = f.child_by_field_name("parameter") {
        // `x => ...` with no parentheses
        params.push(SigType::Opaque(format!(
            "unannotated parameter {}",
            text(src, p)
        )));
    }
    let last = qual.last().map(String::as_str).unwrap_or_default();
    let ret_node = f.child_by_field_name("return_type");
    let mut ret = Vec::new();
    match ret_node {
        Some(t) => ts_types(src, t, &generics, &mut ret),
        None if last != "constructor" => ret.push(SigType::Opaque("unannotated return".to_owned())),
        None => {}
    }
    let compact: String = ret_node
        .map_or("", |t| text(src, t))
        .trim_start_matches(':')
        .chars()
        .filter(|c| !c.is_whitespace())
        .collect();
    let inner = compact
        .strip_prefix("Promise<")
        .and_then(|r| r.strip_suffix('>'))
        .unwrap_or(&compact);
    let (raises, raises_closed) = f
        .child_by_field_name("body")
        .map_or((Vec::new(), false), |b| ts_raises(src, b));
    let ret_shape = match (ret_node, inner) {
        (None, _) => RetShape::Unknown,
        (_, "void" | "undefined" | "never") => RetShape::Unit,
        (_, "boolean") => RetShape::Bool,
        _ => RetShape::Data,
    };
    out.fns.push(FnSignature {
        qual,
        public,
        params,
        ret,
        ret_shape,
        raises,
        raises_closed,
        is_async: is_async(src, f),
    });
}

/// Every type `t` names, by last segment; opaque for `any`, `unknown`, a function type and a
/// generic parameter.
fn ts_types(src: &str, t: Node<'_>, generics: &BTreeSet<String>, out: &mut Vec<SigType>) {
    match t.kind() {
        "type_identifier" => {
            let n = text(src, t);
            out.push(if generics.contains(n) {
                SigType::Opaque(format!("generic parameter {n}"))
            } else {
                SigType::Named(n.to_owned())
            });
        }
        "nested_type_identifier" => {
            let n = t.child_by_field_name("name").map_or("", |n| text(src, n));
            out.push(SigType::Named(n.to_owned()));
        }
        "predefined_type" => {
            let n = text(src, t);
            out.push(if matches!(n, "any" | "unknown") {
                SigType::Opaque(n.to_owned())
            } else {
                SigType::Named(n.to_owned())
            });
        }
        "function_type" | "constructor_type" => {
            out.push(SigType::Opaque("function type".to_owned()));
        }
        "literal_type" | "this_type" | "comment" => {}
        _ => {
            for c in named_children(t) {
                ts_types(src, c, generics, out);
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn rust(src: &str) -> FileSignatures {
        file_signatures(SigLang::Rust, src).expect("parses")
    }

    fn py(src: &str) -> FileSignatures {
        file_signatures(SigLang::Python, src).expect("parses")
    }

    fn ts(src: &str) -> FileSignatures {
        file_signatures(SigLang::TypeScript, src).expect("parses")
    }

    #[test]
    fn ts_function_names_param_and_return_types() {
        let s =
            ts("export async function get(id: string, n?: Opts): Promise<db.Row[]> { return []; }");
        let f = &s.fns[0];
        assert_eq!(f.qual, vec!["get".to_owned()]);
        assert!(f.public);
        assert_eq!(
            f.params,
            vec![
                SigType::Named("string".into()),
                SigType::Named("Opts".into())
            ]
        );
        assert_eq!(
            f.ret,
            vec![
                SigType::Named("Promise".into()),
                SigType::Named("Row".into())
            ]
        );
        assert_eq!(f.ret_shape, RetShape::Data);
    }

    #[test]
    fn ts_unexported_is_not_public_and_untyped_is_opaque() {
        let s = ts("function f(a) { }");
        assert!(!s.fns[0].public);
        assert!(matches!(s.fns[0].params[0], SigType::Opaque(_)));
        assert!(matches!(s.fns[0].ret[0], SigType::Opaque(_)));
        assert_eq!(s.fns[0].ret_shape, RetShape::Unknown);
    }

    #[test]
    fn ts_void_promise_is_unit_and_boolean_is_bool() {
        let s = ts(
            "export function a(): void {} export async function b(): Promise<void> {} export const c = (x: Row): boolean => true;",
        );
        assert_eq!(s.fns[0].ret_shape, RetShape::Unit);
        assert_eq!(s.fns[1].ret_shape, RetShape::Unit);
        assert_eq!(s.fns[2].ret_shape, RetShape::Bool);
        assert_eq!(s.fns[2].params, vec![SigType::Named("Row".into())]);
    }

    #[test]
    fn ts_any_and_generics_are_opaque() {
        let s = ts("export function f<T>(a: T, b: any, c: (x: Row) => void) {}");
        assert!(
            s.fns[0]
                .params
                .iter()
                .all(|p| matches!(p, SigType::Opaque(_)))
        );
        assert_eq!(s.fns[0].params.len(), 3);
    }

    #[test]
    fn ts_throws_are_closed_only_without_calls_or_try() {
        let s = ts(
            "export function f(x: number): void { if (x) { throw new Gone('a'); } throw new errs.Bad(); } export function g(): void { other(); throw new Gone(); } export function h(): void { try { throw new Gone(); } catch (e) {} }",
        );
        let f = &s.fns[0];
        assert_eq!(f.raises, vec!["Bad".to_string(), "Gone".to_string()]);
        assert!(f.raises_closed);
        assert_eq!(s.fns[1].raises, vec!["Gone".to_string()]);
        assert!(!s.fns[1].raises_closed);
        assert!(s.fns[2].raises.is_empty() && !s.fns[2].raises_closed);
    }

    #[test]
    fn ts_class_methods_are_qualified_and_hidden_ones_are_private() {
        let s = ts(
            "export class Repo { get(id: Id): Row { return r; } private x(): Row { return r; } #y(): Row { return r; } }",
        );
        let names: Vec<_> = s.fns.iter().map(|f| (f.qual.join("."), f.public)).collect();
        assert_eq!(
            names,
            vec![
                ("Repo.get".to_owned(), true),
                ("Repo.x".to_owned(), false),
                ("Repo.#y".to_owned(), false)
            ]
        );
    }

    #[test]
    fn ts_interface_members_mark_optional() {
        let s = ts("export interface Msg { id: string; body?: Body; note: string | undefined; }");
        let t = &s.types[0];
        let m = t.members.as_ref().unwrap();
        assert_eq!(
            m.iter()
                .map(|m| (m.name.as_str(), m.required))
                .collect::<Vec<_>>(),
            vec![("id", true), ("body", false), ("note", false)]
        );
        assert!(t.fields.contains(&SigType::Named("Body".into())));
    }

    #[test]
    fn ts_type_alias_object_has_members_and_union_has_none() {
        let s = ts("type A = { x: number }; type B = A | Row; enum E { P }");
        assert!(s.types[0].members.is_some());
        assert!(s.types[1].members.is_none());
        assert_eq!(s.types[1].fields.len(), 2);
        assert!(s.types[2].members.is_none());
    }

    #[test]
    fn ts_tsx_parses() {
        let s = file_signatures(
            SigLang::Tsx,
            "export function V(p: Props): JSX.Element { return <div/>; }",
        )
        .unwrap();
        assert_eq!(s.fns[0].params, vec![SigType::Named("Props".into())]);
    }

    #[test]
    fn ts_extensions_map() {
        assert_eq!(SigLang::of_path("a/b.ts"), Some(SigLang::TypeScript));
        assert_eq!(SigLang::of_path("a/b.tsx"), Some(SigLang::Tsx));
        assert_eq!(SigLang::of_path("a/b.js"), None);
    }

    #[test]
    fn rust_return_type_is_named_by_last_segment() {
        let s = rust("pub fn get(a: u8) -> crate::db::Row { todo!() }");
        assert_eq!(s.fns[0].ret, vec![SigType::Named("Row".into())]);
    }

    #[test]
    fn rust_generic_arguments_are_named() {
        let s = rust("pub fn all() -> Vec<Row> { todo!() }");
        assert_eq!(
            s.fns[0].ret,
            vec![SigType::Named("Vec".into()), SigType::Named("Row".into())]
        );
    }

    #[test]
    fn rust_dyn_and_generic_are_opaque() {
        let s = rust("pub fn f<T>(x: T, y: Box<dyn Any>) {}");
        assert!(
            s.fns[0]
                .params
                .contains(&SigType::Opaque("generic parameter T".into()))
        );
        assert!(s.fns[0].params.contains(&SigType::Opaque("dyn".into())));
    }

    #[test]
    fn rust_impl_of_std_traits_names_its_argument_types() {
        let s = rust(
            "struct S; impl S { pub fn a(&mut self, n: impl Into<String>) {} pub fn b(&self) -> impl Iterator<Item = &Row> { todo!() } pub fn c(&self) -> impl Render { todo!() } }",
        );
        assert!(s.fns[0].params.contains(&SigType::Named("String".into())));
        assert!(
            !s.fns[0]
                .params
                .iter()
                .any(|t| matches!(t, SigType::Opaque(_)))
        );
        assert!(s.fns[1].ret.contains(&SigType::Named("Row".into())));
        assert!(!s.fns[1].ret.iter().any(|t| matches!(t, SigType::Opaque(_))));
        assert_eq!(s.fns[2].ret, vec![SigType::Opaque("impl".into())]);
    }

    #[test]
    fn rust_trait_methods_have_signatures_owned_by_the_trait() {
        let s = rust("pub trait H { fn a(&self) -> Option<&Facts> { None } fn b(&self, x: Row); }");
        assert_eq!(s.fns.len(), 2);
        assert_eq!(s.fns[0].qual, vec!["H".to_owned(), "a".to_owned()]);
        assert!(s.fns[0].ret.contains(&SigType::Named("Facts".into())));
        assert!(s.fns[1].params.contains(&SigType::Named("Row".into())));
    }

    #[test]
    fn rust_method_qualifier_has_its_type() {
        let s = rust("struct S; impl S { pub fn m(&self) -> bool { true } }");
        assert_eq!(s.fns[0].qual, vec!["S".to_owned(), "m".to_owned()]);
        assert_eq!(s.fns[0].ret_shape, RetShape::Bool);
    }

    #[test]
    fn rust_private_fn_is_not_public() {
        assert!(!rust("fn f() {}").fns[0].public);
    }

    #[test]
    fn rust_error_only_result_is_not_data() {
        let s = rust("pub fn f() -> Result<(), E> { Ok(()) }");
        assert_eq!(s.fns[0].ret_shape, RetShape::ErrorOnly);
    }

    #[test]
    fn rust_value_result_is_data() {
        let s = rust("pub fn f() -> Result<Row, E> { todo!() }");
        assert_eq!(s.fns[0].ret_shape, RetShape::Data);
    }

    #[test]
    fn rust_struct_lists_public_fields_only() {
        let s = rust("pub struct A { pub x: Row, y: Hidden }");
        assert_eq!(s.types[0].fields, vec![SigType::Named("Row".into())]);
    }

    #[test]
    fn python_names_dotted_annotation_by_last_segment() {
        let s = py("def get(a: int) -> db.models.Row:\n    pass\n");
        assert_eq!(s.fns[0].ret, vec![SigType::Named("Row".into())]);
    }

    #[test]
    fn python_missing_return_annotation_is_opaque() {
        let s = py("def get():\n    pass\n");
        assert!(matches!(s.fns[0].ret[0], SigType::Opaque(_)));
    }

    #[test]
    fn python_string_annotation_is_split_into_names() {
        let s = py("def get() -> \"Optional[Row]\":\n    pass\n");
        assert!(s.fns[0].ret.contains(&SigType::Named("Row".into())));
    }

    #[test]
    fn python_any_is_opaque() {
        let s = py("def get(x: Any) -> None:\n    pass\n");
        assert_eq!(s.fns[0].params, vec![SigType::Opaque("Any".into())]);
    }

    #[test]
    fn python_method_skips_self_and_qualifies() {
        let s = py("class C:\n    def m(self, x: Row) -> None:\n        pass\n");
        assert_eq!(s.fns[0].qual, vec!["C".to_owned(), "m".to_owned()]);
        assert_eq!(s.fns[0].params, vec![SigType::Named("Row".into())]);
    }

    #[test]
    fn python_class_annotations_are_fields() {
        let s = py("class C:\n    a: Row\n    _b: Hidden\n");
        assert_eq!(s.types[0].fields, vec![SigType::Named("Row".into())]);
    }

    #[test]
    fn rust_members_mark_option_and_serde_default_not_required() {
        let s =
            rust("pub struct A { pub a: u32, pub b: Option<u32>, #[serde(default)] pub c: u32 }");
        let m = s.types[0].members.clone().unwrap();
        let req: Vec<_> = m.iter().map(|x| (x.name.as_str(), x.required)).collect();
        assert_eq!(req, vec![("a", true), ("b", false), ("c", false)]);
    }

    #[test]
    fn rust_enum_has_no_members() {
        assert!(rust("pub enum E { A, B }").types[0].members.is_none());
    }

    #[test]
    fn python_members_mark_defaults_and_optional() {
        let s = py("class C:\n    a: int\n    b: int = 0\n    c: Optional[int]\n");
        let m = s.types[0].members.clone().unwrap();
        let req: Vec<_> = m.iter().map(|x| (x.name.as_str(), x.required)).collect();
        assert_eq!(req, vec![("a", true), ("b", false), ("c", false)]);
    }

    #[test]
    fn python_underscore_function_is_not_public() {
        assert!(!py("def _f() -> None:\n    pass\n").fns[0].public);
    }

    #[test]
    fn python_none_return_is_unit() {
        assert_eq!(
            py("def f() -> None:\n    pass\n").fns[0].ret_shape,
            RetShape::Unit
        );
    }

    // frob:ticket 01MACYTRXHFWNC1X812Y43KZFB
    #[test]
    fn a_generic_impl_owner_is_the_bare_type_name() {
        let s = rust("impl<'a> Lexer<'a> { fn at(&self, i: usize) -> Option<char> { None } }");
        assert_eq!(s.fns[0].qual, vec!["Lexer".to_string(), "at".to_string()]);
    }

    // frob:ticket 01MADNF99KGBHJJ05CEFNQ5DC7
    #[test]
    fn python_raises_are_closed_without_calls_or_try() {
        let f =
            &py("def f(x: int) -> int:\n    if x:\n        raise Gone(\"a\")\n    raise m.Bad\n")
                .fns[0];
        assert_eq!(f.raises, vec!["Bad".to_string(), "Gone".to_string()]);
        assert!(f.raises_closed);
    }

    // frob:ticket 01MADNF99KGBHJJ05CEFNQ5DC7
    #[test]
    fn python_raises_are_open_when_a_call_precedes_them() {
        let g = &py("def g(x: int) -> int:\n    h(x)\n    raise Gone()\n").fns[0];
        assert_eq!(g.raises, vec!["Gone".to_string()]);
        assert!(!g.raises_closed);
    }

    // frob:ticket 01MADNF99KGBHJJ05CEFNQ5DC7
    #[test]
    fn python_raises_inside_try_are_not_listed() {
        let t = &py("def t(x: int) -> int:\n    try:\n        raise Gone()\n    except Gone:\n        pass\n").fns[0];
        assert!(t.raises.is_empty() && !t.raises_closed);
    }

    // frob:ticket 01MADNF99KGBHJJ05CEFNQ5DC7
    #[test]
    fn python_bare_raise_is_open() {
        let b = &py("def b(x: int) -> int:\n    raise\n").fns[0];
        assert!(!b.raises_closed);
    }
}
