//! The Rust adapter (fidelity F3): tree-sitter tree to a U term plus scope graph.
//!
//! # Mapping (rho)
//!
//! - The file is a `unit(file, impl)`; items are `unit(kind, role)` children with
//!   role `impl` (a definition) or `sig` (a bodiless declaration). Impl members are
//!   children of the impl unit (`Type[Trait].member`); enum variants children of
//!   the enum. `mod`, `trait`, `struct`, `enum`, `const`, `static`, `type` and
//!   `macro_rules!` are units too.
//! - Every unit has children in four groups: `attr("doc")` (Doc facet), other
//!   `attr` nodes (Attr facet), a `group` marked `ir.facet = "sig"` holding the
//!   signature tokens and a copy of the outer attributes (G7), and the body.
//! - Parameters are the binders of the function unit; `let`, `for`, `if let`,
//!   `while let` and match arms are `bind` nodes whose scope is the code they
//!   cover; closures are `anon(closure)`; nested `fn` items are `anon(fn)`.
//! - Identifiers in expression position are `ref`s; calls are `apply(call)`
//!   (`apply(method)` for method calls, `apply(construct)` for tuple
//!   constructors); macro invocations are `phase(macro)` over their tokens;
//!   `unsafe` blocks are `region(unsafe)`; `use` is the adapter operator `rust.use`;
//!   syntax errors are `hole(parse-error)` nodes.
//! - Everything else maps to the adapter operator `rust.<tree-sitter kind>` over
//!   its children, with leaves as `lit`s: a token change always changes the
//!   stream, reformatting and comments never do (G8).
//! - Lowering recurses over syntax depth, so a deep file is lowered on a thread whose stack
//!   is sized from the measured depth; subtrees deeper than [`RustAdapter::MAX_DEPTH`]
//!   collapse into one `opaque(depth-limit)` holding their tokens (the honest fallback).

// frob:ticket 01M3Z713F6VY15YSMS15033RN1

use std::cell::RefCell;
use std::collections::{HashMap, HashSet};

use gob_ir::{GroupOrder, NodeId, NodeSpec, Operator, ScopeGraph, Sort, TermError, reserved};
use gob_languages::{
    Language, ParseLimits, ParseResult, grammar_identity, parse, rust_attributes_of,
};
use tree_sitter::Node;

use crate::adapter::{
    Adapter, CapabilityDecl, ConcreteTree, Fidelity, FileInput, FoldError, Folded, Lang,
};
use crate::fold::{
    Cx, base_file, call_text, children, file_root_spec, line_of, local_binding, lower_children,
    span_of, text_of,
};
use crate::model::{
    CallRef, CallSite, DeriveDecl, FieldAccess, FieldAccessKind, FieldDecl, FileSymbols,
    ImportEdge, LocalBinding, MacroUse, MapKind, Receiver, RefKind, RefSite, RetType, SelfKind,
    SymbolKind, UseBinding, Visibility, collapse_ws,
};
use crate::paths::crate_and_module;
use crate::pipeline::EXTRACTOR_VERSION;
use crate::symref::Symref;
use crate::types::FnErrorFacts;
use crate::view::{
    self, ATTR_ARITY, ATTR_IMPLEMENTS, ATTR_RET, ATTR_RET_ARG, ATTR_RET_ARG2, ATTR_RET_TUPLE,
    ATTR_SELF_KIND, ATTR_TEST, ATTR_VISIBILITY, HOLE_MISSING, HOLE_PARSE_ERROR, Naming,
};
use gob_ir::error_flow::{ErrorFacts, RustErrorType};

const MAX_DEPTH: usize = crate::fold::MAX_DEPTH;

type R<T> = Result<T, TermError>;

/// The Rust adapter.
#[derive(Debug, Clone, Copy, Default)]
pub struct RustAdapter;

impl RustAdapter {
    /// Deepest term nesting before a subtree collapses into one opaque node.
    pub const MAX_DEPTH: usize = MAX_DEPTH;
}

impl Adapter for RustAdapter {
    fn language(&self) -> &'static str {
        "rust"
    }

    fn identity(&self) -> String {
        format!(
            "gob-symbols/v{EXTRACTOR_VERSION}/{}",
            grammar_identity(Language::Rust)
        )
    }

    fn fidelity(&self) -> Fidelity {
        gob_caps::lang_fidelity(Lang::Rust)
    }

    fn capabilities(&self) -> CapabilityDecl {
        CapabilityDecl::for_lang(Lang::Rust)
    }

    fn parse(&self, text: &str, limits: &ParseLimits) -> ConcreteTree {
        match parse(Language::Rust, text, limits) {
            ParseResult::Parsed(t) => ConcreteTree::Parsed(t),
            ParseResult::Unresolved(u) => ConcreteTree::Unparsed(u.reason),
        }
    }

    fn fold(&self, tree: &ConcreteTree, input: &FileInput<'_>) -> Result<Folded, FoldError> {
        crate::fold::fold_adapter_tree("rust", tree, input, fold_tree_inline)
    }
}

// frob:ticket 01M68WWDSQW88MYX5EVYK88FQA
/// An enum declared in the file: its variants, or `None` when the simple name is declared twice.
type EnumTable = HashMap<String, Option<(Vec<String>, bool)>>;

// frob:ticket 01M68YF34HSMN38Y5MXEDBM1EV
/// `type Name<..> = Result<T, E>` aliases by simple name: the resolved `E`, or `None` when the
/// name is declared twice.
type AliasTable = HashMap<String, Option<RustErrorType>>;

// frob:ticket 01M691R2Z1MMS5M4NVR42SZBGD
/// `use path::X as Y` renames by the new name `Y` to the original simple name `X`, or `None`
/// when `Y` is renamed to different things.
type RenameTable = HashMap<String, Option<String>>;

// frob:ticket 01M691R2Z1MMS5M4NVR42SZBGD
/// Longest rename chain followed (`use a::X as Y; use b::Y as Z`); guards against cycles.
const MAX_RENAME_HOPS: usize = 8;

// frob:ticket 01M68YF34HSMN38Y5MXEDBM1EV
/// The enums and `Result` aliases a lookup consults: the file's own first, then the linked set.
#[derive(Clone, Copy)]
struct Lookup<'a> {
    local_enums: &'a EnumTable,
    local_aliases: &'a AliasTable,
    global_enums: &'a EnumTable,
    global_aliases: &'a AliasTable,
    renames: &'a RenameTable,
}

impl Lookup<'_> {
    /// The enum named `name`: file-local wins, else the linked set; `None` when unknown or ambiguous.
    fn enum_of(&self, name: &str) -> Option<&(Vec<String>, bool)> {
        self.enum_of_direct(name)
            .or_else(|| self.enum_of_direct(self.original_of(name)?))
    }

    /// The enum named `name` without following renames.
    fn enum_of_direct(&self, name: &str) -> Option<&(Vec<String>, bool)> {
        match self.local_enums.get(name) {
            Some(found) => found.as_ref(),
            None => self.global_enums.get(name).and_then(Option::as_ref),
        }
    }

    /// Follows `pub use X as Y` renames from `name` to the original simple name; `None` when
    /// `name` is not a rename, is ambiguous, or the chain does not end within the hop limit.
    fn original_of<'n>(&'n self, name: &'n str) -> Option<&'n str> {
        let mut cur = name;
        let mut hops = 0;
        while let Some(Some(next)) = self.renames.get(cur) {
            cur = next;
            hops += 1;
            if hops > MAX_RENAME_HOPS {
                tracing::debug!(name, "rename chain too long; unresolved");
                return None;
            }
        }
        (hops > 0).then_some(cur)
    }

    /// The error type behind alias `name`: file-local wins, else the linked set.
    fn alias_of(&self, name: &str) -> Option<&RustErrorType> {
        self.alias_direct(name)
            .or_else(|| self.alias_direct(self.original_of(name)?))
    }

    /// The error type behind alias `name` without following renames.
    fn alias_direct(&self, name: &str) -> Option<&RustErrorType> {
        match self.local_aliases.get(name) {
            Some(found) => found.as_ref(),
            None => self.global_aliases.get(name).and_then(Option::as_ref),
        }
    }
}

// frob:ticket 01M68WWDSQW88MYX5EVYK88FQA
/// Folds the resolved `E` of every `fn ... -> Result<T, E>` in a parsed Rust file into gob-ir
/// error-flow facts: closed enums are Exact, `#[non_exhaustive]` enums Bounds, erased types
/// (`Box<dyn Error>`, `anyhow::Error`) and anything unresolved Unknown (the Unresolved path).
///
/// Resolves against this file only; use [`rust_error_facts_linked`] to see the other files.
pub fn rust_error_facts(tree: &ConcreteTree, file: &FileSymbols) -> Vec<FnErrorFacts> {
    rust_error_facts_linked(&[(tree, file)])
}

// frob:ticket 01M691R2Z1MMS5M4NVR42SZBGD
/// One parsed Rust file with the error-relevant items collected from it.
struct ParsedFile<'t, 's> {
    file: &'s FileSymbols,
    text: &'t str,
    enums: EnumTable,
    aliases: Vec<(String, Node<'t>)>,
    /// `type R2<T> = R<T>` style aliases: (new name, target simple name).
    alias_refs: Vec<(String, String)>,
    /// `use path::X as Y`: (Y, X).
    renames: Vec<(String, String)>,
    fns: Vec<Node<'t>>,
}

// frob:ticket 01M68YF34HSMN38Y5MXEDBM1EV
/// Like [`rust_error_facts`] over a linked set of files: an `E` declared in, or re-exported from,
/// another file (including a `#[non_exhaustive]` enum, or one renamed with `pub use X as Y`)
/// resolves, aliases of aliases (`type R2<T> = R<T>`) follow, and a `type Result<T> =
/// Result<T, MyErr>` alias resolves its `E`. A file's own declarations win over the set's; a
/// name declared twice across the set stays Unresolved. Enums of external crates have no source
/// in the set and stay Unresolved.
pub fn rust_error_facts_linked(files: &[(&ConcreteTree, &FileSymbols)]) -> Vec<FnErrorFacts> {
    let mut parsed: Vec<ParsedFile<'_, '_>> = Vec::new();
    for (tree, file) in files {
        let ConcreteTree::Parsed(t) = tree else {
            tracing::debug!(path = file.path, "no parsed rust tree; no error facts");
            continue;
        };
        let text: &str = &t.text;
        let mut p = ParsedFile {
            file,
            text,
            enums: EnumTable::new(),
            aliases: Vec::new(),
            alias_refs: Vec::new(),
            renames: Vec::new(),
            fns: Vec::new(),
        };
        collect_error_items(t.root(), text, &mut p);
        parsed.push(p);
    }
    let mut global_enums = EnumTable::new();
    for p in &parsed {
        for (name, entry) in &p.enums {
            // A name seen in two files (or ambiguous within one) cannot be told apart by simple name.
            if global_enums.contains_key(name) {
                tracing::debug!(name, "enum name declared in several files; ambiguous");
                global_enums.insert(name.clone(), None);
            } else {
                global_enums.insert(name.clone(), entry.clone());
            }
        }
    }
    let renames = merge_renames(&parsed);
    let no_aliases = AliasTable::new();
    let mut file_aliases: Vec<AliasTable> = Vec::new();
    let mut global_aliases = AliasTable::new();
    for p in &parsed {
        let empty = AliasTable::new();
        let look = Lookup {
            local_enums: &p.enums,
            local_aliases: &empty,
            global_enums: &global_enums,
            global_aliases: &no_aliases,
            renames: &renames,
        };
        let mut local = AliasTable::new();
        for (name, e) in &p.aliases {
            let error = error_node_type(*e, p.text, &look);
            tracing::debug!(name, ?error, "result alias resolved");
            insert_alias(&mut local, name, error);
        }
        for (name, entry) in &local {
            if global_aliases.contains_key(name) {
                global_aliases.insert(name.clone(), None);
            } else {
                global_aliases.insert(name.clone(), entry.clone());
            }
        }
        file_aliases.push(local);
    }
    link_alias_refs(
        &parsed,
        &global_enums,
        &renames,
        &mut file_aliases,
        &mut global_aliases,
    );
    let mut out = Vec::new();
    for (p, local_aliases) in parsed.iter().zip(&file_aliases) {
        let look = Lookup {
            local_enums: &p.enums,
            local_aliases,
            global_enums: &global_enums,
            global_aliases: &global_aliases,
            renames: &renames,
        };
        for f in &p.fns {
            let Some(ret) = f.child_by_field_name("return_type") else {
                continue;
            };
            let Some(error) = result_error_type(ret, p.text, &look) else {
                continue;
            };
            let Some(symref) = fn_symref(p.file, *f) else {
                tracing::debug!(
                    path = p.file.path,
                    at = f.start_byte(),
                    "fn has no symbol; skipped"
                );
                continue;
            };
            let facts = ErrorFacts::rust(&error);
            tracing::debug!(%symref, ?error, "rust fn error type resolved");
            out.push(FnErrorFacts {
                symref,
                error,
                facts,
            });
        }
    }
    out
}

// frob:ticket 01M691R2Z1MMS5M4NVR42SZBGD
/// Merges every file's `use X as Y` renames; a name renamed to different items is ambiguous.
fn merge_renames(parsed: &[ParsedFile<'_, '_>]) -> RenameTable {
    let mut renames = RenameTable::new();
    for p in parsed {
        for (new, old) in &p.renames {
            match renames.get(new) {
                Some(Some(prev)) if prev != old => {
                    tracing::debug!(new, "name renamed to different items; ambiguous");
                    renames.insert(new.clone(), None);
                }
                Some(_) => {}
                None => {
                    renames.insert(new.clone(), Some(old.clone()));
                }
            }
        }
    }
    renames
}

// frob:ticket 01M691R2Z1MMS5M4NVR42SZBGD
/// Alias of alias: `type R2<T> = R<T>` takes the error of `R`; iterates until no chain grows.
fn link_alias_refs(
    parsed: &[ParsedFile<'_, '_>],
    global_enums: &EnumTable,
    renames: &RenameTable,
    file_aliases: &mut [AliasTable],
    global_aliases: &mut AliasTable,
) {
    let mut done: HashSet<(usize, String)> = HashSet::new();
    for _ in 0..MAX_RENAME_HOPS {
        let mut progressed = false;
        for (i, p) in parsed.iter().enumerate() {
            for (name, target) in &p.alias_refs {
                if done.contains(&(i, name.clone())) {
                    continue;
                }
                let look = Lookup {
                    local_enums: &p.enums,
                    local_aliases: &file_aliases[i],
                    global_enums,
                    global_aliases,
                    renames,
                };
                let Some(error) = look.alias_of(target).cloned() else {
                    continue;
                };
                tracing::debug!(name, target, ?error, "alias of alias resolved");
                done.insert((i, name.clone()));
                insert_alias(&mut file_aliases[i], name, error.clone());
                insert_alias(global_aliases, name, error);
                progressed = true;
            }
        }
        if !progressed {
            break;
        }
    }
}

// frob:ticket 01M691R2Z1MMS5M4NVR42SZBGD
/// Records alias `name`; a second declaration of the same name makes it ambiguous (`None`).
fn insert_alias(table: &mut AliasTable, name: &str, error: RustErrorType) {
    if table.contains_key(name) {
        table.insert(name.to_owned(), None);
    } else {
        table.insert(name.to_owned(), Some(error));
    }
}

/// The `Result<T, E>` type arguments of a generic type, without lifetimes and comments.
fn type_args(n: Node<'_>) -> Vec<Node<'_>> {
    n.child_by_field_name("type_arguments")
        .map(children)
        .unwrap_or_default()
        .into_iter()
        .filter(|c| {
            c.is_named() && !matches!(c.kind(), "lifetime" | "line_comment" | "block_comment")
        })
        .collect()
}

/// Collects every enum declaration (by simple name), every `type X = Result<_, E>` alias (with
/// its `E` node) and every function item below `n`.
fn collect_error_items<'t>(n: Node<'t>, text: &str, p: &mut ParsedFile<'t, '_>) {
    match n.kind() {
        "use_as_clause" => {
            let pair = n
                .child_by_field_name("path")
                .zip(n.child_by_field_name("alias"));
            if let Some((path, alias)) = pair {
                let old = text_of(text, path).rsplit("::").next().unwrap_or("").trim();
                p.renames
                    .push((text_of(text, alias).to_owned(), old.to_owned()));
            }
        }
        "type_item" => {
            let alias = n
                .child_by_field_name("name")
                .zip(n.child_by_field_name("type"));
            if let Some((name, ty)) = alias {
                let name = text_of(text, name).to_owned();
                if ty.kind() == "generic_type"
                    && type_head(ty, text) == "Result"
                    && let [_, e] = type_args(ty).as_slice()
                {
                    p.aliases.push((name, *e));
                } else if matches!(ty.kind(), "generic_type" | "type_identifier") {
                    p.alias_refs.push((name, type_head(ty, text).to_owned()));
                }
            }
        }
        "enum_item" => {
            if let Some(name) = n.child_by_field_name("name") {
                let name = text_of(text, name).to_owned();
                let variants: Vec<String> = n
                    .child_by_field_name("body")
                    .map(children)
                    .unwrap_or_default()
                    .into_iter()
                    .filter(|c| c.kind() == "enum_variant")
                    .filter_map(|v| v.child_by_field_name("name"))
                    .map(|v| text_of(text, v).to_owned())
                    .collect();
                let mut non_exhaustive = false;
                let mut prev = n.prev_named_sibling();
                while let Some(p) = prev.filter(|p| {
                    matches!(
                        p.kind(),
                        "attribute_item" | "line_comment" | "block_comment"
                    )
                }) {
                    non_exhaustive |=
                        p.kind() == "attribute_item" && text_of(text, p).contains("non_exhaustive");
                    prev = p.prev_named_sibling();
                }
                let entry = Some((variants, non_exhaustive));
                if p.enums.insert(name.clone(), entry).is_some() {
                    tracing::debug!(name, "enum name declared twice; ambiguous");
                    p.enums.insert(name, None);
                }
            }
        }
        "function_item" => p.fns.push(n),
        _ => {}
    }
    for c in children(n) {
        collect_error_items(c, text, p);
    }
}

/// The last `::` segment of a path type's head (`Result` for `std::result::Result<T, E>`).
fn type_head<'t>(n: Node<'_>, text: &'t str) -> &'t str {
    let head = n.child_by_field_name("type").unwrap_or(n);
    text_of(text, head).rsplit("::").next().unwrap_or("").trim()
}

/// Resolves a simple enum name to a closed or non-exhaustive enum, else Unresolved.
fn resolve_enum(name: &str, look: &Lookup<'_>) -> RustErrorType {
    // A `pub use X as Y` rename reports the enum under its declared name.
    let name = look.original_of(name).unwrap_or(name);
    match look.enum_of(name) {
        Some((variants, false)) => RustErrorType::ClosedEnum {
            name: name.to_owned(),
            variants: variants.clone(),
        },
        Some((variants, true)) => RustErrorType::NonExhaustive {
            name: name.to_owned(),
            variants: variants.clone(),
        },
        None => RustErrorType::Unresolved,
    }
}

/// Resolves the error position of a return type; `None` when it is not a `Result` (or an alias).
fn result_error_type(ret: Node<'_>, text: &str, look: &Lookup<'_>) -> Option<RustErrorType> {
    if ret.kind() == "type_identifier" {
        // A zero-parameter alias: `type Res = Result<(), MyErr>`.
        return look.alias_of(text_of(text, ret)).cloned();
    }
    if ret.kind() != "generic_type" {
        return None;
    }
    let head = type_head(ret, text);
    let full = ret
        .child_by_field_name("type")
        .map_or("", |h| text_of(text, h));
    let args = type_args(ret);
    // Only a bare or crate-relative path can name a workspace alias; `io::Result` cannot.
    let local_path = !full.contains("::")
        || ["crate::", "self::", "super::"]
            .iter()
            .any(|p| full.starts_with(p));
    let aliased = if local_path {
        look.alias_of(head).cloned()
    } else {
        None
    };
    let error = match args.as_slice() {
        [_, e] if head == "Result" => error_node_type(*e, text, look),
        [_] if aliased.is_some() => aliased?,
        // `anyhow::Result<T>` and `eyre::Result<T>` erase E; any other alias hides it.
        [_] if head == "Result" && full.starts_with("anyhow::") => RustErrorType::Erased {
            name: "anyhow::Error".to_owned(),
        },
        [_] if head == "Result" && full.starts_with("eyre::") => RustErrorType::Erased {
            name: "eyre::Report".to_owned(),
        },
        _ if head == "Result" => RustErrorType::Unresolved,
        // Some other generic return type: an alias that did not resolve is Unresolved, the rest
        // is not a Result at all.
        _ if local_path && look.local_aliases.contains_key(head)
            || look.global_aliases.contains_key(head) =>
        {
            RustErrorType::Unresolved
        }
        _ => return None,
    };
    Some(error)
}

/// Resolves one `E` type node against the enums of the file and the linked set.
fn error_node_type(e: Node<'_>, text: &str, look: &Lookup<'_>) -> RustErrorType {
    let written = collapse_ws(text_of(text, e));
    match e.kind() {
        "type_identifier" => resolve_enum(&written, look),
        // `crate::errors::PayErr`, `other::PayErr`: resolved by the last segment across the set.
        "scoped_type_identifier"
            if !matches!(written.as_str(), "anyhow::Error" | "eyre::Report")
                && !written.starts_with("std::")
                && !written.starts_with("core::") =>
        {
            let simple = written.rsplit("::").next().unwrap_or("").to_owned();
            resolve_enum(&simple, look)
        }
        "scoped_type_identifier"
            if matches!(written.as_str(), "anyhow::Error" | "eyre::Report") =>
        {
            RustErrorType::Erased { name: written }
        }
        "generic_type" if type_head(e, text) == "Box" => {
            let erased = e
                .child_by_field_name("type_arguments")
                .map(children)
                .unwrap_or_default()
                .into_iter()
                .any(|a| a.kind() == "dynamic_type");
            if erased {
                RustErrorType::Erased { name: written }
            } else {
                RustErrorType::Unresolved
            }
        }
        _ => RustErrorType::Unresolved,
    }
}

/// The function or method symbol whose span is the narrowest one containing `f`.
fn fn_symref(file: &FileSymbols, f: Node<'_>) -> Option<Symref> {
    let (lo, hi) = (f.start_byte(), f.end_byte());
    file.symbols
        .iter()
        .filter(|s| matches!(s.kind, SymbolKind::Function | SymbolKind::Method))
        .filter(|s| {
            usize::try_from(u32::from(s.span.start())).unwrap_or(usize::MAX) <= lo
                && hi <= usize::try_from(u32::from(s.span.end())).unwrap_or(usize::MAX)
        })
        .min_by_key(|s| {
            usize::try_from(u32::from(s.span.end())).unwrap_or(usize::MAX)
                - usize::try_from(u32::from(s.span.start())).unwrap_or(usize::MAX)
        })
        .map(|s| s.symref.clone())
}

/// Where the item being visited lives.
#[derive(Clone, Default)]
struct Scope {
    /// Inside an impl or trait: functions are methods.
    member: bool,
    /// Visibility inherited by members without a modifier (trait items, variants).
    inherit: Option<Visibility>,
    /// The trait text of the enclosing `impl Trait for Type`.
    implements: Option<String>,
    /// Inside a trait impl: members without a modifier are public.
    trait_impl: bool,
}

/// Leading doc comments, attributes and plain comments waiting for their item.
#[derive(Default)]
struct Lead<'t> {
    docs: Vec<Node<'t>>,
    attrs: Vec<Node<'t>>,
    comments: Vec<Node<'t>>,
}

