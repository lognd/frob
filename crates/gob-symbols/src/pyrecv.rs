//! Receiver types of Python method calls, from the constructor that built the receiver (ticket
//! 01M6422ZRSX74XT6RD0BG4T2RC, audit cases p12 and p13).
//!
//! `s = socket.socket(); s.connect(addr)` names the capability only through the type of `s`, which
//! no callee text spells, and `from socket import socket as S` or `import socket as sk` hide even
//! the constructor. [`python_receiver_calls`] resolves each constructor call through the import
//! aware [`path_uses`] pass and follows it into the receiver of a later method call: an
//! assignment, a `with ... as` target, a one-hop alias (`t = s`) or a directly chained
//! `ctor().m()`. A receiver whose every binding in scope agrees on one constructor is typed; one
//! with a parameter, a loop target, a differing rebinding, an attribute (`self.sock`) or any other
//! source is [`ReceiverCall::ty`] `None`: unresolved, which a consumer reports as a May use and
//! never passes silently. Only syntax-tree nodes are read.

// frob:ticket 01M6422ZRSX74XT6RD0BG4T2RC

use std::collections::{BTreeMap, BTreeSet};

use gob_languages::{Language, ParseLimits, ParseResult, parse};
use tree_sitter::Node;

use crate::canon::path_uses;

/// Deepest alias chain followed (`a = b; b = c; ..`).
const MAX_ALIAS_DEPTH: usize = 8;

/// The type of a connection returned by `accept()` on a socket: a socket, but not a constructor.
pub const ACCEPTED: &str = "socket.<accepted>";

/// One method call `recv.method(..)` on a Python receiver, with the receiver's constructor path.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ReceiverCall {
    /// Byte offset of the receiver expression (the start of the callee `recv.method`).
    pub offset: usize,
    /// One-based line of the call.
    pub line: u32,
    /// The called method name.
    pub method: String,
    /// The receiver as written (`s`, `self.sock`, `socket.socket()`).
    pub recv: String,
    /// The fully qualified constructor path that built the receiver (`socket.socket`), or `None`
    /// when the receiver's origin is not one provable constructor call.
    pub ty: Option<String>,
}

/// Every method call of a Python file with its receiver's constructor, and the distinct
/// import-resolved paths the file uses (what modules it reaches).
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct PythonReceivers {
    /// The method calls on a name, a chained constructor call or another expression.
    pub calls: Vec<ReceiverCall>,
    /// Every import-resolved path the file calls or references, and every module it imports.
    pub reached: BTreeSet<String>,
}

impl PythonReceivers {
    /// True when the file uses `root` or anything under it (`socket`, `socket.socket`).
    #[must_use]
    pub fn reaches(&self, root: &str) -> bool {
        let under = format!("{root}.");
        self.reached
            .iter()
            .any(|p| p == root || p.starts_with(&under))
    }
}

/// What one binding of a name gives it.
#[derive(Clone, Debug)]
enum Bound {
    /// The result of calling a constructor with this qualified path.
    Ctor(String),
    /// A copy of another name in the same scope.
    Alias(String),
    /// The result of calling the function bound to this name.
    Call(String),
    /// A plain function definition, by the index of its scope.
    Func(usize),
    /// The connection from `name.accept()`: only the first element of the unpacked pair.
    Accepted(String),
    /// The result of `name.cursor()`: the same family as `name` (a DB-API cursor runs what its
    /// connection runs).
    Cursor(String),
    /// Anything else: a parameter, a loop target, an import, an unresolved call.
    Other,
}

/// One binding of a name, with where and how it happens in its scope.
#[derive(Clone, Debug)]
struct Binding {
    b: Bound,
    /// Byte offset where the binding statement ends.
    off: usize,
    /// Under an `if`, loop, `try` or `match`: it may not run.
    cond: bool,
    /// Inside a loop: a later binding can reach an earlier use.
    looped: bool,
}

/// One lexical scope: its bindings and its parent.
struct Scope {
    parent: Option<usize>,
    class: bool,
    bound: BTreeMap<String, Vec<Binding>>,
    /// The values of the `return` statements of a function scope.
    returns: Vec<Binding>,
    /// For a method, the class scope that owns it and the name of its first parameter.
    method_of: Option<(usize, String)>,
    /// The type a function's `-> T` annotation names, when `T` is an import-resolved path.
    ret_ann: Option<String>,
}

/// A receiver call awaiting resolution.
struct Pending {
    scope: usize,
    call: ReceiverCall,
    recv: Option<Recv>,
    looped: bool,
}

/// The syntax-tree walk's state.
struct Walk<'a> {
    src: &'a str,
    ctors: BTreeMap<usize, String>,
    /// Import-resolved non-call references by byte offset: what a type annotation can name.
    refs: BTreeMap<usize, String>,
    scopes: Vec<Scope>,
    poisoned: BTreeSet<String>,
    imported: BTreeSet<String>,
    pending: Vec<Pending>,
    /// Instance attributes assigned through the first parameter of a method, per class scope.
    attrs: BTreeMap<(usize, String), Vec<(usize, Binding)>>,
    cond: bool,
    looped: bool,
}

/// A receiver awaiting resolution once every binding is known.
#[derive(Clone, Debug)]
enum Recv {
    Name(String),
    Ctor(String),
    /// `base.attr`, `base` being the first parameter of a method.
    Attr(String, String),
}

