//! Receiver types of C++ member calls, from the declaration that introduced the receiver (ticket
//! 01MAF11NH81ZR09V1632CR30H9).
//!
//! `x.f()` and `p->f()` are typed ([`Receiver::Typed`]) only when the receiver is one of:
//!
//! - a local variable or parameter of the enclosing function with a single, spelled-out class type
//!   (`Foo x`, `const Foo& x`, `Foo* p`, `ns::Foo<int> x`; template arguments are dropped);
//! - a data member of the enclosing class declared in the same file (`items_.push_back(..)`,
//!   `this->items_.push_back(..)`) that no local of the same name shadows;
//! - `this` (`this->f()`), typed as the enclosing class.
//!
//! Everything else stays [`Receiver::Expr`]: `auto`, `decltype`, call results, chained members, a
//! name declared twice with different types, a type that is a `typedef`, a `using` alias or a template
//! parameter in the file, a double pointer, an array, and a `.`/`->` that does not match the declared
//! indirection (`->` on a value is an overloaded `operator->`, as on `std::unique_ptr`, so the
//! callee's class is not the declared type). An unprovable receiver is never guessed.

// frob:ticket 01MAF11NH81ZR09V1632CR30H9

use std::collections::{HashMap, HashSet};

use tree_sitter::Node;

use crate::fold::{children, text_of};
use crate::model::Receiver;

/// A declared variable: its spelled class type and whether it is one pointer deep.
#[derive(Debug, Clone, PartialEq, Eq)]
struct Slot {
    ty: String,
    ptr: bool,
}

/// What a declared name is known to be: `None` when it is declared but its type is unprovable.
type Known = Option<Slot>;

/// Facts read once per file: data members by class, and the names that are not plain class types.
#[derive(Debug, Default)]
pub(crate) struct FileTypes {
    /// Class (last name segment) to its data members declared in this file.
    fields: HashMap<String, HashMap<String, Known>>,
    /// `typedef`, `using` alias and template-parameter names: a variable of such a type is untyped.
    banned: HashSet<String>,
}

/// The declared variables of one function and the class it belongs to.
#[derive(Debug)]
pub(crate) struct FnScope<'a> {
    vars: HashMap<String, Known>,
    class: Option<String>,
    ft: &'a FileTypes,
}

/// The class of the member unit named `full` (`A.run` is `A`, `ns.A.g` is `A`); `None` for a free function.
// frob:ticket 01MAF11NH81ZR09V1632CR30H9
pub(crate) fn class_of(full: &str) -> Option<String> {
    let mut segs = full.rsplit('.');
    segs.next()?;
    segs.next().map(str::to_owned).filter(|s| !s.is_empty())
}

/// Records `name` as `k`, degrading to unprovable when it was already recorded differently.
fn put(map: &mut HashMap<String, Known>, name: String, k: Known) {
    match map.get(&name) {
        Some(prev) if *prev != k => {
            map.insert(name, None);
        }
        Some(_) => {}
        None => {
            map.insert(name, k);
        }
    }
}

/// The class type a `type` node spells, template arguments dropped; `None` for `auto`, primitives and the rest.
fn type_text(text: &str, t: Node<'_>) -> Option<String> {
    match t.kind() {
        "type_identifier" => Some(text_of(text, t).to_owned()),
        "qualified_identifier" => {
            let scope: String = t
                .child_by_field_name("scope")
                .map(|n| text_of(text, n))
                .unwrap_or_default()
                .chars()
                .filter(|c| !c.is_whitespace())
                .collect();
            let name = type_text(text, t.child_by_field_name("name")?)?;
            Some(format!("{scope}::{name}"))
        }
        "template_type" => type_text(text, t.child_by_field_name("name")?),
        "struct_specifier" | "class_specifier" | "union_specifier" | "enum_specifier"
            if t.child_by_field_name("body").is_none() =>
        {
            Some(text_of(text, t.child_by_field_name("name")?).to_owned())
        }
        _ => None,
    }
}

/// The name a declarator declares and whether it is one pointer deep (`None` for arrays, functions, deeper pointers).
fn unwrap_declarator(text: &str, d: Node<'_>) -> Option<(String, bool)> {
    let mut cur = d;
    let mut ptr = false;
    loop {
        match cur.kind() {
            "identifier" | "field_identifier" => return Some((text_of(text, cur).to_owned(), ptr)),
            "init_declarator" => cur = cur.child_by_field_name("declarator")?,
            "pointer_declarator" => {
                if ptr {
                    return None;
                }
                ptr = true;
                cur = cur.child_by_field_name("declarator")?;
            }
            "reference_declarator" => {
                cur = children(cur).into_iter().rev().find(Node::is_named)?;
            }
            _ => return None,
        }
    }
}

/// True when any `::` segment of `ty` is a banned alias or template parameter.
fn is_banned(ft: &FileTypes, ty: &str) -> bool {
    ty.split("::").any(|s| ft.banned.contains(s))
}