use gob_languages::is_rust_test_attr_text as is_test_attr;

enum SiteKind {
    Call { method: bool, in_macro: bool },
    Value,
}

struct Site {
    kind: SiteKind,
    caller: usize,
    name: String,
    qualifier: Option<String>,
    node: Option<NodeId>,
    item_local: bool,
    /// A local variable or nested item binds the name though the site has no scope node (inside a std macro's arguments).
    known_local: bool,
    /// Method-call receiver; `None` for non-method sites.
    receiver: Option<Receiver>,
    /// The qualifying path is a generic parameter or bracketed type.
    opaque: bool,
    /// The std macro whose arguments were parsed as ordinary expressions around this call.
    macro_exact: Option<String>,
    /// Call argument count, receiver excluded (`None` inside macro arguments).
    args: Option<usize>,
    /// The full qualifying path segments of a path call.
    qual_path: Vec<String>,
    /// Trait bounds of a generic qualifier.
    bound: Vec<String>,
    /// One-based source line.
    line: u32,
    /// Byte span of the call expression.
    span: (usize, usize),
    /// The callee expression as written.
    text: String,
}

struct PendingUse {
    container: Option<usize>,
    local: String,
    target: String,
    public: bool,
}

/// What a call's function expression is, read from the syntax alone.
#[allow(
    clippy::struct_excessive_bools,
    reason = "construct/dynamic/method/opaque are independent syntactic facts of one call head"
)]
struct CallTarget {
    name: String,
    qualifier: Option<String>,
    method: bool,
    construct: bool,
    dynamic: bool,
    receiver: Option<Receiver>,
    opaque: bool,
    /// The full qualifying path segments, generics stripped (`frob_ack::inputs`).
    path: Vec<String>,
    /// Trait bounds of a generic qualifier (`C::from_matches` with `C: Command`).
    bound: Vec<String>,
}

/// Methods whose closure argument (at the given position, with the given parameter count unless 0) receives the receiver's item as the listed parameters.
///
/// `Receiver::Item` of a receiver that is not a known standard iterable types nothing, so a method
/// that exists on other types too (`map` on a repository type) is harmless here.
const ITEM_CLOSURES: &[(&str, usize, &[usize], usize)] = &[
    ("map", 0, &[0], 0),
    ("filter", 0, &[0], 0),
    ("for_each", 0, &[0], 0),
    ("any", 0, &[0], 0),
    ("all", 0, &[0], 0),
    ("find", 0, &[0], 0),
    ("position", 0, &[0], 0),
    ("take_while", 0, &[0], 0),
    ("skip_while", 0, &[0], 0),
    ("filter_map", 0, &[0], 0),
    ("flat_map", 0, &[0], 0),
    ("inspect", 0, &[0], 0),
    ("find_map", 0, &[0], 0),
    ("max_by_key", 0, &[0], 0),
    ("min_by_key", 0, &[0], 0),
    ("map_while", 0, &[0], 0),
    ("partition", 0, &[0], 0),
    ("is_some_and", 0, &[0], 0),
    ("is_none_or", 0, &[0], 0),
    ("is_ok_and", 0, &[0], 0),
    ("and_then", 0, &[0], 0),
    ("map_or", 1, &[0], 0),
    ("map_or_else", 1, &[0], 0),
    ("retain", 0, &[0], 1),
    ("sort_by_key", 0, &[0], 0),
    ("sort_unstable_by_key", 0, &[0], 0),
    ("fold", 1, &[1], 0),
    ("max_by", 0, &[0, 1], 0),
    ("min_by", 0, &[0, 1], 0),
    ("sort_by", 0, &[0, 1], 0),
    ("sort_unstable_by", 0, &[0, 1], 0),
    ("reduce", 0, &[0, 1], 0),
];

/// The standard type built by `Type::new()`, `Type::from(..)`, `Type::with_capacity(..)` or `Type::default()`.
///
/// The graph ignores the answer when the repository declares a type of that name.
fn std_constructor<'p>(path: &'p [String], name: &str) -> Option<&'p str> {
    let [.., ty] = path else { return None };
    let ctor = matches!(name, "new" | "default" | "with_capacity" | "from");
    (ctor
        && matches!(
            ty.as_str(),
            "String" | "Vec" | "HashMap" | "HashSet" | "BTreeMap" | "BTreeSet" | "VecDeque"
        ))
    .then_some(ty.as_str())
}

/// The named, non-comment children of `n` other than a `mut` marker.
fn named_children(n: Node<'_>) -> Vec<Node<'_>> {
    children(n)
        .into_iter()
        .filter(|c| c.is_named() && !is_comment(*c) && c.kind() != "mutable_specifier")
        .collect()
}

/// The positional elements of a tuple or tuple-struct pattern, wildcards (`_`, an anonymous token) included.
fn pattern_elements(n: Node<'_>) -> Vec<Node<'_>> {
    children(n)
        .into_iter()
        .filter(|c| !is_comment(*c) && !matches!(c.kind(), "(" | ")" | "," | "::"))
        .collect()
}

/// True for the `..` rest element of a tuple or struct pattern.
fn is_rest_pattern(n: Node<'_>) -> bool {
    n.kind().contains("remaining") || n.kind().contains("rest") || n.kind() == ".."
}

/// Wrapper types whose methods are reached by auto-deref: a declared type of these says nothing about the callee.
const DEREF_WRAPPERS: &[&str] = &[
    "Box",
    "Rc",
    "Arc",
    "Cow",
    "Pin",
    "Ref",
    "RefMut",
    "RefCell",
    "Mutex",
    "RwLock",
    "MutexGuard",
    "RwLockReadGuard",
    "RwLockWriteGuard",
    "ManuallyDrop",
    "Self",
];

/// The caller ordinal of a site written outside every unit (an item-level macro of a module file): the file itself.
const FILE_ROOT: usize = usize::MAX;

/// Std and `tracing` macros whose arguments are ordinary expressions (calls in them resolve like any other).
const EXACT_MACROS: &[&str] = &[
    "assert",
    "assert_eq",
    "assert_ne",
    "debug_assert",
    "debug_assert_eq",
    "debug_assert_ne",
    "format",
    "format_args",
    "print",
    "println",
    "eprint",
    "eprintln",
    "write",
    "writeln",
    "panic",
    "unreachable",
    "todo",
    "unimplemented",
    "dbg",
    "info",
    "debug",
    "warn",
    "error",
    "trace",
    "matches",
    "vec",
];

/// `c` blanked for the synthetic text: newlines stay so line numbers match.
fn blank(c: u8) -> u8 {
    if c == b'\n' { b'\n' } else { b' ' }
}

/// The node of `kind` in the synthetic macro tree that starts at byte `at` (a call is matched by its callee).
fn find_synthetic<'t>(root: Node<'t>, kind: &str, at: usize) -> Option<Node<'t>> {
    let mut stack = vec![root];
    while let Some(n) = stack.pop() {
        let start = match kind {
            "call_expression" => n.child_by_field_name("function").map(|f| f.start_byte()),
            _ => Some(n.start_byte()),
        };
        if n.kind() == kind && start == Some(at) {
            return Some(n);
        }
        stack.extend(children(n));
    }
    None
}

/// True when `n` sits inside a macro invocation of the synthetic tree (its own scan handles it).
fn inside_macro(n: Node<'_>) -> bool {
    let mut cur = n.parent();
    while let Some(p) = cur {
        if p.kind() == "macro_invocation" {
            return true;
        }
        cur = p.parent();
    }
    false
}

/// The first named child of `n` that is not a lifetime.
fn first_named(n: Node<'_>) -> Option<Node<'_>> {
    children(n)
        .into_iter()
        .find(|c| c.is_named() && !matches!(c.kind(), "lifetime" | "lifetime_parameter"))
}

struct RustFold<'a> {
    cx: Cx<'a>,
    path: &'a str,
    module: Vec<String>,
    /// Identifiers are references (expression context) rather than tokens.
    expr: bool,
    /// Depth of enclosing function bodies (uses inside are not file imports).
    fn_depth: usize,
    ord_nodes: Vec<Option<NodeId>>,
    callers: Vec<usize>,
    unit_stack: Vec<usize>,
    /// The unit whose leading attributes are being built: the caller of a function an attribute names.
    attr_owner: Option<usize>,
    /// True while an attribute is rebuilt for the signature group: its references were filed already.
    quiet_attrs: bool,
    locals: Vec<String>,
    sites: Vec<Site>,
    uses: Vec<PendingUse>,
    /// Variables in scope with their declared type when syntactically evident (latest wins).
    env: RefCell<Vec<(String, Option<Receiver>)>>,
    /// Generic parameter names of the enclosing items.
    generics: Vec<String>,
    /// Trait bounds of the generic parameters in scope, as (parameter, trait names), innermost last.
    bounds: Vec<(String, Vec<String>)>,
    /// The calling shape of the function about to become a unit (taken by `make_unit`).
    fn_sig: Option<(SelfKind, usize, Option<RetType>)>,
    /// Struct fields with a concrete declared type.
    fields: Vec<FieldDecl>,
    /// `Result`/`Option` aliases whose first parameter is not the Ok/Some type.
    opaque_aliases: Vec<String>,
    /// The declared type of each module-level `const`/`static` outside function bodies, by name; `None` when the name is declared twice.
    consts: HashMap<String, Option<Receiver>>,
    /// The impl types being visited, innermost last (`Self` in `Self::NAME`).
    impl_types: Vec<String>,
    /// Module-level `type Name = Collection<..>` aliases by name: the collection shape, or `None` when the name is declared twice or does not stand for a collection.
    aliases: HashMap<String, Option<RetType>>,
    /// The derives of each struct and enum declared in this file.
    derives: Vec<DeriveDecl>,
    /// The Rust grammar, for the macro-argument second parse.
    macro_lang: tree_sitter::Language,
    /// The parser of that second parse, built on first use and reused for the whole file.
    macro_parser: Option<tree_sitter::Parser>,
    // frob:ticket 01M9BP6M9NW2P2QY5MZM43PJET
    /// Every macro invocation seen, by the unit it sits in.
    macro_uses: Vec<PendingMacroUse>,
    // frob:ticket 01M9BP6M9NW2P2QY5MZM43PJET
    /// Indices into `sites` of the calls a `macro_rules!` body spells with a name it never binds.
    body_exact: HashSet<usize>,
    // frob:ticket 01MB9NAWB6DXXJKYH8XH7A39AR
    /// Field and associated-constant accesses seen, by the unit they sit in.
    accesses: Vec<PendingAccess>,
}

// frob:ticket 01MB9NAWB6DXXJKYH8XH7A39AR
/// A field access before its unit is mapped to a symref.
struct PendingAccess {
    caller: usize,
    base: Receiver,
    field: String,
    kind: FieldAccessKind,
    line: u32,
    span: (usize, usize),
}

// frob:ticket 01M9BP6M9NW2P2QY5MZM43PJET
/// A macro invocation before its caller is mapped to a symref.
struct PendingMacroUse {
    caller: usize,
    name: String,
    line: u32,
    span: (usize, usize),
    args: Vec<String>,
}

fn is_comment(n: Node<'_>) -> bool {
    matches!(n.kind(), "line_comment" | "block_comment")
}

// frob:ticket 01M9BP6M9NW2P2QY5MZM43PJET
/// The names every one of whose occurrences among `tokens` is a plain call head (`name(`, not `fn name(` or `.name(`).
///
/// A name that also appears as a binder, a declaration or a value could be a local rather than the
/// function of that name, so it is never listed.
fn plain_call_heads(tokens: &[Node<'_>], src: &str) -> HashSet<String> {
    let text = |t: &Node<'_>| src.get(t.byte_range()).unwrap_or_default().to_owned();
    let mut heads: HashSet<String> = HashSet::new();
    let mut other: HashSet<String> = HashSet::new();
    for (i, t) in tokens.iter().enumerate() {
        if t.kind() != "identifier" {
            continue;
        }
        let prev = i.checked_sub(1).map(|j| text(&tokens[j]));
        let called = tokens.get(i + 1).map(&text).as_deref() == Some("(");
        let is_head = called && !matches!(prev.as_deref(), Some("fn" | "."));
        let set = if is_head { &mut heads } else { &mut other };
        set.insert(text(t));
    }
    heads.retain(|n| !other.contains(n));
    heads
}

fn upper_first(s: &str) -> bool {
    s.chars().next().is_some_and(char::is_uppercase)
}

/// Removes `<...>` generic arguments (nesting-aware).
fn strip_generics(s: &str) -> String {
    let mut depth = 0u32;
    let mut out = String::new();
    for ch in s.chars() {
        match ch {
            '<' => depth += 1,
            '>' => depth = depth.saturating_sub(1),
            _ if depth == 0 => out.push(ch),
            _ => {}
        }
    }
    out
}

fn split_path(s: &str) -> Vec<String> {
    strip_generics(s)
        .split("::")
        .map(|p| p.split_whitespace().collect::<String>())
        .filter(|p| !p.is_empty())
        .collect()
}

fn vis_text(v: Visibility) -> &'static str {
    match v {
        Visibility::Public => "public",
        Visibility::Crate => "crate",
        Visibility::Private => "private",
    }
}