/// The method calls of Python `source` with their receivers' constructors.
///
/// Returns an empty result when the file does not parse.
// frob:ticket 01M65H96VGNFJW5GY8BVMAW61Q
// frob:ticket 01M65JKTKG95V20BG9SQZ5SJDH
// frob:ticket 01M65JKV4GY7XHQ0ER4YRQVZCV
#[must_use]
pub fn python_receiver_calls(source: &str) -> PythonReceivers {
    let ParseResult::Parsed(tree) = parse(Language::Python, source, &ParseLimits::default()) else {
        tracing::debug!("pyrecv: file not parsed, no receiver calls");
        return PythonReceivers::default();
    };
    let (mut reached, ctors, refs) = sound_uses(source);
    let mut w = Walk {
        src: &tree.text,
        ctors,
        refs,
        scopes: vec![Scope {
            parent: None,
            class: false,
            bound: BTreeMap::new(),
            returns: Vec::new(),
            method_of: None,
            ret_ann: None,
        }],
        poisoned: BTreeSet::new(),
        imported: BTreeSet::new(),
        pending: Vec::new(),
        attrs: BTreeMap::new(),
        cond: false,
        looped: false,
    };
    w.visit(tree.root(), 0);
    reached.extend(std::mem::take(&mut w.imported));
    let calls = type_calls(&mut w);
    tracing::debug!(calls = calls.len(), "pyrecv: receiver calls typed");
    PythonReceivers { calls, reached }
}

/// The canonical paths the file reaches, and the sound constructor calls and annotation references by offset.
// frob:ticket 01MB6QPNQCB265H9027PGYZY9Y
fn sound_uses(
    source: &str,
) -> (
    BTreeSet<String>,
    BTreeMap<usize, String>,
    BTreeMap<usize, String>,
) {
    let uses = path_uses("python", source);
    let reached: BTreeSet<String> = uses
        .iter()
        .filter(|u| !u.dynamic && u.wildcards.is_empty())
        .map(|u| u.path.clone())
        .collect();
    let sound =
        |u: &crate::canon::PathUse| !u.dynamic && !u.computed && !u.maybe && u.wildcards.is_empty();
    let refs = crate::canon::python_uses_with_annotations(source)
        .iter()
        .filter(|u| !u.call && sound(u))
        .map(|u| (u.offset, u.path.clone()))
        .collect();
    let ctors = uses
        .into_iter()
        .filter(|u| u.call && sound(u))
        .map(|u| (u.offset, u.path))
        .collect();
    (reached, ctors, refs)
}

/// Resolves the receiver type of every pending method call of a finished walk.
// frob:ticket 01MB6QPNQCB265H9027PGYZY9Y
fn type_calls(w: &mut Walk<'_>) -> Vec<ReceiverCall> {
    let pending = std::mem::take(&mut w.pending);
    pending
        .into_iter()
        .map(|p| {
            let mut call = p.call;
            call.ty = match p.recv {
                Some(Recv::Ctor(c)) => Some(c),
                Some(Recv::Name(n)) => w.resolve(&n, p.scope, Some(call.offset), p.looped, 0),
                Some(Recv::Attr(base, attr)) => w.resolve_attr(&base, &attr, p.scope, 0),
                None => None,
            };
            call
        })
        .collect()
}