/// Folds every declaration under `n` (a function or class body) into `out`.
fn declarations(
    text: &str,
    n: Node<'_>,
    ft_banned: &HashSet<String>,
    out: &mut HashMap<String, Known>,
) {
    let mut stack = vec![n];
    while let Some(x) = stack.pop() {
        match x.kind() {
            "declaration"
            | "parameter_declaration"
            | "optional_parameter_declaration"
            | "field_declaration"
            | "for_range_loop" => {
                let ty = x
                    .child_by_field_name("type")
                    .and_then(|t| type_text(text, t))
                    .filter(|t| !t.split("::").any(|s| ft_banned.contains(s)));
                let mut cursor = x.walk();
                let decls: Vec<Node<'_>> = x
                    .children_by_field_name("declarator", &mut cursor)
                    .collect();
                for d in decls {
                    let Some(name) = crate::c::declared_name(text, d) else {
                        continue;
                    };
                    let known = match (&ty, unwrap_declarator(text, d)) {
                        (Some(ty), Some((_, ptr))) => Some(Slot {
                            ty: ty.clone(),
                            ptr,
                        }),
                        _ => None,
                    };
                    put(out, name, known);
                }
            }
            "structured_binding_declarator" => {
                for c in children(x) {
                    if c.kind() == "identifier" {
                        put(out, text_of(text, c).to_owned(), None);
                    }
                }
            }
            _ => {}
        }
        stack.extend(children(x));
    }
}

impl FileTypes {
    /// Reads the data members and the non-class type names of one file.
    // frob:ticket 01MAF11NH81ZR09V1632CR30H9
    pub(crate) fn scan(text: &str, root: Node<'_>) -> Self {
        let mut ft = Self::default();
        let mut stack = vec![root];
        let mut classes: Vec<(String, Node<'_>)> = Vec::new();
        while let Some(x) = stack.pop() {
            match x.kind() {
                "type_definition" => {
                    let mut cursor = x.walk();
                    for d in x.children_by_field_name("declarator", &mut cursor) {
                        let n = if d.kind() == "type_identifier" {
                            Some(text_of(text, d).to_owned())
                        } else {
                            crate::c::declared_name(text, d)
                        };
                        ft.banned.extend(n);
                    }
                }
                "alias_declaration" => {
                    if let Some(n) = x.child_by_field_name("name") {
                        ft.banned.insert(text_of(text, n).to_owned());
                    }
                }
                "type_parameter_declaration"
                | "variadic_type_parameter_declaration"
                | "template_template_parameter_declaration" => {
                    for c in children(x) {
                        if c.kind() == "type_identifier" {
                            ft.banned.insert(text_of(text, c).to_owned());
                        }
                    }
                }
                "class_specifier" | "struct_specifier" => {
                    if let (Some(name), Some(body)) =
                        (x.child_by_field_name("name"), x.child_by_field_name("body"))
                    {
                        let n = text_of(text, name).rsplit("::").next().unwrap_or_default();
                        classes.push((n.to_owned(), body));
                    }
                }
                _ => {}
            }
            stack.extend(children(x));
        }
        for (class, body) in classes {
            let mut fields = HashMap::new();
            for m in children(body) {
                if m.kind() == "field_declaration" {
                    declarations(text, m, &ft.banned, &mut fields);
                }
            }
            // A class defined twice (two scopes, one name) keeps only the facts both agree on.
            match ft.fields.get_mut(&class) {
                Some(prev) => {
                    for (k, v) in fields {
                        put(prev, k, v);
                    }
                }
                None => {
                    ft.fields.insert(class, fields);
                }
            }
        }
        ft
    }
}

impl<'a> FnScope<'a> {
    /// The variables declared anywhere in `func` (parameters, locals, lambda parameters).
    // frob:ticket 01MAF11NH81ZR09V1632CR30H9
    pub(crate) fn new(
        text: &str,
        func: Node<'_>,
        class: Option<String>,
        names: &[String],
        ft: &'a FileTypes,
    ) -> Self {
        let mut vars = HashMap::new();
        declarations(text, func, &ft.banned, &mut vars);
        for n in names {
            vars.entry(n.clone()).or_insert(None);
        }
        Self { vars, class, ft }
    }

    /// The receiver of the member call whose callee is the `field_expression` `f`.
    // frob:ticket 01MAF11NH81ZR09V1632CR30H9
    pub(crate) fn receiver(&self, text: &str, f: Node<'_>) -> Receiver {
        self.typed(text, f).map_or(Receiver::Expr, Receiver::Typed)
    }

    /// The class type of `f`'s argument, when provable.
    fn typed(&self, text: &str, f: Node<'_>) -> Option<String> {
        let arg = f.child_by_field_name("argument")?;
        let field = f.child_by_field_name("field")?;
        let arrow = text.get(arg.end_byte()..field.start_byte())?.trim() == "->";
        let slot = match arg.kind() {
            "identifier" => {
                let name = text_of(text, arg);
                match self.vars.get(name) {
                    Some(k) => k.clone()?,
                    None => self.field(name)?,
                }
            }
            "this" if arrow => {
                return self.class.clone().filter(|c| !self.ft.banned.contains(c));
            }
            "field_expression" => {
                let inner = arg.child_by_field_name("argument")?;
                let op = text
                    .get(inner.end_byte()..arg.child_by_field_name("field")?.start_byte())?
                    .trim();
                if inner.kind() != "this" || op != "->" {
                    return None;
                }
                self.field(text_of(text, arg.child_by_field_name("field")?))?
            }
            _ => return None,
        };
        (slot.ptr == arrow && !is_banned(self.ft, &slot.ty)).then_some(slot.ty)
    }

    /// The data member `name` of the enclosing class, declared in this file.
    fn field(&self, name: &str) -> Known {
        self.ft
            .fields
            .get(self.class.as_deref()?)?
            .get(name)?
            .clone()
    }
}