/// All leaf tokens of `n` in source order, comments skipped.
fn leaves(n: Node<'_>) -> Vec<Node<'_>> {
    crate::fold::leaves(n, is_comment)
}

// frob:ticket 01MAHDSN31PNSH7Q8193CG90M7
/// Records each `use` of the file as an import and a binding, its container resolved by `symref_of`.
fn push_uses(
    file: &mut FileSymbols,
    uses: Vec<PendingUse>,
    symref_of: &dyn Fn(usize) -> Option<Symref>,
) {
    for u in uses {
        file.imports.push(ImportEdge {
            from_file: file.path.clone(),
            target: u.target.clone(),
        });
        file.uses.push(UseBinding {
            from_file: file.path.clone(),
            local: u.local,
            target: u.target,
            public: u.public,
            container: u.container.and_then(symref_of),
            kind: crate::UseKind::Plain,
        });
    }
}

fn fold_tree_inline(
    text: &str,
    root: Node<'_>,
    input: &FileInput<'_>,
) -> Result<Folded, FoldError> {
    let (_, module) = crate_and_module(input.path);
    let mut f = RustFold {
        cx: Cx::new(input.path, "rust", text),
        path: input.path,
        module,
        expr: false,
        fn_depth: 0,
        ord_nodes: Vec::new(),
        callers: Vec::new(),
        unit_stack: Vec::new(),
        attr_owner: None,
        quiet_attrs: false,
        locals: Vec::new(),
        sites: Vec::new(),
        uses: Vec::new(),
        env: RefCell::new(Vec::new()),
        generics: Vec::new(),
        bounds: Vec::new(),
        fn_sig: None,
        fields: Vec::new(),
        opaque_aliases: Vec::new(),
        consts: HashMap::new(),
        impl_types: Vec::new(),
        aliases: HashMap::new(),
        derives: Vec::new(),
        macro_lang: tree_sitter::Language::clone(&root.language()),
        macro_parser: None,
        macro_uses: Vec::new(),
        body_exact: HashSet::new(),
        accesses: Vec::new(),
    };
    f.collect_decls(root);
    let kids = f.container(root, &Scope::default(), true)?;
    let root_id =
        f.cx.add(file_root_spec(&f.cx, input.size as usize), &kids)?;
    let RustFold {
        cx,
        ord_nodes,
        sites,
        uses,
        fields,
        opaque_aliases,
        derives,
        macro_uses,
        body_exact,
        accesses,
        ..
    } = f;
    let term = cx.b.finish(root_id)?;
    let mut scopes = ScopeGraph::from_term(&term);
    bind_super_paths(&term, &mut scopes);
    let v = view::build(&term, input.path, Naming::Rust);
    let mut file = base_file(input, "rust");
    file.fidelity = gob_caps::lang_fidelity(Lang::Rust);
    file.parse_status = view::parse_status_of(&term);
    let symref_of = |ord: usize| -> Option<Symref> {
        ord_nodes
            .get(ord)
            .copied()
            .flatten()
            .and_then(|n| v.by_node.get(&n).cloned())
    };
    push_uses(&mut file, uses, &symref_of);
    let owner_of = |ord: usize| {
        if ord == FILE_ROOT {
            Some(Symref::file(input.path))
        } else {
            symref_of(ord)
        }
    };
    for (i, site) in sites.into_iter().enumerate() {
        if let Some(caller) = owner_of(site.caller) {
            push_site(&mut file, &scopes, site, caller, body_exact.contains(&i));
        }
    }
    file.macro_uses = macro_uses_of(macro_uses, owner_of);
    file.accesses = accesses_of(accesses, owner_of);
    file.symbols = v.symbols;
    file.extras = v.extras;
    file.fields = fields;
    file.opaque_aliases = opaque_aliases;
    file.derives = derives;
    tracing::debug!(
        path = input.path,
        symbols = file.symbols.len(),
        calls = file.calls.len(),
        refs = file.refs.len(),
        status = ?file.parse_status,
        "rust file folded"
    );
    Ok(Folded { term, scopes, file })
}

// frob:ticket 01M53BEYPGE27A1202G8KS9TG8
/// Makes `super::name` references resolve: each gets an alias declaration, in the reference's
/// scope, of `name` as seen from the scope enclosing the nearest module.
fn bind_super_paths(term: &gob_ir::Term, scopes: &mut ScopeGraph) {
    use gob_ir::{Label, Universal};
    let wanted: Vec<(gob_ir::ScopeId, String)> = scopes
        .refs()
        .iter()
        .filter_map(|r| {
            let leaf = r.name.strip_prefix("super::")?;
            (!leaf.contains("::")).then(|| (r.scope, leaf.to_owned()))
        })
        .collect();
    for (scope, leaf) in wanted {
        let mut cur = scope;
        let module = loop {
            let is_module = scopes.scope_node(cur).is_some_and(|n| {
                matches!(term.node(n).op(),
                    Operator::Universal(Universal::Unit { kind, .. }) if kind == "module")
            });
            let next = scopes
                .edges(cur)
                .iter()
                .find(|e| e.label == Label::Lexical)
                .map(|e| e.target);
            match (is_module, next) {
                (true, Some(parent)) => break Some(parent),
                (false, Some(n)) => cur = n,
                _ => break None,
            }
        };
        let Some(parent) = module else {
            tracing::debug!(leaf, "super:: path outside a module");
            continue;
        };
        if let gob_ir::Resolution::Must(d) = scopes.resolve_name(parent, &leaf) {
            scopes.declare_alias(scope, &format!("super::{leaf}"), d);
            tracing::trace!(leaf, "super:: path bound");
        }
    }
}

// frob:ticket 01MB9NAWB6DXXJKYH8XH7A39AR
/// The accesses whose enclosing unit mapped to a symref, as model rows, in source order.
fn accesses_of(
    pending: Vec<PendingAccess>,
    owner_of: impl Fn(usize) -> Option<Symref>,
) -> Vec<FieldAccess> {
    pending
        .into_iter()
        .filter_map(|a| {
            Some(FieldAccess {
                unit: owner_of(a.caller)?,
                base: a.base,
                field: a.field,
                kind: a.kind,
                line: a.line,
                start: a.span.0,
                end: a.span.1,
            })
        })
        .collect()
}

// frob:ticket 01M9BP6M9NW2P2QY5MZM43PJET
/// The invocations whose enclosing unit mapped to a symref, as model rows.
fn macro_uses_of(
    pending: Vec<PendingMacroUse>,
    owner_of: impl Fn(usize) -> Option<Symref>,
) -> Vec<MacroUse> {
    pending
        .into_iter()
        .filter_map(|u| {
            Some(MacroUse {
                caller: owner_of(u.caller)?,
                name: u.name,
                line: u.line,
                start: u.span.0,
                end: u.span.1,
                args: u.args,
            })
        })
        .collect()
}

// frob:ticket 01M9BFKSHJDYGD554H60WQ2V2F
/// Files `site` (found in `caller`) as a call or a value reference of `file`.
fn push_site(
    file: &mut FileSymbols,
    scopes: &ScopeGraph,
    s: Site,
    caller: Symref,
    body_exact: bool,
) {
    match s.kind {
        SiteKind::Call { method, in_macro } => {
            let local = match (s.known_local, s.node) {
                (true, None) if s.item_local => LocalBinding::Item,
                (true, None) => LocalBinding::Value,
                _ => local_binding(scopes, s.node, s.item_local),
            };
            file.calls.push(CallSite {
                caller,
                callee: s.name,
                qualifier: s.qualifier,
                method,
                local,
                in_macro,
                receiver: s.receiver,
                opaque_qualifier: s.opaque,
                macro_exact: s.macro_exact,
                args: s.args,
                qual_path: s.qual_path,
                bound: s.bound,
                line: s.line,
                text: s.text,
                start: s.span.0,
                end: s.span.1,
                body_exact,
            });
        }
        SiteKind::Value => push_value(file, scopes, s, caller),
    }
}

// frob:ticket 01M9BFKSHJDYGD554H60WQ2V2F
/// Files `s` as a function-value reference of `file`, unless a parameter, `let` or closure binding names it.
///
/// A bound identifier (`parse(&text)` with a local `text`) is a variable, not a function used as a value:
/// resolving it by name would invent a May edge to every function of that name.
fn push_value(file: &mut FileSymbols, scopes: &ScopeGraph, s: Site, caller: Symref) {
    if local_binding(scopes, s.node, s.item_local) == LocalBinding::Value {
        return;
    }
    file.refs.push(RefSite {
        from: caller,
        name: s.name,
        qualifier: s.qualifier,
        kind: RefKind::Value,
    });
}

/// Kinds whose identifiers are tokens, not references.
fn token_kind(kind: &str) -> bool {
    (kind.contains("type") && kind != "type_cast_expression")
        || matches!(
            kind,
            "where_clause"
                | "trait_bounds"
                | "attribute_item"
                | "inner_attribute_item"
                | "attribute"
                | "lifetime"
                | "visibility_modifier"
                | "token_tree"
                | "label"
        )
}

impl<'a> RustFold<'a> {
    fn t(&self, n: Node<'_>) -> &'a str {
        text_of(self.cx.text, n)
    }

    fn alloc(&mut self) -> usize {
        self.ord_nodes.push(None);
        self.ord_nodes.len() - 1
    }

    fn with_expr<T>(&mut self, on: bool, f: impl FnOnce(&mut Self) -> T) -> T {
        let saved = std::mem::replace(&mut self.expr, on);
        let out = f(self);
        self.expr = saved;
        out
    }

    // ---- generic translation ----

    fn hole(&mut self, n: Node<'_>) -> R<NodeId> {
        let kind = if n.is_missing() {
            HOLE_MISSING
        } else {
            HOLE_PARSE_ERROR
        };
        tracing::debug!(path = self.path, kind, at = n.start_byte(), "rust hole");
        self.cx.op(Operator::hole(kind), n, &[])
    }

    fn comment(&mut self, n: Node<'_>) -> R<NodeId> {
        let text = self.t(n).to_owned();
        self.cx.op(Operator::comment(&text), n, &[])
    }

    fn collapse(&mut self, nodes: &[Node<'_>]) -> R<NodeId> {
        let mut toks: Vec<&str> = Vec::new();
        for n in nodes {
            for l in leaves(*n) {
                toks.push(self.t(l));
            }
            self.scan_calls(*n);
        }
        let payload = toks.join(" ");
        let (start, end) = nodes
            .first()
            .zip(nodes.last())
            .map_or((0, 0), |(a, b)| (a.start_byte(), b.end_byte()));
        tracing::debug!(
            path = self.path,
            start,
            end,
            "depth limit: subtree collapsed"
        );
        let spec = NodeSpec::new(
            Operator::opaque("depth-limit", payload.as_bytes()),
            self.cx.loc(start, end),
        );
        self.cx.add(spec, &[])
    }

    /// Records the calls inside a collapsed subtree (no term nodes exist for them).
    fn scan_calls(&mut self, root: Node<'_>) {
        let Some(&caller) = self.callers.last() else {
            return;
        };
        let mut stack = vec![root];
        while let Some(n) = stack.pop() {
            if n.kind() == "call_expression"
                && let Some(f) = n.child_by_field_name("function")
            {
                let t = self.call_target(f);
                if !t.construct {
                    self.sites.push(Site {
                        kind: SiteKind::Call {
                            method: t.method,
                            in_macro: false,
                        },
                        caller,
                        name: t.name,
                        qualifier: t.qualifier,
                        node: None,
                        item_local: false,
                        known_local: false,
                        receiver: t.receiver,
                        opaque: t.opaque,
                        macro_exact: None,
                        args: Some(Self::arg_count(n)),
                        qual_path: t.path,
                        bound: t.bound,
                        line: line_of(n),
                        span: span_of(n),
                        text: call_text(self.t(f)),
                    });
                }
            }
            if n.kind() == "macro_invocation" {
                self.scan_macro(n, caller);
            } else {
                stack.extend(children(n));
            }
        }
    }

    fn tr(&mut self, n: Node<'_>, depth: usize) -> R<NodeId> {
        if depth > MAX_DEPTH {
            return self.collapse(&[n]);
        }
        let kind = n.kind();
        if is_comment(n) {
            return self.comment(n);
        }
        if n.is_error() || n.is_missing() {
            return self.hole(n);
        }
        match kind {
            "identifier" if self.expr => self.ident_ref(n),
            "self" if self.expr => self.cx.op(Operator::reference("self"), n, &[]),
            "scoped_identifier" if self.expr => self.path_ref(n),
            "call_expression" if self.expr => self.call(n, depth),
            "field_expression" if self.expr => {
                self.note_field_access(n);
                self.generic(n, depth)
            }
            "macro_invocation" => self.macro_call(n),
            "attribute_item" => self.with_expr(false, |s| s.attr_node(n)),
            "block" => self.block(n, depth),
            "unsafe_block" => {
                let kids = self.gen_children(n, depth)?;
                self.cx.op(Operator::region("unsafe"), n, &kids)
            }
            "closure_expression" => self.closure(n, depth),
            "match_expression" => self.match_expr(n, depth),
            "for_expression" => self.for_expr(n, depth),
            "if_expression" | "while_expression" => self.cond_expr(n, depth),
            "let_condition" => self.let_condition(n, depth),
            "use_declaration" => self.use_node(n),
            "function_item" => self.nested_fn(n, depth),
            _ if token_kind(kind) => self.with_expr(false, |s| s.generic(n, depth)),
            _ => self.generic(n, depth),
        }
    }

    fn generic(&mut self, n: Node<'_>, depth: usize) -> R<NodeId> {
        if n.child_count() == 0 {
            return self.cx.lit(n.kind(), self.t(n), n);
        }
        let kids = self.gen_children(n, depth)?;
        let op = Operator::adapter("rust", n.kind(), Sort::Exp);
        self.cx.op(op, n, &kids)
    }

    fn gen_children(&mut self, n: Node<'_>, depth: usize) -> R<Vec<NodeId>> {
        lower_children(n, |c| self.tr(c, depth + 1))
    }

    fn ident_ref(&mut self, n: Node<'_>) -> R<NodeId> {
        let name = self.t(n);
        let id = self.cx.op(Operator::reference(name), n, &[])?;
        if !upper_first(name) {
            self.value_site(name, None, id);
        }
        Ok(id)
    }

    fn path_ref(&mut self, n: Node<'_>) -> R<NodeId> {
        let segs = split_path(self.t(n));
        let text = segs.join("::");
        let id = self.cx.op(Operator::reference(&text), n, &[])?;
        if let Some((leaf, rest)) = segs.split_last()
            && !upper_first(leaf)
        {
            self.value_site(leaf, rest.last().cloned(), id);
        }
        self.note_assoc_const(n);
        Ok(id)
    }

    // frob:ticket 01MB9NAWB6DXXJKYH8XH7A39AR
    /// Files `x.f` (a field or tuple index, never a method: a call's callee is not walked) as a read, a
    /// write when it is the whole left side of `=`, or both for a compound assignment.
    fn note_field_access(&mut self, n: Node<'_>) {
        let Some(&caller) = self.callers.last() else {
            return;
        };
        let Some(field) = n
            .child_by_field_name("field")
            .filter(|f| matches!(f.kind(), "field_identifier" | "integer_literal"))
        else {
            return;
        };
        let kind = match n.parent() {
            Some(p)
                if p.child_by_field_name("left")
                    .is_some_and(|l| l.id() == n.id()) =>
            {
                match p.kind() {
                    "assignment_expression" => FieldAccessKind::Write,
                    "compound_assignment_expr" => FieldAccessKind::ReadWrite,
                    _ => FieldAccessKind::Read,
                }
            }
            _ => FieldAccessKind::Read,
        };
        let base = self.receiver_of(n.child_by_field_name("value"));
        self.accesses.push(PendingAccess {
            caller,
            base,
            field: self.t(field).to_owned(),
            kind,
            line: line_of(n),
            span: span_of(n),
        });
    }

    // frob:ticket 01MB9NAWB6DXXJKYH8XH7A39AR
    /// Files `Type::NAME` / `Self::NAME` with an all-upper-case last segment as an associated-constant read.
    fn note_assoc_const(&mut self, n: Node<'_>) {
        let Some(&caller) = self.callers.last() else {
            return;
        };
        if let Receiver::Assoc(base, name) = self.scoped_receiver(n)
            && !name.chars().any(char::is_lowercase)
        {
            self.accesses.push(PendingAccess {
                caller,
                base: *base,
                field: name,
                kind: FieldAccessKind::AssocConst,
                line: line_of(n),
                span: span_of(n),
            });
        }
    }

    fn value_site(&mut self, name: &str, qualifier: Option<String>, node: NodeId) {
        let Some(&caller) = self.callers.last() else {
            return;
        };
        self.push_value_site(caller, name, qualifier, Some(node));
    }

    /// Files a value reference to `name` made by unit `caller` (`node` is absent inside a macro's tokens).
    fn push_value_site(
        &mut self,
        caller: usize,
        name: &str,
        qualifier: Option<String>,
        node: Option<NodeId>,
    ) {
        let item_local = self.locals.iter().any(|l| l == name);
        self.sites.push(Site {
            kind: SiteKind::Value,
            caller,
            name: name.to_owned(),
            qualifier,
            node,
            item_local,
            known_local: false,
            receiver: None,
            opaque: false,
            macro_exact: None,
            args: None,
            qual_path: Vec::new(),
            bound: Vec::new(),
            line: 0,
            span: (0, 0),
            text: String::new(),
        });
    }

    /// Files a value site for a function passed by name (`.map(f)`, `.map(Type::f)`) in a std macro's arguments.
    fn macro_value_arg(&mut self, x: Node<'_>, caller: usize) {
        if !matches!(x.kind(), "identifier" | "scoped_identifier")
            || x.parent().is_none_or(|p| p.kind() != "arguments")
        {
            return;
        }
        let segs = split_path(self.t(x));
        let Some(last) = segs.last() else {
            return;
        };
        if self.env.borrow().iter().any(|(n, _)| n == last) || self.locals.contains(last) {
            return;
        }
        let qualifier = segs.len().checked_sub(2).map(|i| segs[i].clone());
        if segs.len() == 1 && upper_first(last) {
            return;
        }
        self.push_value_site(caller, last, qualifier, None);
    }

    // ---- calls and macros ----

    fn call_target(&self, f: Node<'_>) -> CallTarget {
        let dynamic = || CallTarget {
            name: String::new(),
            qualifier: None,
            method: false,
            construct: false,
            dynamic: true,
            receiver: None,
            opaque: false,
            path: Vec::new(),
            bound: Vec::new(),
        };
        match f.kind() {
            "identifier" => {
                let name = self.t(f).to_owned();
                CallTarget {
                    construct: upper_first(&name),
                    name,
                    qualifier: None,
                    method: false,
                    dynamic: false,
                    receiver: None,
                    opaque: false,
                    path: Vec::new(),
                    bound: Vec::new(),
                }
            }
            "scoped_identifier" => {
                let Some(leaf) = f.child_by_field_name("name").map(|n| self.t(n).to_owned()) else {
                    return dynamic();
                };
                let path = f.child_by_field_name("path");
                let qualifier = path.and_then(|p| {
                    strip_generics(self.t(p))
                        .rsplit("::")
                        .next()
                        .map(str::to_owned)
                });
                let opaque = path.is_some_and(|p| {
                    !matches!(
                        p.kind(),
                        "identifier"
                            | "scoped_identifier"
                            | "self"
                            | "crate"
                            | "super"
                            | "generic_type"
                            | "generic_type_with_turbofish"
                    )
                }) || qualifier
                    .as_ref()
                    .is_some_and(|q| self.generics.contains(q));
                let bound_of: Vec<String> = qualifier
                    .as_ref()
                    .and_then(|q| self.bounds.iter().rev().find(|(n, _)| n == q))
                    .map(|(_, b)| b.clone())
                    .unwrap_or_default();
                CallTarget {
                    construct: upper_first(&leaf),
                    name: leaf,
                    qualifier,
                    method: false,
                    dynamic: false,
                    receiver: None,
                    opaque,
                    path: path.map(|p| split_path(self.t(p))).unwrap_or_default(),
                    bound: bound_of,
                }
            }
            "field_expression" => match f.child_by_field_name("field") {
                Some(n) => CallTarget {
                    name: self.t(n).to_owned(),
                    qualifier: None,
                    method: true,
                    construct: false,
                    dynamic: false,
                    receiver: Some(self.receiver_of(f.child_by_field_name("value"))),
                    opaque: false,
                    path: Vec::new(),
                    bound: Vec::new(),
                },
                None => dynamic(),
            },
            "generic_function" => f
                .child_by_field_name("function")
                .map_or_else(dynamic, |inner| self.call_target(inner)),
            _ => dynamic(),
        }
    }

    // frob:ticket 01M9BFRZJEESEY3SMD525JP5VE
    /// The receiver kind of a method call: `self`, a typed local, or an unknown expression.
    fn receiver_of(&self, value: Option<Node<'_>>) -> Receiver {
        let Some(v) = value else {
            return Receiver::Expr;
        };
        match v.kind() {
            "self" => Receiver::SelfValue,
            "identifier" => self.identifier_receiver(self.t(v)),
            "scoped_identifier" => self.scoped_receiver(v),
            "parenthesized_expression" | "reference_expression" => {
                let inner = if v.kind() == "reference_expression" {
                    v.child_by_field_name("value")
                } else {
                    children(v).into_iter().find(tree_sitter::Node::is_named)
                };
                self.receiver_of(inner)
            }
            "try_expression" => {
                match self.receiver_of(children(v).into_iter().find(tree_sitter::Node::is_named)) {
                    Receiver::Expr => Receiver::Expr,
                    inner => Receiver::Unwrap(Box::new(inner)),
                }
            }
            "call_expression" => self.call_receiver(v),
            "string_literal" | "raw_string_literal" => Receiver::Typed("str".to_owned()),
            "range_expression" => Receiver::Typed(crate::stdtypes::RANGE.to_owned()),
            "array_expression" => Receiver::Typed(crate::stdtypes::SLICE.to_owned()),
            "tuple_expression" => Receiver::Tuple(
                children(v)
                    .into_iter()
                    .filter(|c| c.is_named() && !is_comment(*c))
                    .map(|c| self.receiver_of(Some(c)))
                    .collect(),
            ),
            "struct_expression" => self.struct_literal_receiver(v),
            "macro_invocation" => match v
                .child_by_field_name("macro")
                .and_then(|m| self.t(m).rsplit("::").next())
            {
                Some("format") => Receiver::Typed("String".to_owned()),
                Some("vec") => Receiver::Typed("Vec".to_owned()),
                _ => Receiver::Expr,
            },
            "index_expression" => {
                let parts: Vec<Node<'_>> = children(v)
                    .into_iter()
                    .filter(|c| c.is_named() && !is_comment(*c))
                    .collect();
                match (parts.as_slice(), self.receiver_of(parts.first().copied())) {
                    (_, Receiver::Expr | Receiver::Bound(_)) => Receiver::Expr,
                    ([_, idx], b) if idx.kind() == "range_expression" => {
                        Receiver::Slice(Box::new(b))
                    }
                    ([_, _], b) => Receiver::Index(Box::new(b)),
                    _ => Receiver::Expr,
                }
            }
            "field_expression" => {
                let field = v.child_by_field_name("field");
                match (self.receiver_of(v.child_by_field_name("value")), field) {
                    (Receiver::Expr, _) | (_, None) => Receiver::Expr,
                    (base, Some(f))
                        if matches!(f.kind(), "field_identifier" | "integer_literal") =>
                    {
                        Receiver::Field(Box::new(base), self.t(f).to_owned())
                    }
                    _ => Receiver::Expr,
                }
            }
            _ => Receiver::Expr,
        }
    }

    /// The receiver of the bare name `name`: a typed local, a module-level constant, or a unit struct.
    fn identifier_receiver(&self, name: &str) -> Receiver {
        let local = self
            .env
            .borrow()
            .iter()
            .rev()
            .find(|(n, _)| n == name)
            .map(|(_, t)| t.clone());
        match local {
            Some(t) => t.unwrap_or(Receiver::Expr),
            None => self.consts.get(name).map_or_else(
                || {
                    if upper_first(name) && !self.locals.iter().any(|l| l == name) {
                        Receiver::Unit(name.to_owned())
                    } else {
                        Receiver::Expr
                    }
                },
                |t| t.clone().unwrap_or(Receiver::Expr),
            ),
        }
    }

    /// The receiver of a path value `Type::NAME` (an associated constant or unit variant).
    fn scoped_receiver(&self, v: Node<'_>) -> Receiver {
        let (Some(path), Some(name)) =
            (v.child_by_field_name("path"), v.child_by_field_name("name"))
        else {
            return Receiver::Expr;
        };
        let leaf = self.t(name);
        let base = match self.t(path) {
            "Self" => self.impl_types.last().cloned(),
            t if path.kind() == "identifier" && upper_first(t) => Some(t.to_owned()),
            _ => None,
        };
        match base {
            Some(b) if upper_first(leaf) => {
                Receiver::Assoc(Box::new(Receiver::Typed(b)), leaf.to_owned())
            }
            _ => Receiver::Expr,
        }
    }

    /// The collection a `source.collect::<C>()` call builds: the turbofish type, its `_` elements taken from the items of `source`.
    fn collect_receiver(&self, call: Node<'_>, source: &Receiver) -> Option<Receiver> {
        let f = call.child_by_field_name("function")?;
        let targs = (f.kind() == "generic_function")
            .then(|| f.child_by_field_name("type_arguments"))
            .flatten()?;
        let ty = children(targs)
            .into_iter()
            .find(|c| c.is_named() && c.kind() != "lifetime" && !is_comment(*c))?;
        self.collected(ty, source)
    }

    /// The receiver of the declared collection type `ty` filled from the iterator `source` (`Vec<_>`), or the type itself when fully written.
    fn collected(&self, ty: Node<'_>, source: &Receiver) -> Option<Receiver> {
        let shape = self.ret_type(ty)?;
        if shape.head == "String" && shape.arg.is_none() {
            return Some(Receiver::Typed("String".to_owned()));
        }
        if !crate::stdtypes::is_collection(&shape.head) {
            return None;
        }
        if shape.arg.as_deref() == Some("_") || (shape.arg.is_none() && shape.tuple.is_none()) {
            return Some(Receiver::Collected {
                shape: Box::new(shape),
                source: Box::new(source.clone()),
            });
        }
        Some(Receiver::Decl(Box::new(shape)))
    }

    // frob:ticket 01MAHDSN31PNSH7Q8193CG90M7
    /// The receiver standing for the value of the method call `v` (`t` its parsed head, `args` its argument count).
    fn method_receiver(&self, v: Node<'_>, t: CallTarget, args: usize) -> Receiver {
        if matches!(t.receiver, None | Some(Receiver::Expr | Receiver::Bound(_))) {
            return Receiver::Expr;
        }
        // `v.get(a..b)` is a slice, not an element.
        let range_arg = v
            .child_by_field_name("arguments")
            .and_then(|a| {
                children(a)
                    .into_iter()
                    .find(|c| c.is_named() && !is_comment(*c))
            })
            .is_some_and(|c| c.kind() == "range_expression");
        if range_arg && matches!(t.name.as_str(), "get" | "get_mut") {
            return Receiver::Expr;
        }
        let recv = t.receiver;
        if matches!(t.name.as_str(), "unwrap" | "expect") && args <= 1 {
            return recv.map_or(Receiver::Expr, |r| Receiver::Unwrap(Box::new(r)));
        }
        let kind = match t.name.as_str() {
            "map" => Some(MapKind::Map),
            "and_then" => Some(MapKind::AndThen),
            "filter_map" => Some(MapKind::FilterMap),
            _ => None,
        };
        if t.name == "collect"
            && args == 0
            && let Some(recv) = &recv
            && let Some(c) = self.collect_receiver(v, recv)
        {
            return c;
        }
        if let Some(kind) = kind
            && args == 1
            && let Some(recv) = &recv
            && let Some(result) = self.mapper_result(v, recv)
        {
            return Receiver::Mapped {
                recv: Box::new(recv.clone()),
                result: Box::new(result),
                kind,
            };
        }
        Receiver::Ret(Box::new(CallRef {
            name: t.name,
            path: Vec::new(),
            bound: Vec::new(),
            recv,
            args,
        }))
    }

    // frob:ticket 01MAHDSN31PNSH7Q8193CG90M7
    /// What the single closure or `Result::ok` argument of the mapping call `v` makes of an item of `recv`.
    fn mapper_result(&self, v: Node<'_>, recv: &Receiver) -> Option<Receiver> {
        let arg = children(v.child_by_field_name("arguments")?)
            .into_iter()
            .find(|c| c.is_named() && !is_comment(*c))?;
        match arg.kind() {
            "closure_expression" => self.closure_result(arg),
            "scoped_identifier"
                if matches!(self.t(arg), "Result::ok" | "std::result::Result::ok") =>
            {
                Some(Receiver::Ret(Box::new(CallRef {
                    name: "ok".to_owned(),
                    path: Vec::new(),
                    bound: Vec::new(),
                    recv: Some(Receiver::Item(Box::new(recv.clone()))),
                    args: 0,
                })))
            }
            _ => None,
        }
    }

    /// The receiver of a struct literal: its struct, or the enum of a struct-like variant (`Kind::A { .. }`).
    fn struct_literal_receiver(&self, v: Node<'_>) -> Receiver {
        let Some(name) = v.child_by_field_name("name") else {
            return Receiver::Expr;
        };
        let segs = split_path(self.t(name));
        let plain = || {
            self.plain_type(name)
                .map_or(Receiver::Expr, Receiver::Typed)
        };
        match segs.as_slice() {
            [s] if s == "Self" => self
                .impl_types
                .last()
                .cloned()
                .map_or(Receiver::Expr, Receiver::Typed),
            [.., ty, _] if upper_first(ty) => self
                .variant_owner(&segs[..segs.len() - 1])
                .map_or(Receiver::Expr, Receiver::Typed),
            _ => plain(),
        }
    }

    /// The enum type named by the path `owner` of a variant (`Kind`, `module::Kind`, `Self`).
    fn variant_owner(&self, owner: &[String]) -> Option<String> {
        match owner {
            [s] if s == "Self" => self.impl_types.last().cloned(),
            [] => None,
            _ => Some(owner.join("::")),
        }
    }

    /// The receiver standing for the value of the call expression `v`: its callee, for a return-type lookup.
    fn call_receiver(&self, v: Node<'_>) -> Receiver {
        let Some(f) = v.child_by_field_name("function") else {
            return Receiver::Expr;
        };
        let f = if f.kind() == "generic_function" {
            f.child_by_field_name("function").unwrap_or(f)
        } else {
            f
        };
        let t = self.call_target(f);
        let args = Self::arg_count(v);
        if t.construct {
            // `Kind::A(..)`: the value of a tuple-variant constructor is the enum.
            return match t.path.as_slice() {
                [.., ty] if upper_first(ty) => self
                    .variant_owner(&t.path)
                    .map_or(Receiver::Expr, Receiver::Typed),
                _ => Receiver::Expr,
            };
        }
        if t.dynamic || (t.opaque && t.bound.is_empty()) {
            return Receiver::Expr;
        }
        if t.method {
            return self.method_receiver(v, t, args);
        }
        let bound =
            self.env.borrow().iter().any(|(n, _)| *n == t.name) || self.locals.contains(&t.name);
        if bound && t.path.is_empty() {
            return Receiver::Expr;
        }
        if let Some(std) = std_constructor(&t.path, &t.name) {
            return Receiver::Typed(std.to_owned());
        }
        // `Self::default()` is `Self` (`Default::default` returns `Self`; `new` is looked up by its signature).
        if t.name == "default" && args == 0 && t.path == ["Self"] {
            return self
                .impl_types
                .last()
                .cloned()
                .map_or(Receiver::Expr, Receiver::Typed);
        }
        Receiver::Ret(Box::new(CallRef {
            name: t.name,
            path: t.path,
            bound: t.bound,
            recv: None,
            args,
        }))
    }

    /// The receiver a `let` value evidently has: a struct literal, `Type::new`/`Type::default`, or a typed expression.
    fn value_receiver(&self, v: Node<'_>) -> Option<Receiver> {
        if let Some(t) = self.value_type(v) {
            return Some(Receiver::Typed(t));
        }
        match self.receiver_of(Some(v)) {
            Receiver::Expr => None,
            r => Some(r),
        }
    }

    // frob:ticket 01MAHDSN31PNSH7Q8193CG90M7
    /// Records the aliases, then the constants, declared outside function bodies under `root`.
    fn collect_decls(&mut self, root: Node<'_>) {
        self.collect_aliases(root);
        self.collect_consts(root, None);
    }

    // frob:ticket 01MAHDSN31PNSH7Q8193CG90M7
    /// Records the module-level non-generic `type` aliases under `n` (not inside function, impl or trait bodies).
    fn collect_aliases(&mut self, n: Node<'_>) {
        for c in children(n) {
            match c.kind() {
                "type_item" => self.note_alias(c),
                "impl_item" | "trait_item" | "function_item" | "closure_expression"
                | "macro_definition" => {}
                _ => self.collect_aliases(c),
            }
        }
    }

    // frob:ticket 01MAHDSN31PNSH7Q8193CG90M7
    /// Records the alias `item` with its collection shape, or only that its name is taken.
    fn note_alias(&mut self, item: Node<'_>) {
        let Some(name) = item.child_by_field_name("name") else {
            return;
        };
        let shape = item
            .child_by_field_name("type")
            .filter(|_| item.child_by_field_name("type_parameters").is_none())
            .and_then(|t| self.ret_type(t))
            .filter(|r| crate::stdtypes::is_collection(&r.head));
        self.aliases
            .entry(self.t(name).to_owned())
            .and_modify(|e| *e = None)
            .or_insert(shape);
    }

    // frob:ticket 01MAHDSN31PNSH7Q8193CG90M7
    /// The collection shape the alias `t` names, when it is a module-level alias of exactly one standard collection.
    fn alias_shape(&self, t: Node<'_>) -> Option<RetType> {
        if t.kind() != "type_identifier" {
            return None;
        }
        let name = self.t(t);
        if self.generics.iter().any(|g| g == name) {
            return None;
        }
        self.aliases.get(name)?.clone()
    }

    /// Records the declared types of the `const` and `static` items under `n` (not inside function bodies):
    /// module-level ones in `consts`, associated ones of an impl in the field table (`Type::NAME`).
    fn collect_consts(&mut self, n: Node<'_>, owner: Option<&str>) {
        for c in children(n) {
            match c.kind() {
                "const_item" | "static_item" => {
                    let (Some(name), ty) =
                        (c.child_by_field_name("name"), c.child_by_field_name("type"))
                    else {
                        continue;
                    };
                    let name = self.t(name).to_owned();
                    if let Some(owner) = owner {
                        if let Some(shape) = ty
                            .and_then(|t| self.ret_type(t))
                            .map(|r| self.subst_self(r))
                        {
                            self.push_field(owner, name, shape);
                        }
                    } else {
                        let recv = ty.and_then(|t| self.typed_receiver(t));
                        self.consts
                            .entry(name)
                            .and_modify(|e| *e = None)
                            .or_insert(recv);
                    }
                }
                "impl_item" => {
                    let owner = c.child_by_field_name("type").map(|t| self.type_name(t));
                    if let (Some(body), Some(owner)) = (c.child_by_field_name("body"), owner) {
                        let saved = self.enter_generics(c);
                        self.impl_types.push(owner.clone());
                        self.collect_consts(body, Some(&owner));
                        self.impl_types.pop();
                        self.leave_generics(saved);
                    }
                }
                "trait_item" | "function_item" | "closure_expression" | "macro_definition" => {}
                _ => self.collect_consts(c, owner),
            }
        }
    }

    // frob:ticket 01M9BP6M9NW2P2QY5MZM43PJET
    /// The `T` of `Box<T>`, `Rc<T>` and `Arc<T>` when `t` is one: a method call on the pointer reaches `T` by
    /// auto-deref. A trait object stays with its own head.
    fn pointer_inner<'t>(&self, t: Node<'t>) -> Option<Node<'t>> {
        let head = t.child_by_field_name("type")?;
        let name = self.t(head).rsplit("::").next()?;
        if !matches!(name, "Box" | "Rc" | "Arc") || self.generics.iter().any(|g| g == name) {
            return None;
        }
        let args = t.child_by_field_name("type_arguments")?;
        let mut kids = children(args)
            .into_iter()
            .filter(|c| c.is_named() && c.kind() != "lifetime" && !is_comment(*c));
        let only = kids.next().filter(|_| kids.next().is_none())?;
        self.dyn_head(only).is_none().then_some(only)
    }

    // frob:ticket 01MAHDSN31PNSH7Q8193CG90M7
    /// `RefCell`, `Mutex`, `RwLock`, `OnceCell` or `OnceLock` when the generic type `t` is one: their lock, borrow and init methods are typed.
    fn cell_head(&self, t: Node<'_>) -> Option<&'static str> {
        let head = t.child_by_field_name("type")?;
        let name = self.t(head).rsplit("::").next().unwrap_or("");
        ["RefCell", "Mutex", "RwLock", "OnceCell", "OnceLock"]
            .into_iter()
            .find(|c| *c == name)
            .filter(|_| !self.generics.iter().any(|g| g == name))
    }

    /// The `T` of `impl Iterator<Item = T>` (also `IntoIterator`, `DoubleEndedIterator`, `ExactSizeIterator`), as a shape.
    fn iterator_item(&self, t: Node<'_>) -> Option<RetType> {
        let mut stack = vec![t];
        while let Some(n) = stack.pop() {
            if n.kind() == "generic_type"
                && let Some(head) = n.child_by_field_name("type")
                && matches!(
                    self.t(head),
                    "Iterator" | "IntoIterator" | "DoubleEndedIterator" | "ExactSizeIterator"
                )
                && let Some(args) = n.child_by_field_name("type_arguments")
            {
                let item = children(args).into_iter().find(|c| {
                    c.kind() == "type_binding"
                        && c.child_by_field_name("name")
                            .is_some_and(|b| self.t(b) == "Item")
                })?;
                return self.ret_type(item.child_by_field_name("type")?);
            }
            stack.extend(
                children(n)
                    .into_iter()
                    .filter(|c| c.kind() != "type_arguments"),
            );
        }
        None
    }

    /// `dyn:A+B` for a trait object type (`dyn A + B`, `Box<dyn A>`, `Arc<dyn A>`, `&dyn A`), else `None`.
    fn dyn_head(&self, t: Node<'_>) -> Option<String> {
        let obj = match t.kind() {
            "reference_type" => return self.dyn_head(t.child_by_field_name("type")?),
            "dynamic_type" => t,
            "generic_type" => {
                let head = self.t(t.child_by_field_name("type")?);
                if !matches!(head.rsplit("::").next(), Some("Box" | "Arc" | "Rc")) {
                    return None;
                }
                let args = t.child_by_field_name("type_arguments")?;
                let mut kids = children(args)
                    .into_iter()
                    .filter(|c| c.is_named() && c.kind() != "lifetime" && !is_comment(*c));
                let only = kids.next().filter(|_| kids.next().is_none())?;
                return self.dyn_head(only);
            }
            _ => return None,
        };
        let mut traits = self.trait_names(obj);
        traits.sort();
        traits.dedup();
        (!traits.is_empty()).then(|| format!("{}{}", crate::stdtypes::DYN, traits.join("+")))
    }

    // frob:ticket 01MAHDSN31PNSH7Q8193CG90M7
    /// A declared type reduced to its plain head, plain generic arguments and tuple elements.
    fn ret_type(&self, t: Node<'_>) -> Option<RetType> {
        let name = |n: Node<'_>| -> Option<String> {
            if n.kind() == "type_identifier" && self.t(n) == "Self" {
                return Some("Self".to_owned());
            }
            if self.t(n) == "_" {
                return Some("_".to_owned());
            }
            self.nested_name(n)
                .or_else(|| self.dyn_head(n))
                .or_else(|| self.plain_type(n))
        };
        let tuple_elems = |n: Node<'_>| -> Option<Vec<Option<String>>> {
            let elems: Vec<Option<String>> = children(n)
                .into_iter()
                .filter(|c| c.is_named() && !is_comment(*c))
                .map(name)
                .collect();
            (n.kind() == "tuple_type" && !elems.is_empty()).then_some(elems)
        };
        match t.kind() {
            "reference_type" => self.ret_type(t.child_by_field_name("type")?),
            "type_identifier" if self.alias_shape(t).is_some() => self.alias_shape(t),
            "abstract_type" => {
                let item = self.iterator_item(t)?;
                Some(crate::stdtypes::wrap(crate::stdtypes::ITER, &item))
            }
            "generic_type"
                if t.child_by_field_name("type")
                    .is_some_and(|h| self.t(h).rsplit("::").next() == Some("Cow")) =>
            {
                // `Cow<'_, str>` and `Cow<'_, [T]>` read as `str` and `[T]`: no repository type hides behind them.
                let arg = t.child_by_field_name("type_arguments").and_then(|a| {
                    children(a)
                        .into_iter()
                        .find(|c| c.is_named() && c.kind() != "lifetime" && !is_comment(*c))
                })?;
                self.ret_type(arg)
                    .filter(|r| r.head == "str" || r.head == crate::stdtypes::SLICE)
            }
            "generic_type" if self.pointer_inner(t).is_some() => {
                self.ret_type(self.pointer_inner(t)?)
            }
            "generic_type" => {
                let head = self.cell_head(t).map_or_else(
                    || name(t.child_by_field_name("type")?),
                    |h| Some(h.to_owned()),
                )?;
                let mut args = t
                    .child_by_field_name("type_arguments")
                    .map(children)
                    .into_iter()
                    .flatten()
                    .filter(|c| c.is_named() && c.kind() != "lifetime" && !is_comment(*c));
                let first = args.next();
                let second = args.next();
                Some(RetType {
                    head,
                    arg: first.and_then(name),
                    arg2: second.and_then(name),
                    tuple: first.and_then(tuple_elems),
                })
            }
            "array_type" => {
                let elem = t.child_by_field_name("element")?;
                Some(RetType {
                    head: crate::stdtypes::SLICE.to_owned(),
                    arg: name(elem),
                    arg2: None,
                    tuple: tuple_elems(elem),
                })
            }
            "tuple_type" => tuple_elems(t).map(|elems| RetType {
                head: crate::stdtypes::TUPLE.to_owned(),
                arg: None,
                arg2: None,
                tuple: Some(elems),
            }),
            _ => Some(RetType {
                head: name(t)?,
                arg: None,
                arg2: None,
                tuple: None,
            }),
        }
    }

    /// Number of arguments in the call expression `n` (comments excluded).
    fn arg_count(n: Node<'_>) -> usize {
        n.child_by_field_name("arguments").map_or(0, |a| {
            children(a)
                .into_iter()
                .filter(|c| c.is_named() && !is_comment(*c))
                .count()
        })
    }

    // frob:ticket 01MAHDSN31PNSH7Q8193CG90M7
    /// `Head<A>` / `Head<A,B>` when `t` (through references) is a standard generic type over plain names, so a generic
    /// argument such as the `Vec<Env>` of `OnceLock<Vec<Env>>` keeps its own element type.
    fn nested_name(&self, t: Node<'_>) -> Option<String> {
        if t.kind() == "reference_type" {
            return self.nested_name(t.child_by_field_name("type")?);
        }
        if t.kind() != "generic_type" || self.cell_head(t).is_some() {
            return None;
        }
        if let Some(inner) = self.pointer_inner(t) {
            return self.nested_name(inner);
        }
        let shape = self.ret_type(t)?;
        let head = self.plain_type(t)?;
        let nested = crate::stdtypes::encode(&shape);
        (nested.contains('<') && nested.starts_with(head.rsplit("::").next()?)).then_some(nested)
    }

    /// The plain type named by `t` (through references), when it says what a method call on it reaches.
    fn plain_type(&self, t: Node<'_>) -> Option<String> {
        let path = match t.kind() {
            "reference_type" => return self.plain_type(t.child_by_field_name("type")?),
            "type_identifier" | "primitive_type" => self.t(t).to_owned(),
            "scoped_type_identifier" => self.scoped_type_path(t)?,
            "generic_type" => {
                let head = t.child_by_field_name("type")?;
                match head.kind() {
                    "type_identifier" => self.t(head).to_owned(),
                    "scoped_type_identifier" => self.scoped_type_path(head)?,
                    _ => return None,
                }
            }
            _ => return None,
        };
        let name = path.rsplit("::").next().unwrap_or(&path);
        (name != "_" && !DEREF_WRAPPERS.contains(&name) && !self.generics.iter().any(|g| g == name))
            .then_some(path)
    }

    /// `module::Type` as written; `None` for associated types (`Self::Item`, `T::Output`), whose prefix is a type.
    fn scoped_type_path(&self, t: Node<'_>) -> Option<String> {
        let path = split_path(self.t(t.child_by_field_name("path")?));
        if !path.iter().all(|s| !upper_first(s)) {
            return None;
        }
        let name = self.t(t.child_by_field_name("name")?);
        Some(
            path.into_iter()
                .chain([name.to_owned()])
                .collect::<Vec<_>>()
                .join("::"),
        )
    }

    /// The type a `let` value evidently has: a struct literal or `Type::new`/`Type::default`.
    fn value_type(&self, v: Node<'_>) -> Option<String> {
        match v.kind() {
            "struct_expression" => self.plain_type(v.child_by_field_name("name")?),
            "call_expression" => {
                let f = v.child_by_field_name("function")?;
                if f.kind() != "scoped_identifier" {
                    return None;
                }
                let leaf = self.t(f.child_by_field_name("name")?);
                let path = f.child_by_field_name("path")?;
                let name = self.t(path);
                (matches!(leaf, "new" | "default")
                    && path.kind() == "identifier"
                    && upper_first(name)
                    && !DEREF_WRAPPERS.contains(&name)
                    && !self.generics.iter().any(|g| g == name))
                .then(|| name.to_owned())
            }
            _ => None,
        }
    }

    /// Generic parameter names declared by `node`'s `type_parameters`.
    fn declared_generics(&self, node: Node<'_>) -> Vec<String> {
        let Some(tp) = node.child_by_field_name("type_parameters") else {
            return Vec::new();
        };
        children(tp)
            .into_iter()
            .filter_map(|c| match c.kind() {
                "type_parameter" | "const_parameter" => c.child_by_field_name("name"),
                "constrained_type_parameter" => c.child_by_field_name("left"),
                _ => None,
            })
            .map(|n| self.t(n).to_owned())
            .collect()
    }

    /// The trait bounds `node` puts on its generic parameters, inline and in its `where` clause.
    fn declared_bounds(&self, node: Node<'_>) -> Vec<(String, Vec<String>)> {
        let mut out: Vec<(String, Vec<String>)> = Vec::new();
        let mut add = |name: &str, bounds: Option<Node<'_>>| {
            let traits = bounds.map(|b| self.trait_names(b)).unwrap_or_default();
            if let Some((_, have)) = out.iter_mut().find(|(n, _)| n == name) {
                have.extend(traits);
            } else {
                out.push((name.to_owned(), traits));
            }
        };
        if let Some(tp) = node.child_by_field_name("type_parameters") {
            for c in children(tp) {
                if c.kind() == "type_parameter"
                    && let Some(l) = c.child_by_field_name("name")
                {
                    add(self.t(l), c.child_by_field_name("bounds"));
                }
            }
        }
        for w in children(node)
            .into_iter()
            .filter(|c| c.kind() == "where_clause")
        {
            for p in children(w)
                .into_iter()
                .filter(|c| c.kind() == "where_predicate")
            {
                if let Some(l) = p.child_by_field_name("left")
                    && l.kind() == "type_identifier"
                {
                    add(self.t(l), p.child_by_field_name("bounds"));
                }
            }
        }
        out
    }

    /// The trait names written in a bound list or trait type (`A + B`, `dyn A`, `impl A<T>`).
    fn trait_names(&self, n: Node<'_>) -> Vec<String> {
        match n.kind() {
            "type_identifier" => vec![self.t(n).to_owned()],
            "scoped_type_identifier" => n
                .child_by_field_name("name")
                .map(|x| vec![self.t(x).to_owned()])
                .unwrap_or_default(),
            "generic_type" => n
                .child_by_field_name("type")
                .map(|x| self.trait_names(x))
                .unwrap_or_default(),
            "trait_bounds" | "bounded_type" | "abstract_type" | "dynamic_type" => children(n)
                .into_iter()
                .filter(tree_sitter::Node::is_named)
                .flat_map(|c| self.trait_names(c))
                .collect(),
            _ => Vec::new(),
        }
    }

    /// Brings the generics and bounds of `node` into scope; returns the marks for [`Self::leave_generics`].
    fn enter_generics(&mut self, node: Node<'_>) -> (usize, usize) {
        let marks = (self.generics.len(), self.bounds.len());
        let own = self.declared_generics(node);
        self.generics.extend(own);
        let bounds = self.declared_bounds(node);
        self.bounds.extend(bounds);
        marks
    }

    /// Drops the generics and bounds brought in since `marks`.
    fn leave_generics(&mut self, marks: (usize, usize)) {
        self.generics.truncate(marks.0);
        self.bounds.truncate(marks.1);
    }

    /// Types the binders of the pattern `p` (their slots are in `env[at..]`) as the parts of `value`.
    ///
    /// Plain binders take the value, tuple patterns its elements, `Some(x)`/`Ok(x)` its success value
    /// and enum-variant or struct patterns the declared field types. Or-patterns, slices, `@` bindings
    /// and anything after a `..` stay untyped.
    fn type_pattern(&self, at: usize, p: Node<'_>, value: &Receiver) {
        match p.kind() {
            "identifier" => self.set_slot(at, self.t(p), value),
            "mut_pattern" | "reference_pattern" | "ref_pattern" => {
                if let Some(inner) = named_children(p).into_iter().next() {
                    self.type_pattern(at, inner, value);
                }
            }
            "tuple_pattern" => {
                for (i, c) in pattern_elements(p).into_iter().enumerate() {
                    if is_rest_pattern(c) {
                        break;
                    }
                    let part = match value {
                        Receiver::Tuple(elems) => match elems.get(i) {
                            Some(Receiver::Expr) | None => continue,
                            Some(e) => e.clone(),
                        },
                        _ => Receiver::Elem(Box::new(value.clone()), i),
                    };
                    self.type_pattern(at, c, &part);
                }
            }
            "tuple_struct_pattern" => {
                let Some(path) = p.child_by_field_name("type") else {
                    return;
                };
                let segs = split_path(self.t(path));
                let elems: Vec<Node<'_>> = pattern_elements(p)
                    .into_iter()
                    .filter(|c| c.id() != path.id())
                    .collect();
                match (segs.as_slice(), elems.as_slice()) {
                    ([s], [one]) if s == "Some" || s == "Ok" => {
                        self.type_pattern(at, *one, &Receiver::Unwrap(Box::new(value.clone())));
                    }
                    (segs, _) if segs.len() >= 2 => {
                        for (i, c) in elems.into_iter().enumerate() {
                            if is_rest_pattern(c) {
                                break;
                            }
                            let field = Receiver::Variant {
                                path: segs.to_vec(),
                                field: i.to_string(),
                            };
                            self.type_pattern(at, c, &field);
                        }
                    }
                    _ => {}
                }
            }
            "struct_pattern" => {
                let Some(path) = p.child_by_field_name("type") else {
                    return;
                };
                let segs = split_path(self.t(path));
                for fp in named_children(p)
                    .into_iter()
                    .filter(|c| c.kind() == "field_pattern")
                {
                    let parts = named_children(fp);
                    let (name, sub) = match parts.as_slice() {
                        [n] => (*n, None),
                        [n, pat] => (*n, Some(*pat)),
                        _ => continue,
                    };
                    let field = self.t(name).to_owned();
                    let recv = match segs.as_slice() {
                        [s] if s == "Self" => {
                            Receiver::Field(Box::new(Receiver::SelfValue), field.clone())
                        }
                        [s] if upper_first(s) => {
                            Receiver::Field(Box::new(Receiver::Typed(s.clone())), field.clone())
                        }
                        segs if segs.len() >= 2 => Receiver::Variant {
                            path: segs.to_vec(),
                            field: field.clone(),
                        },
                        _ => continue,
                    };
                    match sub {
                        Some(pat) => self.type_pattern(at, pat, &recv),
                        None => self.set_slot(at, &field, &recv),
                    }
                }
            }
            _ => {}
        }
    }

    /// Declares the type of the variable `name` pushed at or after `env[at]`.
    fn set_slot(&self, at: usize, name: &str, ty: &Receiver) {
        if upper_first(name) {
            return;
        }
        let mut env = self.env.borrow_mut();
        if let Some(slot) = env.iter_mut().skip(at).find(|(n, _)| n == name) {
            slot.1 = Some(ty.clone());
        }
    }

    /// The receiver standing for the value of the `for`/closure/`if let` source `v`, when it is typed at all.
    fn typed_source(&self, v: Node<'_>) -> Option<Receiver> {
        match self.receiver_of(Some(v)) {
            Receiver::Expr | Receiver::Bound(_) => None,
            r => Some(r),
        }
    }

    /// The type of the body of closure `n` (an expression or a block holding only one), its parameters typed as in `closure`.
    fn closure_result(&self, n: Node<'_>) -> Option<Receiver> {
        let body = n.child_by_field_name("body")?;
        let tail = if body.kind() == "block" {
            let mut inner = children(body)
                .into_iter()
                .filter(|c| !matches!(c.kind(), "{" | "}") && !is_comment(*c));
            let only = inner.next()?;
            inner.next().is_none().then_some(only)?
        } else {
            body
        };
        let saved = self.env.borrow().len();
        if let Some(ps) = children(n)
            .into_iter()
            .find(|c| c.kind() == "closure_parameters")
        {
            self.bind_closure_params(n, ps);
        }
        let out = self.typed_source(tail);
        self.env.borrow_mut().truncate(saved);
        out
    }

    /// The receiver for the closure parameter `param` of closure `n`, when `n` is an argument of a method call
    /// whose receiver is typed and the method passes its item to the closure.
    fn closure_item(&self, n: Node<'_>, param: usize) -> Option<Receiver> {
        let args = n.parent().filter(|a| a.kind() == "arguments")?;
        let call = args.parent().filter(|c| c.kind() == "call_expression")?;
        let f = call.child_by_field_name("function")?;
        let f = if f.kind() == "generic_function" {
            f.child_by_field_name("function")?
        } else {
            f
        };
        if f.kind() != "field_expression" {
            return None;
        }
        let method = self.t(f.child_by_field_name("field")?);
        let pos = children(args)
            .into_iter()
            .filter(|c| c.is_named() && !is_comment(*c))
            .position(|c| c.id() == n.id())?;
        let arity = n.child_by_field_name("parameters").map_or(0, |ps| {
            children(ps)
                .into_iter()
                .filter(|x| x.is_named() && !is_comment(*x))
                .count()
        });
        let (_, _, params, want) = ITEM_CLOSURES
            .iter()
            .find(|(m, at, _, _)| *m == method && *at == pos)?;
        if !params.contains(&param) || (*want != 0 && *want != arity) {
            return None;
        }
        let recv = self.typed_source(f.child_by_field_name("value")?)?;
        Some(Receiver::Item(Box::new(recv)))
    }

    /// `shape` with `Self` replaced by the type of the impl being visited (a local declaration is read in the impl's own file).
    fn subst_self(&self, mut shape: RetType) -> RetType {
        let Some(me) = self.impl_types.last() else {
            return shape;
        };
        let fix = |s: &mut String| {
            if s == "Self" {
                me.clone_into(s);
            }
        };
        fix(&mut shape.head);
        shape.arg.iter_mut().for_each(fix);
        shape.arg2.iter_mut().for_each(fix);
        shape.tuple.iter_mut().flatten().flatten().for_each(fix);
        shape
    }

    // frob:ticket 01MAHDSN31PNSH7Q8193CG90M7
    /// The receiver that a declared type `t` stands for: a plain type (with its generic arguments), else its trait bounds.
    fn typed_receiver(&self, t: Node<'_>) -> Option<Receiver> {
        let mut peeled = t;
        while peeled.kind() == "reference_type" {
            peeled = peeled.child_by_field_name("type")?;
        }
        if peeled.kind() == "type_identifier" && self.t(peeled) == "Self" {
            return self.impl_types.last().cloned().map(Receiver::Typed);
        }
        if let Some(shape) = self.alias_shape(peeled) {
            return Some(Receiver::Decl(Box::new(shape)));
        }
        let shape = self.ret_type(peeled).map(|r| self.subst_self(r));
        if matches!(peeled.kind(), "array_type" | "tuple_type") {
            return shape.map(|r| Receiver::Decl(Box::new(r)));
        }
        if let Some(r) = self.dyn_head(t) {
            return Some(Receiver::Decl(Box::new(RetType {
                head: r,
                arg: None,
                arg2: None,
                tuple: None,
            })));
        }
        if let Some(plain) = self.plain_type(t) {
            return Some(match shape {
                Some(r)
                    if r.head == plain
                        && (r.arg.is_some() || r.arg2.is_some() || r.tuple.is_some()) =>
                {
                    Receiver::Decl(Box::new(r))
                }
                _ => Receiver::Typed(plain),
            });
        }
        self.bound_receiver(t)
    }

    /// The receiver a parameter or `let` type stands for when it is only known by its trait bounds.
    fn bound_receiver(&self, t: Node<'_>) -> Option<Receiver> {
        let traits: Vec<String> = match t.kind() {
            "reference_type" => return self.bound_receiver(t.child_by_field_name("type")?),
            "abstract_type" | "dynamic_type" => self.trait_names(t),
            "type_identifier" => {
                let name = self.t(t);
                self.bounds
                    .iter()
                    .rev()
                    .find(|(n, _)| n == name)
                    .map(|(_, b)| b.clone())
                    .unwrap_or_default()
            }
            _ => Vec::new(),
        };
        let mut traits = traits;
        traits.sort();
        traits.dedup();
        (!traits.is_empty()).then_some(Receiver::Bound(traits))
    }

    fn call(&mut self, n: Node<'_>, depth: usize) -> R<NodeId> {
        let Some(f) = n.child_by_field_name("function") else {
            return self.generic(n, depth);
        };
        let (head_node, targs) = if f.kind() == "generic_function" {
            (
                f.child_by_field_name("function").unwrap_or(f),
                f.child_by_field_name("type_arguments"),
            )
        } else {
            (f, None)
        };
        let target = self.call_target(head_node);
        let mut kids = Vec::new();
        let kind = if target.construct {
            "construct"
        } else if target.method {
            "method"
        } else {
            "call"
        };
        let head = if target.dynamic {
            self.tr(head_node, depth + 1)?
        } else if target.method {
            let name = format!(".{}", target.name);
            let field = head_node.child_by_field_name("field").unwrap_or(head_node);
            self.cx.op(Operator::reference(&name), field, &[])?
        } else if head_node.kind() == "scoped_identifier" {
            let text = split_path(self.t(head_node)).join("::");
            self.cx.op(Operator::reference(&text), head_node, &[])?
        } else {
            self.cx
                .op(Operator::reference(self.t(head_node)), head_node, &[])?
        };
        kids.push(head);
        if target.method
            && let Some(recv) = head_node.child_by_field_name("value")
        {
            kids.push(self.tr(recv, depth + 1)?);
        }
        if let Some(t) = targs {
            kids.push(self.tr(t, depth + 1)?);
        }
        if let Some(args) = n.child_by_field_name("arguments") {
            for a in children(args) {
                if a.is_named() {
                    kids.push(self.tr(a, depth + 1)?);
                }
            }
        }
        if !target.construct
            && let Some(&caller) = self.callers.last()
        {
            let item_local = self.locals.contains(&target.name);
            self.sites.push(Site {
                kind: SiteKind::Call {
                    method: target.method,
                    in_macro: false,
                },
                caller,
                name: target.name,
                qualifier: target.qualifier,
                node: Some(head),
                item_local,
                known_local: false,
                receiver: target.receiver,
                opaque: target.opaque,
                macro_exact: None,
                args: Some(Self::arg_count(n)),
                qual_path: target.path,
                bound: target.bound,
                line: line_of(n),
                span: span_of(n),
                text: call_text(self.t(f)),
            });
        }
        self.cx.op(Operator::apply(kind), n, &kids)
    }

    // frob:ticket 01M9BHWD69Z3PTGCX962WXJF1E
    /// The macro invocation `n`; one written as an item (no enclosing fn) belongs to the enclosing module.
    fn macro_call(&mut self, n: Node<'_>) -> R<NodeId> {
        let mut toks = Vec::new();
        for l in leaves(n) {
            toks.push(self.cx.lit(l.kind(), self.t(l), l)?);
        }
        let group = self
            .cx
            .op(Operator::group(GroupOrder::Sequence), n, &toks)?;
        let mut kids = vec![group];
        if let Some(caller) = self
            .callers
            .last()
            .or(self.unit_stack.last())
            .copied()
            .or(Some(FILE_ROOT))
        {
            self.note_macro_use(n, caller);
            self.scan_macro(n, caller);
            let args = self.macro_arg_terms(n);
            if !args.is_empty() {
                kids.push(
                    self.cx
                        .op(Operator::group(GroupOrder::Sequence), n, &args)?,
                );
            }
        }
        self.cx.op(Operator::phase("macro"), n, &kids)
    }

    // frob:ticket 01M9BP6M9NW2P2QY5MZM43PJET
    /// Files the invocation `n` as a use of its macro by `caller`.
    fn note_macro_use(&mut self, n: Node<'_>, caller: usize) {
        let Some(name) = n
            .child_by_field_name("macro")
            .and_then(|m| self.t(m).rsplit("::").next())
            .map(str::to_owned)
        else {
            return;
        };
        self.macro_uses.push(PendingMacroUse {
            caller,
            name,
            line: line_of(n),
            span: span_of(n),
            args: self.macro_args(n),
        });
    }

    // frob:ticket 01M9BP6M9NW2P2QY5MZM43PJET
    /// The top-level comma-separated arguments of the invocation `n`, each as its tokens joined without spaces.
    fn macro_args(&self, n: Node<'_>) -> Vec<String> {
        let Some(tree) = children(n).into_iter().find(|c| c.kind() == "token_tree") else {
            return Vec::new();
        };
        let kids = children(tree);
        let inner = kids.get(1..kids.len().saturating_sub(1)).unwrap_or(&[]);
        inner
            .split(|k| self.t(*k) == ",")
            .map(|group| group.iter().map(|k| self.t(*k)).collect::<String>())
            .filter(|a| !a.is_empty())
            .collect()
    }

    /// Records the calls inside the macro invocation `n`: exactly when it is a std macro with expression
    /// arguments, else by the token-shape scan (status capped at May).
    fn scan_macro(&mut self, n: Node<'_>, caller: usize) {
        if !self.scan_exact_macro(n, caller) {
            self.scan_macro_calls(n, caller);
        }
    }

    /// Parses the arguments of a std macro (`assert_eq!`, `format!`, ...) as ordinary call arguments and
    /// records their calls like any others; false when the macro is not one of those or does not parse.
    ///
    /// The arguments are re-parsed inside a synthetic `fn g(){f(ARGS);}` laid over blanks so every node
    /// keeps its byte offset and line in the real file. Names bound inside the arguments (closure
    /// parameters, `let`, match arms) shadow outer typed variables for the whole invocation.
    fn scan_exact_macro(&mut self, n: Node<'_>, caller: usize) -> bool {
        self.with_exact_macro_args(n, |s: &mut RustFold<'_>, root, name| {
            let saved_env = s.env.borrow().len();
            s.macro_walk(root, caller, name);
            s.env.borrow_mut().truncate(saved_env);
            tracing::trace!(
                path = s.path,
                macro_name = name,
                "std macro arguments scanned as expressions"
            );
        })
        .is_some()
    }

    // frob:ticket 01M53BEYPGE27A1202G8KS9TG8
    /// Term nodes for the call arguments of a std macro, so calls inside it are `apply` nodes the
    /// scope graph sees; empty when the macro is not exact or is `matches!`.
    ///
    /// Sites and bindings the translation records are dropped: [`Self::scan_exact_macro`] owns them.
    fn macro_arg_terms(&mut self, n: Node<'_>) -> Vec<NodeId> {
        let sites = self.sites.len();
        let out = self
            .with_exact_macro_args(n, |s, root, name| {
                if name == "matches" {
                    return Vec::new();
                }
                let saved_env = s.env.borrow().len();
                let mut out = Vec::new();
                for a in children(root).into_iter().filter(Node::is_named) {
                    match s.with_expr(true, |s| s.tr(a, 0)) {
                        Ok(id) => out.push(id),
                        Err(_) => return Vec::new(),
                    }
                }
                s.env.borrow_mut().truncate(saved_env);
                out
            })
            .unwrap_or_default();
        self.sites.truncate(sites);
        out
    }

    /// Re-parses the arguments of std macro `n` as expressions and runs `f` on the argument list
    /// node (the `match` for `matches!`) and the macro name; `None` when it is not such a macro.
    fn with_exact_macro_args<T>(
        &mut self,
        n: Node<'_>,
        f: impl FnOnce(&mut Self, Node<'_>, &str) -> T,
    ) -> Option<T> {
        let name = n
            .child_by_field_name("macro")
            .and_then(|m| self.t(m).rsplit("::").next())
            .filter(|m| EXACT_MACROS.contains(m))?;
        let tt = children(n).into_iter().find(|c| c.kind() == "token_tree")?;
        let (start, tail) = self.synthetic_macro_text(name, tt)?;
        let tree = self.parse_synthetic(start, &tail, tt)?;
        if tree.root_node().has_error() {
            tracing::trace!(
                path = self.path,
                macro_name = name,
                "macro arguments are not plain expressions"
            );
            return None;
        }
        let a = tt.start_byte();
        let root = if name == "matches" {
            find_synthetic(tree.root_node(), "match_expression", a - 5)
        } else {
            find_synthetic(tree.root_node(), "call_expression", a - 1)
                .and_then(|c| c.child_by_field_name("arguments"))
        }?;
        Some(f(self, root, name))
    }

    /// The synthetic Rust text that re-parses the arguments of macro `name` (token tree `tt`) as expressions.
    ///
    /// Returned as the synthetic text from byte `start` on (the part the second parse reads; the head
    /// is the fixed `fn g(){` and the gap between is skipped by included ranges, never lexed), so each
    /// node keeps its byte offset and line: `f(ARGS)` for most macros, `match E { P if G =>0 }` for
    /// `matches!(E, P if G)`, and `vec![x; n]` with its `;` read as a comma.
    // frob:ticket 01M4D6NJZYKMD1J9PSFE4GA6NV
    fn synthetic_macro_text(&self, name: &str, tt: Node<'_>) -> Option<(usize, Vec<u8>)> {
        let (a, b) = (tt.start_byte(), tt.end_byte());
        let bytes = self.cx.text.as_bytes();
        let is_matches = name == "matches";
        if a < if is_matches { 13 } else { 8 } || b > bytes.len() || b < a + 2 {
            return None;
        }
        let start = if is_matches { a - 5 } else { a - 1 };
        // Everything before the arguments is blank in the synthetic text, so only `start..b` is copied.
        let mut synth: Vec<u8> = bytes[start..b]
            .iter()
            .enumerate()
            .map(|(i, &c)| if start + i < a { blank(c) } else { c })
            .collect();
        let at = |i: usize| i - start;
        let top_level = |tok: &str| {
            children(tt)
                .into_iter()
                .find(|c| c.kind() == tok && c.child_count() == 0)
                .map(|c| c.start_byte())
        };
        if is_matches {
            // `matches!(E, P if G)` is `match E { P if G =>0 }`: the closing text lies past the real arguments.
            let comma = top_level(",")?;
            synth[..5].copy_from_slice(b"match");
            synth[at(a)] = b' ';
            synth[at(comma)] = b'{';
            synth[at(b - 1)] = b' ';
        } else {
            synth[0] = b'f';
            synth[at(a)] = b'(';
            synth[at(b - 1)] = b')';
            if name == "vec"
                && let Some(semi) = top_level(";")
            {
                synth[at(semi)] = b',';
            }
        }
        // `%x` and `?x` field values (tracing) are not Rust expressions: blank the sigil.
        for i in a + 1..b - 1 {
            if matches!(synth[at(i)], b'%' | b'?')
                && synth[..at(i)]
                    .iter()
                    .rev()
                    .find(|c| !c.is_ascii_whitespace())
                    .is_some_and(|c| matches!(c, b'=' | b',' | b'('))
            {
                synth[at(i)] = b' ';
            }
        }
        synth.extend_from_slice(if is_matches { b"=>0};}" } else { b";}" });
        Some((start, synth))
    }

    /// Parses the synthetic macro text `tail` (which begins at byte `start` of the file) with the
    /// reused parser, lexing only `fn g(){` and `tail`: included ranges skip the gap, so cost follows
    /// the macro body and not the file prefix. `tt` supplies the row and column of its own start.
    // frob:ticket 01M4D6NJZYKMD1J9PSFE4GA6NV
    fn parse_synthetic(
        &mut self,
        start: usize,
        tail: &[u8],
        tt: Node<'_>,
    ) -> Option<tree_sitter::Tree> {
        const HEAD: &[u8] = b"fn g(){";
        let bytes = self.cx.text.as_bytes();
        let a = tt.start_byte();
        let (row_a, col_a) = (tt.start_position().row, tt.start_position().column);
        let newlines = bytes[start..a]
            .iter()
            .fold(0, |n, &c| n + usize::from(c == b'\n'));
        let (row, column) = if newlines == 0 {
            (row_a, col_a - (a - start))
        } else {
            let line_start = bytes[..start]
                .iter()
                .rposition(|&c| c == b'\n')
                .map_or(0, |p| p + 1);
            (row_a - newlines, start - line_start)
        };
        let end = tt.end_position();
        let extra = tail.len() - (tt.end_byte() - start);
        let point = |row, column| tree_sitter::Point { row, column };
        let ranges = [
            tree_sitter::Range {
                start_byte: 0,
                end_byte: HEAD.len(),
                start_point: point(0, 0),
                end_point: point(0, HEAD.len()),
            },
            tree_sitter::Range {
                start_byte: start,
                end_byte: start + tail.len(),
                start_point: point(row, column),
                end_point: point(end.row, end.column + extra),
            },
        ];
        let lang = self.macro_lang.clone();
        let parser = self
            .macro_parser
            .get_or_insert_with(tree_sitter::Parser::new);
        if parser.set_language(&lang).is_err() || parser.set_included_ranges(&ranges).is_err() {
            return None;
        }
        parser.parse_with_options(
            &mut |offset, _| {
                if offset < HEAD.len() {
                    &HEAD[offset..]
                } else if offset >= start {
                    tail.get(offset - start..).unwrap_or_default()
                } else {
                    &[]
                }
            },
            None,
            None,
        )
    }

    /// Walks the parsed argument tree `x` of a std macro in scope order: records its call sites with
    /// the variables each pattern binds (typed where the source is typed) visible only where Rust scopes them.
    fn macro_walk(&mut self, x: Node<'_>, caller: usize, macro_name: &str) {
        match x.kind() {
            "closure_expression" => {
                let saved = self.env.borrow().len();
                for c in children(x) {
                    if c.kind() == "closure_parameters" {
                        self.bind_closure_params(x, c);
                    } else {
                        self.macro_walk(c, caller, macro_name);
                    }
                }
                self.env.borrow_mut().truncate(saved);
            }
            "match_expression" => {
                let scrutinee = x.child_by_field_name("value");
                if let Some(v) = scrutinee {
                    self.macro_walk(v, caller, macro_name);
                }
                let value = scrutinee.and_then(|v| self.typed_source(v));
                let Some(body) = x.child_by_field_name("body") else {
                    return;
                };
                for arm in children(body) {
                    let saved = self.env.borrow().len();
                    if arm.kind() == "match_arm" {
                        self.bind_arm(arm, value.as_ref());
                    }
                    for c in children(arm) {
                        self.macro_walk(c, caller, macro_name);
                    }
                    self.env.borrow_mut().truncate(saved);
                }
            }
            "for_expression" => {
                let source = x.child_by_field_name("value");
                if let Some(v) = source {
                    self.macro_walk(v, caller, macro_name);
                }
                let saved = self.env.borrow().len();
                if let Some(p) = x.child_by_field_name("pattern") {
                    let item = source
                        .and_then(|v| self.typed_source(v))
                        .map(|r| Receiver::Item(Box::new(r)));
                    let names = self.pattern_shape(p).0;
                    self.bind_typed(p, &names, item.as_ref());
                }
                if let Some(body) = x.child_by_field_name("body") {
                    self.macro_walk(body, caller, macro_name);
                }
                self.env.borrow_mut().truncate(saved);
            }
            "if_expression" | "while_expression" => {
                let saved = self.env.borrow().len();
                for c in children(x) {
                    if Some(c.id()) == x.child_by_field_name("alternative").map(|a| a.id()) {
                        self.env.borrow_mut().truncate(saved);
                    }
                    self.macro_walk(c, caller, macro_name);
                }
                self.env.borrow_mut().truncate(saved);
            }
            "let_condition" | "let_declaration" => {
                for c in children(x) {
                    if x.child_by_field_name("pattern")
                        .is_none_or(|p| p.id() != c.id())
                    {
                        self.macro_walk(c, caller, macro_name);
                    }
                }
                if let Some(p) = x.child_by_field_name("pattern") {
                    let value = x.child_by_field_name("value");
                    let declared = x
                        .child_by_field_name("type")
                        .and_then(|t| self.typed_receiver(t));
                    let ty = declared.or_else(|| value.and_then(|v| self.typed_source(v)));
                    let names = self.pattern_shape(p).0;
                    self.bind_typed(p, &names, ty.as_ref());
                }
            }
            "block" => {
                let saved = self.env.borrow().len();
                for c in children(x) {
                    self.macro_walk(c, caller, macro_name);
                }
                self.env.borrow_mut().truncate(saved);
            }
            _ => {
                self.macro_value_arg(x, caller);
                self.exact_macro_node(x, caller, macro_name);
                if x.kind() != "macro_invocation" {
                    for c in children(x) {
                        self.macro_walk(c, caller, macro_name);
                    }
                }
            }
        }
    }

    /// Records the site of `x` (a node of a parsed std-macro argument) when it is a call or a nested macro.
    fn exact_macro_node(&mut self, x: Node<'_>, caller: usize, macro_name: &str) {
        if x.kind() == "macro_invocation" {
            // Handled whole (the walk of its token tree below is token-shaped, not expression-shaped).
            self.scan_macro(x, caller);
            return;
        }
        if x.kind() != "call_expression" || inside_macro(x) {
            return;
        }
        let Some(f) = x.child_by_field_name("function") else {
            return;
        };
        let t = self.call_target(f);
        if t.construct {
            return;
        }
        let variable =
            !t.method && t.path.is_empty() && self.env.borrow().iter().any(|(n, _)| *n == t.name);
        let item = !t.method && t.path.is_empty() && self.locals.contains(&t.name);
        let bare_local = variable || item;
        self.sites.push(Site {
            kind: SiteKind::Call {
                method: t.method,
                in_macro: true,
            },
            caller,
            name: t.name,
            qualifier: t.qualifier,
            node: None,
            item_local: item && !variable,
            known_local: bare_local,
            receiver: t.receiver,
            opaque: t.opaque,
            macro_exact: Some(macro_name.to_owned()),
            args: Some(Self::arg_count(x)),
            qual_path: t.path,
            bound: t.bound,
            line: line_of(x),
            span: span_of(x),
            text: call_text(self.t(f)),
        });
    }

    /// The type or module before `::name` at `kids[i]` inside a macro, skipping a turbofish (`Vec::<T>::new`).
    fn macro_qualifier(&self, kids: &[Node<'_>], i: usize) -> Option<String> {
        let mut j = i.checked_sub(2)?;
        if self.t(kids[j]) == ">" {
            let mut depth = 0usize;
            loop {
                match self.t(kids[j]) {
                    ">" => depth += 1,
                    "<" => depth -= 1,
                    _ => {}
                }
                if depth == 0 {
                    break;
                }
                j = j.checked_sub(1)?;
            }
            if j < 2 || self.t(kids[j - 1]) != "::" {
                return None;
            }
            j -= 2;
        }
        (kids[j].kind() == "identifier").then(|| self.t(kids[j]).to_owned())
    }

    /// Records `name(` call shapes inside a macro's token trees (status capped at May).
    /// Files a value site when the parenthesised token tree `tt` is just a path naming a function
    /// (`.map(Tool::listing)` inside a non-std macro).
    fn macro_token_path_arg(&mut self, tt: Node<'_>, caller: usize) {
        if !self.t(tt).starts_with('(') {
            return;
        }
        let inner: Vec<Node<'_>> = children(tt)
            .into_iter()
            .filter(|c| !matches!(c.kind(), "(" | ")"))
            .collect();
        let path = !inner.is_empty()
            && inner.iter().enumerate().all(|(i, c)| {
                if i % 2 == 0 {
                    c.kind() == "identifier"
                } else {
                    self.t(*c) == "::"
                }
            })
            && inner.len() % 2 == 1;
        let Some(last) = inner.last().filter(|_| path) else {
            return;
        };
        let name = self.t(*last).to_owned();
        if upper_first(&name) || self.env.borrow().iter().any(|(n, _)| *n == name) {
            return;
        }
        let qualifier = inner
            .len()
            .checked_sub(3)
            .map(|i| self.t(inner[i]).to_owned());
        self.push_value_site(caller, &name, qualifier, None);
    }

    // frob:ticket 01M9BP6M9NW2P2QY5MZM43PJET
    /// The receiver of the method call whose name is `kids[i]` in a token tree: the bound local or `self` written just
    /// before the `.`, else unknown.
    fn macro_receiver(&self, kids: &[Node<'_>], i: usize) -> Receiver {
        let Some(base) = i.checked_sub(2).map(|j| kids[j]) else {
            return Receiver::Expr;
        };
        let chained = i
            .checked_sub(3)
            .is_some_and(|j| matches!(self.t(kids[j]), "." | "::"));
        match base.kind() {
            _ if chained => Receiver::Expr,
            "self" => Receiver::SelfValue,
            "identifier" => self.identifier_receiver(self.t(base)),
            "token_tree" if self.t(base).starts_with('(') => self.macro_call_receiver(kids, i),
            _ => Receiver::Expr,
        }
    }

    // frob:ticket 01M9BP6M9NW2P2QY5MZM43PJET
    /// The receiver `head(args)` written before the method call `kids[i]` in a token tree: the value that call
    /// returns, when its own receiver (if a method) is known.
    fn macro_call_receiver(&self, kids: &[Node<'_>], i: usize) -> Receiver {
        let Some(head) = i
            .checked_sub(3)
            .map(|j| kids[j])
            .filter(|h| h.kind() == "identifier" && !upper_first(self.t(*h)))
        else {
            return Receiver::Expr;
        };
        let recv = match i.checked_sub(4).map(|j| self.t(kids[j])) {
            Some("::") => return Receiver::Expr,
            Some(".") => Some(self.macro_receiver(kids, i - 3)),
            _ => None,
        };
        if matches!(recv, Some(Receiver::Expr)) || (recv.is_none() && self.is_bound(self.t(head))) {
            return Receiver::Expr;
        }
        Receiver::Ret(Box::new(CallRef {
            name: self.t(head).to_owned(),
            path: Vec::new(),
            bound: Vec::new(),
            recv,
            args: self.token_arg_count(kids[i - 2]),
        }))
    }

    /// True when `name` is a local, parameter or closure in scope.
    fn is_bound(&self, name: &str) -> bool {
        self.env.borrow().iter().any(|(n, _)| n == name) || self.locals.iter().any(|l| l == name)
    }

    /// The number of top-level comma-separated arguments of the parenthesised token tree `tree`.
    fn token_arg_count(&self, tree: Node<'_>) -> usize {
        let kids = children(tree);
        let inner = kids.get(1..kids.len().saturating_sub(1)).unwrap_or(&[]);
        if inner.is_empty() {
            return 0;
        }
        inner.iter().filter(|k| self.t(**k) == ",").count() + 1
    }

    // frob:ticket 01M9BQE8A59S0RQPDC2P3KPVNZ
    /// The calls spelled in the token tree `n`, with the locals it binds by `let x = Type::new(..)` typed.
    fn scan_macro_calls(&mut self, n: Node<'_>, caller: usize) {
        let base = self.env.borrow().len();
        let lets = self.macro_lets(n);
        self.env.borrow_mut().extend(
            lets.into_iter()
                .map(|(name, ty)| (name, Some(Receiver::Typed(ty)))),
        );
        self.scan_macro_tokens(n, caller);
        self.env.borrow_mut().truncate(base);
    }

    // frob:ticket 01M9BQE8A59S0RQPDC2P3KPVNZ
    /// The `(name, type)` of every local the token tree `n` binds by `let x = Type::new(..)` or
    /// `let (a, b) = (Type::new(..), Type::default())`, each name once and with one type.
    fn macro_lets(&self, n: Node<'_>) -> Vec<(String, String)> {
        let mut found: Vec<(String, String)> = Vec::new();
        let mut stack = vec![n];
        while let Some(x) = stack.pop() {
            let kids = children(x);
            for (i, k) in kids.iter().enumerate() {
                if self.t(*k) == "let" {
                    found.extend(self.token_let(&kids[i + 1..]));
                }
                if k.kind() == "token_tree" {
                    stack.push(*k);
                }
            }
        }
        let clash = |name: &String| found.iter().filter(|(n, _)| n == name).count() > 1;
        let mut typed: Vec<(String, String)> =
            found.iter().filter(|(n, _)| !clash(n)).cloned().collect();
        typed.dedup();
        typed
    }

    // frob:ticket 01M9BQE8A59S0RQPDC2P3KPVNZ
    /// What the tokens after a `let` bind and to which types: `[mut] name = ctor` or `(a, b) = (ctor, ctor)`.
    fn token_let(&self, toks: &[Node<'_>]) -> Vec<(String, String)> {
        let at = usize::from(toks.first().is_some_and(|t| self.t(*t) == "mut"));
        let (Some(pat), Some(eq)) = (toks.get(at), toks.get(at + 1)) else {
            return Vec::new();
        };
        if self.t(*eq) != "=" {
            return Vec::new();
        }
        let init = &toks[at + 2..];
        if pat.kind() == "identifier" {
            return self
                .token_ctor(init)
                .map(|ty| (self.t(*pat).to_owned(), ty))
                .into_iter()
                .collect();
        }
        let (Some(names), Some(first)) = (self.tuple_binders(*pat), init.first()) else {
            return Vec::new();
        };
        let elems = self.tuple_elements(*first);
        if elems.len() != names.len() {
            return Vec::new();
        }
        names
            .into_iter()
            .zip(elems)
            .filter_map(|(name, e)| Some((name, self.token_ctor(&e)?)))
            .collect()
    }

    /// The names a parenthesised token-tree pattern binds, `None` when it is not a plain tuple of names.
    fn tuple_binders(&self, pat: Node<'_>) -> Option<Vec<String>> {
        if pat.kind() != "token_tree" || !self.t(pat).starts_with('(') {
            return None;
        }
        let kids = children(pat);
        let inner = kids.get(1..kids.len().checked_sub(1)?)?;
        let mut names = Vec::new();
        for k in inner {
            match (k.kind(), self.t(*k)) {
                (_, "," | "mut") => {}
                ("identifier", name) => names.push(name.to_owned()),
                _ => return None,
            }
        }
        Some(names)
    }

    /// The comma-separated element token runs of the parenthesised token tree `tree`.
    fn tuple_elements<'t>(&self, tree: Node<'t>) -> Vec<Vec<Node<'t>>> {
        if tree.kind() != "token_tree" || !self.t(tree).starts_with('(') {
            return Vec::new();
        }
        let kids = children(tree);
        let inner = kids.get(1..kids.len().saturating_sub(1)).unwrap_or(&[]);
        inner
            .split(|k| self.t(*k) == ",")
            .map(<[Node<'t>]>::to_vec)
            .collect()
    }

    /// The type a constructor call `Type::new(..)`, `Type::default(..)` or `Type::with_capacity(..)` makes.
    fn token_ctor(&self, toks: &[Node<'_>]) -> Option<String> {
        let [ty, sep, ctor, args, ..] = toks else {
            return None;
        };
        let ty_name = self.t(*ty);
        (ty.kind() == "identifier"
            && upper_first(ty_name)
            && ty_name != "Self"
            && self.t(*sep) == "::"
            && matches!(self.t(*ctor), "new" | "default" | "with_capacity")
            && args.kind() == "token_tree"
            && self.t(*args).starts_with('('))
        .then(|| ty_name.to_owned())
    }

    fn scan_macro_tokens(&mut self, n: Node<'_>, caller: usize) {
        let mut stack = vec![n];
        while let Some(x) = stack.pop() {
            let kids = children(x);
            for (i, k) in kids.iter().enumerate() {
                if matches!(k.kind(), "identifier" | "metavariable")
                    && let Some(next) = kids.get(i + 1)
                    && next.kind() == "token_tree"
                    && self.t(*next).starts_with('(')
                {
                    let prev = i.checked_sub(1).map(|j| self.t(kids[j]));
                    let method = prev == Some(".");
                    let qualifier = if prev == Some("::") {
                        self.macro_qualifier(&kids, i)
                    } else {
                        None
                    };
                    let name = self.t(*k).to_owned();
                    if !upper_first(&name) {
                        self.sites.push(Site {
                            kind: SiteKind::Call {
                                method,
                                in_macro: true,
                            },
                            caller,
                            text: call_text(&match (&qualifier, method) {
                                (Some(q), _) => format!("{q}::{name}"),
                                (None, true) => format!(".{name}"),
                                (None, false) => name.clone(),
                            }),
                            line: line_of(*k),
                            span: span_of(*k),
                            name,
                            qualifier,
                            node: None,
                            item_local: false,
                            known_local: false,
                            receiver: method.then(|| self.macro_receiver(&kids, i)),
                            opaque: false,
                            macro_exact: None,
                            args: None,
                            qual_path: Vec::new(),
                            bound: Vec::new(),
                        });
                    }
                }
                if k.kind() == "token_tree" {
                    self.macro_token_path_arg(*k, caller);
                    stack.push(*k);
                }
            }
        }
    }

    // ---- patterns and binders ----

    fn is_binder_leaf(&self, l: Node<'_>) -> bool {
        match l.kind() {
            "shorthand_field_identifier" => true,
            "identifier" => {
                let name = self.t(l);
                !upper_first(name)
                    && !l
                        .parent()
                        .is_some_and(|p| matches!(p.kind(), "scoped_identifier"))
            }
            _ => false,
        }
    }

    /// The variables a pattern binds (deduplicated, in order) and its shape text, without declaring them.
    fn pattern_shape(&self, p: Node<'_>) -> (Vec<String>, String) {
        let mut names: Vec<String> = Vec::new();
        let mut shape: Vec<String> = Vec::new();
        for l in leaves(p) {
            if self.is_binder_leaf(l) {
                let name = self.t(l).to_owned();
                if !names.contains(&name) {
                    names.push(name);
                }
                shape.push("_".to_owned());
            } else {
                shape.push(self.t(l).to_owned());
            }
        }
        (names, shape.join(" "))
    }

    /// Declares `names` as untyped variables in scope.
    fn declare(&self, names: &[String]) {
        let mut env = self.env.borrow_mut();
        env.extend(names.iter().map(|n| (n.clone(), None)));
    }

    /// Declares the binders of `p` and types them as the parts of `value` (when it is known).
    fn bind_typed(&self, p: Node<'_>, names: &[String], value: Option<&Receiver>) {
        let at = self.env.borrow().len();
        self.declare(names);
        if let Some(v) = value {
            self.type_pattern(at, p, v);
        }
    }

    fn bind_node(
        &mut self,
        kind: &str,
        n: Node<'_>,
        binders: &[String],
        scope: NodeId,
        rhs: NodeId,
    ) -> R<NodeId> {
        let names: Vec<&str> = binders.iter().map(String::as_str).collect();
        let spec = NodeSpec::new(Operator::bind(kind, ""), self.cx.node_loc(n)).binders(&names);
        self.cx.add(spec, &[scope, rhs])
    }

    // ---- blocks and statements ----

    fn block(&mut self, n: Node<'_>, depth: usize) -> R<NodeId> {
        let kids: Vec<Node<'_>> = children(n)
            .into_iter()
            .filter(|c| !matches!(c.kind(), "{" | "}"))
            .collect();
        let saved = self.locals.len();
        let saved_env = self.env.borrow().len();
        let nodes = self.with_expr(true, |s| s.seq(&kids, depth + 1))?;
        self.locals.truncate(saved);
        self.env.borrow_mut().truncate(saved_env);
        self.cx.op(Operator::group(GroupOrder::Sequence), n, &nodes)
    }

    fn seq(&mut self, kids: &[Node<'_>], depth: usize) -> R<Vec<NodeId>> {
        let mut out = Vec::new();
        for (i, k) in kids.iter().enumerate() {
            match k.kind() {
                "let_declaration" if !k.has_error() => {
                    if depth > MAX_DEPTH {
                        out.push(self.collapse(&kids[i..])?);
                    } else {
                        out.push(self.let_stmt(*k, &kids[i + 1..], depth)?);
                    }
                    return Ok(out);
                }
                "function_item"
                    if !k.has_error()
                        && let Some(name) = k.child_by_field_name("name") =>
                {
                    if depth > MAX_DEPTH {
                        out.push(self.collapse(&kids[i..])?);
                    } else {
                        let name = self.t(name).to_owned();
                        out.push(self.item_stmt(*k, &name, &kids[i + 1..], depth)?);
                    }
                    return Ok(out);
                }
                _ => out.push(self.tr(*k, depth)?),
            }
        }
        Ok(out)
    }

    fn rest_group(&mut self, at: Node<'_>, rest: &[Node<'_>], depth: usize) -> R<NodeId> {
        let nodes = self.seq(rest, depth + 1)?;
        let (s, e) = rest
            .first()
            .zip(rest.last())
            .map_or((at.end_byte(), at.end_byte()), |(a, b)| {
                (a.start_byte(), b.end_byte())
            });
        let spec = NodeSpec::new(Operator::group(GroupOrder::Sequence), self.cx.loc(s, e));
        self.cx.add(spec, &nodes)
    }

    fn let_stmt(&mut self, k: Node<'_>, rest: &[Node<'_>], depth: usize) -> R<NodeId> {
        let pat = k.child_by_field_name("pattern");
        let (binders, shape) = pat.map_or((Vec::new(), String::new()), |p| self.pattern_shape(p));
        let mut rhs = vec![self.cx.lit("pattern", &shape, k)?];
        for field in ["type", "value", "alternative"] {
            if let Some(c) = k.child_by_field_name(field) {
                rhs.push(self.tr(c, depth + 1)?);
            }
        }
        // The value is typed against the variables in scope before the new ones shadow them.
        let declared = k
            .child_by_field_name("type")
            .and_then(|t| self.typed_receiver(t));
        let ty = self.collected_let(k).or(declared).or_else(|| {
            k.child_by_field_name("value")
                .and_then(|v| self.value_receiver(v))
        });
        match pat {
            Some(p) => self.bind_typed(p, &binders, ty.as_ref()),
            None => self.declare(&binders),
        }
        let rhs = self.cx.op(Operator::group(GroupOrder::Sequence), k, &rhs)?;
        let scope = self.rest_group(k, rest, depth)?;
        self.bind_node("let", k, &binders, scope, rhs)
    }

    /// For `let v: Vec<_> = it.collect();`, the collection filled from the items of `it`.
    fn collected_let(&self, k: Node<'_>) -> Option<Receiver> {
        let ty = k.child_by_field_name("type")?;
        let call = k.child_by_field_name("value")?;
        let f = call.child_by_field_name("function")?;
        if call.kind() != "call_expression"
            || f.kind() != "field_expression"
            || self.t(f.child_by_field_name("field")?) != "collect"
        {
            return None;
        }
        let source = self.typed_source(f.child_by_field_name("value")?)?;
        self.collected(ty, &source)
    }

    fn nested_fn_anon(&mut self, k: Node<'_>, depth: usize) -> R<NodeId> {
        let name = k.child_by_field_name("name");
        let ord_guard = self.callers.len();
        let mut kids = Vec::new();
        let saved_locals = self.locals.len();
        let saved_env = std::mem::take(&mut *self.env.borrow_mut());
        for c in children(k) {
            if Some(c.id()) == name.map(|n| n.id()) {
                continue;
            }
            let is_body = k
                .child_by_field_name("body")
                .is_some_and(|b| b.id() == c.id());
            let node = if is_body {
                self.with_expr(true, |s| s.tr(c, depth + 1))?
            } else {
                self.with_expr(false, |s| s.tr(c, depth + 1))?
            };
            kids.push(node);
        }
        self.locals.truncate(saved_locals);
        *self.env.borrow_mut() = saved_env;
        debug_assert_eq!(ord_guard, self.callers.len());
        self.cx.op(Operator::anon("fn"), k, &kids)
    }

    fn nested_fn(&mut self, k: Node<'_>, depth: usize) -> R<NodeId> {
        self.nested_fn_anon(k, depth)
    }

    fn item_stmt(&mut self, k: Node<'_>, name: &str, rest: &[Node<'_>], depth: usize) -> R<NodeId> {
        let rhs = self.nested_fn_anon(k, depth + 1)?;
        self.locals.push(name.to_owned());
        let scope = self.rest_group(k, rest, depth)?;
        self.bind_node("item", k, &[name.to_owned()], scope, rhs)
    }

    fn closure(&mut self, n: Node<'_>, depth: usize) -> R<NodeId> {
        let mut binders: Vec<String> = Vec::new();
        let mut kids = Vec::new();
        let saved_env = self.env.borrow().len();
        for c in children(n) {
            if c.kind() == "closure_parameters" {
                for (names, shape, p) in self.bind_closure_params(n, c) {
                    for nm in names {
                        if !binders.contains(&nm) {
                            binders.push(nm);
                        }
                    }
                    kids.push(self.cx.lit("pattern", &shape, p)?);
                    if p.kind() == "parameter"
                        && let Some(t) = p.child_by_field_name("type")
                    {
                        kids.push(self.tr(t, depth + 1)?);
                    }
                }
            } else {
                kids.push(self.tr(c, depth + 1)?);
            }
        }
        self.env.borrow_mut().truncate(saved_env);
        let names: Vec<&str> = binders.iter().map(String::as_str).collect();
        let spec = NodeSpec::new(Operator::anon("closure"), self.cx.node_loc(n)).binders(&names);
        self.cx.add(spec, &kids)
    }

    /// Declares the parameters `ps` of closure `n`, typed by their annotation or by the item the
    /// closure receives; returns each parameter's binders, pattern shape and node.
    fn bind_closure_params<'t>(
        &self,
        n: Node<'t>,
        ps: Node<'t>,
    ) -> Vec<(Vec<String>, String, Node<'t>)> {
        let params = children(ps)
            .into_iter()
            .filter(|x| x.is_named() && !is_comment(*x));
        let mut out = Vec::new();
        for (j, p) in params.enumerate() {
            let pat = if p.kind() == "parameter" {
                p.child_by_field_name("pattern").unwrap_or(p)
            } else {
                p
            };
            let (names, shape) = self.pattern_shape(pat);
            let annotated = p
                .child_by_field_name("type")
                .filter(|_| p.kind() == "parameter")
                .and_then(|t| self.typed_receiver(t));
            let ty = annotated.or_else(|| self.closure_item(n, j));
            self.bind_typed(pat, &names, ty.as_ref());
            out.push((names, shape, p));
        }
        out
    }

    /// Declares the binders of the match arm `arm` (typed from `value` when the arm has a single pattern); returns the binders and pattern shapes.
    fn bind_arm(&self, arm: Node<'_>, value: Option<&Receiver>) -> (Vec<String>, Vec<String>) {
        let mp = arm.child_by_field_name("pattern");
        let cond = mp.and_then(|m| m.child_by_field_name("condition"));
        let mut binders = Vec::new();
        let mut shapes = Vec::new();
        let Some(m) = mp else {
            return (binders, shapes);
        };
        let pats: Vec<Node<'_>> = children(m)
            .into_iter()
            .filter(|c| c.is_named() && cond.is_none_or(|x| x.id() != c.id()))
            .collect();
        for c in &pats {
            let (names, shape) = self.pattern_shape(*c);
            for nm in names {
                if !binders.contains(&nm) {
                    binders.push(nm);
                }
            }
            shapes.push(shape);
        }
        // One pattern types its binders; alternatives (`a | b`) leave them untyped.
        match pats.as_slice() {
            [only] => self.bind_typed(*only, &binders, value),
            _ => self.declare(&binders),
        }
        (binders, shapes)
    }

    fn match_expr(&mut self, n: Node<'_>, depth: usize) -> R<NodeId> {
        let mut kids = Vec::new();
        let scrutinee = n.child_by_field_name("value");
        if let Some(v) = scrutinee {
            kids.push(self.tr(v, depth + 1)?);
        }
        let value = scrutinee.and_then(|v| self.typed_source(v));
        if let Some(body) = n.child_by_field_name("body") {
            let mut arms = Vec::new();
            for c in children(body) {
                match c.kind() {
                    "match_arm" => arms.push(self.match_arm(c, value.as_ref(), depth + 2)?),
                    "{" | "}" => {}
                    _ => arms.push(self.tr(c, depth + 2)?),
                }
            }
            kids.push(
                self.cx
                    .op(Operator::group(GroupOrder::Sequence), body, &arms)?,
            );
        }
        self.cx.op(Operator::group(GroupOrder::Sequence), n, &kids)
    }

    fn match_arm(&mut self, arm: Node<'_>, value: Option<&Receiver>, depth: usize) -> R<NodeId> {
        let mp = arm.child_by_field_name("pattern");
        let cond = mp.and_then(|m| m.child_by_field_name("condition"));
        let saved_env = self.env.borrow().len();
        let (binders, shapes) = self.bind_arm(arm, value);
        let shape = self
            .cx
            .lit("pattern", &shapes.join(" | "), mp.unwrap_or(arm))?;
        let mut scope_kids = Vec::new();
        if let Some(c) = cond {
            scope_kids.push(self.tr(c, depth + 1)?);
        }
        if let Some(v) = arm.child_by_field_name("value") {
            scope_kids.push(self.tr(v, depth + 1)?);
        }
        self.env.borrow_mut().truncate(saved_env);
        let scope = self
            .cx
            .op(Operator::group(GroupOrder::Sequence), arm, &scope_kids)?;
        self.bind_node("pattern", arm, &binders, scope, shape)
    }

    fn for_expr(&mut self, n: Node<'_>, depth: usize) -> R<NodeId> {
        let (Some(p), Some(body)) = (
            n.child_by_field_name("pattern"),
            n.child_by_field_name("body"),
        ) else {
            return self.generic(n, depth);
        };
        let (binders, shape) = self.pattern_shape(p);
        let mut rhs = vec![self.cx.lit("pattern", &shape, p)?];
        let source = n.child_by_field_name("value");
        if let Some(v) = source {
            rhs.push(self.tr(v, depth + 1)?);
        }
        let item = source
            .and_then(|v| self.typed_source(v))
            .map(|r| Receiver::Item(Box::new(r)));
        let saved_env = self.env.borrow().len();
        self.bind_typed(p, &binders, item.as_ref());
        let rhs = self.cx.op(Operator::group(GroupOrder::Sequence), n, &rhs)?;
        let scope = self.tr(body, depth + 1)?;
        self.env.borrow_mut().truncate(saved_env);
        self.bind_node("for", n, &binders, scope, rhs)
    }

    /// Binders of every `let` condition in `cond` (not looking into blocks or closures).
    fn cond_binders(&self, cond: Node<'_>) -> Vec<String> {
        let mut out: Vec<String> = Vec::new();
        let mut stack = vec![cond];
        while let Some(x) = stack.pop() {
            match x.kind() {
                "let_condition" => {
                    if let Some(p) = x.child_by_field_name("pattern") {
                        for nm in self.pattern_shape(p).0 {
                            if !out.contains(&nm) {
                                out.push(nm);
                            }
                        }
                    }
                }
                "block" | "closure_expression" => {}
                _ => stack.extend(children(x)),
            }
        }
        out
    }

    fn cond_expr(&mut self, n: Node<'_>, depth: usize) -> R<NodeId> {
        let Some(cond) = n.child_by_field_name("condition") else {
            return self.generic(n, depth);
        };
        let saved_env = self.env.borrow().len();
        let binders = self.cond_binders(cond);
        let body = n
            .child_by_field_name("consequence")
            .or_else(|| n.child_by_field_name("body"));
        let Some(body) = body.filter(|_| !binders.is_empty()) else {
            let out = self.generic(n, depth);
            self.env.borrow_mut().truncate(saved_env);
            return out;
        };
        let rhs = self.tr(cond, depth + 1)?;
        let scope = self.tr(body, depth + 1)?;
        // The `let` binders live in the consequence only.
        self.env.borrow_mut().truncate(saved_env);
        let kind = if n.kind() == "if_expression" {
            "if-let"
        } else {
            "while-let"
        };
        let bound = self.bind_node(kind, n, &binders, scope, rhs)?;
        match n.child_by_field_name("alternative") {
            Some(alt) => {
                let alt = self.tr(alt, depth + 1)?;
                self.cx
                    .op(Operator::group(GroupOrder::Sequence), n, &[bound, alt])
            }
            None => Ok(bound),
        }
    }

    fn let_condition(&mut self, n: Node<'_>, depth: usize) -> R<NodeId> {
        let mut kids = Vec::new();
        let pat = n.child_by_field_name("pattern");
        let names = pat.map(|p| {
            let (names, shape) = self.pattern_shape(p);
            (p, names, shape)
        });
        if let Some((p, _, shape)) = &names {
            kids.push(self.cx.lit("pattern", shape, *p)?);
        }
        let source = n.child_by_field_name("value");
        if let Some(v) = source {
            kids.push(self.tr(v, depth + 1)?);
        }
        if let Some((p, names, _)) = &names {
            let value = source.and_then(|v| self.typed_source(v));
            self.bind_typed(*p, names, value.as_ref());
        }
        self.cx.op(Operator::group(GroupOrder::Sequence), n, &kids)
    }

    // ---- items ----

    fn visibility(&self, node: Node<'_>, scope: &Scope) -> Visibility {
        let modifier = children(node)
            .into_iter()
            .find(|k| k.kind() == "visibility_modifier");
        match modifier {
            Some(m) => {
                let t = collapse_ws(self.t(m));
                if t == "pub" {
                    Visibility::Public
                } else if t.replace(' ', "") == "pub(self)" {
                    Visibility::Private
                } else {
                    Visibility::Crate
                }
            }
            None => scope.inherit.unwrap_or(if scope.trait_impl {
                Visibility::Public
            } else {
                Visibility::Private
            }),
        }
    }

    fn doc_text(&self, docs: &[Node<'_>]) -> String {
        let mut lines: Vec<String> = Vec::new();
        for d in docs {
            let t = self.t(*d);
            if t.starts_with("/**") {
                let inner = t.trim_start_matches("/**").trim_end_matches("*/");
                lines.push(collapse_ws(inner));
            } else if let Some(r) = t.trim_end().strip_prefix("///") {
                lines.push(r.trim().to_owned());
            } else if let Some(r) = t.trim_end().strip_prefix("//!") {
                lines.push(r.trim().to_owned());
            }
        }
        lines.join("\n")
    }

    // frob:ticket 01M97NZ8B1ZDR4F02PBCAAYP81
    /// The unit that calls a function an attribute names: the unit being built, else the enclosing one;
    /// `None` while an attribute is rebuilt only for the signature group.
    fn attr_caller(&self) -> Option<usize> {
        if self.quiet_attrs {
            return None;
        }
        self.callers
            .last()
            .copied()
            .or(self.attr_owner)
            .or_else(|| self.unit_stack.last().copied())
    }

    // frob:ticket 01M9BP6M9NW2P2QY5MZM43PJET
    /// Files the method calls on a field of the item `owner` that its `#[error(.., .field.method())]` attribute
    /// writes: the derive calls them, and the field's declared type says which method.
    fn attr_field_calls(&mut self, attr: Node<'_>, owner: &str) {
        let Some(caller) = self.attr_caller() else {
            return;
        };
        if !self.t(attr).contains("error(") {
            return;
        }
        for (field, method) in self.field_method_heads(&leaves(attr)) {
            let receiver = Receiver::Field(
                Box::new(Receiver::Typed(owner.to_owned())),
                self.t(field).to_owned(),
            );
            self.push_attr_method(caller, method, receiver);
        }
    }

    /// Each `.field.method(` written in `ls`, as the field and method leaves.
    fn field_method_heads<'t>(&self, ls: &[Node<'t>]) -> Vec<(Node<'t>, Node<'t>)> {
        ls.windows(5)
            .filter(|w| {
                self.t(w[0]) == "."
                    && w[1].kind() == "identifier"
                    && self.t(w[2]) == "."
                    && w[3].kind() == "identifier"
                    && self.t(w[4]) == "("
            })
            .map(|w| (w[1], w[3]))
            .collect()
    }

    /// Files the method call `method` made from `caller` on `receiver`.
    fn push_attr_method(&mut self, caller: usize, method: Node<'_>, receiver: Receiver) {
        let name = self.t(method).to_owned();
        self.sites.push(Site {
            kind: SiteKind::Call {
                method: true,
                in_macro: false,
            },
            caller,
            text: call_text(&format!(".{name}")),
            line: line_of(method),
            span: span_of(method),
            name,
            qualifier: None,
            node: None,
            item_local: false,
            known_local: false,
            receiver: Some(receiver),
            opaque: false,
            macro_exact: None,
            args: None,
            qual_path: Vec::new(),
            bound: Vec::new(),
        });
    }

    // frob:ticket 01M97NZ8B1ZDR4F02PBCAAYP81
    /// Files a value reference for a function name written in an attribute (`serialize_with = "f"`,
    /// `value_parser = f`, `#[error(.., f(x))]`), since derive macros call those functions.
    fn attr_value_site(&mut self, leaf: Node<'_>, node: NodeId) {
        let raw = self.t(leaf);
        let name = if leaf.kind() == "string_content" {
            raw.trim()
        } else if leaf.kind() == "identifier" {
            raw
        } else {
            return;
        };
        let (qualifier, last) = match name.rsplit_once("::") {
            Some((q, l)) => (q.rsplit("::").next().map(str::to_owned), l),
            None => (None, name),
        };
        let ident = !last.is_empty()
            && last.chars().all(|c| c.is_ascii_alphanumeric() || c == '_')
            && !last.starts_with(|c: char| c.is_ascii_digit() || c.is_ascii_uppercase());
        if !ident {
            return;
        }
        let Some(caller) = self.attr_caller() else {
            return;
        };
        let saved = self.callers.len();
        self.callers.push(caller);
        self.value_site(last, qualifier, node);
        self.callers.truncate(saved);
        tracing::trace!(name = last, "attribute names a function");
    }

    // frob:ticket 01M61DFC5ZCSJTKMNBP88AKFVS
    /// Files value references to `serialize` and `deserialize` of the module a serde
    /// `with = "module"` attribute names, since the derive calls both.
    fn attr_with_module_sites(&mut self, leaf: Node<'_>, node: NodeId) {
        let module = self.t(leaf).trim().to_owned();
        let Some(last) = module.rsplit("::").next().filter(|m| !m.is_empty()) else {
            return;
        };
        let Some(caller) = self.attr_caller() else {
            return;
        };
        let saved = self.callers.len();
        self.callers.push(caller);
        for f in ["serialize", "deserialize"] {
            self.value_site(f, Some(last.to_owned()), node);
        }
        self.callers.truncate(saved);
        tracing::trace!(module = last, "serde with-module names serialize functions");
    }

    fn attr_node(&mut self, item: Node<'_>) -> R<NodeId> {
        let attr = children(item)
            .into_iter()
            .find(|c| c.kind() == "attribute")
            .unwrap_or(item);
        let kids = children(attr);
        let (name, rest): (String, &[Node<'_>]) = match kids.split_first() {
            Some((first, rest)) if first.is_named() => {
                (split_path(self.t(*first)).join("::"), rest)
            }
            _ => (collapse_ws(self.t(attr)), &[]),
        };
        let mut payload = Vec::new();
        for r in rest {
            let ls = leaves(*r);
            for (i, l) in ls.iter().enumerate() {
                let id = self.cx.lit(l.kind(), self.t(*l), *l)?;
                let is_key = ls.get(i + 1).is_some_and(|n| n.kind() == "=");
                if !is_key {
                    let before: Vec<&str> = ls[..i]
                        .iter()
                        .rev()
                        .map(|p| self.t(*p))
                        .filter(|t| *t != "\"")
                        .take(2)
                        .collect();
                    let with_mod = l.kind() == "string_content" && before == ["=", "with"];
                    if with_mod {
                        self.attr_with_module_sites(*l, id);
                    } else {
                        self.attr_value_site(*l, id);
                    }
                }
                payload.push(id);
            }
        }
        self.cx.op(Operator::attr(&name), item, &payload)
    }

    fn doc_node(&mut self, docs: &[Node<'_>]) -> R<Option<NodeId>> {
        let Some(first) = docs.first() else {
            return Ok(None);
        };
        let text = self.doc_text(docs);
        let payload = self.cx.lit("str", &text, *first)?;
        Ok(Some(self.cx.op(
            Operator::attr("doc"),
            *first,
            &[payload],
        )?))
    }

    // frob:ticket 01M97NZ8B1ZDR4F02PBCAAYP81
    /// Builds a unit with its doc, attribute, comment, sig and body children.
    #[allow(
        clippy::too_many_arguments,
        reason = "one unit constructor, inputs distinct"
    )]
    fn make_unit(
        &mut self,
        ord: usize,
        node: Node<'_>,
        kind: &str,
        role: &str,
        name: &str,
        qualifier: Option<&str>,
        extra: (Option<Visibility>, Option<&str>, &[String]),
        lead: &Lead<'_>,
        sig: Vec<NodeId>,
        body: Vec<NodeId>,
    ) -> R<NodeId> {
        let (vis, implements, binders) = extra;
        let mut kids = Vec::new();
        if let Some(d) = self.doc_node(&lead.docs)? {
            kids.push(d);
        }
        self.attr_owner = Some(ord);
        for a in &lead.attrs {
            kids.push(self.attr_node(*a)?);
            self.attr_field_calls(*a, name);
        }
        self.attr_owner = None;
        for c in &lead.comments {
            kids.push(self.comment(*c)?);
        }
        let mut sig_kids = Vec::new();
        self.quiet_attrs = true;
        for a in &lead.attrs {
            sig_kids.push(self.attr_node(*a)?);
        }
        self.quiet_attrs = false;
        sig_kids.extend(sig);
        let sig_group = NodeSpec::new(
            Operator::group(GroupOrder::Sequence),
            self.cx.node_loc(node),
        )
        .attr(reserved::FACET, "sig");
        kids.push(self.cx.add(sig_group, &sig_kids)?);
        kids.extend(body);
        let names: Vec<&str> = binders.iter().map(String::as_str).collect();
        let mut spec = NodeSpec::new(Operator::unit(kind, role), self.cx.node_loc(node))
            .named(name)
            .binders(&names);
        if let Some(q) = qualifier {
            spec = spec.attr(reserved::QUALIFIER, q);
        }
        if let Some(v) = vis {
            spec = spec.attr(ATTR_VISIBILITY, vis_text(v));
        }
        if let Some(i) = implements {
            spec = spec.attr(ATTR_IMPLEMENTS, i);
        }
        if lead.attrs.iter().any(|a| is_test_attr(self.t(*a))) {
            spec = spec.attr(ATTR_TEST, true);
        }
        if let Some((self_kind, arity, ret)) = self.fn_sig.take() {
            spec = spec
                .attr(ATTR_SELF_KIND, self_kind.as_attr())
                .attr(ATTR_ARITY, arity.to_string().as_str());
            if let Some(r) = ret {
                spec = spec.attr(ATTR_RET, r.head.as_str());
                if let Some(a) = r.arg {
                    spec = spec.attr(ATTR_RET_ARG, a.as_str());
                }
                if let Some(a) = r.arg2 {
                    spec = spec.attr(ATTR_RET_ARG2, a.as_str());
                }
                if let Some(t) = r.tuple {
                    let joined: Vec<&str> = t.iter().map(|e| e.as_deref().unwrap_or("_")).collect();
                    spec = spec.attr(ATTR_RET_TUPLE, joined.join(",").as_str());
                }
            }
        }
        let id = self.cx.add(spec, &kids)?;
        self.ord_nodes[ord] = Some(id);
        tracing::trace!(path = self.path, kind, name, "rust unit");
        Ok(id)
    }

    /// Token-mode translation of every child of `node` except those in `skip`.
    fn sig_tokens(&mut self, node: Node<'_>, skip: &[Option<Node<'_>>]) -> R<Vec<NodeId>> {
        let skip: HashSet<usize> = skip.iter().flatten().map(Node::id).collect();
        let mut out = Vec::new();
        for c in children(node) {
            if skip.contains(&c.id()) {
                continue;
            }
            out.push(self.with_expr(false, |s| s.tr(c, 1))?);
        }
        Ok(out)
    }

    fn container(&mut self, c: Node<'_>, scope: &Scope, inner_docs: bool) -> R<Vec<NodeId>> {
        let mut out = Vec::new();
        let mut lead = Lead::default();
        let mut inner: Vec<Node<'_>> = Vec::new();
        for k in children(c) {
            if matches!(k.kind(), "{" | "}" | ",") {
                continue;
            }
            match k.kind() {
                "line_comment" | "block_comment" => {
                    let t = self.t(k).trim_end();
                    let outer = (t.starts_with("///") && !t.starts_with("////"))
                        || (t.starts_with("/**") && !t.starts_with("/***") && t != "/**/");
                    let inner_doc = t.starts_with("//!") || t.starts_with("/*!");
                    if inner_doc && inner_docs {
                        inner.push(k);
                    } else if outer {
                        lead.docs.push(k);
                    } else {
                        // frob:ticket 01M4FH86F1XAWKC7KQZSH5B4JE
                        // A plain comment (a `// frob:doc` line included) is whitespace to rustc: the
                        // `///` block above it still documents the item below.
                        lead.comments.push(k);
                    }
                }
                "attribute_item" => lead.attrs.push(k),
                "inner_attribute_item" => out.push(self.with_expr(false, |s| s.attr_node(k))?),
                _ => {
                    let taken = std::mem::take(&mut lead);
                    if let Some(id) = self.item(k, scope, &taken)? {
                        out.push(id);
                    } else {
                        for a in &taken.attrs {
                            out.push(self.with_expr(false, |s| s.tr(*a, 1))?);
                        }
                        for d in taken.docs.iter().chain(&taken.comments) {
                            out.push(self.comment(*d)?);
                        }
                        out.push(self.tr(k, 1)?);
                    }
                }
            }
        }
        for d in lead.docs.iter().chain(&lead.comments) {
            out.push(self.comment(*d)?);
        }
        for a in &lead.attrs {
            out.push(self.with_expr(false, |s| s.tr(*a, 1))?);
        }
        if let Some(d) = self.doc_node(&inner)? {
            out.insert(0, d);
        }
        Ok(out)
    }

    fn name_of<'n>(&self, node: Node<'n>) -> Option<(Node<'n>, String)> {
        node.child_by_field_name("name")
            .map(|n| (n, self.t(n).to_owned()))
    }

    fn item(&mut self, node: Node<'_>, scope: &Scope, lead: &Lead<'_>) -> R<Option<NodeId>> {
        match node.kind() {
            "function_item" | "function_signature_item" => self.function(node, scope, lead),
            "struct_item" | "union_item" => self.simple(node, "struct", scope, lead),
            "enum_item" => self.enum_item(node, scope, lead),
            "trait_item" => self.trait_item(node, scope, lead),
            "impl_item" => self.impl_item(node, scope, lead),
            "mod_item" => self.mod_item(node, scope, lead),
            "const_item" => self.value_item(node, "const", scope, lead),
            "static_item" => self.value_item(node, "static", scope, lead),
            "type_item" => self.simple(node, "type", scope, lead),
            "macro_definition" => self.macro_def(node, lead),
            "enum_variant" => self.variant(node, scope, lead),
            "use_declaration" => {
                let id = self.use_node(node)?;
                Ok(Some(id))
            }
            _ => Ok(None),
        }
    }

    fn simple(
        &mut self,
        node: Node<'_>,
        kind: &str,
        scope: &Scope,
        lead: &Lead<'_>,
    ) -> R<Option<NodeId>> {
        let Some((name_node, name)) = self.name_of(node) else {
            return Ok(None);
        };
        let vis = self.visibility(node, scope);
        let body = node.child_by_field_name("body");
        if node.kind() == "struct_item" {
            self.struct_fields(node, &name);
            self.record_derives(&name, lead);
        }
        if kind == "type"
            && matches!(name.as_str(), "Result" | "Option")
            && !self.alias_keeps_first(node)
        {
            self.opaque_aliases.push(name.clone());
        }
        let ord = self.alloc();
        self.unit_stack.push(ord);
        let sig = self.sig_tokens(node, &[Some(name_node), body])?;
        let body_nodes = match body {
            Some(b) => vec![self.with_expr(false, |s| s.tr(b, 1))?],
            None => Vec::new(),
        };
        self.unit_stack.pop();
        let role = "impl";
        let id = self.make_unit(
            ord,
            node,
            kind,
            role,
            &name,
            None,
            (Some(vis), scope.implements.as_deref(), &[]),
            lead,
            sig,
            body_nodes,
        )?;
        Ok(Some(id))
    }

    fn function(&mut self, node: Node<'_>, scope: &Scope, lead: &Lead<'_>) -> R<Option<NodeId>> {
        let Some((name_node, name)) = self.name_of(node) else {
            return Ok(None);
        };
        let vis = self.visibility(node, scope);
        let body = node.child_by_field_name("body");
        let params = node.child_by_field_name("parameters");
        let kind = if scope.member { "method" } else { "function" };
        let ord = self.alloc();
        self.unit_stack.push(ord);
        self.callers.push(ord);
        self.fn_depth += 1;
        let saved_env = std::mem::take(&mut *self.env.borrow_mut());
        let saved_generics = self.enter_generics(node);
        let ret = node
            .child_by_field_name("return_type")
            .and_then(|t| self.ret_type(t));
        let mut binders: Vec<String> = Vec::new();
        let mut sig = Vec::new();
        for c in children(node) {
            if c.id() == name_node.id() || body.is_some_and(|b| b.id() == c.id()) {
                continue;
            }
            if params.is_some_and(|p| p.id() == c.id()) {
                self.params(c, &mut binders, &mut sig)?;
            } else {
                sig.push(self.with_expr(false, |s| s.tr(c, 1))?);
            }
        }
        let body_nodes = match body {
            Some(b) => vec![self.with_expr(true, |s| s.tr(b, 1))?],
            None => Vec::new(),
        };
        self.fn_depth -= 1;
        self.leave_generics(saved_generics);
        *self.env.borrow_mut() = saved_env;
        self.callers.pop();
        self.unit_stack.pop();
        let role = if body.is_some() { "impl" } else { "sig" };
        self.fn_sig = Some(self.signature_of(params, ret));
        let id = self.make_unit(
            ord,
            node,
            kind,
            role,
            &name,
            None,
            (Some(vis), scope.implements.as_deref(), &binders),
            lead,
            sig,
            body_nodes,
        )?;
        Ok(Some(id))
    }

    /// The `self` kind and parameter count of a function with parameter list `params`.
    fn signature_of(
        &self,
        params: Option<Node<'_>>,
        ret: Option<RetType>,
    ) -> (SelfKind, usize, Option<RetType>) {
        let mut kind = SelfKind::None;
        let mut arity = 0;
        for p in params.map(children).into_iter().flatten() {
            match p.kind() {
                "self_parameter" => {
                    let text = collapse_ws(self.t(p));
                    kind = if text.starts_with('&') {
                        if text
                            .split(|c: char| !c.is_alphanumeric())
                            .any(|w| w == "mut")
                        {
                            SelfKind::RefMut
                        } else {
                            SelfKind::Ref
                        }
                    } else {
                        SelfKind::Value
                    };
                }
                "parameter" | "variadic_parameter" => arity += 1,
                _ => {}
            }
        }
        (kind, arity, ret)
    }

    /// True when the `type` item `node` is `type X<T, ..> = Result<T, ..>` (or `Option<T>`): its first parameter is the Ok/Some type.
    fn alias_keeps_first(&self, node: Node<'_>) -> bool {
        let param = node
            .child_by_field_name("type_parameters")
            .and_then(|tp| first_named(tp))
            .and_then(|p| p.child_by_field_name("name").or(Some(p)))
            .map(|p| self.t(p).to_owned());
        let Some(rhs) = node.child_by_field_name("type") else {
            return false;
        };
        let head = (rhs.kind() == "generic_type")
            .then(|| rhs.child_by_field_name("type"))
            .flatten()
            .map(|h| self.t(h).rsplit("::").next().unwrap_or("").to_owned());
        let arg = rhs
            .child_by_field_name("type_arguments")
            .and_then(|ta| first_named(ta))
            .map(|a| self.t(a).to_owned());
        matches!(head.as_deref(), Some("Result" | "Option")) && param.is_some() && param == arg
    }

    /// Records the `#[derive(..)]` traits among the attributes of the struct or enum `owner`.
    // frob:ticket 01M67XMFG8F77JHFRM7ST6HAEZ
    fn record_derives(&mut self, owner: &str, lead: &Lead<'_>) {
        let mut traits: Vec<String> = Vec::new();
        for a in &lead.attrs {
            for attr in rust_attributes_of(*a, self.cx.text) {
                if attr.path != "derive" || attr.has_value {
                    continue;
                }
                traits.extend(
                    attr.args
                        .iter()
                        .filter_map(|t| t.rsplit("::").next())
                        .filter(|t| !t.is_empty())
                        .map(str::to_owned),
                );
            }
        }
        if !traits.is_empty() {
            tracing::trace!(path = self.path, owner, ?traits, "type derives");
            self.derives.push(DeriveDecl {
                owner: owner.to_owned(),
                traits,
            });
        }
    }

    /// Records the concrete-typed fields of the struct `node` named `owner` (the field type table).
    fn struct_fields(&mut self, node: Node<'_>, owner: &str) {
        let Some(list) = node.child_by_field_name("body") else {
            return;
        };
        let saved = self.enter_generics(node);
        self.record_fields(list, owner, "");
        self.leave_generics(saved);
    }

    /// Records the concrete-typed fields of every variant of the enum `node` named `owner` as `Variant.field`,
    /// and each unit variant as an associated value of the enum's own type (`Kind::Plain`).
    fn enum_fields(&mut self, node: Node<'_>, owner: &str) {
        let Some(list) = node.child_by_field_name("body") else {
            return;
        };
        let saved = self.enter_generics(node);
        for v in children(list)
            .into_iter()
            .filter(|c| c.kind() == "enum_variant")
        {
            let Some(name) = v.child_by_field_name("name") else {
                continue;
            };
            match v.child_by_field_name("body") {
                Some(body) => {
                    let prefix = format!("{}.", self.t(name));
                    self.record_fields(body, owner, &prefix);
                }
                None if self.generics.is_empty() => {
                    let own = RetType {
                        head: owner.to_owned(),
                        arg: None,
                        arg2: None,
                        tuple: None,
                    };
                    self.push_field(owner, self.t(name).to_owned(), own);
                }
                None => {}
            }
        }
        self.leave_generics(saved);
    }

    /// Records the typed fields of a named or tuple field list as `owner.<prefix><field>`.
    fn record_fields(&mut self, list: Node<'_>, owner: &str, prefix: &str) {
        match list.kind() {
            "field_declaration_list" => {
                for d in children(list)
                    .into_iter()
                    .filter(|c| c.kind() == "field_declaration")
                {
                    if let (Some(name), Some(ty)) = (
                        d.child_by_field_name("name"),
                        d.child_by_field_name("type").and_then(|t| self.ret_type(t)),
                    ) {
                        self.push_field(owner, format!("{prefix}{}", self.t(name)), ty);
                    }
                }
            }
            "ordered_field_declaration_list" => {
                let types = children(list)
                    .into_iter()
                    .filter(|c| c.is_named() && !is_comment(*c))
                    .filter(|c| !matches!(c.kind(), "attribute_item" | "visibility_modifier"));
                for (i, t) in types.enumerate() {
                    if let Some(ty) = self.ret_type(t) {
                        self.push_field(owner, format!("{prefix}{i}"), ty);
                    }
                }
            }
            _ => {}
        }
    }

    /// Adds one field to the field type table.
    fn push_field(&mut self, owner: &str, field: String, ty: RetType) {
        tracing::trace!(path = self.path, owner, %field, head = %ty.head, "field type");
        self.fields.push(FieldDecl {
            owner: owner.to_owned(),
            field,
            ty,
        });
    }

    fn params(
        &mut self,
        params: Node<'_>,
        binders: &mut Vec<String>,
        sig: &mut Vec<NodeId>,
    ) -> R<()> {
        for p in children(params)
            .into_iter()
            .filter(tree_sitter::Node::is_named)
        {
            match p.kind() {
                "parameter" => {
                    let pat = p.child_by_field_name("pattern");
                    let (names, mut shape) =
                        pat.map_or((Vec::new(), String::new()), |x| self.pattern_shape(x));
                    if children(p).iter().any(|c| c.kind() == "mutable_specifier") {
                        shape.insert_str(0, "mut ");
                    }
                    for nm in &names {
                        if !binders.contains(nm) {
                            binders.push(nm.clone());
                        }
                    }
                    let ty = p
                        .child_by_field_name("type")
                        .and_then(|t| self.typed_receiver(t));
                    match pat {
                        Some(x) => self.bind_typed(x, &names, ty.as_ref()),
                        None => self.declare(&names),
                    }
                    let mut kids = vec![self.cx.lit("pattern", &shape, pat.unwrap_or(p))?];
                    if let Some(t) = p.child_by_field_name("type") {
                        kids.push(self.with_expr(false, |s| s.tr(t, 2))?);
                    }
                    let op = Operator::adapter("rust", "parameter", Sort::Exp);
                    sig.push(self.cx.op(op, p, &kids)?);
                }
                "self_parameter" => {
                    if !binders.iter().any(|b| b == "self") {
                        binders.push("self".to_owned());
                    }
                    let text = collapse_ws(self.t(p));
                    sig.push(self.cx.lit("self_parameter", &text, p)?);
                }
                _ => sig.push(self.with_expr(false, |s| s.tr(p, 2))?),
            }
        }
        Ok(())
    }

    fn value_item(
        &mut self,
        node: Node<'_>,
        kind: &str,
        scope: &Scope,
        lead: &Lead<'_>,
    ) -> R<Option<NodeId>> {
        let Some((name_node, name)) = self.name_of(node) else {
            return Ok(None);
        };
        let vis = self.visibility(node, scope);
        let value = node.child_by_field_name("value");
        let ord = self.alloc();
        self.unit_stack.push(ord);
        self.callers.push(ord);
        let sig = self.sig_tokens(node, &[Some(name_node), value])?;
        let body = match value {
            Some(v) => vec![self.with_expr(true, |s| s.tr(v, 1))?],
            None => Vec::new(),
        };
        self.callers.pop();
        self.unit_stack.pop();
        let id = self.make_unit(
            ord,
            node,
            kind,
            "impl",
            &name,
            None,
            (Some(vis), scope.implements.as_deref(), &[]),
            lead,
            sig,
            body,
        )?;
        Ok(Some(id))
    }

    // frob:ticket 01M67XMFG8F77JHFRM7ST6HAEZ
    fn macro_def(&mut self, node: Node<'_>, lead: &Lead<'_>) -> R<Option<NodeId>> {
        let Some((name_node, name)) = self.name_of(node) else {
            return Ok(None);
        };
        let exported = lead.attrs.iter().any(|a| {
            rust_attributes_of(*a, self.cx.text)
                .iter()
                .any(|attr| attr.path == "macro_export")
        });
        let vis = if exported {
            Visibility::Public
        } else {
            Visibility::Private
        };
        let ord = self.alloc();
        self.unit_stack.push(ord);
        let sig = vec![self.cx.lit("keyword", "macro_rules!", name_node)?];
        let mut body = Vec::new();
        for c in children(node) {
            if c.start_byte() > name_node.end_byte() {
                // The expansion calls whatever the rule bodies spell, with the macro as the caller.
                let first = self.sites.len();
                self.scan_macro_calls(c, ord);
                self.mark_body_exact(first, &plain_call_heads(&leaves(node), self.cx.text));
                self.number_param_calls(first, &self.macro_params(node));
                body.push(self.with_expr(false, |s| s.tr(c, 1))?);
            }
        }
        self.unit_stack.pop();
        let id = self.make_unit(
            ord,
            node,
            "macro",
            "impl",
            &name,
            None,
            (Some(vis), None, &[]),
            lead,
            sig,
            body,
        )?;
        Ok(Some(id))
    }

    // frob:ticket 01M9BP6M9NW2P2QY5MZM43PJET
    /// The metavariables the first rule of the `macro_rules!` item `node` binds at its top level, in order.
    fn macro_params(&self, node: Node<'_>) -> Vec<String> {
        let Some(left) = children(node)
            .into_iter()
            .find(|c| c.kind() == "macro_rule")
            .and_then(|r| r.child_by_field_name("left"))
        else {
            return Vec::new();
        };
        children(left)
            .into_iter()
            .filter(|c| c.kind() == "token_binding_pattern")
            .filter_map(|b| b.child_by_field_name("name"))
            .map(|m| self.t(m).to_owned())
            .collect()
    }

    // frob:ticket 01M9BP6M9NW2P2QY5MZM43PJET
    /// Renames the calls from `first` on that call a metavariable (`$render(..)`) to `$<position>` among `params`:
    /// the call each invocation spells at that argument.
    fn number_param_calls(&mut self, first: usize, params: &[String]) {
        for site in self.sites.iter_mut().skip(first) {
            if let Some(i) = params.iter().position(|p| *p == site.name) {
                site.name = format!("${i}");
                site.text = call_text(&site.name);
            }
        }
    }

    // frob:ticket 01M9BP6M9NW2P2QY5MZM43PJET
    /// Marks the call sites from `first` on whose name is in `names` as certain once expanded.
    fn mark_body_exact(&mut self, first: usize, names: &HashSet<String>) {
        for (i, site) in self.sites.iter().enumerate().skip(first) {
            if matches!(site.kind, SiteKind::Call { method: false, .. })
                && names.contains(&site.name)
            {
                self.body_exact.insert(i);
            }
        }
    }

    fn enum_item(&mut self, node: Node<'_>, scope: &Scope, lead: &Lead<'_>) -> R<Option<NodeId>> {
        let Some((name_node, name)) = self.name_of(node) else {
            return Ok(None);
        };
        let vis = self.visibility(node, scope);
        let body = node.child_by_field_name("body");
        self.enum_fields(node, &name);
        self.record_derives(&name, lead);
        let ord = self.alloc();
        self.unit_stack.push(ord);
        let sig = self.sig_tokens(node, &[Some(name_node), body])?;
        let body_nodes = match body {
            Some(b) => {
                let inner = Scope {
                    inherit: Some(vis),
                    ..Scope::default()
                };
                let saved_generics = self.enter_generics(node);
                let out = self.container(b, &inner, false);
                self.leave_generics(saved_generics);
                out?
            }
            None => Vec::new(),
        };
        self.unit_stack.pop();
        let id = self.make_unit(
            ord,
            node,
            "enum",
            "impl",
            &name,
            None,
            (Some(vis), scope.implements.as_deref(), &[]),
            lead,
            sig,
            body_nodes,
        )?;
        Ok(Some(id))
    }

    fn variant(&mut self, node: Node<'_>, scope: &Scope, lead: &Lead<'_>) -> R<Option<NodeId>> {
        let Some((name_node, name)) = self.name_of(node) else {
            return Ok(None);
        };
        let vis = scope.inherit.unwrap_or(Visibility::Private);
        let body = node.child_by_field_name("body");
        let value = node.child_by_field_name("value");
        let ord = self.alloc();
        self.unit_stack.push(ord);
        let sig = self.sig_tokens(node, &[Some(name_node), body, value])?;
        let mut body_nodes = Vec::new();
        for part in [body, value].into_iter().flatten() {
            body_nodes.push(self.with_expr(false, |s| s.tr(part, 1))?);
        }
        self.unit_stack.pop();
        let id = self.make_unit(
            ord,
            node,
            "variant",
            "impl",
            &name,
            None,
            (Some(vis), None, &[]),
            lead,
            sig,
            body_nodes,
        )?;
        Ok(Some(id))
    }

    fn trait_item(&mut self, node: Node<'_>, scope: &Scope, lead: &Lead<'_>) -> R<Option<NodeId>> {
        let Some((name_node, name)) = self.name_of(node) else {
            return Ok(None);
        };
        let vis = self.visibility(node, scope);
        let body = node.child_by_field_name("body");
        let ord = self.alloc();
        self.unit_stack.push(ord);
        let sig = self.sig_tokens(node, &[Some(name_node), body])?;
        let body_nodes = match body {
            Some(b) => {
                let inner = Scope {
                    member: true,
                    inherit: Some(vis),
                    ..Scope::default()
                };
                let saved_generics = self.enter_generics(node);
                let out = self.container(b, &inner, false);
                self.leave_generics(saved_generics);
                out?
            }
            None => Vec::new(),
        };
        self.unit_stack.pop();
        let id = self.make_unit(
            ord,
            node,
            "trait",
            "impl",
            &name,
            None,
            (Some(vis), scope.implements.as_deref(), &[]),
            lead,
            sig,
            body_nodes,
        )?;
        Ok(Some(id))
    }

    fn type_name(&self, node: Node<'_>) -> String {
        match node.kind() {
            "generic_type" | "reference_type" | "pointer_type" => node
                .child_by_field_name("type")
                .map_or_else(|| collapse_ws(self.t(node)), |n| self.type_name(n)),
            "scoped_type_identifier" => node
                .child_by_field_name("name")
                .map_or_else(|| collapse_ws(self.t(node)), |n| self.t(n).to_owned()),
            _ => collapse_ws(self.t(node)),
        }
    }

    fn impl_item(&mut self, node: Node<'_>, scope: &Scope, lead: &Lead<'_>) -> R<Option<NodeId>> {
        let Some(ty) = node.child_by_field_name("type") else {
            return Ok(None);
        };
        let tname = self.type_name(ty);
        let tr: Option<String> = node
            .child_by_field_name("trait")
            .map(|n| self.t(n).split_whitespace().collect());
        let label = tr.clone().unwrap_or_else(|| "impl".to_owned());
        let body = node.child_by_field_name("body");
        let ord = self.alloc();
        self.unit_stack.push(ord);
        let sig = self.sig_tokens(node, &[body])?;
        let body_nodes = match body {
            Some(b) => {
                let inner = Scope {
                    member: true,
                    inherit: None,
                    implements: tr.clone(),
                    trait_impl: tr.is_some(),
                };
                let saved_generics = self.enter_generics(node);
                self.impl_types.push(tname.clone());
                let out = self.container(b, &inner, false);
                self.impl_types.pop();
                self.leave_generics(saved_generics);
                out?
            }
            None => Vec::new(),
        };
        self.unit_stack.pop();
        let _ = scope;
        let id = self.make_unit(
            ord,
            node,
            "impl",
            "impl",
            &tname,
            Some(&label),
            (None, tr.as_deref(), &[]),
            lead,
            sig,
            body_nodes,
        )?;
        Ok(Some(id))
    }

    fn mod_item(&mut self, node: Node<'_>, scope: &Scope, lead: &Lead<'_>) -> R<Option<NodeId>> {
        let Some((name_node, name)) = self.name_of(node) else {
            return Ok(None);
        };
        let vis = self.visibility(node, scope);
        let body = node.child_by_field_name("body");
        let ord = self.alloc();
        self.unit_stack.push(ord);
        let sig = self.sig_tokens(node, &[Some(name_node), body])?;
        let body_nodes = match body {
            Some(b) => self.container(b, &Scope::default(), true)?,
            None => Vec::new(),
        };
        self.unit_stack.pop();
        let role = if body.is_some() { "impl" } else { "sig" };
        let id = self.make_unit(
            ord,
            node,
            "module",
            role,
            &name,
            None,
            (Some(vis), scope.implements.as_deref(), &[]),
            lead,
            sig,
            body_nodes,
        )?;
        Ok(Some(id))
    }

    // ---- imports ----

    fn use_node(&mut self, node: Node<'_>) -> R<NodeId> {
        let public = children(node)
            .into_iter()
            .find(|k| k.kind() == "visibility_modifier")
            .is_some_and(|m| collapse_ws(self.t(m)) == "pub");
        let mut kids = Vec::new();
        if let Some(arg) = node.child_by_field_name("argument") {
            let mut paths = Vec::new();
            self.flatten_use(arg, &[], None, &mut paths);
            let container = self.unit_stack.last().copied();
            for (segs, alias) in paths {
                let target = self.normalize_import(&segs);
                let local = alias.unwrap_or_else(|| segs.last().cloned().unwrap_or_default());
                kids.push(
                    self.cx
                        .lit("use-path", &format!("{target} as {local}"), arg)?,
                );
                if self.fn_depth == 0 {
                    tracing::trace!(file = self.path, %target, "rust import");
                    self.uses.push(PendingUse {
                        container,
                        local,
                        target,
                        public,
                    });
                }
            }
        }
        if public {
            kids.push(self.cx.lit("visibility", "pub", node)?);
        }
        self.cx
            .op(Operator::adapter("rust", "use", Sort::Exp), node, &kids)
    }

    fn flatten_use(
        &self,
        node: Node<'_>,
        prefix: &[String],
        alias: Option<String>,
        out: &mut Vec<(Vec<String>, Option<String>)>,
    ) {
        let with = |segs: Vec<String>| {
            let mut v = prefix.to_vec();
            v.extend(segs);
            v
        };
        match node.kind() {
            "scoped_use_list" => {
                let mut pre = prefix.to_vec();
                if let Some(p) = node.child_by_field_name("path") {
                    pre.extend(split_path(self.t(p)));
                }
                if let Some(list) = node.child_by_field_name("list") {
                    self.flatten_use(list, &pre, None, out);
                }
            }
            "use_list" => {
                for ch in children(node)
                    .into_iter()
                    .filter(tree_sitter::Node::is_named)
                {
                    self.flatten_use(ch, prefix, None, out);
                }
            }
            "use_as_clause" => {
                let alias = node
                    .child_by_field_name("alias")
                    .map(|a| self.t(a).to_owned());
                if let Some(p) = node.child_by_field_name("path") {
                    self.flatten_use(p, prefix, alias, out);
                }
            }
            "use_wildcard" => {
                let mut segs = children(node)
                    .into_iter()
                    .find(tree_sitter::Node::is_named)
                    .map(|p| split_path(self.t(p)))
                    .unwrap_or_default();
                segs.push("*".to_owned());
                out.push((with(segs), Some("*".to_owned())));
            }
            "line_comment" | "block_comment" => {}
            _ => {
                let segs = split_path(self.t(node));
                if segs.len() == 1 && segs[0] == "self" && !prefix.is_empty() {
                    out.push((prefix.to_vec(), alias));
                } else {
                    out.push((with(segs), alias));
                }
            }
        }
    }

    fn normalize_import(&self, segs: &[String]) -> String {
        let join = |v: &[String]| v.join("::");
        match segs.first().map(String::as_str) {
            Some("self") => {
                let mut v = vec!["crate".to_owned()];
                v.extend(self.module.iter().cloned());
                v.extend(segs[1..].iter().cloned());
                join(&v)
            }
            Some("super") => {
                let mut module = self.module.clone();
                let mut i = 0;
                while segs.get(i).is_some_and(|s| s == "super") {
                    module.pop();
                    i += 1;
                }
                let mut v = vec!["crate".to_owned()];
                v.extend(module);
                v.extend(segs[i..].iter().cloned());
                join(&v)
            }
            _ => join(segs),
        }
    }
}