impl Walk<'_> {
    fn text(&self, n: Node<'_>) -> String {
        self.src[n.start_byte()..n.end_byte()].to_owned()
    }

    // frob:ticket 01M65H96VGNFJW5GY8BVMAW61Q
    fn binding(&self, b: Bound, at: Node<'_>) -> Binding {
        Binding {
            b,
            off: at.end_byte(),
            cond: self.cond,
            looped: self.looped,
        }
    }

    // frob:ticket 01M65H96VGNFJW5GY8BVMAW61Q
    fn bind(&mut self, scope: usize, name: String, b: Binding) {
        self.scopes[scope].bound.entry(name).or_default().push(b);
    }

    /// The method scope whose first parameter is `base`, seen from `scope`.
    // frob:ticket 01M65JKTKG95V20BG9SQZ5SJDH
    fn method_scope(&self, base: &str, scope: usize) -> Option<usize> {
        let mut cur = Some(scope);
        while let Some(i) = cur {
            if matches!(&self.scopes[i].method_of, Some((_, s)) if s == base) {
                return Some(i);
            }
            cur = self.scopes[i].parent;
        }
        None
    }

    /// Records an assignment to `obj.attr` where `obj` is the first parameter of a method.
    // frob:ticket 01M65JKTKG95V20BG9SQZ5SJDH
    fn note_attr(&mut self, target: Node<'_>, b: Bound, scope: usize) {
        let (Some(obj), Some(attr)) = (
            target.child_by_field_name("object"),
            target.child_by_field_name("attribute"),
        ) else {
            return;
        };
        if obj.kind() != "identifier" {
            return;
        }
        let Some(m) = self.method_scope(&self.text(obj), scope) else {
            return;
        };
        let Some((class, _)) = self.scopes[m].method_of.clone() else {
            return;
        };
        let at = self.binding(b, target);
        let name = self.text(attr);
        self.attrs
            .entry((class, name))
            .or_default()
            .push((scope, at));
    }

    /// What binding `v` to a name gives it.
    // frob:ticket 01M65JKV4GY7XHQ0ER4YRQVZCV
    // frob:ticket 01M9ME7NEHBHKWFN97TNPDCX5R
    fn value_bound(&self, v: Node<'_>) -> Bound {
        if let Some(p) = self.ctor_of(v) {
            return Bound::Ctor(p);
        }
        match v.kind() {
            "identifier" => Bound::Alias(self.text(v)),
            "call" => match v.child_by_field_name("function") {
                Some(f) if f.kind() == "identifier" => Bound::Call(self.text(f)),
                Some(f) => self.method_on_name(f, "accept").map_or_else(
                    || {
                        self.method_on_name(f, "cursor")
                            .map_or(Bound::Other, Bound::Cursor)
                    },
                    Bound::Accepted,
                ),
                None => Bound::Other,
            },
            _ => Bound::Other,
        }
    }

    /// The receiver name when the callee `f` is `name.<method>`.
    // frob:ticket 01M9ME7NEHBHKWFN97TNPDCX5R
    // frob:ticket 01MAF11TJ23XH5YWDQCJ5VGHZ0
    fn method_on_name(&self, f: Node<'_>, method: &str) -> Option<String> {
        let (obj, attr) = (
            f.child_by_field_name("object")?,
            f.child_by_field_name("attribute")?,
        );
        (f.kind() == "attribute" && obj.kind() == "identifier" && self.text(attr) == method)
            .then(|| self.text(obj))
    }

    /// The type a type annotation `t` names, when it is an import-resolved path.
    // frob:ticket 01MAF11TJ23XH5YWDQCJ5VGHZ0
    fn annotated(&self, t: Node<'_>) -> Option<String> {
        let inner = if t.kind() == "type" {
            t.named_child(0)?
        } else {
            t
        };
        self.refs.get(&inner.start_byte()).cloned()
    }

    /// The qualified constructor path of `n` when it is a call of an import-resolved callee.
    fn ctor_of(&self, n: Node<'_>) -> Option<String> {
        if n.kind() != "call" {
            return None;
        }
        let f = n.child_by_field_name("function")?;
        self.ctors.get(&f.start_byte()).cloned()
    }

    /// Marks every name a pattern binds as bound to something unknown.
    // frob:ticket 01M65JKTKG95V20BG9SQZ5SJDH
    fn bind_pattern_other(&mut self, n: Node<'_>, scope: usize) {
        match n.kind() {
            "identifier" => {
                let name = self.text(n);
                let b = self.binding(Bound::Other, n);
                self.bind(scope, name, b);
            }
            "attribute" => self.note_attr(n, Bound::Other, scope),
            "subscript" => {}
            _ => {
                let mut c = n.walk();
                for k in n.named_children(&mut c) {
                    self.bind_pattern_other(k, scope);
                }
            }
        }
    }

    /// Binds the simple target `name` to what `value` is, else to `Other`. A tuple target of a
    /// constructor call (`a, b = socket.socketpair()`) binds each plain name to that constructor.
    // frob:ticket 01M65JKV4GY7XHQ0ER4YRQVZCV
    // frob:ticket 01M65JKTKG95V20BG9SQZ5SJDH
    // frob:ticket 01M9ME7NEHBHKWFN97TNPDCX5R
    fn bind_value(
        &mut self,
        target: Node<'_>,
        value: Option<Node<'_>>,
        scope: usize,
        end: Node<'_>,
        ann: Option<String>,
    ) {
        let mut bound = value.map_or(Bound::Other, |v| self.value_bound(v));
        if let (Bound::Other | Bound::Call(_), Some(t)) = (&bound, ann) {
            bound = Bound::Ctor(t);
        }
        match target.kind() {
            "identifier" => {
                let name = self.text(target);
                let b = self.binding(bound, end);
                self.bind(scope, name, b);
            }
            "attribute" => self.note_attr(target, bound, scope),
            "pattern_list" | "tuple_pattern" | "list_pattern" => {
                let mut c = target.walk();
                for (i, k) in target.named_children(&mut c).enumerate() {
                    match (&bound, k.kind()) {
                        (Bound::Ctor(_) | Bound::Call(_), "identifier") => {
                            let name = self.text(k);
                            let b = self.binding(bound.clone(), end);
                            self.bind(scope, name, b);
                        }
                        (Bound::Accepted(_), "identifier") if i == 0 => {
                            let name = self.text(k);
                            let b = self.binding(bound.clone(), end);
                            self.bind(scope, name, b);
                        }
                        _ => self.bind_pattern_other(k, scope),
                    }
                }
            }
            _ => self.bind_pattern_other(target, scope),
        }
    }

    fn bind_params(&mut self, params: Node<'_>, scope: usize) {
        let mut c = params.walk();
        for p in params.named_children(&mut c) {
            let name = match p.kind() {
                "identifier" => Some(p),
                "default_parameter" | "typed_default_parameter" => p.child_by_field_name("name"),
                _ => {
                    let mut k = p.walk();
                    p.named_children(&mut k).find(|x| x.kind() == "identifier")
                }
            };
            let ann = p
                .child_by_field_name("type")
                .or_else(|| {
                    let mut k = p.walk();
                    p.named_children(&mut k).find(|x| x.kind() == "type")
                })
                .and_then(|t| self.annotated(t))
                .filter(|_| matches!(p.kind(), "typed_parameter" | "typed_default_parameter"));
            match (name, ann) {
                (Some(n), Some(t)) if n.kind() == "identifier" => {
                    let id = self.text(n);
                    let b = self.binding(Bound::Ctor(t), n);
                    self.bind(scope, id, b);
                }
                (Some(n), _) => self.bind_pattern_other(n, scope),
                (None, _) => {}
            }
        }
    }

    fn new_scope(&mut self, parent: usize, class: bool) -> usize {
        self.scopes.push(Scope {
            parent: Some(parent),
            class,
            bound: BTreeMap::new(),
            returns: Vec::new(),
            method_of: None,
            ret_ann: None,
        });
        self.scopes.len() - 1
    }

    /// Binds the name of a function definition: a plain `def` is a known function, an `async def`,
    /// a decorated one and a lambda are not.
    // frob:ticket 01M65JKV4GY7XHQ0ER4YRQVZCV
    fn bind_def(&mut self, n: Node<'_>, scope: usize, inner: usize) {
        let Some(name) = n.child_by_field_name("name") else {
            return;
        };
        let decorated = n
            .parent()
            .is_some_and(|p| p.kind() == "decorated_definition");
        let is_async = n.child(0).is_some_and(|c| c.kind() == "async");
        if n.kind() != "function_definition" || decorated || is_async {
            self.bind_pattern_other(name, scope);
            return;
        }
        let text = self.text(name);
        let b = self.binding(Bound::Func(inner), n);
        self.bind(scope, text, b);
    }

    /// Records the value of a `return` statement of the function `scope`.
    // frob:ticket 01M65JKV4GY7XHQ0ER4YRQVZCV
    fn note_return(&mut self, n: Node<'_>, scope: usize) {
        let bound = n
            .named_child(0)
            .map_or(Bound::Other, |v| self.value_bound(v));
        let b = self.binding(bound, n);
        self.scopes[scope].returns.push(b);
    }

    // frob:ticket 01M65H96VGNFJW5GY8BVMAW61Q
    // frob:ticket 01M65JKTKG95V20BG9SQZ5SJDH
    // frob:ticket 01M65JKV4GY7XHQ0ER4YRQVZCV
    fn visit(&mut self, n: Node<'_>, scope: usize) {
        let saved = (self.cond, self.looped);
        match n.kind() {
            "if_statement"
            | "try_statement"
            | "match_statement"
            | "conditional_expression"
            | "for_in_clause" => self.cond = true,
            "for_statement" | "while_statement" => {
                self.cond = true;
                self.looped = true;
            }
            _ => {}
        }
        let mut inner = scope;
        match n.kind() {
            "function_definition" | "lambda" => {
                inner = self.new_scope(scope, false);
                self.bind_def(n, scope, inner);
                self.scopes[inner].ret_ann = n
                    .child_by_field_name("return_type")
                    .and_then(|t| self.annotated(t));
                if let Some(p) = n.child_by_field_name("parameters") {
                    if self.scopes[scope].class
                        && let Some(first) = p.named_child(0).filter(|f| f.kind() == "identifier")
                    {
                        let first = self.text(first);
                        self.scopes[inner].method_of = Some((scope, first));
                    }
                    (self.cond, self.looped) = (false, false);
                    self.bind_params(p, inner);
                }
                (self.cond, self.looped) = (false, false);
            }
            "class_definition" => {
                if let Some(name) = n.child_by_field_name("name") {
                    self.bind_pattern_other(name, scope);
                }
                inner = self.new_scope(scope, true);
                (self.cond, self.looped) = (false, false);
            }
            "return_statement" => self.note_return(n, scope),
            "yield" => {
                let b = self.binding(Bound::Other, n);
                self.scopes[scope].returns.push(b);
            }
            "assignment" => {
                if let Some(left) = n.child_by_field_name("left") {
                    let right = n.child_by_field_name("right");
                    let ann = n
                        .child_by_field_name("type")
                        .and_then(|t| self.annotated(t));
                    self.bind_value(left, right, scope, n, ann);
                }
            }
            "augmented_assignment" | "named_expression" => {
                if let Some(left) = n
                    .child_by_field_name("left")
                    .or_else(|| n.child_by_field_name("name"))
                {
                    self.bind_pattern_other(left, scope);
                }
            }
            "for_statement" | "for_in_clause" => {
                if let Some(left) = n.child_by_field_name("left") {
                    self.bind_pattern_other(left, scope);
                }
            }
            "as_pattern" => {
                let mut c = n.walk();
                let value = n.named_children(&mut c).next();
                if let Some(alias) = n.child_by_field_name("alias") {
                    let target = if alias.kind() == "as_pattern_target" {
                        alias.named_child(0).unwrap_or(alias)
                    } else {
                        alias
                    };
                    self.bind_value(target, value.filter(|v| v.kind() == "call"), scope, n, None);
                }
            }
            "import_statement" | "import_from_statement" => {
                self.bind_import(n, scope);
            }
            "global_statement" | "nonlocal_statement" => {
                let mut c = n.walk();
                for id in n.named_children(&mut c) {
                    let name = self.text(id);
                    self.poisoned.insert(name);
                }
            }
            "call" => self.note_call(n, scope),
            _ => {}
        }
        let mut c = n.walk();
        for k in n.children(&mut c) {
            self.visit(k, inner);
        }
        (self.cond, self.looped) = saved;
    }

    /// Every name an import statement binds becomes `Other`.
    fn bind_import(&mut self, n: Node<'_>, scope: usize) {
        if let Some(m) = n.child_by_field_name("module_name") {
            let m = self.text(m);
            self.imported.insert(m);
        }
        let mut c = n.walk();
        for k in n.named_children(&mut c) {
            let module = match k.kind() {
                "aliased_import" => k.child_by_field_name("name"),
                "dotted_name" if n.kind() == "import_statement" => Some(k),
                _ => None,
            };
            if let Some(m) = module {
                let m = self.text(m);
                self.imported.insert(m);
            }
            let bound = match k.kind() {
                "aliased_import" => k.child_by_field_name("alias"),
                "dotted_name" => k.named_child(0),
                _ => None,
            };
            if let Some(b) = bound {
                let name = self.text(b);
                let b = self.binding(Bound::Other, n);
                self.bind(scope, name, b);
            }
        }
    }

    /// Records `recv.method(..)` for later resolution.
    // frob:ticket 01M65JKTKG95V20BG9SQZ5SJDH
    fn note_call(&mut self, call: Node<'_>, scope: usize) {
        let Some(f) = call.child_by_field_name("function") else {
            return;
        };
        if f.kind() != "attribute" {
            return;
        }
        let (Some(obj), Some(attr)) = (
            f.child_by_field_name("object"),
            f.child_by_field_name("attribute"),
        ) else {
            return;
        };
        let recv = match obj.kind() {
            "identifier" => Some(Recv::Name(self.text(obj))),
            "attribute" => match (
                obj.child_by_field_name("object"),
                obj.child_by_field_name("attribute"),
            ) {
                (Some(base), Some(a)) if base.kind() == "identifier" => {
                    Some(Recv::Attr(self.text(base), self.text(a)))
                }
                _ => None,
            },
            _ => self.ctor_of(obj).map(Recv::Ctor),
        };
        let rc = ReceiverCall {
            offset: f.start_byte(),
            line: u32::try_from(call.start_position().row + 1).unwrap_or(u32::MAX),
            method: self.text(attr),
            recv: self.text(obj),
            ty: None,
        };
        self.pending.push(Pending {
            scope,
            call: rc,
            recv,
            looped: self.looped,
        });
    }

    /// The scope that owns `name` as seen from `scope` (class scopes are visible only directly).
    fn owner(&self, name: &str, scope: usize) -> Option<usize> {
        let mut cur = Some(scope);
        while let Some(i) = cur {
            let s = &self.scopes[i];
            if (i == scope || !s.class) && s.bound.contains_key(name) {
                return Some(i);
            }
            cur = s.parent;
        }
        None
    }

    /// The bindings of a name that can reach a use at `pos` of the same scope: from the last
    /// unconditional binding before it onward. Every binding when the use is in another scope,
    /// in a loop, or has no binding before it.
    // frob:ticket 01M65H96VGNFJW5GY8BVMAW61Q
    fn reaching(bs: &[Binding], pos: Option<usize>, looped: bool) -> Vec<&Binding> {
        let Some(p) = pos.filter(|_| !looped) else {
            return bs.iter().collect();
        };
        let before: Vec<&Binding> = bs.iter().filter(|b| b.off < p).collect();
        if before.is_empty() {
            return bs.iter().collect();
        }
        let start = before.iter().rposition(|b| !b.cond).unwrap_or(0);
        before[start..].to_vec()
    }

    /// The constructor one binding gives, else `None`.
    // frob:ticket 01M65H96VGNFJW5GY8BVMAW61Q
    // frob:ticket 01M65JKV4GY7XHQ0ER4YRQVZCV
    // frob:ticket 01M9ME7NEHBHKWFN97TNPDCX5R
    fn eval(&self, b: &Binding, name: Option<&str>, scope: usize, depth: usize) -> Option<String> {
        match &b.b {
            Bound::Ctor(p) => Some(p.clone()),
            Bound::Alias(o) if Some(o.as_str()) != name => {
                self.resolve(o, scope, Some(b.off), b.looped, depth + 1)
            }
            Bound::Call(f) => self.resolve_call(f, scope, Some(b.off), b.looped, depth + 1),
            Bound::Accepted(o) => self
                .resolve(o, scope, Some(b.off), b.looped, depth + 1)
                .filter(|p| p.starts_with("socket."))
                .map(|_| ACCEPTED.to_owned()),
            Bound::Cursor(o) => self
                .resolve(o, scope, Some(b.off), b.looped, depth + 1)
                .filter(|p| !p.starts_with("socket.")),
            Bound::Alias(_) | Bound::Func(_) | Bound::Other => None,
        }
    }

    /// The one constructor every binding of `name` agrees on, else `None`.
    // frob:ticket 01M65H96VGNFJW5GY8BVMAW61Q
    fn resolve(
        &self,
        name: &str,
        scope: usize,
        pos: Option<usize>,
        looped: bool,
        depth: usize,
    ) -> Option<String> {
        if depth > MAX_ALIAS_DEPTH || self.poisoned.contains(name) {
            return None;
        }
        let owner = self.owner(name, scope)?;
        let use_pos = pos.filter(|_| owner == scope);
        let mut found: Option<String> = None;
        for b in Self::reaching(&self.scopes[owner].bound[name], use_pos, looped) {
            let p = self.eval(b, Some(name), owner, depth)?;
            match &found {
                Some(f) if *f != p => return None,
                _ => found = Some(p),
            }
        }
        found
    }

    /// The one constructor every value the plain function `f` returns agrees on, else `None`.
    // frob:ticket 01M65JKV4GY7XHQ0ER4YRQVZCV
    fn resolve_call(
        &self,
        f: &str,
        scope: usize,
        pos: Option<usize>,
        looped: bool,
        depth: usize,
    ) -> Option<String> {
        if depth > MAX_ALIAS_DEPTH || self.poisoned.contains(f) {
            return None;
        }
        let owner = self.owner(f, scope)?;
        let use_pos = pos.filter(|_| owner == scope);
        let mut found: Option<String> = None;
        for def in Self::reaching(&self.scopes[owner].bound[f], use_pos, looped) {
            let Bound::Func(i) = def.b else {
                return None;
            };
            if let Some(t) = &self.scopes[i].ret_ann {
                match &found {
                    Some(x) if x != t => return None,
                    _ => found = Some(t.clone()),
                }
                continue;
            }
            if self.scopes[i].returns.is_empty() {
                return None;
            }
            for r in &self.scopes[i].returns {
                let p = self.eval(r, None, i, depth)?;
                match &found {
                    Some(x) if *x != p => return None,
                    _ => found = Some(p),
                }
            }
        }
        found
    }

    /// The one constructor every `base.attr = ..` assignment of the class agrees on, else `None`.
    // frob:ticket 01M65JKTKG95V20BG9SQZ5SJDH
    fn resolve_attr(&self, base: &str, attr: &str, scope: usize, depth: usize) -> Option<String> {
        let m = self.method_scope(base, scope)?;
        let (class, _) = self.scopes[m].method_of.as_ref()?;
        let list = self.attrs.get(&(*class, attr.to_owned()))?;
        let mut found: Option<String> = None;
        for (bscope, b) in list {
            let p = self.eval(b, None, *bscope, depth)?;
            match &found {
                Some(x) if *x != p => return None,
                _ => found = Some(p),
            }
        }
        found
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn tys(src: &str) -> Vec<(String, String, Option<String>)> {
        python_receiver_calls(src)
            .calls
            .into_iter()
            .map(|c| (c.recv, c.method, c.ty))
            .collect()
    }

    fn sock(t: &[(String, String, Option<String>)], m: &str) -> Option<String> {
        t.iter()
            .find(|(_, mm, _)| mm == m)
            .and_then(|c| c.2.clone())
    }

    // frob:tests crates/gob-symbols/src/pyrecv.rs::python_receiver_calls
    #[test]
    fn p12_cap_a_constructor_result_keeps_its_type() {
        let t = tys("import socket\ndef go():\n    s = socket.socket()\n    s.connect(1)\n");
        assert_eq!(sock(&t, "connect").as_deref(), Some("socket.socket"));
    }

    // frob:tests crates/gob-symbols/src/pyrecv.rs::python_receiver_calls
    #[test]
    fn p12_cap_aliased_imports_resolve_the_constructor() {
        let t = tys("from socket import socket as S\ndef go():\n    s = S()\n    s.send(b'')\n");
        assert_eq!(sock(&t, "send").as_deref(), Some("socket.socket"));
    }

    // frob:tests crates/gob-symbols/src/pyrecv.rs::python_receiver_calls
    #[test]
    fn p12_cap_aliased_imports_resolve_the_constructor_part_2() {
        let t = tys(
            "import socket as sk\ndef go():\n    s = sk.create_connection(1)\n    s.sendall(b'')\n",
        );
        assert_eq!(
            sock(&t, "sendall").as_deref(),
            Some("socket.create_connection")
        );
    }

    // frob:tests crates/gob-symbols/src/pyrecv.rs::python_receiver_calls
    #[test]
    fn p13_cap_with_alias_and_chained_forms_are_typed() {
        let t = tys(
            "import socket\ndef go():\n    with socket.socket() as s:\n        t = s\n        t.connect(1)\n",
        );
        assert_eq!(sock(&t, "connect").as_deref(), Some("socket.socket"));
    }

    // frob:tests crates/gob-symbols/src/pyrecv.rs::python_receiver_calls
    #[test]
    fn p13_cap_with_alias_and_chained_forms_are_typed_part_2() {
        let t = tys("import socket\nsocket.socket().connect(1)\n");
        assert_eq!(sock(&t, "connect").as_deref(), Some("socket.socket"));
    }

    // frob:tests crates/gob-symbols/src/pyrecv.rs::python_receiver_calls
    #[test]
    fn p13_cap_unprovable_receivers_stay_untyped() {
        for src in [
            "import socket\ndef go(s):\n    s.connect(1)\n",
            "import socket\ndef go():\n    s = socket.socket()\n    s = make()\n    s.connect(1)\n",
            "import socket\nclass A:\n    def go(self):\n        self.sock.connect(1)\n",
            "import socket\ndef go():\n    for s in many():\n        s.connect(1)\n",
            "import socket\ndef go():\n    s = socket.socket()\n    t = other.make()\n    s = t\n    s.connect(1)\n",
        ] {
            assert_eq!(sock(&tys(src), "connect"), None, "{src}");
        }
    }

    // frob:tests crates/gob-symbols/src/pyrecv.rs::python_receiver_calls
    #[test]
    fn p13_cap_a_name_rebound_to_different_constructors_is_untyped() {
        let t = tys(
            "import socket, sqlite3\ndef go(c):\n    s = socket.socket()\n    if c:\n        s = sqlite3.connect('x')\n    s.connect(1)\n",
        );
        assert_eq!(sock(&t, "connect"), None);
    }

    // frob:ticket 01M65H96VGNFJW5GY8BVMAW61Q
    // frob:tests crates/gob-symbols/src/pyrecv.rs::python_receiver_calls
    #[test]
    fn a_dead_rebinding_does_not_hide_the_live_constructor() {
        let live = tys(
            "import socket\ndef go():\n    s = make()\n    s = socket.socket()\n    s.connect(1)\n",
        );
        assert_eq!(sock(&live, "connect").as_deref(), Some("socket.socket"));
    }

    // frob:ticket 01M65H96VGNFJW5GY8BVMAW61Q
    // frob:tests crates/gob-symbols/src/pyrecv.rs::python_receiver_calls
    #[test]
    fn a_dead_rebinding_does_not_hide_an_aliased_constructor() {
        let alias = tys(
            "import socket\ndef go():\n    s = socket.socket()\n    t = s\n    s = make()\n    t.connect(1)\n",
        );
        assert_eq!(sock(&alias, "connect").as_deref(), Some("socket.socket"));
    }

    // frob:ticket 01M65H96VGNFJW5GY8BVMAW61Q
    // frob:tests crates/gob-symbols/src/pyrecv.rs::python_receiver_calls
    #[test]
    fn a_conditional_or_looped_rebinding_still_blocks_typing() {
        for src in [
            "import socket\ndef go(c):\n    s = socket.socket()\n    if c:\n        s = make()\n    s.connect(1)\n",
            "import socket\ndef go(c):\n    s = socket.socket()\n    while c:\n        s.connect(1)\n        s = make()\n",
            "import socket\ndef go():\n    s = socket.socket()\n    def h():\n        s.connect(1)\n    s = make()\n",
        ] {
            assert_eq!(sock(&tys(src), "connect"), None, "{src}");
        }
    }

    // frob:ticket 01M65JKTKG95V20BG9SQZ5SJDH
    // frob:tests crates/gob-symbols/src/pyrecv.rs::python_receiver_calls
    #[test]
    fn a_self_attribute_built_from_a_constructor_is_typed() {
        let t = tys(
            "import socket\nclass A:\n    def __init__(self):\n        self.sock = socket.socket()\n    def go(self):\n        self.sock.connect(1)\n",
        );
        assert_eq!(sock(&t, "connect").as_deref(), Some("socket.socket"));
    }

    // frob:ticket 01M65JKTKG95V20BG9SQZ5SJDH
    // frob:tests crates/gob-symbols/src/pyrecv.rs::python_receiver_calls
    #[test]
    fn a_self_attribute_built_from_a_local_constructor_is_typed() {
        let t = tys(
            "import socket\nclass A:\n    def __init__(self):\n        s = socket.socket()\n        self.sock = s\n    def go(self):\n        self.sock.connect(1)\n",
        );
        assert_eq!(sock(&t, "connect").as_deref(), Some("socket.socket"));
    }

    // frob:ticket 01M65JKTKG95V20BG9SQZ5SJDH
    // frob:tests crates/gob-symbols/src/pyrecv.rs::python_receiver_calls
    #[test]
    fn a_self_attribute_with_a_disagreeing_assignment_stays_untyped() {
        for src in [
            "import socket\nclass A:\n    def __init__(self, s):\n        self.sock = socket.socket()\n    def reset(self, s):\n        self.sock = s\n    def go(self):\n        self.sock.connect(1)\n",
            "import socket\nclass A:\n    def __init__(self):\n        self.sock, self.x = make()\n        self.sock = socket.socket()\n    def go(self):\n        self.sock.connect(1)\n",
        ] {
            assert_eq!(sock(&tys(src), "connect"), None, "{src}");
        }
    }

    // frob:ticket 01M65JKV4GY7XHQ0ER4YRQVZCV
    // frob:tests crates/gob-symbols/src/pyrecv.rs::python_receiver_calls
    #[test]
    fn a_socket_returned_by_a_function_is_typed() {
        let t = tys(
            "import socket\ndef make():\n    s = socket.socket()\n    return s\ndef go():\n    c = make()\n    c.connect(1)\n",
        );
        assert_eq!(sock(&t, "connect").as_deref(), Some("socket.socket"));
    }

    // frob:ticket 01M65JKV4GY7XHQ0ER4YRQVZCV
    // frob:tests crates/gob-symbols/src/pyrecv.rs::python_receiver_calls
    #[test]
    fn a_call_chained_on_a_returned_socket_stays_untyped() {
        let t = tys(
            "import socket\ndef make():\n    return socket.socket()\ndef go():\n    make().connect(1)\n    make2 = make\n",
        );
        assert_eq!(sock(&t, "connect"), None);
    }

    // frob:ticket 01M65JKV4GY7XHQ0ER4YRQVZCV
    // frob:tests crates/gob-symbols/src/pyrecv.rs::python_receiver_calls
    #[test]
    fn a_function_with_mixed_returns_stays_untyped() {
        for src in [
            "import socket\ndef make(c):\n    if c:\n        return socket.socket()\n    return None\ndef go():\n    s = make(1)\n    s.connect(1)\n",
            "import socket\nasync def make():\n    return socket.socket()\nasync def go():\n    s = make()\n    s.connect(1)\n",
        ] {
            assert_eq!(sock(&tys(src), "connect"), None, "{src}");
        }
    }

    // frob:ticket 01M65JKV4GY7XHQ0ER4YRQVZCV
    // frob:tests crates/gob-symbols/src/pyrecv.rs::python_receiver_calls
    #[test]
    fn a_tuple_unpacked_constructor_result_types_each_name() {
        let t = tys(
            "import socket\ndef go():\n    a, b = socket.socketpair()\n    a.send(b'')\n    b.recv(1)\n",
        );
        assert_eq!(sock(&t, "send").as_deref(), Some("socket.socketpair"));
        assert_eq!(sock(&t, "recv").as_deref(), Some("socket.socketpair"));
    }

    // frob:ticket 01M9ME7NEHBHKWFN97TNPDCX5R
    // frob:tests crates/gob-symbols/src/pyrecv.rs::python_receiver_calls
    #[test]
    fn an_accepted_connection_is_typed_as_accepted_not_as_a_constructor() {
        let t = tys(
            "import socket\ndef go():\n    s = socket.socket()\n    s.listen()\n    conn, addr = s.accept()\n    conn.sendall(b'')\n",
        );
        assert_eq!(sock(&t, "sendall").as_deref(), Some(ACCEPTED));
    }

    // frob:ticket 01M9ME7NEHBHKWFN97TNPDCX5R
    // frob:tests crates/gob-symbols/src/pyrecv.rs::python_receiver_calls
    #[test]
    fn the_address_of_an_accept_pair_stays_untyped() {
        let t = tys(
            "import socket\ndef go():\n    s = socket.socket()\n    conn, addr = s.accept()\n    addr.count(1)\n",
        );
        assert_eq!(sock(&t, "count"), None);
    }

    // frob:tests crates/gob-symbols/src/pyrecv.rs::python_receiver_calls
    #[test]
    fn p12_cap_reached_paths_name_the_modules_a_file_uses() {
        let r = python_receiver_calls("import socket as sk\nsk.socket()\n");
        assert!(r.reaches("socket") && !r.reaches("sock"));
        assert!(python_receiver_calls("import socket\n").reaches("socket"));
        assert!(python_receiver_calls("from socket import socket\n").reaches("socket"));
        assert!(!python_receiver_calls("import os\n").reaches("socket"));
    }

    // frob:ticket 01MAF11TJ23XH5YWDQCJ5VGHZ0
    // frob:tests crates/gob-symbols/src/pyrecv.rs::python_receiver_calls
    #[test]
    fn a_parameter_annotation_types_the_name() {
        let t = tys("import socket\ndef go(s: socket.socket):\n    s.connect(1)\n");
        assert_eq!(sock(&t, "connect").as_deref(), Some("socket.socket"));
    }

    // frob:ticket 01MAG0S0H30MC18TT4WKSC7SVQ
    // frob:tests crates/gob-symbols/src/pyrecv.rs::python_receiver_calls
    #[test]
    fn a_variable_annotation_types_the_name() {
        let t = tys("import socket\ndef go():\n    s: socket.socket = get()\n    s.connect(1)\n");
        assert_eq!(sock(&t, "connect").as_deref(), Some("socket.socket"));
    }

    // frob:ticket 01MAG0S0H30MC18TT4WKSC7SVQ
    // frob:tests crates/gob-symbols/src/pyrecv.rs::python_receiver_calls
    #[test]
    fn a_return_annotation_types_the_call_result() {
        let t = tys(
            "import socket\ndef mk() -> socket.socket:\n    return get()\n\ndef go():\n    s = mk()\n    s.connect(1)\n",
        );
        assert_eq!(sock(&t, "connect").as_deref(), Some("socket.socket"));
    }

    // frob:ticket 01MAG0S0H30MC18TT4WKSC7SVQ
    // frob:tests crates/gob-symbols/src/pyrecv.rs::python_receiver_calls
    #[test]
    fn an_aliased_annotation_types_the_parameter() {
        let t = tys("from socket import socket as S\ndef go(s: S):\n    s.send(1)\n");
        assert_eq!(sock(&t, "send").as_deref(), Some("socket.socket"));
    }

    // frob:ticket 01MAF11TJ23XH5YWDQCJ5VGHZ0
    // frob:tests crates/gob-symbols/src/pyrecv.rs::python_receiver_calls
    #[test]
    fn unprovable_annotations_stay_untyped() {
        for src in [
            "def go(s: Sock):\n    s.connect(1)\n",
            "import socket\nfrom typing import Optional\ndef go(s: Optional[socket.socket]):\n    s.connect(1)\n",
            "def go(s: \"socket.socket\"):\n    s.connect(1)\n",
        ] {
            assert_eq!(sock(&tys(src), "connect"), None, "{src}");
        }
    }

    // frob:ticket 01MAF11TJ23XH5YWDQCJ5VGHZ0
    // frob:tests crates/gob-symbols/src/pyrecv.rs::python_receiver_calls
    #[test]
    fn a_cursor_has_its_connections_type() {
        let t = tys(
            "import sqlite3\ndef go():\n    c = sqlite3.connect('x')\n    cur = c.cursor()\n    cur.execute('x')\n",
        );
        assert_eq!(sock(&t, "execute").as_deref(), Some("sqlite3.connect"));
    }

    // frob:ticket 01MAG0S0H30MC18TT4WKSC7SVQ
    // frob:tests crates/gob-symbols/src/pyrecv.rs::python_receiver_calls
    #[test]
    fn a_cursor_of_an_untyped_connection_is_untyped() {
        let t = tys("import sqlite3\ndef go(c):\n    cur = c.cursor()\n    cur.execute('x')\n");
        assert_eq!(sock(&t, "execute"), None);
    }

    // frob:ticket 01MAG0S0H30MC18TT4WKSC7SVQ
    // frob:tests crates/gob-symbols/src/pyrecv.rs::python_receiver_calls
    #[test]
    fn a_socket_has_no_cursor() {
        let t = tys(
            "import socket\ndef go():\n    c = socket.socket()\n    cur = c.cursor()\n    cur.send(1)\n",
        );
        assert_eq!(sock(&t, "send"), None);
    }

    // frob:ticket 01MAF11TJ23XH5YWDQCJ5VGHZ0
    // frob:tests crates/gob-symbols/src/pyrecv.rs::python_receiver_calls
    #[test]
    fn a_pair_returned_by_a_function_types_each_name() {
        let t = tys(
            "import socket\ndef pair():\n    return socket.socketpair()\n\ndef go():\n    a, b = pair()\n    a.send(1)\n",
        );
        assert_eq!(sock(&t, "send").as_deref(), Some("socket.socketpair"));
    }

    // frob:ticket 01MAG0S0H30MC18TT4WKSC7SVQ
    // frob:tests crates/gob-symbols/src/pyrecv.rs::python_receiver_calls
    #[test]
    fn a_pair_from_an_untyped_function_stays_untyped() {
        let t =
            tys("def pair():\n    return get()\n\ndef go():\n    a, b = pair()\n    a.send(1)\n");
        assert_eq!(sock(&t, "send"), None);
    }
}
