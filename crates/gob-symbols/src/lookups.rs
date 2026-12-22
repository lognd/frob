//! Name-computed lookups in the TypeScript family and C#: `require(n)`, `import(n)`, `obj[n]`,
//! `Reflect.get(o, n)`, `Type.GetType(n)`, `asm.GetType(n)`, `t.GetMethod(n)` and kin.
//!
//! Each adapter here only parses and folds its own syntax into a gob-ir [`ConstValue`]; which
//! calls are lookups, and whether a name is a literal, is decided once by
//! [`gob_ir::name_lookup`]. A literal name resolves to the same path the direct form has; any
//! other name yields a `computed` [`PathUse`] (see `canon`), which consumers report Unresolved.
//!
//! Direct uses resolve through the import system too (ticket PKW7X2J): `import * as cp from
//! "node:child_process"`, `const { exec } = require("child_process")`, `import fs = require("fs")`
//! and the ambient globals (`fetch`, `process`, `Deno`, `globalThis.fetch`) in the TypeScript
//! family; `using` namespaces, `using static`, `using A = X.Y`, `global::` and fully qualified
//! names in C#. A name the program binds itself (a local `fs`, a class `File`) resolves to nothing, but
//! only where that binding is in scope (see `lexscope`): a shadow in one function leaves the
//! import visible in every other, and a use two bindings could reach is reported unresolved.
//!
//! `import("m").then(cb)` binds the first parameter of an inline callback `cb` to the module `m`,
//! inside `cb` only (so `m` may name different modules in different callbacks). A callback that is
//! not an inline function (`.then(h)`) hands the module to code that cannot be followed, so it
//! yields a `computed` [`PathUse`] on `m` and is reported Unresolved, never silently clean.
//!
//! C# values with a declared type (a typed parameter, field, property or non-`var` local, also
//! reached as `this.f`) resolve a method call through that type, so `HttpClient c; c.GetAsync(u)`
//! is `System.Net.Http.HttpClient.GetAsync`; a `dynamic` receiver is reported Unresolved. A `var`
//! local initialised from a call is not inferred (a documented limitation). In the TypeScript
//! family, calling an imported or required factory (`const app = express()`) yields a value of
//! that module, so `app.listen(..)` is `express.listen`.

// frob:ticket 01M6422ZFEPZJYJQDDM6CV37RW
// frob:ticket 01M642307T98S89GQ4APKW7X2J
// frob:ticket 01M67HFSK2YWDBR37W8NTP5BXK
// frob:ticket 01M973TCJ90FQDPJHT1WTY5YN7
// frob:ticket 01M9NB94X3WXSGDAAFDAEWDCSE
// frob:ticket 01M9NB9K7VT8WJYVGQ5CNFJ9K7
// frob:ticket 01M9NKG8EFHYTEVAK5M762WHX2
// frob:ticket 01M9P03NJBW92ADG6RZ4Y596SK
// frob:ticket 01M9P4T4E34GNJCHY345WVGGZ7
// frob:ticket 01MAF11STKN75KN4XPHYJDQTYD

use gob_ir::const_value::{ConstValue, Fragment};
use gob_ir::name_lookup::{LookupKind, Resolved, concat, literal, primitive, resolve_name};
use tree_sitter::Node;

use crate::canon::{COMPUTED, PathUse, known_prefix};
use crate::lexscope::{Span, Table};
use crate::tree_text::text;

/// Ambient TypeScript-family globals a capability can hide behind when the program binds none.
const TS_GLOBALS: &[&str] = &[
    "process",
    "console",
    "fetch",
    "eval",
    "Function",
    "Deno",
    "Bun",
    "Date",
    "performance",
    "XMLHttpRequest",
    "navigator",
    "WebSocket",
    "EventSource",
    "RTCPeerConnection",
    // the DOM / Deno constructors; a program-bound `Worker` (a user class, an import) is never ambient
    // frob:ticket 01M9Y6ANK3D211XYPH9N51QHSZ
    "Worker",
    "SharedWorker",
    "location",
    "document",
    "globalThis",
    "window",
    "self",
    "global",
];

/// Roots that name the global object; they are dropped from a path.
const GLOBAL_ROOTS: &[&str] = &["globalThis", "window", "self", "global"];

/// Namespaces C# imports implicitly (`ImplicitUsings`), tried after every written `using`.
const IMPLICIT_USINGS: &[&str] = &[
    "System",
    "System.IO",
    "System.Net.Http",
    "System.Threading",
    "System.Threading.Tasks",
    "System.Collections.Generic",
    "System.Linq",
];

/// Deepest alias or constant chain followed.
const MAX_DEPTH: usize = 8;