#[cfg(test)]
mod error_facts_tests {
    use gob_ir::Answer;
    use gob_ir::error_flow::ErrorResolution;

    use super::*;

    fn facts_of(src: &str) -> Vec<FnErrorFacts> {
        let a = RustAdapter;
        let tree = a.parse(src, &ParseLimits::default());
        let input = FileInput {
            path: "src/lib.rs",
            digest: "d",
            size: u32::try_from(src.len()).unwrap(),
        };
        let folded = a.fold(&tree, &input).expect("fold");
        rust_error_facts(&tree, &folded.file)
    }

    fn one(src: &str) -> FnErrorFacts {
        let mut v = facts_of(src);
        assert_eq!(v.len(), 1, "{v:?}");
        v.remove(0)
    }

    // frob:tests crates/gob-symbols/src/rust.rs::rust_error_facts
    #[test]
    fn closed_enum_is_exact_with_variants() {
        let f = one(
            "enum PayErr { Declined, Expired(u8) }\nfn pay() -> Result<(), PayErr> { Ok(()) }\n",
        );
        assert_eq!(f.symref.to_string().rsplit("::").next(), Some("pay"));
        assert!(
            matches!(&f.error, RustErrorType::ClosedEnum { name, variants } if name == "PayErr" && variants == &["Declined", "Expired"])
        );
        let Answer::Exact(set) = &f.facts.errors else {
            panic!("not exact: {:?}", f.facts)
        };
        assert!(
            set.members.contains("PayErr::Declined") && set.members.contains("PayErr::Expired")
        );
        assert_eq!(f.facts.resolution(), ErrorResolution::Closed);
    }

    // frob:tests crates/gob-symbols/src/rust.rs::rust_error_facts
    #[test]
    fn non_exhaustive_enum_is_bounds() {
        let f = one(
            "#[non_exhaustive]\n#[derive(Debug)]\nenum E { A }\nfn f() -> Result<u8, E> { Ok(1) }\n",
        );
        assert!(matches!(f.error, RustErrorType::NonExhaustive { .. }));
        assert!(matches!(f.facts.errors, Answer::Bounds { .. }));
    }

    // frob:tests crates/gob-symbols/src/rust.rs::rust_error_facts
    #[test]
    fn erased_and_unresolved_error_types() {
        let src = "fn a() -> Result<(), Box<dyn std::error::Error>> { Ok(()) }\n\
                   fn b() -> anyhow::Result<()> { Ok(()) }\n\
                   fn c() -> Result<(), anyhow::Error> { Ok(()) }\n\
                   fn d() -> Result<(), Foreign> { Ok(()) }\n\
                   fn e() -> io::Result<()> { Ok(()) }\n\
                   fn plain() -> u8 { 1 }\n";
        let v = facts_of(src);
        assert_eq!(v.len(), 5);
        assert!(matches!(v[0].error, RustErrorType::Erased { .. }));
        assert!(matches!(v[1].error, RustErrorType::Erased { .. }));
        assert!(matches!(v[2].error, RustErrorType::Erased { .. }));
        assert_eq!(v[3].error, RustErrorType::Unresolved);
        assert_eq!(v[4].error, RustErrorType::Unresolved);
        assert!(
            v.iter()
                .all(|f| matches!(f.facts.resolution(), ErrorResolution::Unresolved(_)))
        );
    }