/// What one binding of a name is.
#[derive(Clone, Debug)]
enum Bind<'t> {
    /// `name = value` (a declaration with an initializer).
    Plain(Node<'t>),
    /// `{ key: name } = value` or `{ name } = value`.
    Member(Node<'t>, String),
    /// An import binding, with the path it names.
    Import(String),
    /// A name declared with an explicit type (a typed parameter, field, property or local): the
    /// type node it denotes, so a method call on it resolves as `Type.method`.
    Type(Node<'t>),
    /// A name declared `dynamic`: its members are looked up at run time, so a use is unresolved.
    Dynamic,
    /// Any other binder (parameter, assignment, function name): the name denotes nothing known.
    Opaque,
}

/// What a name denotes at one position.
enum Found<'a, 't> {
    /// No declaration of the name is visible there.
    Unbound,
    /// The visible declarations of the innermost scope that declares it (several when it may have
    /// been rebound, or is declared twice in one scope).
    /// `None` is a value nothing is known about (a parameter, or a rebinding).
    Bound(Vec<Option<&'a Bind<'t>>>),
}

struct Cx<'s, 't> {
    src: &'s str,
    /// The language tag the primitive table is keyed by (`typescript` or `csharp`).
    lang: &'static str,
    /// Every declaration, each visible only in its own lexical scope (ticket AEWDCSE).
    binds: Table<Bind<'t>>,
    /// Plain assignments `name = ..`, applied once every declaration is known.
    assigns: Vec<(Node<'t>, String)>,
    /// C# `using Ns;` namespaces.
    usings: Vec<String>,
    /// C# `using static Type;` types.
    static_usings: Vec<String>,
    out: Vec<PathUse>,
}

fn named(n: Node<'_>) -> Vec<Node<'_>> {
    let mut c = n.walk();
    n.named_children(&mut c).collect()
}

/// TypeScript scopes a `let`, `const`, class or function name lives in.
const BLOCK_SCOPES: &[&str] = &[
    "statement_block",
    "program",
    "for_statement",
    "for_in_statement",
    "switch_body",
    "class_static_block",
];

/// TypeScript scopes a `var` lives in: its function (or the file).
const FUNCTION_SCOPES: &[&str] = &[
    "function_declaration",
    "generator_function_declaration",
    "function_expression",
    "function",
    "generator_function",
    "arrow_function",
    "method_definition",
    "class_static_block",
    "program",
];

/// C# scopes a declared name lives in: a block, loop, `using`, switch section, class body or file.
const CSHARP_SCOPES: &[&str] = &[
    "block",
    "for_statement",
    "foreach_statement",
    "using_statement",
    "switch_section",
    "declaration_list",
    "compilation_unit",
];

/// The nearest ancestor of `n` whose kind is one of `kinds`.
// frob:ticket 01M9NB94X3WXSGDAAFDAEWDCSE
fn enclosing<'t>(n: Node<'t>, kinds: &[&str]) -> Option<Node<'t>> {
    let mut at = n.parent();
    while let Some(p) = at {
        if kinds.contains(&p.kind()) {
            return Some(p);
        }
        at = p.parent();
    }
    None
}

/// The scope `n` spans, with a name declared in it visible from `from`.
// frob:ticket 01M9NB94X3WXSGDAAFDAEWDCSE
fn node_span(n: Node<'_>, from: usize) -> Span {
    Span::new(n.start_byte(), n.end_byte(), from)
}

/// Scans a TypeScript-family or C# tree for name-computed lookups.
pub(crate) fn scan(language: &str, src: &str, root: Node<'_>) -> Vec<PathUse> {
    let lang = if language == "csharp" {
        "csharp"
    } else {
        "typescript"
    };
    let mut cx = Cx {
        src,
        lang,
        binds: Table::default(),
        assigns: Vec::new(),
        usings: Vec::new(),
        static_usings: Vec::new(),
        out: Vec::new(),
    };
    cx.collect(root);
    cx.apply_assignments();
    cx.visit(root);
    tracing::debug!(language, uses = cx.out.len(), "lookups: scanned");
    cx.out
}

impl<'t> Cx<'_, 't> {
    fn csharp(&self) -> bool {
        self.lang == "csharp"
    }

    /// Declares `name` in the scope of `span`.
    // frob:ticket 01M9NB94X3WXSGDAAFDAEWDCSE
    fn bind_in(&mut self, name: &str, span: Span, b: Bind<'t>) {
        self.binds.declare(name, span, b);
    }

    /// Declares `name` for the whole file (an import, a using alias).
    // frob:ticket 01M9NB94X3WXSGDAAFDAEWDCSE
    fn bind_file(&mut self, name: &str, b: Bind<'t>) {
        self.binds.declare(name, Span::file(), b);
    }

    /// Binds `name` inside the node `f` only, from its start.
    // frob:ticket 01M9NB94X3WXSGDAAFDAEWDCSE
    fn bind_scoped(&mut self, f: Node<'t>, name: &str, bind: Bind<'t>) {
        self.bind_in(name, node_span(f, f.start_byte()), bind);
    }

    /// Binds every name of `pattern` as unknown ([`Bind::Opaque`]) over `span`.
    // frob:ticket 01M9NB94X3WXSGDAAFDAEWDCSE
    fn bind_opaque(&mut self, pattern: Node<'t>, span: Span) {
        let mut names = Vec::new();
        idents(self.src, pattern, &mut names);
        for x in names {
            self.bind_in(&x, span, Bind::Opaque);
        }
    }

    /// What `name` denotes at expression `e`: the declarations of the innermost scope that holds
    /// it there. A name rebound by an assignment also stands for an unknown value.
    // frob:ticket 01M9NB94X3WXSGDAAFDAEWDCSE
    fn lookup(&self, e: Node<'t>, name: &str) -> Found<'_, 't> {
        let here = self.binds.innermost(name, e.start_byte(), e.end_byte());
        if here.is_empty() {
            return Found::Unbound;
        }
        // a declared type or `dynamic` is the more specific fact about the same name
        if let Some(t) = here
            .iter()
            .find(|d| matches!(d.bind, Bind::Type(_) | Bind::Dynamic))
        {
            return Found::Bound(vec![Some(&t.bind)]);
        }
        let mut all: Vec<Option<&Bind<'t>>> = Vec::new();
        for d in here {
            let known = (!matches!(d.bind, Bind::Opaque)).then_some(&d.bind);
            let dup = matches!(known, Some(Bind::Import(p))
                if all.iter().any(|b| matches!(b, Some(Bind::Import(q)) if q == p)));
            if !dup {
                all.push(known);
            }
            if d.reassigned && known.is_some() {
                all.push(None);
            }
        }
        Found::Bound(all)
    }

    /// The one known binding of `name` at `e`, when exactly one is visible and nothing rebinds it.
    // frob:ticket 01M9NB94X3WXSGDAAFDAEWDCSE
    fn only(&self, e: Node<'t>, name: &str) -> Option<&Bind<'t>> {
        match self.lookup(e, name) {
            Found::Bound(all) => match all.as_slice() {
                [Some(b)] => Some(*b),
                _ => None,
            },
            Found::Unbound => None,
        }
    }

    /// Records each assignment `name = ..` against the declaration it may rebind; an assignment
    /// to a name nothing declares makes it an unknown global.
    // frob:ticket 01M9NB94X3WXSGDAAFDAEWDCSE
    fn apply_assignments(&mut self) {
        for (at, name) in std::mem::take(&mut self.assigns) {
            if !self.binds.reassign(&name, at.start_byte(), at.end_byte()) {
                self.bind_file(&name, Bind::Opaque);
            }
        }
    }

    // frob:ticket 01M9NB94X3WXSGDAAFDAEWDCSE
    // frob:ticket 01M9NB9K7VT8WJYVGQ5CNFJ9K7
    fn collect(&mut self, n: Node<'t>) {
        if let Some(call) = self.then_import_call(n) {
            self.collect_then_callback(n, call);
            return;
        }
        match n.kind() {
            "variable_declarator" => self.collect_declarator(n),
            "variable_declaration" if self.csharp() => self.bind_typed_declaration(n),
            "property_declaration" if self.csharp() => self.bind_typed_property(n),
            "import_statement" => self.collect_import(n),
            "import_require_clause" => self.collect_import_require(n),
            "using_directive" => self.collect_using(n),
            "assignment_expression" | "augmented_assignment_expression" => {
                self.collect_assignment(n);
            }
            "for_in_statement" => self.collect_for_in(n),
            "foreach_statement" => self.collect_foreach(n),
            "formal_parameters" => self.collect_bare_parameters(n),
            "required_parameter" | "optional_parameter" | "parameter" => {
                self.bind_typed_parameter(n);
                let target = n
                    .child_by_field_name("pattern")
                    .or_else(|| n.child_by_field_name("name"));
                if let Some(t) = target {
                    let scope = Self::parameter_scope(n);
                    self.bind_opaque(t, node_span(scope, scope.start_byte()));
                }
            }
            "arrow_function" | "catch_clause" | "lambda_expression" => {
                if let Some(t) = n
                    .child_by_field_name("parameter")
                    .filter(|t| matches!(t.kind(), "identifier" | "implicit_parameter"))
                {
                    self.bind_opaque(t, node_span(n, n.start_byte()));
                }
            }
            "catch_declaration" | "single_variable_designation" => self.collect_csharp_name(n),
            "function_declaration"
            | "generator_function_declaration"
            | "class_declaration"
            | "abstract_class_declaration"
            | "enum_declaration"
            | "struct_declaration"
            | "interface_declaration"
            | "record_declaration"
            | "local_function_statement" => self.collect_named_declaration(n),
            _ => {}
        }
        for k in named(n) {
            self.collect(k);
        }
    }

    /// `const a = v`, `var a = v`, `T a = v`, `const { k: a } = v`: each binds its names in the
    /// scope the language gives the declaration.
    // frob:ticket 01M9NB94X3WXSGDAAFDAEWDCSE
    // frob:ticket 01M9NB9K7VT8WJYVGQ5CNFJ9K7
    fn collect_declarator(&mut self, n: Node<'t>) {
        let name = n.child_by_field_name("name");
        let value = if self.csharp() {
            named(n)
                .into_iter()
                .find(|c| Some(c.id()) != name.map(|x| x.id()))
        } else {
            n.child_by_field_name("value")
        };
        let span = self.declarator_span(n);
        match (name, value) {
            (Some(nm), Some(v)) if nm.kind() == "identifier" => {
                self.bind_in(text(self.src, nm), span, Bind::Plain(v));
            }
            (Some(nm), Some(v)) if nm.kind() == "object_pattern" => {
                self.bind_object_pattern(nm, v, span);
            }
            (Some(nm), _) => self.bind_opaque(nm, span),
            _ => {}
        }
    }

    /// The scope a variable declarator's names live in: a TypeScript `var` the function, a `let` or
    /// `const` the enclosing block; a C# local the enclosing block from the declarator on, a field
    /// the whole class body.
    // frob:ticket 01M9NB94X3WXSGDAAFDAEWDCSE
    // frob:ticket 01M9NB9K7VT8WJYVGQ5CNFJ9K7
    fn declarator_span(&self, n: Node<'t>) -> Span {
        if self.csharp() {
            return Self::csharp_span(n, n.start_byte());
        }
        let is_var = n
            .parent()
            .is_some_and(|d| d.kind() == "variable_declaration");
        let scopes = if is_var {
            FUNCTION_SCOPES
        } else {
            BLOCK_SCOPES
        };
        enclosing(n, scopes).map_or_else(Span::file, |s| node_span(s, s.start_byte()))
    }

    /// The scope of a C# name declared at `n`, visible from `from`: the enclosing block (or loop,
    /// `using`, switch section) after `from`, a class member throughout its class body.
    // frob:ticket 01M9NB9K7VT8WJYVGQ5CNFJ9K7
    fn csharp_span(n: Node<'t>, from: usize) -> Span {
        match enclosing(n, CSHARP_SCOPES) {
            Some(s) if matches!(s.kind(), "declaration_list" | "compilation_unit") => {
                node_span(s, s.start_byte())
            }
            Some(s) => node_span(s, from),
            None => Span::file(),
        }
    }

    /// The function a parameter node belongs to (its list sits in the function).
    // frob:ticket 01M9NB94X3WXSGDAAFDAEWDCSE
    fn parameter_scope(n: Node<'t>) -> Node<'t> {
        n.parent().and_then(|p| p.parent()).unwrap_or(n)
    }

    /// `x = v`: the declaration of `x` in scope may no longer denote its first value.
    // frob:ticket 01M9NB94X3WXSGDAAFDAEWDCSE
    fn collect_assignment(&mut self, n: Node<'t>) {
        let Some(l) = n.child_by_field_name("left") else {
            return;
        };
        self.note_assigned(n, l);
    }

    /// Queues an assignment to each plain name of the target `l` (never `a.b` or `a[i]`).
    // frob:ticket 01M9NB94X3WXSGDAAFDAEWDCSE
    fn note_assigned(&mut self, at: Node<'t>, l: Node<'t>) {
        let mut names = Vec::new();
        if l.kind() == "identifier" || l.kind().ends_with("pattern") {
            idents(self.src, l, &mut names);
        }
        for x in names {
            self.assigns.push((at, x));
        }
    }

    /// `for (const k in o)` declares `k` in the loop (a `var`, in the function); `for (k in o)` assigns it.
    // frob:ticket 01M9NB94X3WXSGDAAFDAEWDCSE
    fn collect_for_in(&mut self, n: Node<'t>) {
        let Some(l) = n.child_by_field_name("left") else {
            return;
        };
        match n.child_by_field_name("kind") {
            Some(k) if text(self.src, k) == "var" => {
                let span = enclosing(n, FUNCTION_SCOPES)
                    .map_or_else(Span::file, |s| node_span(s, s.start_byte()));
                self.bind_opaque(l, span);
            }
            Some(_) => self.bind_opaque(l, node_span(n, n.start_byte())),
            None => self.note_assigned(n, l),
        }
    }

    /// C# `foreach (var x in xs)` declares `x` in the loop.
    // frob:ticket 01M9NB9K7VT8WJYVGQ5CNFJ9K7
    fn collect_foreach(&mut self, n: Node<'t>) {
        if let Some(nm) = n
            .child_by_field_name("name")
            .or_else(|| n.child_by_field_name("left"))
        {
            self.bind_opaque(nm, node_span(n, n.start_byte()));
        }
    }

    /// JavaScript parameters are bare patterns (`function f(fs, { a }, b = 1)`) of the function.
    // frob:ticket 01M9NB94X3WXSGDAAFDAEWDCSE
    fn collect_bare_parameters(&mut self, n: Node<'t>) {
        let Some(f) = n.parent() else {
            return;
        };
        for p in named(n) {
            if matches!(
                p.kind(),
                "identifier"
                    | "assignment_pattern"
                    | "rest_pattern"
                    | "object_pattern"
                    | "array_pattern"
            ) {
                self.bind_opaque(p, node_span(f, f.start_byte()));
            }
        }
    }

    /// A C# `catch (E e)` name (in its clause) or pattern/`out` variable (in its block, from here).
    // frob:ticket 01M9NB9K7VT8WJYVGQ5CNFJ9K7
    fn collect_csharp_name(&mut self, n: Node<'t>) {
        let span = if n.kind() == "catch_declaration" {
            let clause = n.parent().unwrap_or(n);
            node_span(clause, clause.start_byte())
        } else {
            Self::csharp_span(n, n.start_byte())
        };
        let name = if n.kind() == "catch_declaration" {
            n.child_by_field_name("name")
        } else {
            Some(n)
        };
        if let Some(nm) = name {
            self.bind_in(text(self.src, nm), span, Bind::Opaque);
        }
    }

    /// A function, class, local function or type name binds in the block (class body, namespace) that holds it.
    // frob:ticket 01M9NB94X3WXSGDAAFDAEWDCSE
    // frob:ticket 01M9NB9K7VT8WJYVGQ5CNFJ9K7
    fn collect_named_declaration(&mut self, n: Node<'t>) {
        let Some(nm) = n.child_by_field_name("name") else {
            return;
        };
        if !matches!(nm.kind(), "identifier" | "type_identifier") {
            return;
        }
        let scopes = if self.csharp() {
            CSHARP_SCOPES
        } else {
            BLOCK_SCOPES
        };
        let span = enclosing(n, scopes).map_or_else(Span::file, |s| node_span(s, s.start_byte()));
        self.bind_in(text(self.src, nm), span, Bind::Opaque);
    }

    /// Binds `name` to the declared type `ty` inside `span` only (`dynamic` binds [`Bind::Dynamic`]).
    // frob:ticket 01M64VBRNZ32N2JR6EYVVKBEKG
    // frob:ticket 01M9NB9K7VT8WJYVGQ5CNFJ9K7
    fn bind_declared(&mut self, span: Span, name: &str, ty: Node<'t>) {
        let bind = if text(self.src, ty) == "dynamic" {
            Bind::Dynamic
        } else {
            Bind::Type(ty)
        };
        tracing::debug!(name, ty = text(self.src, ty), "lookups: typed binding");
        self.bind_in(name, span, bind);
    }

    /// A parameter with a declared type (C# `HttpClient c`, TypeScript `app: Express`) is a value of that type inside its function.
    // frob:ticket 01M64VBRNZ32N2JR6EYVVKBEKG
    fn bind_typed_parameter(&mut self, n: Node<'t>) {
        let (Some(name), Some(ty)) = (
            n.child_by_field_name("name")
                .or_else(|| n.child_by_field_name("pattern")),
            n.child_by_field_name("type"),
        ) else {
            return;
        };
        // a parameter list sits in its function (method, constructor, lambda, local function)
        let scope = Self::parameter_scope(n);
        // TypeScript wraps the type in a `type_annotation`
        let ty = if ty.kind() == "type_annotation" {
            match named(ty).first() {
                Some(t) => *t,
                None => return,
            }
        } else {
            ty
        };
        if name.kind() == "identifier" {
            let name = text(self.src, name).to_owned();
            self.bind_declared(node_span(scope, scope.start_byte()), &name, ty);
        }
    }

    /// A C# declaration with an explicit (non-`var`) type binds its names to that type in its block (after the declarator) or class body.
    // frob:ticket 01M64VBRNZ32N2JR6EYVVKBEKG
    // frob:ticket 01M9NB9K7VT8WJYVGQ5CNFJ9K7
    fn bind_typed_declaration(&mut self, n: Node<'t>) {
        let Some(ty) = n.child_by_field_name("type") else {
            return;
        };
        if text(self.src, ty) == "var" {
            return;
        }
        for d in named(n)
            .into_iter()
            .filter(|c| c.kind() == "variable_declarator")
        {
            if let Some(nm) = d.child_by_field_name("name") {
                let name = text(self.src, nm).to_owned();
                self.bind_declared(Self::csharp_span(d, d.start_byte()), &name, ty);
            }
        }
    }

    /// A C# property is a value of its declared type throughout its class body.
    // frob:ticket 01M64VBRNZ32N2JR6EYVVKBEKG
    fn bind_typed_property(&mut self, n: Node<'t>) {
        if let (Some(ty), Some(nm), Some(scope)) = (
            n.child_by_field_name("type"),
            n.child_by_field_name("name"),
            n.parent(),
        ) {
            let name = text(self.src, nm).to_owned();
            self.bind_declared(node_span(scope, scope.start_byte()), &name, ty);
        }
    }

    /// The `import(..)` call whose `.then(cb)` callback is the inline function `f` (its first parameter is the module).
    // frob:ticket 01M67HFSK2YWDBR37W8NTP5BXK
    fn then_import_call(&self, f: Node<'t>) -> Option<Node<'t>> {
        if self.csharp()
            || !matches!(
                f.kind(),
                "arrow_function" | "function_expression" | "function"
            )
        {
            return None;
        }
        let call = f.parent()?.parent()?;
        let (callee, import) = then_callee(self.src, call)?;
        (Self::args(call).first().map(Node::id) == Some(f.id())).then_some(())?;
        tracing::trace!(
            callee = text(self.src, callee),
            "lookups: inline then callback"
        );
        Some(import)
    }

    /// Binds the first parameter of the `.then` callback `f` to the module `import` loads, inside `f` only.
    // frob:ticket 01M67HFSK2YWDBR37W8NTP5BXK
    fn collect_then_callback(&mut self, f: Node<'t>, import: Node<'t>) {
        let src = self.src;
        let module = Self::args(import)
            .first()
            .map(|a| resolve_name(&self.fold(*a, 0)));
        let literal_module = match module {
            Some(Resolved::Literal(m)) => Some(m),
            _ => None,
        };
        let params = f
            .child_by_field_name("parameters")
            .or_else(|| f.child_by_field_name("parameter"));
        let mut rest = Vec::new();
        if let Some(p) = params {
            let all = if p.kind() == "formal_parameters" {
                named(p)
            } else {
                vec![p]
            };
            for (i, param) in all.into_iter().enumerate() {
                let target = param
                    .child_by_field_name("pattern")
                    .or_else(|| param.child_by_field_name("name"))
                    .unwrap_or(param);
                if i > 0 {
                    rest.push(param);
                    continue;
                }
                tracing::debug!(
                    kind = target.kind(),
                    module = literal_module.as_deref().unwrap_or("<computed>"),
                    "lookups: then callback parameter bound to module"
                );
                match target.kind() {
                    "identifier" => {
                        let bind = literal_module
                            .clone()
                            .map_or(Bind::Plain(import), Bind::Import);
                        self.bind_scoped(f, text(src, target), bind);
                    }
                    "object_pattern" => {
                        self.bind_pattern_scoped(f, target, import, literal_module.as_deref());
                    }
                    _ => {}
                }
            }
        }
        for param in rest {
            self.collect(param);
        }
        if let Some(b) = f.child_by_field_name("body") {
            self.collect(b);
        }
    }

    /// Binds each name of the callback pattern `({ a, k: b })` as a member of the module, inside `f` only.
    fn bind_pattern_scoped(
        &mut self,
        f: Node<'t>,
        pattern: Node<'t>,
        import: Node<'t>,
        module: Option<&str>,
    ) {
        let src = self.src;
        let member = |key: &str| match module {
            Some(m) => Bind::Import(format!("{m}.{key}")),
            None => Bind::Member(import, key.to_owned()),
        };
        for p in named(pattern) {
            match p.kind() {
                "shorthand_property_identifier_pattern" => {
                    let k = text(src, p);
                    self.bind_scoped(f, k, member(k));
                }
                "pair_pattern" => {
                    if let (Some(k), Some(val)) =
                        (p.child_by_field_name("key"), p.child_by_field_name("value"))
                        && val.kind() == "identifier"
                    {
                        let key = text(src, k).trim_matches(['"', '\'']);
                        self.bind_scoped(f, text(src, val), member(key));
                    }
                }
                _ => {}
            }
        }
    }

    /// Binds each name of `const { a, k: b } = v` as a member of `v`, over `span`.
    // frob:ticket 01M9NB94X3WXSGDAAFDAEWDCSE
    fn bind_object_pattern(&mut self, pattern: Node<'t>, v: Node<'t>, span: Span) {
        let src = self.src;
        for p in named(pattern) {
            match p.kind() {
                "shorthand_property_identifier_pattern" => {
                    let k = text(src, p).to_owned();
                    self.bind_in(&k.clone(), span, Bind::Member(v, k));
                }
                "pair_pattern" => {
                    if let (Some(k), Some(val)) =
                        (p.child_by_field_name("key"), p.child_by_field_name("value"))
                        && val.kind() == "identifier"
                    {
                        let key = text(src, k).to_owned();
                        self.bind_in(text(src, val), span, Bind::Member(v, key));
                    } else if let Some(val) = p.child_by_field_name("value") {
                        self.bind_opaque(val, span);
                    }
                }
                "object_assignment_pattern" | "rest_pattern" => self.bind_opaque(p, span),
                _ => {}
            }
        }
    }

    fn collect_import(&mut self, n: Node<'t>) {
        let src = self.src;
        let Some(source) = n.child_by_field_name("source") else {
            return;
        };
        let Resolved::Literal(module) = resolve_name(&self.fold(source, 0)) else {
            return;
        };
        for clause in named(n).into_iter().filter(|c| c.kind() == "import_clause") {
            for part in named(clause) {
                match part.kind() {
                    "identifier" => self.bind_file(text(src, part), Bind::Import(module.clone())),
                    "namespace_import" => {
                        for id in named(part) {
                            self.bind_file(text(src, id), Bind::Import(module.clone()));
                        }
                    }
                    "named_imports" => {
                        for spec in named(part) {
                            let (Some(nm), local) = (
                                spec.child_by_field_name("name"),
                                spec.child_by_field_name("alias"),
                            ) else {
                                continue;
                            };
                            let member = text(src, nm).trim_matches(['"', '\'']).to_owned();
                            let local =
                                local.map_or_else(|| member.clone(), |a| text(src, a).to_owned());
                            self.bind_file(&local, Bind::Import(format!("{module}.{member}")));
                        }
                    }
                    _ => {}
                }
            }
        }
    }

    /// `import fs = require("fs")`.
    fn collect_import_require(&mut self, n: Node<'t>) {
        let (Some(id), Some(source)) = (
            named(n).into_iter().find(|c| c.kind() == "identifier"),
            n.child_by_field_name("source"),
        ) else {
            return;
        };
        if let Resolved::Literal(module) = resolve_name(&self.fold(source, 0)) {
            let local = text(self.src, id).to_owned();
            self.bind_file(&local, Bind::Import(module));
        }
    }

    /// C# `using Ns;`, `using static T;`, `using A = X.Y;` (and their `global` forms).
    fn collect_using(&mut self, n: Node<'t>) {
        let alias = n.child_by_field_name("name");
        let Some(target) = named(n)
            .into_iter()
            .rev()
            .find(|c| alias.is_none_or(|a| a.id() != c.id()))
        else {
            return;
        };
        let spelled: String = text(self.src, target).split_whitespace().collect();
        let target = spelled
            .strip_prefix("global::")
            .unwrap_or(&spelled)
            .to_owned();
        if let Some(a) = alias {
            let local = text(self.src, a).to_owned();
            self.bind_file(&local, Bind::Import(target));
        } else if text(self.src, n)
            .split_whitespace()
            .take(3)
            .any(|w| w == "static")
        {
            self.static_usings.push(target);
        } else {
            self.usings.push(target);
        }
    }

    // ---- folding names to static values ------------------------------------------------------

    /// The static value of a name expression, as a gob-ir constant.
    fn fold(&self, n: Node<'t>, depth: usize) -> ConstValue {
        if depth > MAX_DEPTH {
            return ConstValue::Unknown;
        }
        let d = depth + 1;
        match n.kind() {
            "parenthesized_expression"
            | "as_expression"
            | "non_null_expression"
            | "satisfies_expression" => named(n)
                .first()
                .map_or(ConstValue::Unknown, |c| self.fold(*c, d)),
            "binary_expression" => {
                let plus = n
                    .child_by_field_name("operator")
                    .is_some_and(|o| text(self.src, o) == "+");
                match (
                    plus,
                    n.child_by_field_name("left"),
                    n.child_by_field_name("right"),
                ) {
                    (true, Some(l), Some(r)) => concat(&self.fold(l, d), &self.fold(r, d)),
                    _ => ConstValue::Unknown,
                }
            }
            "identifier" => match self.only(n, text(self.src, n)) {
                Some(Bind::Plain(v)) => self.fold(*v, d),
                _ => ConstValue::Unknown,
            },
            "string" | "template_string" => self.fold_ts_string(n),
            "string_literal"
            | "verbatim_string_literal"
            | "interpolated_string_expression"
            | "raw_string_literal" => self.fold_cs_string(n),
            _ => ConstValue::Unknown,
        }
    }

    fn fold_ts_string(&self, n: Node<'_>) -> ConstValue {
        let mut s = String::new();
        for p in named(n) {
            match p.kind() {
                "string_fragment" => s.push_str(text(self.src, p)),
                _ => return ConstValue::Fragments(vec![Fragment::Unknown]),
            }
        }
        literal(s)
    }

    fn fold_cs_string(&self, n: Node<'_>) -> ConstValue {
        let t = text(self.src, n);
        let partial = || ConstValue::Fragments(vec![Fragment::Unknown]);
        if let Some(body) = t.strip_prefix("@\"").and_then(|r| r.strip_suffix('"')) {
            return literal(body.replace("\"\"", "\""));
        }
        if let Some(body) = t.strip_prefix("$\"").and_then(|r| r.strip_suffix('"')) {
            return if body.contains(['{', '\\']) {
                partial()
            } else {
                literal(body)
            };
        }
        match t.strip_prefix('"').and_then(|r| r.strip_suffix('"')) {
            Some(body) if !body.contains('\\') && n.kind() == "string_literal" => literal(body),
            _ => partial(),
        }
    }

    /// The name argument `arg` as a path segment: its literal, or [`COMPUTED`].
    fn name_of(&self, arg: Node<'t>) -> String {
        match resolve_name(&self.fold(arg, 0)) {
            Resolved::Literal(s) => s,
            Resolved::Unresolved(gap) => {
                tracing::debug!(?gap, "lookups: computed lookup name");
                COMPUTED.to_owned()
            }
        }
    }

    // ---- resolving expressions to paths ------------------------------------------------------

    /// True when `name`, unbound by the program, denotes an ambient global or type.
    fn ambient(&self, name: &str) -> bool {
        if self.csharp() {
            name.chars().next().is_some_and(char::is_uppercase)
        } else {
            TS_GLOBALS.contains(&name)
        }
    }

    /// The call arguments of a call-like node, unwrapping C# `argument` nodes.
    fn args(call: Node<'t>) -> Vec<Node<'t>> {
        let Some(a) = call.child_by_field_name("arguments") else {
            return Vec::new();
        };
        named(a)
            .into_iter()
            .filter_map(|x| {
                if x.kind() == "argument" {
                    named(x).last().copied()
                } else {
                    Some(x)
                }
            })
            .collect()
    }

    /// The dotted path an expression denotes and whether a lookup primitive produced it.
    // frob:ticket 01M9P03NJBW92ADG6RZ4Y596SK
    fn resolve(&self, e: Node<'t>, depth: usize) -> Option<(String, bool)> {
        if depth > MAX_DEPTH {
            return None;
        }
        let d = depth + 1;
        match e.kind() {
            "parenthesized_expression"
            | "await_expression"
            | "as_expression"
            | "non_null_expression"
            | "satisfies_expression"
            | "nullable_type"
            | "generic_type"
            | "generic_name" => self.resolve(*named(e).first()?, d),
            "identifier" | "type_identifier" | "shorthand_property_identifier" => {
                let name = text(self.src, e);
                match self.lookup(e, name) {
                    Found::Unbound => self.ambient(name).then(|| (name.to_owned(), false)),
                    Found::Bound(all) => merge(all.into_iter().map(|b| self.resolve_bind(b, d))),
                }
            }
            // a value built by `new T(..)` is a `T`: its methods resolve as `T.method`
            "new_expression" => self.resolve(e.child_by_field_name("constructor")?, d),
            "object_creation_expression" => self.resolve(e.child_by_field_name("type")?, d),
            "qualified_name" => {
                let (p, dy) = self.resolve(e.child_by_field_name("qualifier")?, d)?;
                Some((
                    format!("{p}.{}", text(self.src, e.child_by_field_name("name")?)),
                    dy,
                ))
            }
            "alias_qualified_name" => {
                let alias = text(self.src, e.child_by_field_name("alias")?);
                let name = e.child_by_field_name("name")?;
                (alias == "global").then(|| (text(self.src, name).to_owned(), false))
            }
            "member_expression" => {
                let (p, dy) = self.resolve(e.child_by_field_name("object")?, d)?;
                // `f.call(..)`, `f.apply(..)` and `f.bind(..)` run (or hand out) `f` itself
                // frob:ticket 01M9P03NJBW92ADG6RZ4Y596SK
                if !self.csharp()
                    && e.parent().is_some_and(|c| {
                        c.kind() == "call_expression"
                            && c.child_by_field_name("function").map(|f| f.id()) == Some(e.id())
                    })
                    && matches!(
                        text(self.src, e.child_by_field_name("property")?),
                        "call" | "apply" | "bind"
                    )
                {
                    return Some((p, dy));
                }
                Some((
                    format!("{p}.{}", text(self.src, e.child_by_field_name("property")?)),
                    dy,
                ))
            }
            // `this._c`: the field `_c` of the enclosing class
            "member_access_expression"
                if self.csharp()
                    && e.child_by_field_name("expression")
                        .is_some_and(|x| x.kind() == "this") =>
            {
                self.resolve(e.child_by_field_name("name")?, d)
            }
            "member_access_expression" => {
                let (p, dy) = self.resolve(e.child_by_field_name("expression")?, d)?;
                Some((
                    format!("{p}.{}", text(self.src, e.child_by_field_name("name")?)),
                    dy,
                ))
            }
            "subscript_expression" => {
                let index = e.child_by_field_name("index")?;
                if index.kind() == "number" {
                    return None;
                }
                let (p, _) = self.resolve(e.child_by_field_name("object")?, d)?;
                Some((format!("{p}.{}", self.name_of(index)), true))
            }
            "typeof_expression" => {
                let t = e.child_by_field_name("type")?;
                Some((text(self.src, t).split_whitespace().collect(), false))
            }
            "call_expression" => self.resolve_ts_call(e, d),
            "invocation_expression" => self.resolve_cs_call(e, d),
            _ => None,
        }
    }

    /// The path one binding of a name denotes (`None` for a binding nothing is known about).
    // frob:ticket 01M9NB94X3WXSGDAAFDAEWDCSE
    fn resolve_bind(&self, b: Option<&Bind<'t>>, d: usize) -> Option<(String, bool)> {
        match b? {
            Bind::Import(p) => Some((p.clone(), false)),
            Bind::Member(v, key) => {
                let (p, dy) = self.resolve(*v, d)?;
                Some((format!("{p}.{key}"), dy))
            }
            Bind::Plain(v) => self.resolve(*v, d),
            Bind::Type(t) => self.resolve(*t, d),
            Bind::Dynamic => Some((COMPUTED.to_owned(), true)),
            Bind::Opaque => None,
        }
    }

    /// `require(n)`, `import(n)` and `Reflect.get(o, n)`.
    // frob:ticket 01M9P03NJBW92ADG6RZ4Y596SK
    fn resolve_ts_call(&self, call: Node<'t>, d: usize) -> Option<(String, bool)> {
        let f = unwrap_expr(call.child_by_field_name("function")?);
        // an alias of `require`, `(require as any)(..)`, `createRequire(..)(..)`
        // frob:ticket 01M9P03NJBW92ADG6RZ4Y596SK
        let Some(callee) = self.lookup_callee(f, d) else {
            // calling an imported factory (`const app = express()`) builds a value of that module
            if f.kind() == "identifier"
                && let Found::Bound(all) = self.lookup(f, text(self.src, f))
            {
                return merge(all.into_iter().map(|b| match b {
                    Some(Bind::Import(_)) => self.resolve_bind(b, d),
                    Some(Bind::Plain(v)) if v.kind() == "call_expression" => {
                        self.resolve_bind(b, d)
                    }
                    _ => None,
                }));
            }
            return None;
        };
        let prim = primitive(self.lang, &callee)?;
        let args = Self::args(call);
        let name = self.name_of(*args.get(prim.name_arg)?);
        match (prim.kind, prim.object_arg) {
            (LookupKind::Attribute, Some(o)) => {
                let (p, _) = self.resolve(*args.get(o)?, d)?;
                Some((format!("{p}.{name}"), true))
            }
            _ => Some((name, true)),
        }
    }

    /// The lookup primitive a call's callee `f` denotes, spelled as the primitive table has it: a
    /// bare `require` / `import` / `Reflect.get`, a name bound to one (`const m = require`),
    /// `process.mainModule.require`, `module.require` or a `createRequire(..)` result.
    // frob:ticket 01M9P03NJBW92ADG6RZ4Y596SK
    fn lookup_callee(&self, f: Node<'t>, d: usize) -> Option<String> {
        if d > MAX_DEPTH {
            return None;
        }
        let f = unwrap_expr(f);
        match f.kind() {
            "import" => Some("import".to_owned()),
            "identifier" => match self.lookup(f, text(self.src, f)) {
                Found::Unbound => Some(text(self.src, f).to_owned()),
                Found::Bound(_) => match self.only(f, text(self.src, f)) {
                    Some(Bind::Plain(v)) => self.lookup_callee(*v, d + 1),
                    _ => None,
                },
            },
            "member_expression" => {
                // type assertions and non-null marks do not change what is reached:
                // `process.mainModule!.require`, `(module.constructor as any)._load`
                // frob:ticket 01M9P4T3XJNKETCRSZ34WM44TW
                let spelled = spelled_chain(self.src, f);
                Some(match spelled.as_str() {
                    "process.mainModule.require"
                    | "module.constructor._load"
                    | "module.constructor.prototype.require"
                    | "module.require"
                    | "require.main.require"
                    | "globalThis.require"
                    | "global.require" => "require".to_owned(),
                    _ => spelled,
                })
            }
            "call_expression" => {
                let g = f.child_by_field_name("function")?;
                let (path, _) = self.resolve(g, d + 1)?;
                (normalize(path, false) == "module.createRequire").then(|| "require".to_owned())
            }
            _ => None,
        }
    }

    /// True when identifier `n` stands where a function value can be handed on: an argument, an
    /// array element, an object property value, a class field initializer, an assigned or returned
    /// value, a branch of a conditional (`setTimeout(exec, 1)`, `[exec]`, `{ run: exec }`).
    // frob:ticket 01M9P03NJBW92ADG6RZ4Y596SK
    fn is_value_position(n: Node<'_>) -> bool {
        let Some(p) = n.parent() else { return false };
        let field = |name: &str| p.child_by_field_name(name).map(|x| x.id()) == Some(n.id());
        match p.kind() {
            "arguments"
            | "array"
            | "spread_element"
            | "return_statement"
            | "parenthesized_expression"
            | "as_expression"
            | "non_null_expression"
            | "satisfies_expression" => true,
            "object" => n.kind() == "shorthand_property_identifier",
            "pair" | "public_field_definition" | "field_definition" => field("value"),
            "assignment_expression" => field("right"),
            "arrow_function" => field("body"),
            "ternary_expression" => field("consequence") || field("alternative"),
            _ => false,
        }
    }

    /// `Type.GetType(n)`, `Assembly.Load(n)` and the reflection methods `t.GetMethod(n)`.
    fn resolve_cs_call(&self, call: Node<'t>, d: usize) -> Option<(String, bool)> {
        let f = call.child_by_field_name("function")?;
        let spelled: String = text(self.src, f).split_whitespace().collect();
        let short = spelled
            .strip_prefix("System.Reflection.")
            .or_else(|| spelled.strip_prefix("System."))
            .unwrap_or(&spelled);
        let args = Self::args(call);
        let (prim, receiver) = match primitive(self.lang, short) {
            Some(p) => (p, None),
            None if f.kind() == "member_access_expression" => {
                let member = text(self.src, f.child_by_field_name("name")?);
                (
                    primitive(self.lang, &format!(".{member}"))?,
                    f.child_by_field_name("expression"),
                )
            }
            None => return None,
        };
        let name = self.name_of(*args.get(prim.name_arg)?);
        match (prim.kind, receiver) {
            (LookupKind::Attribute, Some(r)) => {
                // an instance of unknown origin (`o.GetType().GetMethod(n)`) still reflects:
                // report the lookup as computed rather than dropping the chain
                // frob:ticket 01M64ZYSNAWWBYFVHEC10TMK06
                let Some((p, _)) = self.resolve(r, d) else {
                    tracing::debug!(
                        line = call.start_position().row + 1,
                        "lookups: reflection on a value of unknown origin"
                    );
                    return Some((COMPUTED.to_owned(), true));
                };
                Some((format!("{p}.{name}"), true))
            }
            (LookupKind::Attribute, None) => None,
            _ => Some((name, true)),
        }
    }

    // ---- emitting ----------------------------------------------------------------------------

    /// The paths a resolved `path` may name: itself, and for C# every namespace it may sit in.
    fn candidates(&self, path: &str) -> Vec<String> {
        if !self.csharp() || path.is_empty() {
            return vec![path.to_owned()];
        }
        let mut out = vec![path.to_owned()];
        if path.starts_with("System.") || path.starts_with("Microsoft.") {
            return out;
        }
        for ns in self
            .usings
            .iter()
            .map(String::as_str)
            .chain(IMPLICIT_USINGS.iter().copied())
        {
            out.push(format!("{ns}.{path}"));
        }
        // `using static System.IO.File; ReadAllText(p)`
        for ty in &self.static_usings {
            out.push(format!("{ty}.{path}"));
        }
        out.dedup();
        out
    }

    fn emit(&mut self, e: Node<'t>, call: bool) {
        let Some((path, dynamic)) = self.resolve(e, 0) else {
            return;
        };
        let (path, computed) = known_prefix(path);
        let path = normalize(path, self.csharp());
        if path.is_empty() && !computed {
            return;
        }
        tracing::debug!(line = e.start_position().row + 1, %path, computed, dynamic, "lookups: resolved use");
        self.push_uses(e, &path, call, dynamic, computed);
    }

    /// Records one [`PathUse`] per candidate spelling of `path` at expression `e`.
    fn push_uses(&mut self, e: Node<'t>, path: &str, call: bool, dynamic: bool, computed: bool) {
        let external_root = self.csharp() && path.starts_with("System.");
        for path in self.candidates(path) {
            self.out.push(PathUse {
                offset: e.start_byte(),
                line: u32::try_from(e.start_position().row + 1).unwrap_or(u32::MAX),
                spelled: text(self.src, e).split_whitespace().collect(),
                path,
                call,
                dynamic,
                external_root,
                computed,
                wildcards: Vec::new(),
                maybe: false,
            });
        }
    }

    /// `import('m').then(cb)` with a callback that is not an inline function: `m` reaches code that cannot be followed.
    // frob:ticket 01M67HFSK2YWDBR37W8NTP5BXK
    fn emit_opaque_then(&mut self, call: Node<'t>) {
        let Some((_, import)) = then_callee(self.src, call) else {
            return;
        };
        let inline = Self::args(call).first().is_some_and(|a| {
            matches!(
                a.kind(),
                "arrow_function" | "function_expression" | "function"
            )
        });
        if self.csharp() || inline {
            return;
        }
        let Some((module, _)) = self.resolve(import, 0) else {
            return;
        };
        let path = normalize(module, false);
        tracing::debug!(%path, "lookups: then callback is not inline, module use is unresolved");
        self.push_uses(call, &path, false, true, true);
    }

    /// Calls that reach a capability without naming it as the callee: `(0, eval)(s)` calls the
    /// last operand of the comma expression, and `setTimeout("code", ..)` / `setInterval("code",
    /// ..)` with a string evaluates it as code. A shadowed `setTimeout` is not the global.
    // frob:ticket 01M9P4T3XJNKETCRSZ34WM44TW
    fn emit_indirect_callee(&mut self, call: Node<'t>) {
        if self.csharp() {
            return;
        }
        if let Some(target) = sequence_callee(call) {
            self.emit(target, true);
            return;
        }
        let Some(f) = call.child_by_field_name("function") else {
            return;
        };
        let f = unwrap_expr(f);
        let name = text(self.src, f);
        if f.kind() == "identifier"
            && matches!(name, "setTimeout" | "setInterval" | "setImmediate")
            && matches!(self.lookup(f, name), Found::Unbound)
            && Self::args(call).first().is_some_and(|a| {
                matches!(
                    unwrap_expr(*a).kind(),
                    "string" | "template_string" | "binary_expression"
                )
            })
        {
            tracing::debug!(%name, "lookups: a timer given a string evaluates it");
            self.push_uses(call, "eval", true, false, false);
        }
    }

    /// `fs.readSync(0, ..)` reads standard input and `fs.writeSync(1 | 2, ..)` writes standard output or error: a call
    /// on a literal descriptor 0, 1 or 2 is also a use of the matching `process.<stream>` path. Any other descriptor
    /// (a variable, a file) is left to the `fs` rows.
    // frob:ticket 01MAF11STKN75KN4XPHYJDQTYD
    fn emit_fd_stdio(&mut self, call: Node<'t>) {
        if self.csharp() {
            return;
        }
        let Some(f) = call.child_by_field_name("function") else {
            return;
        };
        let Some((path, _)) = self.resolve(f, 0) else {
            return;
        };
        let path = normalize(path, false);
        let Some(fd) = Self::args(call)
            .first()
            .map(|a| text(self.src, unwrap_expr(*a)))
        else {
            return;
        };
        let stream = match (path.as_str(), fd) {
            ("fs.readSync" | "fs.readFileSync", "0" | "'/dev/stdin'" | "\"/dev/stdin\"") => {
                "process.stdin"
            }
            ("fs.writeSync", "1") => "process.stdout",
            ("fs.writeSync", "2") => "process.stderr",
            // a descriptor that is not a literal number may be 0, 1 or 2 at run time: a May use, so a grant that
            // forbids the stream cannot pass over it unseen (fail closed)
            ("fs.writeSync" | "fs.readSync", d) if d.parse::<u32>().is_err() => {
                let stream = if path == "fs.readSync" {
                    "process.stdin"
                } else {
                    "process.stdout"
                };
                tracing::debug!(%path, fd, stream, "lookups: a non-literal descriptor may be a standard stream");
                let at = self.out.len();
                self.push_uses(call, stream, true, false, false);
                for u in &mut self.out[at..] {
                    u.maybe = true;
                }
                return;
            }
            _ => return,
        };
        tracing::debug!(%path, fd, stream, "lookups: a literal standard descriptor");
        self.push_uses(call, stream, true, false, false);
    }

    // frob:ticket 01M9P03NJBW92ADG6RZ4Y596SK
    fn visit(&mut self, n: Node<'t>) {
        if n.kind() == "call_expression" {
            self.emit_opaque_then(n);
            self.emit_indirect_callee(n);
            self.emit_fd_stdio(n);
        }
        // a bound name called directly: `const { exec } = require("m"); exec(x)`
        if n.kind() == "identifier"
            && n.parent().is_some_and(|p| {
                matches!(p.kind(), "call_expression" | "invocation_expression")
                    && p.child_by_field_name("function").map(|f| f.id()) == Some(n.id())
            })
        {
            self.emit(n, true);
        }
        // a bound function handed on as a value: `setTimeout(exec, 1)`, `[exec]`, `{ run: exec }`
        // frob:ticket 01M9P03NJBW92ADG6RZ4Y596SK
        if !self.csharp()
            && matches!(n.kind(), "identifier" | "shorthand_property_identifier")
            && Self::is_value_position(n)
        {
            self.emit(n, false);
        }
        // `new T(..)` / `new ns.T(..)`: the constructed type is the callee
        match n.kind() {
            "new_expression" => {
                if let Some(c) = n.child_by_field_name("constructor") {
                    self.emit(c, true);
                }
            }
            "object_creation_expression" => {
                if let Some(t) = n.child_by_field_name("type") {
                    self.emit(t, true);
                }
            }
            // `[DllImport("lib")]`: the attribute type is the use, resolved through the usings
            "attribute" if self.csharp() => {
                if let Some(t) = n.child_by_field_name("name") {
                    self.emit(t, true);
                }
            }
            _ => {}
        }
        let lookup_form = matches!(
            n.kind(),
            "call_expression"
                | "invocation_expression"
                | "subscript_expression"
                | "member_expression"
                | "member_access_expression"
        );
        if lookup_form && let Some(parent) = n.parent() {
            let id = n.id();
            let is_callee = matches!(parent.kind(), "call_expression" | "invocation_expression")
                && parent.child_by_field_name("function").map(|f| f.id()) == Some(id);
            let is_object = matches!(
                parent.kind(),
                "member_expression" | "subscript_expression" | "member_access_expression"
            ) && parent
                .child_by_field_name("object")
                .or_else(|| parent.child_by_field_name("expression"))
                .map(|o| o.id())
                == Some(id);
            if is_callee {
                self.emit(n, true);
            } else if !is_object || (self.csharp() && n.kind() == "invocation_expression") {
                // a C# reflection chain (`Type.GetType(..).GetMethod(..).Invoke(..)`) resolves
                // through its inner call even though that call is the object of the next one
                self.emit(n, false);
            }
        } else if lookup_form {
            self.emit(n, false);
        }
        for k in named(n) {
            self.visit(k);
        }
    }
}

/// The path several possible bindings of one name agree on: none when no binding denotes a path,
/// that path when all do and agree, otherwise a computed use (the name may be any of them), never
/// a silent drop.
// frob:ticket 01M9NB94X3WXSGDAAFDAEWDCSE
fn merge(paths: impl Iterator<Item = Option<(String, bool)>>) -> Option<(String, bool)> {
    let all: Vec<Option<(String, bool)>> = paths.collect();
    let first = all.first()?.clone();
    if all.iter().all(|p| *p == first) {
        return first;
    }
    if all.iter().all(Option::is_none) {
        return None;
    }
    tracing::debug!("lookups: a name with several bindings is a computed use");
    Some((COMPUTED.to_owned(), true))
}

/// `n` with enclosing parentheses, type assertions and non-null marks peeled off.
/// A member chain spelled without whitespace, looking through parentheses, `as` casts and `!`
/// on each object (`(module.constructor as any)._load` is `module.constructor._load`).
// frob:ticket 01M9P4T3XJNKETCRSZ34WM44TW
fn spelled_chain(src: &str, n: Node<'_>) -> String {
    let n = unwrap_expr(n);
    if n.kind() == "member_expression"
        && let (Some(o), Some(p)) = (
            n.child_by_field_name("object"),
            n.child_by_field_name("property"),
        )
    {
        return format!("{}.{}", spelled_chain(src, o), text(src, p));
    }
    text(src, n).split_whitespace().collect()
}

/// The callee of `call` when it is a parenthesised comma expression, whose value is its last
/// operand: `(0, eval)(s)` calls `eval`.
// frob:ticket 01M9P4T3XJNKETCRSZ34WM44TW
fn sequence_callee(call: Node<'_>) -> Option<Node<'_>> {
    let f = unwrap_expr(call.child_by_field_name("function")?);
    if f.kind() != "sequence_expression" {
        return None;
    }
    let mut right = f.child_by_field_name("right").or_else(|| named(f).pop())?;
    while right.kind() == "sequence_expression" {
        right = right
            .child_by_field_name("right")
            .or_else(|| named(right).pop())?;
    }
    Some(unwrap_expr(right))
}

fn unwrap_expr(mut n: Node<'_>) -> Node<'_> {
    while matches!(
        n.kind(),
        "parenthesized_expression"
            | "as_expression"
            | "non_null_expression"
            | "satisfies_expression"
    ) {
        let Some(inner) = named(n).into_iter().next() else {
            break;
        };
        n = inner;
    }
    n
}

/// For `import(..).then(..)`, the `.then` member and the `import(..)` call it is called on.
fn then_callee<'t>(src: &str, call: Node<'t>) -> Option<(Node<'t>, Node<'t>)> {
    if call.kind() != "call_expression" {
        return None;
    }
    let f = call.child_by_field_name("function")?;
    if f.kind() != "member_expression" || text(src, f.child_by_field_name("property")?) != "then" {
        return None;
    }
    let mut o = f.child_by_field_name("object")?;
    while o.kind() == "parenthesized_expression" {
        o = *named(o).first()?;
    }
    let is_import = o.kind() == "call_expression"
        && o.child_by_field_name("function")
            .is_some_and(|c| c.kind() == "import");
    is_import.then_some((f, o))
}

/// A resolved path with the `node:` scheme and any global-object root dropped (`globalThis.fetch`
/// names `fetch`).
// frob:ticket 01M9P4T4E34GNJCHY345WVGGZ7
fn normalize(path: String, csharp: bool) -> String {
    if csharp {
        return path;
    }
    let path = path.strip_prefix("node:").unwrap_or(&path);
    match path.split_once('.') {
        // `window.open(u)` navigates; a bare `open` is the npm package, so keep the root
        Some((root, "open")) if GLOBAL_ROOTS.contains(&root) => "window.open".to_owned(),
        Some((root, rest)) if GLOBAL_ROOTS.contains(&root) => rest.to_owned(),
        _ => path.to_owned(),
    }
}

/// The identifiers bound by a pattern or parameter node.
fn idents(src: &str, n: Node<'_>, out: &mut Vec<String>) {
    match n.kind() {
        "identifier" | "shorthand_property_identifier_pattern" | "implicit_parameter" => {
            out.push(text(src, n).to_owned());
        }
        // `a = default`: only the target binds, never the default's names
        "assignment_pattern" | "object_assignment_pattern" => {
            if let Some(l) = n.child_by_field_name("left") {
                idents(src, l, out);
            }
        }
        _ => {
            for c in named(n) {
                idents(src, c, out);
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use crate::canon::path_uses;

    fn uses(lang: &str, src: &str) -> Vec<(String, bool)> {
        path_uses(lang, src)
            .into_iter()
            .map(|u| (u.path, u.computed))
            .collect()
    }

    fn has(u: &[(String, bool)], p: &str) -> bool {
        u.iter().any(|(x, _)| x == p)
    }

    // frob:tests crates/gob-symbols/src/lookups.rs::scan
    #[test]
    fn csharp_reflection_chain_and_dllimport_attribute_are_looked_up() {
        let chain = uses(
            "csharp",
            "using System;\nclass A { void G(){ Type.GetType(\"System.Diagnostics.Process\").GetMethod(\"Start\").Invoke(null, null); } }\n",
        );
        assert!(
            chain.iter().any(|(p, _)| p.contains("Process")),
            "{chain:?}"
        );
        let attr = uses(
            "csharp",
            "using System.Runtime.InteropServices;\nclass A { [DllImport(\"c\")] static extern int f(); }\n",
        );
        assert!(
            has(&attr, "System.Runtime.InteropServices.DllImport"),
            "{attr:?}"
        );
    }

    // frob:ticket 01M648G0HAPTHCHX4BKCFHG5QT
    // frob:tests crates/gob-symbols/src/lookups.rs::scan
    #[test]
    fn typescript_default_import_call_resolves_to_module_member() {
        let u = uses("typescript", "import cp from \"x\"; cp.exec(y);");
        assert!(has(&u, "x.exec"), "{u:?}");
    }

    // frob:tests crates/gob-symbols/src/lookups.rs::scan
    #[test]
    fn typescript_imports_resolve_to_module_paths() {
        for (src, want) in [
            (
                "import * as cp from \"child_process\"; cp.exec(x);",
                "child_process.exec",
            ),
            (
                "import { exec } from \"child_process\"; exec(x);",
                "child_process.exec",
            ),
            (
                "import { exec as r } from \"node:child_process\"; r(x);",
                "child_process.exec",
            ),
            ("import fs = require(\"fs\"); fs.rmSync(p);", "fs.rmSync"),
            (
                "const { exec } = require('child_process'); exec(x);",
                "child_process.exec",
            ),
            ("globalThis.fetch(u);", "fetch"),
            ("const h = process.env.HOME;", "process.env.HOME"),
            ("new WebSocket(u);", "WebSocket"),
        ] {
            assert!(
                has(&uses("typescript", src), want),
                "{src}: {:?}",
                uses("typescript", src)
            );
        }
    }

    // frob:ticket 01M67HFSK2YWDBR37W8NTP5BXK
    // frob:tests crates/gob-symbols/src/lookups.rs::scan
    #[test]
    fn dynamic_import_then_callback_binds_its_first_parameter() {
        let u = uses(
            "javascript",
            "import('child_process').then(m => m.exec(x));",
        );
        assert!(has(&u, "child_process.exec"), "{u:?}");
        let opaque = uses("javascript", "import('child_process').then(h);");
        assert!(opaque.iter().any(|(_, c)| *c), "{opaque:?}");
        let decoy = uses("javascript", "p.then(m => m.exec(x));");
        assert!(decoy.is_empty(), "{decoy:?}");
    }

    // frob:ticket 01M64VBRNZ32N2JR6EYVVKBEKG
    // frob:tests crates/gob-symbols/src/lookups.rs::scan
    #[test]
    fn csharp_typed_receivers_resolve_through_their_declared_type() {
        for src in [
            "using System.Net.Http; class C { void M(HttpClient c) { c.GetAsync(u); } }",
            "using System.Net.Http; class C { HttpClient c; void M() { this.c.GetAsync(u); } }",
            "using System.Net.Http; class C { void M() { HttpClient c = Make(); c.GetAsync(u); } }",
        ] {
            let u = uses("csharp", src);
            assert!(
                has(&u, "System.Net.Http.HttpClient.GetAsync"),
                "{src}: {u:?}"
            );
        }
        let dynamic = uses("csharp", "class C { void M(dynamic c) { c.GetAsync(u); } }");
        assert!(dynamic.iter().any(|(_, computed)| *computed), "{dynamic:?}");
    }

    // frob:ticket 01M64VBRNZ32N2JR6EYVVKBEKG
    // frob:tests crates/gob-symbols/src/lookups.rs::scan
    #[test]
    fn typescript_imported_factory_call_is_an_instance_of_its_module() {
        for src in [
            "import express from 'express'; const app = express(); app.listen(1);",
            "const express = require('express'); const app = express(); app.listen(1);",
        ] {
            let u = uses("typescript", src);
            assert!(has(&u, "express.listen"), "{src}: {u:?}");
        }
        let local = uses(
            "typescript",
            "function express() {} const app = express(); app.listen(1);",
        );
        assert!(!has(&local, "express.listen"), "{local:?}");
    }

    // frob:tests crates/gob-symbols/src/lookups.rs::scan
    #[test]
    fn typescript_local_names_shadow_ambient_ones() {
        for src in [
            "function fetch(u) { return u; } fetch(1);",
            "const fs = { readFile(p) { return p; } }; fs.readFile(p);",
            "function f(fs) { fs.readFile(p); }",
        ] {
            let u = uses("typescript", src);
            assert!(!has(&u, "fetch") && !has(&u, "fs.readFile"), "{src}: {u:?}");
        }
    }

    /// `(line, computed, maybe)` of each use of `path`.
    fn pairs(lang: &str, src: &str, path: &str) -> Vec<(u32, bool, bool)> {
        path_uses(lang, src)
            .into_iter()
            .filter(|u| u.path == path)
            .map(|u| (u.line, u.computed, u.maybe))
            .collect()
    }

    /// The distinct lines of plain (neither computed nor maybe) uses; asserts none is flagged.
    fn lines(got: &[(u32, bool, bool)]) -> Vec<u32> {
        assert!(got.iter().all(|&(_, c, m)| !c && !m), "{got:?}");
        let mut l: Vec<u32> = got.iter().map(|g| g.0).collect();
        l.dedup();
        l
    }

    // frob:ticket 01M9NB94X3WXSGDAAFDAEWDCSE
    // frob:tests crates/gob-symbols/src/lookups.rs::scan
    #[test]
    fn typescript_a_local_shadow_hides_only_its_own_scope() {
        let src = "import * as fs from 'fs';\n\
            function a() { fs.writeFileSync('x', 'y'); }\n\
            function b() { const fs = {}; fs.writeFileSync('x', 'y'); }\n\
            function c(fs) { fs.writeFileSync('x', 'y'); }\n\
            function d() { { const fs = 1; } fs.writeFileSync('x', 'y'); }\n\
            function e() { fs.writeFileSync('x', 'y'); const fs = 1; }\n";
        let got = pairs("typescript", src, "fs.writeFileSync");
        // a and d (the shadow is in a closed inner block) still resolve; b, c and e (a `const`
        // is hoisted over its whole block, so the early use hits it) are shadowed.
        assert_eq!(lines(&got), vec![2, 5], "{got:?}");
    }

    // frob:ticket 01M9NB94X3WXSGDAAFDAEWDCSE
    // frob:tests crates/gob-symbols/src/lookups.rs::scan
    #[test]
    fn typescript_a_reassigned_import_is_unresolved_not_dropped() {
        let src = "import * as fs from 'fs';\nfunction a() { fs = other(); fs.writeFileSync('x', 'y'); }\n";
        let u = path_uses("typescript", src);
        assert!(u.iter().any(|u| u.computed && u.path.is_empty()), "{u:?}");
    }

    // frob:ticket 01M9NB9K7VT8WJYVGQ5CNFJ9K7
    // frob:tests crates/gob-symbols/src/lookups.rs::scan
    #[test]
    fn csharp_a_local_named_like_a_type_hides_only_its_own_scope() {
        let src = "using System.IO;\nclass M {\n\
            void A() { File.WriteAllText(\"x\", \"y\"); }\n\
            void B() { var File = new { }; File.WriteAllText(\"x\", \"y\"); }\n\
            void C() { File.WriteAllText(\"x\", \"y\"); var File = 1; }\n\
            void D() { { var File = 1; } File.WriteAllText(\"x\", \"y\"); }\n}\n";
        let got = pairs("csharp", src, "System.IO.File.WriteAllText");
        assert_eq!(lines(&got), vec![3, 5, 6], "{got:?}");
    }

    // frob:ticket 01M9P03NJBW92ADG6RZ4Y596SK
    // frob:tests crates/gob-symbols/src/lookups.rs::scan
    #[test]
    fn typescript_aliased_functions_still_resolve_to_their_module_member() {
        let pre = "import * as cp from 'child_process';\nimport { exec, execFile } from 'child_process';\nimport { promisify } from 'util';\n";
        for body in [
            "cp.exec.call(null, x);",
            "cp.exec.apply(null, [x]);",
            "const b = cp.exec.bind(null); b(x);",
            "[exec].forEach(e => e(x));",
            "({ run: exec }).run(x);",
            "const o = { exec }; o.exec(x);",
            "class A { run = exec; }",
            "setTimeout(exec, 1);",
            "p.then(exec);",
            "promisify(exec)(x);",
            "promisify(execFile)(x);",
            "const f = cond ? exec : null;",
            "function g() { return exec; }",
        ] {
            let u = uses("typescript", &format!("{pre}{body}"));
            assert!(
                has(&u, "child_process.exec") || has(&u, "child_process.execFile"),
                "{body}: {u:?}"
            );
        }
    }

    // frob:ticket 01M9P03NJBW92ADG6RZ4Y596SK
    // frob:tests crates/gob-symbols/src/lookups.rs::scan
    #[test]
    fn typescript_aliased_require_resolves_its_module() {
        for src in [
            "const m = require; const cp = m('child_process'); cp.exec(x);",
            "const cp = (require as any)('child_process'); cp.exec(x);",
            "import { createRequire } from 'module'; const cp = createRequire(import.meta.url)('child_process'); cp.exec(x);",
            "import { createRequire } from 'node:module'; const r = createRequire(u); r('child_process').exec(x);",
            "import * as mod from 'module'; mod.createRequire(u)('child_process').exec(x);",
            "const cp = process.mainModule.require('child_process'); cp.exec(x);",
            "const cp = module.require('child_process'); cp.exec(x);",
        ] {
            let u = uses("typescript", src);
            assert!(has(&u, "child_process.exec"), "{src}: {u:?}");
        }
        let computed = uses(
            "typescript",
            "const m = require; function f(n) { return m(n); }",
        );
        assert!(computed.iter().any(|(_, c)| *c), "{computed:?}");
    }

    // frob:ticket 01M9P03NJBW92ADG6RZ4Y596SK
    // frob:tests crates/gob-symbols/src/lookups.rs::scan
    #[test]
    fn typescript_local_lookalike_names_are_not_the_module_member() {
        for src in [
            "function exec(x) {} setTimeout(exec, 1); [exec]; ({ run: exec });",
            "function f(exec) { return [exec]; } f(1);",
            "const o = { exec() {} }; o.exec.call(null, x);",
            "function require(x) { return x; } const m = require; m('child_process');",
            "function createRequire(u) { return u; } createRequire(u)('child_process');",
            "const cp = other.require('child_process'); cp.exec(x);",
            "const exec = 1; [exec];",
        ] {
            let u = uses("typescript", src);
            assert!(!has(&u, "child_process.exec"), "{src}: {u:?}");
            assert!(!u.iter().any(|(_, c)| *c), "{src}: {u:?}");
        }
    }

    // frob:tests crates/gob-symbols/src/lookups.rs::scan
    #[test]
    fn csharp_usings_resolve_to_qualified_paths() {
        for (src, want) in [
            (
                "using System.Diagnostics; class C { void M(string x) { Process.Start(x); } }",
                "System.Diagnostics.Process.Start",
            ),
            (
                "using P = System.Diagnostics.Process; class C { void M(string x) { P.Start(x); } }",
                "System.Diagnostics.Process.Start",
            ),
            (
                "using static System.IO.File; class C { string M(string p) { return ReadAllText(p); } }",
                "System.IO.File.ReadAllText",
            ),
            (
                "class C { void M(string x) { global::System.Diagnostics.Process.Start(x); } }",
                "System.Diagnostics.Process.Start",
            ),
            (
                "using System.Net.Http; class C { object M() { return new HttpClient(); } }",
                "System.Net.Http.HttpClient",
            ),
        ] {
            assert!(
                has(&uses("csharp", src), want),
                "{src}: {:?}",
                uses("csharp", src)
            );
        }
    }

    // frob:tests crates/gob-symbols/src/lookups.rs::scan
    #[test]
    fn javascript_literal_lookups_resolve_to_the_module() {
        let u = uses(
            "javascript",
            "const cp = require('child_process'); cp.exec(x);",
        );
        assert!(
            u.contains(&("child_process.exec".to_owned(), false)),
            "{u:?}"
        );
        let u = uses("javascript", "const fs = require('fs'); fs['readFile'](p);");
        assert!(u.contains(&("fs.readFile".to_owned(), false)), "{u:?}");
        let u = uses("typescript", "const m = await import('node:fs'); m.rm(p);");
        assert!(u.contains(&("fs.rm".to_owned(), false)), "{u:?}");
    }

    // frob:tests crates/gob-symbols/src/lookups.rs::scan
    #[test]
    fn javascript_computed_lookups_are_flagged_not_dropped() {
        let u = uses("javascript", "function f(n) { return require(n); }");
        assert!(u.contains(&(String::new(), true)), "{u:?}");
        let u = uses(
            "javascript",
            "const fs = require('fs'); function f(k) { fs[k](1); }",
        );
        assert!(u.contains(&("fs".to_owned(), true)), "{u:?}");
    }

    // frob:tests crates/gob-symbols/src/lookups.rs::scan
    #[test]
    fn javascript_constant_names_fold_and_shadowing_blocks() {
        let u = uses("javascript", "const k = 'child' + '_process'; require(k);");
        assert!(u.contains(&("child_process".to_owned(), false)), "{u:?}");
        let u = uses(
            "javascript",
            "function require(x) { return x; } require(n);",
        );
        assert!(u.is_empty(), "{u:?}");
        let u = uses(
            "javascript",
            "const t = `fs`; require(t); require(`a${b}`);",
        );
        assert!(u.contains(&("fs".to_owned(), false)), "{u:?}");
        assert!(u.contains(&(String::new(), true)), "{u:?}");
    }

    // frob:tests crates/gob-symbols/src/lookups.rs::scan
    #[test]
    fn csharp_literal_and_computed_type_lookups() {
        let lit = uses(
            "csharp",
            "class C { void M() { var t = Type.GetType(\"System.Diagnostics.Process\"); } }",
        );
        assert!(
            lit.contains(&("System.Diagnostics.Process".to_owned(), false)),
            "{lit:?}"
        );
        let m = uses(
            "csharp",
            "class C { void M(string n) { var t = Type.GetType(n); } }",
        );
        assert!(m.contains(&(String::new(), true)), "{m:?}");
        let meth = uses(
            "csharp",
            "class C { void M() { Type.GetType(\"A.B\").GetMethod(\"Run\"); } }",
        );
        assert!(meth.contains(&("A.B.Run".to_owned(), false)), "{meth:?}");
    }
}