    /// Facts of the last file, linked against all the `(path, source)` files.
    fn linked(files: &[(&str, &str)]) -> Vec<FnErrorFacts> {
        let a = RustAdapter;
        let folded: Vec<_> = files
            .iter()
            .map(|(path, src)| {
                let tree = a.parse(src, &ParseLimits::default());
                let input = FileInput {
                    path,
                    digest: "d",
                    size: u32::try_from(src.len()).unwrap(),
                };
                let file = a.fold(&tree, &input).expect("fold").file;
                (tree, file)
            })
            .collect();
        let refs: Vec<_> = folded.iter().map(|(t, f)| (t, f)).collect();
        rust_error_facts_linked(&refs)
    }

    // frob:ticket 01M68YF34HSMN38Y5MXEDBM1EV
    // frob:tests crates/gob-symbols/src/rust.rs::rust_error_facts_linked
    #[test]
    fn enum_in_another_file_resolves_closed_and_non_exhaustive() {
        let v = linked(&[
            (
                "src/errors.rs",
                "pub enum PayErr { Declined }
#[non_exhaustive]
pub enum NetErr { Down, Slow }
",
            ),
            (
                "src/lib.rs",
                "use crate::errors::PayErr;
fn pay() -> Result<(), PayErr> { Ok(()) }
                 fn net() -> Result<(), crate::errors::NetErr> { Ok(()) }
",
            ),
        ]);
        assert_eq!(v.len(), 2, "{v:?}");
        assert!(
            matches!(&v[0].error, RustErrorType::ClosedEnum { name, variants }
            if name == "PayErr" && variants == &["Declined"])
        );
        assert!(
            matches!(&v[1].error, RustErrorType::NonExhaustive { name, variants }
            if name == "NetErr" && variants == &["Down", "Slow"])
        );
        assert!(matches!(v[1].facts.errors, Answer::Bounds { .. }));
    }

    // frob:ticket 01M68YF34HSMN38Y5MXEDBM1EV
    // frob:tests crates/gob-symbols/src/rust.rs::rust_error_facts_linked
    #[test]
    fn same_name_in_two_files_is_ambiguous_unless_local() {
        let v = linked(&[
            (
                "src/a.rs",
                "enum E { A }
",
            ),
            (
                "src/b.rs",
                "enum E { B }
",
            ),
            (
                "src/c.rs",
                "fn f() -> Result<(), E> { Ok(()) }
",
            ),
            (
                "src/d.rs",
                "enum E { D }
fn g() -> Result<(), E> { Ok(()) }
",
            ),
        ]);
        assert_eq!(v.len(), 2, "{v:?}");
        assert_eq!(v[0].error, RustErrorType::Unresolved);
        assert!(
            matches!(&v[1].error, RustErrorType::ClosedEnum { variants, .. } if variants == &["D"])
        );
    }

    // frob:ticket 01M68YF34HSMN38Y5MXEDBM1EV
    // frob:tests crates/gob-symbols/src/rust.rs::rust_error_facts_linked
    #[test]
    fn result_alias_resolves_its_error_type() {
        let v = linked(&[
            (
                "src/error.rs",
                "pub enum MyErr { Bad }
pub type Result<T> = std::result::Result<T, MyErr>;
                 pub type Res = Result<(), MyErr>;
",
            ),
            (
                "src/lib.rs",
                "fn a() -> Result<u8> { Ok(1) }
fn b() -> Res { Ok(()) }
                 fn c() -> io::Result<()> { Ok(()) }
fn d() -> anyhow::Result<()> { Ok(()) }
",
            ),
        ]);
        assert_eq!(v.len(), 4, "{v:?}");
        assert!(matches!(&v[0].error, RustErrorType::ClosedEnum { name, .. } if name == "MyErr"));
        assert!(matches!(&v[1].error, RustErrorType::ClosedEnum { name, .. } if name == "MyErr"));
        // A path-qualified `Result` is never the workspace alias.
        assert_eq!(v[2].error, RustErrorType::Unresolved);
        assert!(matches!(v[3].error, RustErrorType::Erased { .. }));
    }

    // frob:ticket 01M691R2Z1MMS5M4NVR42SZBGD
    // frob:tests crates/gob-symbols/src/rust.rs::rust_error_facts_linked
    #[test]
    fn use_rename_and_alias_of_alias_resolve() {
        let v = linked(&[
            (
                "src/error.rs",
                "pub enum PayErr { Declined }
pub type R<T> = Result<T, PayErr>;
",
            ),
            (
                "src/lib.rs",
                "pub use crate::error::PayErr as Err2;
use crate::error::R as R1;
type R2<T> = R1<T>;
type R3<T> = R2<T>;
fn a() -> Result<(), Err2> { Ok(()) }
fn b() -> R2<u8> { Ok(1) }
fn c() -> R3<u8> { Ok(1) }
",
            ),
        ]);
        assert_eq!(v.len(), 3, "{v:?}");
        for f in &v {
            assert!(
                matches!(&f.error, RustErrorType::ClosedEnum { name, .. } if name == "PayErr"),
                "{f:?}"
            );
        }
    }

    // frob:ticket 01M68YF34HSMN38Y5MXEDBM1EV
    // frob:tests crates/gob-symbols/src/rust.rs::rust_error_facts_linked
    #[test]
    fn external_crate_enum_stays_unresolved() {
        let v = linked(&[(
            "src/lib.rs",
            "fn f() -> Result<(), reqwest::Error> { Ok(()) }
",
        )]);
        assert_eq!(v[0].error, RustErrorType::Unresolved);
    }

    // frob:tests crates/gob-symbols/src/rust.rs::rust_error_facts
    #[test]
    fn method_in_impl_resolves() {
        let f =
            one("enum E { A }\nstruct S;\nimpl S { fn m(&self) -> Result<(), E> { Ok(()) } }\n");
        assert!(matches!(f.error, RustErrorType::ClosedEnum { .. }));
        assert!(f.symref.to_string().contains('m'));
    }

    // frob:ticket 01M9XB2863HCWJNWZBCAJWVT6H
    // frob:tests crates/gob-languages/src/rust_attrs.rs::is_rust_test_attr_text
    #[test]
    fn every_test_attribute_form_marks_its_item() {
        let src = "#[test]\nfn a() {}\n#[tokio::test(flavor = \"x\")]\nasync fn b() {}\n#[rstest]\nfn c() {}\n#[cfg(test)]\nmod m {}\n#[test]\n#[ignore]\nfn d() {}\n#[ignore]\nfn e() {}\nfn f() {}\n";
        let a = RustAdapter;
        let tree = a.parse(src, &ParseLimits::default());
        let input = FileInput {
            path: "src/lib.rs",
            digest: "d",
            size: u32::try_from(src.len()).unwrap(),
        };
        let folded = a.fold(&tree, &input).expect("fold");
        let term = &folded.term;
        let mut marked: Vec<String> = term
            .ids()
            .filter(|id| {
                matches!(
                    term.node(*id).attrs().get("test"),
                    Some(gob_ir::AttrValue::Bool(true))
                )
            })
            .filter_map(|id| term.node(id).name().map(str::to_owned))
            .collect();
        marked.sort();
        assert_eq!(marked, ["a", "b", "c", "d", "m"]);
    }
}
