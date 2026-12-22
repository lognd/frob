//! Include-resolved C and C++ uses: `system`, `popen`, `exec*`, `fopen`, `open`, `socket`,
//! `connect`, `bind`, `getenv`, `dlopen`, resolved to the header that supplies them.
//!
//! A path is the supplying header plus the function, so `#include <stdlib.h>` then `system(c)` is
//! `stdlib.h.system`. C++ spells the same header `<cstdlib>` and the call `std::system(c)`; both
//! give the same path. Resolution is over tree-sitter nodes, never text:
//!
//! - a call or function reference binds to its nearest enclosing declaration first: a function
//!   defined in the file (a local `system`) hides the library one and names nothing; a local,
//!   parameter or global variable of that name is a function pointer, so a call through it is
//!   Unresolved unless it was initialised from a resolvable name (then that name, as `maybe`);
//! - otherwise the name is the library function when a header known to declare it is included, or
//!   a prototype for it is present; with no such header (an implicit declaration, a declaration in
//!   a project header) it is emitted as `maybe`, never dropped;
//! - a call through a function pointer expression (`s->run(x)`, `tbl[i](x)`, `(*fp)(x)`) and a
//!   call or use of a macro (`#define RUN system`) are emitted computed: the callee is not known
//!   without running the preprocessor, so the consumer reports them Unresolved;
//! - names inside strings, comments and `#if 0` text are never nodes, so they name nothing;
//! - a C++ namespace alias (`namespace s = std;`, chained, or declared in a nested scope) is
//!   followed to its target, the innermost visible alias winning, so `s::system` is `std::system`.
//!   An alias is visible in every reopening of its namespace, in the parent of an `inline`
//!   namespace (and spelled `o::s` from outside), after a `using namespace` of its namespace, and
//!   in a class body and the out-of-line members of that class (ill-formed C++ that compilers
//!   reject but tree-sitter parses as a field, so it is recognised defensively);
//! - a function the file itself defines inside `namespace std` hides the library name `std::f`
//!   unless a declaring header is also included;
//!
//! A bare name needs no `using namespace` handling: it is already the library function (or
//! `maybe`) whatever namespace a directive names, so `using namespace <alias-of-std>;` then
//! `system(c)` is reported.
//!
//! Not modelled: transitive includes (a project header may include `<stdlib.h>`; the use is then
//! `maybe`), a `using namespace` that renames what a bare name means, member
//! functions named like a library function, and C++ method calls through a stored callable.

// frob:ticket 01M64VBRHX20P2EJGQ2S1VG0FG
// frob:ticket 01MAF11M462CFNMB9ZVAVCQNAG

use std::collections::{BTreeMap, BTreeSet};

use tree_sitter::Node;

use crate::canon::PathUse;
use crate::tree_text::{compact, is_call_function, path_use, text};

/// Deepest alias chain followed (`fp = g; g = system`).
const MAX_ALIAS_DEPTH: usize = 6;

/// One library function: its name, the headers that declare it (the first is canonical in the
/// path) and whether `std::` names it in C++.
struct Libc {
    name: &'static str,
    headers: &'static [&'static str],
    std: bool,
    /// Whether the unqualified name is the function (false for names only `std::` gives: `cout`,
    /// `thread`; a bare `thread` is then a library use only under `using namespace std`).
    bare: bool,
    /// The stream a call must name to be this use (`fgets(.., stdin)`): a call without it is a
    /// file or buffer operation and names nothing here.
    gate: Gate,
    /// A type whose construction is the use (`std::thread t(f)`, `std::random_device rd`).
    ctor: bool,
}

/// The standard stream a stream function must be given to touch the process's own streams.
#[derive(Clone, Copy, PartialEq)]
enum Gate {
    None,
    /// `stdin`
    In,
    /// `stdout` or `stderr`
    Out,
}

// frob:ticket 01MAF11KE2J4J001N2C9YDPNGP
const fn libc(name: &'static str, headers: &'static [&'static str], std: bool) -> Libc {
    Libc {
        name,
        headers,
        std,
        bare: true,
        gate: Gate::None,
        ctor: false,
    }
}

// frob:ticket 01MAF11KE2J4J001N2C9YDPNGP
/// A function that is a use only when called on the process's own stream.
const fn stream(
    name: &'static str,
    headers: &'static [&'static str],
    std: bool,
    gate: Gate,
) -> Libc {
    Libc {
        name,
        headers,
        std,
        bare: true,
        gate,
        ctor: false,
    }
}

// frob:ticket 01MAF11KE2J4J001N2C9YDPNGP
/// A name only `std::` gives (an object, a function or a type).
const fn std_only(name: &'static str, headers: &'static [&'static str], ctor: bool) -> Libc {
    Libc {
        name,
        headers,
        std: true,
        bare: false,
        gate: Gate::None,
        ctor,
    }
}

/// `scope::name` members of `std` that are uses: (the resolved scope, the member, the header).
const SCOPED: &[(&str, &str, &str)] = &[
    ("std::chrono::system_clock", "now", "chrono"),
    ("std::chrono::steady_clock", "now", "chrono"),
    ("std::chrono::high_resolution_clock", "now", "chrono"),
    ("std::this_thread", "sleep_for", "thread"),
    ("std::this_thread", "sleep_until", "thread"),
];

/// The library functions capabilities live in.
const LIBC: &[Libc] = &[
    libc("system", &["stdlib.h"], true),
    libc("popen", &["stdio.h"], false),
    libc("execl", &["unistd.h"], false),
    libc("execlp", &["unistd.h"], false),
    libc("execle", &["unistd.h"], false),
    libc("execv", &["unistd.h"], false),
    libc("execvp", &["unistd.h"], false),
    libc("execve", &["unistd.h"], false),
    libc("execvpe", &["unistd.h"], false),
    libc("fexecve", &["unistd.h"], false),
    libc("posix_spawn", &["spawn.h"], false),
    libc("posix_spawnp", &["spawn.h"], false),
    libc("fopen", &["stdio.h"], true),
    libc("freopen", &["stdio.h"], true),
    libc("open", &["fcntl.h"], false),
    libc("openat", &["fcntl.h"], false),
    libc("creat", &["fcntl.h"], false),
    libc("opendir", &["dirent.h"], false),
    libc("remove", &["stdio.h"], true),
    libc("rename", &["stdio.h"], true),
    libc("unlink", &["unistd.h"], false),
    libc("mkdir", &["sys/stat.h"], false),
    libc("socket", &["sys/socket.h", "winsock2.h"], false),
    libc("connect", &["sys/socket.h", "winsock2.h"], false),
    libc("bind", &["sys/socket.h", "winsock2.h"], false),
    libc("listen", &["sys/socket.h", "winsock2.h"], false),
    libc("accept", &["sys/socket.h", "winsock2.h"], false),
    libc("getaddrinfo", &["netdb.h", "ws2tcpip.h"], false),
    libc("gethostbyname", &["netdb.h", "winsock2.h"], false),
    libc("getenv", &["stdlib.h"], true),
    libc("secure_getenv", &["stdlib.h"], false),
    libc("dlopen", &["dlfcn.h"], false),
    libc("dlsym", &["dlfcn.h"], false),
    // non-local jumps: unsafe (ticket 01MAF11M462CFNMB9ZVAVCQNAG)
    libc("setjmp", &["setjmp.h"], false),
    libc("longjmp", &["setjmp.h"], true),
    libc("sigsetjmp", &["setjmp.h"], false),
    libc("siglongjmp", &["setjmp.h"], false),
    // clock, rng, exit, stdio, env.write and thread (ticket 01MAF11KE2J4J001N2C9YDPNGP)
    libc("time", &["time.h"], true),
    libc("clock", &["time.h"], true),
    libc("clock_gettime", &["time.h"], false),
    libc("gettimeofday", &["sys/time.h"], false),
    libc("nanosleep", &["time.h"], false),
    libc("sleep", &["unistd.h"], false),
    libc("usleep", &["unistd.h"], false),
    libc("rand", &["stdlib.h"], true),
    libc("srand", &["stdlib.h"], true),
    libc("random", &["stdlib.h"], false),
    libc("srandom", &["stdlib.h"], false),
    libc("rand_r", &["stdlib.h"], false),
    libc("drand48", &["stdlib.h"], false),
    libc("lrand48", &["stdlib.h"], false),
    libc("arc4random", &["stdlib.h"], false),
    libc("arc4random_buf", &["stdlib.h"], false),
    libc("getrandom", &["sys/random.h"], false),
    libc("getentropy", &["unistd.h"], false),
    libc("exit", &["stdlib.h"], true),
    libc("abort", &["stdlib.h"], true),
    libc("_Exit", &["stdlib.h"], true),
    libc("quick_exit", &["stdlib.h"], true),
    libc("_exit", &["unistd.h"], false),
    libc("printf", &["stdio.h"], true),
    libc("puts", &["stdio.h"], true),
    libc("putchar", &["stdio.h"], true),
    libc("vprintf", &["stdio.h"], true),
    libc("perror", &["stdio.h"], true),
    stream("fprintf", &["stdio.h"], true, Gate::Out),
    stream("vfprintf", &["stdio.h"], true, Gate::Out),
    stream("fputs", &["stdio.h"], true, Gate::Out),
    stream("fputc", &["stdio.h"], true, Gate::Out),
    stream("putc", &["stdio.h"], true, Gate::Out),
    stream("fwrite", &["stdio.h"], true, Gate::Out),
    libc("scanf", &["stdio.h"], true),
    libc("vscanf", &["stdio.h"], true),
    libc("getchar", &["stdio.h"], true),
    libc("gets", &["stdio.h"], true),
    stream("fgets", &["stdio.h"], true, Gate::In),
    stream("fgetc", &["stdio.h"], true, Gate::In),
    stream("getc", &["stdio.h"], true, Gate::In),
    stream("fscanf", &["stdio.h"], true, Gate::In),
    stream("vfscanf", &["stdio.h"], true, Gate::In),
    stream("fread", &["stdio.h"], true, Gate::In),
    stream("getline", &["stdio.h"], false, Gate::In),
    libc("setenv", &["stdlib.h"], false),
    libc("putenv", &["stdlib.h"], false),
    libc("unsetenv", &["stdlib.h"], false),
    libc("clearenv", &["stdlib.h"], false),
    libc("chdir", &["unistd.h"], false),
    libc("fchdir", &["unistd.h"], false),
    libc("pthread_create", &["pthread.h"], false),
    libc("thrd_create", &["threads.h"], false),
    std_only("cout", &["iostream"], false),
    std_only("cerr", &["iostream"], false),
    std_only("clog", &["iostream"], false),
    std_only("wcout", &["iostream"], false),
    std_only("wcerr", &["iostream"], false),
    std_only("wclog", &["iostream"], false),
    std_only("cin", &["iostream"], false),
    std_only("wcin", &["iostream"], false),
    std_only("thread", &["thread"], true),
    std_only("jthread", &["thread"], true),
    std_only("async", &["future"], false),
    std_only("random_device", &["random"], true),
    std_only("terminate", &["exception"], false),
];

// frob:ticket 01MAF11KE2J4J001N2C9YDPNGP
fn libc_entry(name: &str) -> Option<&'static Libc> {
    LIBC.iter().find(|l| l.name == name)
}

// frob:ticket 01MAF11KE2J4J001N2C9YDPNGP
/// Whether the call names the stream its function needs to be a use (`fgets(b, n, stdin)`).
fn gate_holds(src: &str, gate: Gate, call: Option<Node<'_>>) -> bool {
    if gate == Gate::None {
        return true;
    }
    let Some(args) = call.and_then(|c| c.child_by_field_name("arguments")) else {
        return false;
    };
    let mut c = args.walk();
    args.named_children(&mut c).any(|a| {
        a.kind() == "identifier"
            && match gate {
                Gate::In => text(src, a) == "stdin",
                _ => matches!(text(src, a), "stdout" | "stderr"),
            }
    })
}

/// What a name binds to at a use site.
enum Bind<'t> {
    /// A variable (local, parameter, global), with its initialiser when it has one.
    Var(Option<Node<'t>>),
    /// A function defined in this file.
    Defined,
    /// A function declared (a prototype) but not defined here.
    Proto,
    /// A macro defined in this file, with whether its replacement may hide a call.
    Macro { hides_call: bool },
    /// Nothing declared in this file.
    Unbound,
}

/// What a use resolves to.
enum Out {
    /// A library function; `maybe` when its supplier is not proven.
    Path { path: String, maybe: bool },
    /// A callee only the preprocessor or the program run can know.
    Computed,
    /// Nothing capability-bearing.
    Nothing,
}

struct Cx<'s> {
    src: &'s str,
    cpp: bool,
    /// Included headers, normalised (`<cstdlib>` is `stdlib.h`).
    includes: BTreeSet<String>,
    /// Whether an `#include` the scanner cannot read (a macro operand) is present.
    opaque_include: bool,
    macros: BTreeMap<String, bool>,
    /// File-scope declarations by name, looked through namespaces and linkage blocks.
    file_scope: BTreeMap<String, FileDecl>,
    /// Every `namespace a = b;` alias, wherever it is declared.
    aliases: Vec<NsAlias>,
    /// Every namespace and class body, for reopened and inline scope merging.
    regions: Vec<Region>,
    /// Out-of-line member definitions as (qualified class path, definition range).
    out_of_line: Vec<(String, (usize, usize))>,
    /// Functions the file defines inside `namespace std`.
    std_defined: BTreeSet<String>,
    /// Whether the file has `using namespace std;` (so `cout` and `thread` name the std objects).
    using_std: bool,
    out: Vec<PathUse>,
}

/// A namespace or class body: its qualified path and byte range.
struct Region {
    path: String,
    /// Whether the namespace is declared `inline` (its names also belong to the parent).
    inline: bool,
    range: (usize, usize),
}

/// A C++ namespace alias and the scope that makes it visible.
struct NsAlias {
    name: String,
    /// The aliased namespace as spelled (`std`, `::std`, `a::b`, or another alias).
    target: String,
    /// Where the alias begins; it is visible only after this.
    start: usize,
    /// Byte ranges where the bare name is visible (every reopening, inline parents, using-directives).
    scopes: Vec<(usize, usize)>,
    /// Qualified paths of the namespaces (or classes) that hold the alias, inline parents included.
    home: Vec<String>,
}

/// Deepest alias chain followed before giving up (a cycle is a compile error).
const ALIAS_DEPTH: usize = 16;

/// A file-scope declaration kind.
#[derive(Clone, Copy)]
enum FileDecl {
    Defined,
    Proto,
    Var,
}

/// Every include-resolved library use in a C (`cpp` false) or C++ syntax tree.
pub(crate) fn scan(src: &str, root: Node<'_>, cpp: bool) -> Vec<PathUse> {
    let mut cx = Cx {
        src,
        cpp,
        includes: BTreeSet::new(),
        opaque_include: false,
        macros: BTreeMap::new(),
        file_scope: BTreeMap::new(),
        aliases: Vec::new(),
        regions: Vec::new(),
        out_of_line: Vec::new(),
        std_defined: BTreeSet::new(),
        using_std: false,
        out: Vec::new(),
    };
    cx.collect(root);
    tracing::debug!(
        cpp,
        includes = cx.includes.len(),
        macros = cx.macros.len(),
        file_decls = cx.file_scope.len(),
        "c: file bound"
    );
    cx.visit(root);
    cx.out
}

// frob:ticket 01MAF11M462CFNMB9ZVAVCQNAG
/// True for the callee of `reinterpret_cast<T>(x)`: a template function named by that keyword.
fn is_reinterpret_cast(src: &str, f: Node<'_>) -> bool {
    f.kind() == "template_function"
        && f.child_by_field_name("name")
            .is_some_and(|n| text(src, n) == "reinterpret_cast")
}

// frob:ticket 01MAF11M462CFNMB9ZVAVCQNAG
/// True for a C-style cast whose target type is a pointer to a `volatile` type (`(volatile T *)addr`),
/// the memory-mapped register access idiom.
fn is_volatile_pointer_cast(src: &str, cast: Node<'_>) -> bool {
    let Some(ty) = cast.child_by_field_name("type") else {
        return false;
    };
    let mut c = ty.walk();
    let volatile = ty
        .children(&mut c)
        .any(|k| k.kind() == "type_qualifier" && text(src, k) == "volatile");
    let mut c = ty.walk();
    let pointer = ty
        .children(&mut c)
        .any(|k| k.kind() == "abstract_pointer_declarator");
    volatile && pointer
}

/// The name node a declarator declares, and whether it declares a function (not a pointer to one).
fn peel(d: Node<'_>) -> Option<(Node<'_>, bool)> {
    let mut cur = d;
    loop {
        match cur.kind() {
            "identifier"
            | "field_identifier"
            | "qualified_identifier"
            | "destructor_name"
            | "operator_name" => return Some((cur, false)),
            "function_declarator" => {
                let inner = cur.child_by_field_name("declarator")?;
                if matches!(
                    inner.kind(),
                    "identifier" | "field_identifier" | "qualified_identifier"
                ) {
                    return Some((inner, true));
                }
                cur = inner;
            }
            _ => {
                cur = cur
                    .child_by_field_name("declarator")
                    .or_else(|| cur.named_child(0))?;
            }
        }
    }
}

/// What `decl` (a `declaration`) declares under `name`: whether it is a function, and its initialiser.
fn declares<'t>(src: &str, decl: Node<'t>, name: &str) -> Option<(bool, Option<Node<'t>>)> {
    let mut c = decl.walk();
    for d in decl.children_by_field_name("declarator", &mut c) {
        let init = (d.kind() == "init_declarator")
            .then(|| d.child_by_field_name("value"))
            .flatten();
        let target = if d.kind() == "init_declarator" {
            d.child_by_field_name("declarator")?
        } else {
            d
        };
        if let Some((n, func)) = peel(target)
            && text(src, n) == name
        {
            return Some((func, init));
        }
    }
    None
}

/// The declarator chain's parameter list (a function definition's or lambda's), if any.
fn params_of(def: Node<'_>) -> Option<Node<'_>> {
    let mut cur = def.child_by_field_name("declarator");
    while let Some(n) = cur {
        if let Some(p) = n.child_by_field_name("parameters") {
            return Some(p);
        }
        cur = n.child_by_field_name("declarator");
    }
    None
}

/// Whether a replacement text may hide a call (it holds a parenthesis or names a library function).
fn body_hides_call(body: &str) -> bool {
    body.contains('(')
        || body
            .split(|c: char| !(c.is_ascii_alphanumeric() || c == '_'))
            .any(|t| libc_entry(t).is_some())
}

impl<'t> Cx<'_> {
    /// Bind includes, macros and file-scope declarations.
    fn collect(&mut self, root: Node<'_>) {
        let mut stack = vec![root];
        while let Some(n) = stack.pop() {
            match n.kind() {
                "preproc_include" => self.bind_include(n),
                "preproc_def" | "preproc_function_def" => {
                    if let Some(name) = n.child_by_field_name("name") {
                        let body = n
                            .child_by_field_name("value")
                            .map_or("", |v| text(self.src, v));
                        let hides = n.kind() == "preproc_function_def" || body_hides_call(body);
                        self.macros.insert(text(self.src, name).to_owned(), hides);
                    }
                }
                "function_definition" => {
                    if let Some((name, _)) = n.child_by_field_name("declarator").and_then(peel) {
                        if in_namespace_std(self.src, n) {
                            self.std_defined.insert(text(self.src, name).to_owned());
                        }
                        self.file_scope
                            .insert(text(self.src, name).to_owned(), FileDecl::Defined);
                    }
                    // a body holds only local scopes
                    continue;
                }
                "declaration" => {
                    let mut c = n.walk();
                    for d in n.children_by_field_name("declarator", &mut c) {
                        let target = if d.kind() == "init_declarator" {
                            d.child_by_field_name("declarator").unwrap_or(d)
                        } else {
                            d
                        };
                        if let Some((name, func)) = peel(target) {
                            let kind = if func { FileDecl::Proto } else { FileDecl::Var };
                            self.file_scope
                                .entry(text(self.src, name).to_owned())
                                .or_insert(kind);
                        }
                    }
                    continue;
                }
                "compound_statement" | "field_declaration_list" => continue,
                _ => {}
            }
            let mut c = n.walk();
            stack.extend(n.children(&mut c));
        }
        self.collect_aliases(root);
    }

    /// Bind every namespace alias in the tree, including those in function bodies, with the
    /// scopes that see them.
    fn collect_aliases(&mut self, root: Node<'_>) {
        let mut found = Vec::new();
        let mut directives = Vec::new();
        let mut stack = vec![root];
        while let Some(n) = stack.pop() {
            match n.kind() {
                "namespace_definition"
                | "struct_specifier"
                | "class_specifier"
                | "union_specifier" => {
                    if let Some(body) = n.child_by_field_name("body") {
                        let inline = n.kind() == "namespace_definition"
                            && n.children(&mut n.walk()).any(|c| c.kind() == "inline");
                        self.regions.push(Region {
                            path: scope_path(self.src, n, true),
                            inline,
                            range: (body.start_byte(), body.end_byte()),
                        });
                    }
                }
                "function_definition" => {
                    if let Some((q, _)) = n
                        .child_by_field_name("declarator")
                        .and_then(peel)
                        .filter(|(q, _)| q.kind() == "qualified_identifier")
                        && let Some(sc) = q.child_by_field_name("scope")
                    {
                        let own = scope_path(self.src, n, false);
                        let class: String = text(self.src, sc).split_whitespace().collect();
                        let path = if own.is_empty() {
                            class
                        } else {
                            format!("{own}::{class}")
                        };
                        self.out_of_line
                            .push((path, (n.start_byte(), n.end_byte())));
                    }
                }
                "namespace_alias_definition" => found.push(n),
                // a class-scope alias is not valid C++ and parses as a field named `namespace`
                "field_declaration"
                    if n.child_by_field_name("type")
                        .is_some_and(|t| text(self.src, t) == "namespace") =>
                {
                    found.push(n);
                }
                "using_declaration"
                    if n.children(&mut n.walk()).any(|c| c.kind() == "namespace") =>
                {
                    directives.push(n);
                }
                _ => {}
            }
            let mut c = n.walk();
            stack.extend(n.children(&mut c));
        }
        for n in found {
            self.bind_alias(n);
        }
        for d in directives {
            self.apply_directive(d);
        }
    }

    /// Bind one alias node (`namespace s = std;` or the field form inside a class).
    fn bind_alias(&mut self, n: Node<'_>) {
        let (name, target) = if n.kind() == "namespace_alias_definition" {
            let Some(name) = n.child_by_field_name("name") else {
                return;
            };
            let Some(target) = n
                .named_children(&mut n.walk())
                .find(|c| c.id() != name.id() && c.kind() != "comment")
            else {
                return;
            };
            (name, target)
        } else {
            match (
                n.child_by_field_name("declarator"),
                n.child_by_field_name("default_value"),
            ) {
                (Some(d), Some(t)) => (d, t),
                _ => return,
            }
        };
        let Some(scope) = n.parent() else { return };
        let name = text(self.src, name).to_owned();
        let (scopes, home) = self.alias_scopes(scope);
        let alias = NsAlias {
            name,
            target: text(self.src, target).split_whitespace().collect(),
            start: n.start_byte(),
            scopes,
            home,
        };
        tracing::debug!(
            alias = %alias.name, target = %alias.target, scopes = alias.scopes.len(),
            "c: namespace alias bound"
        );
        self.aliases.push(alias);
    }

    /// Every range that sees an alias declared directly in `scope`, and the paths that hold it.
    fn alias_scopes(&self, scope: Node<'_>) -> (Vec<(usize, usize)>, Vec<String>) {
        let own = (scope.start_byte(), scope.end_byte());
        let Some(region) = self.regions.iter().find(|r| r.range == own) else {
            return (vec![own], Vec::new());
        };
        let mut scopes = Vec::new();
        let mut home = Vec::new();
        let mut path = region.path.clone();
        loop {
            scopes.extend(
                self.regions
                    .iter()
                    .filter(|r| r.path == path)
                    .map(|r| r.range),
            );
            scopes.extend(
                self.out_of_line
                    .iter()
                    .filter(|(p, _)| *p == path)
                    .map(|(_, r)| *r),
            );
            home.push(path.clone());
            if !self.regions.iter().any(|r| r.path == path && r.inline) {
                break;
            }
            // an inline namespace's names also belong to its parent
            let Some((parent, _)) = path.rsplit_once("::") else {
                scopes.push((0, self.src.len()));
                break;
            };
            path = parent.to_owned();
        }
        tracing::debug!(?home, ranges = scopes.len(), "c: alias scopes merged");
        (scopes, home)
    }

    // frob:ticket 01MAF11KE2J4J001N2C9YDPNGP
    /// A `using namespace N;` makes the aliases held by `N` visible to the rest of its scope.
    fn apply_directive(&mut self, d: Node<'_>) {
        let Some(scope) = d.parent() else { return };
        let Some(target) = d
            .named_children(&mut d.walk())
            .find(|c| c.kind() != "comment")
        else {
            return;
        };
        let target: String = text(self.src, target).split_whitespace().collect();
        let target = target.trim_start_matches("::");
        if target == "std" {
            self.using_std = true;
        }
        let reach = (d.start_byte(), scope.end_byte());
        for a in self
            .aliases
            .iter_mut()
            .filter(|a| a.home.iter().any(|h| h == target))
        {
            tracing::debug!(alias = %a.name, %target, "c: using-directive exposes alias");
            a.scopes.push(reach);
        }
    }

    /// The namespace `scope` really names at byte `at`, following visible aliases (innermost wins).
    fn resolve_ns(&self, scope: &str, at: usize) -> String {
        let mut cur = scope.split_whitespace().collect::<String>();
        for _ in 0..ALIAS_DEPTH {
            let segs: Vec<&str> = cur.split("::").collect();
            let mut hit = None;
            for k in 1..=segs.len() {
                let prefix = segs[..k].join("::");
                let found = self
                    .aliases
                    .iter()
                    .filter(|a| a.start < at || k > 1)
                    .filter(|a| {
                        if k == 1 {
                            a.name == prefix && a.scopes.iter().any(|&(lo, hi)| lo <= at && at < hi)
                        } else {
                            a.home.iter().any(|h| format!("{h}::{}", a.name) == prefix)
                        }
                    })
                    .min_by_key(|a| a.scopes.iter().map(|&(lo, hi)| hi - lo).min());
                if let Some(a) = found {
                    hit = Some((k, a));
                    break;
                }
            }
            let Some((k, alias)) = hit else { return cur };
            tracing::debug!(prefix = %segs[..k].join("::"), target = %alias.target, "c: namespace alias followed");
            cur = std::iter::once(alias.target.as_str())
                .chain(segs[k..].iter().copied())
                .collect::<Vec<_>>()
                .join("::");
        }
        cur
    }

    fn bind_include(&mut self, n: Node<'_>) {
        let Some(path) = n.child_by_field_name("path") else {
            return;
        };
        let raw = text(self.src, path);
        match path.kind() {
            "system_lib_string" | "string_literal" => {
                let inner = raw.trim_matches(['<', '>', '"']).trim();
                let header = normalise_header(inner);
                tracing::debug!(%header, "c: include bound");
                self.includes.insert(header);
            }
            _ => self.opaque_include = true,
        }
    }

    // frob:ticket 01MAF11M462CFNMB9ZVAVCQNAG
    fn visit(&mut self, root: Node<'_>) {
        let mut stack = vec![root];
        while let Some(n) = stack.pop() {
            let mut c = n.walk();
            stack.extend(n.children(&mut c));
            match n.kind() {
                "call_expression" => self.call(n),
                "gnu_asm_expression" => self.language_unsafe(n, "asm"),
                "cast_expression" if is_volatile_pointer_cast(self.src, n) => {
                    self.language_unsafe(n, "volatile_pointer_cast");
                }
                "identifier" if Self::is_reference(n) => self.reference(n),
                "type_identifier"
                    if self.using_std
                        && n.parent()
                            .is_some_and(|p| p.kind() != "qualified_identifier") =>
                {
                    self.type_reference(n);
                }
                "qualified_identifier"
                    if !is_call_function(n)
                        && n.parent()
                            .is_none_or(|p| p.kind() != "qualified_identifier") =>
                {
                    self.qualified(n, n, false);
                }
                _ => {}
            }
        }
    }

    /// True when the identifier is an expression reference, not a declared name, a call's callee
    /// (the call is handled whole) or the member of a qualified name.
    fn is_reference(n: Node<'_>) -> bool {
        let Some(p) = n.parent() else { return false };
        if is_call_function(n) {
            return false;
        }
        if matches!(
            p.kind(),
            "qualified_identifier"
                | "parenthesized_declarator"
                | "parameter_declaration"
                | "optional_parameter_declaration"
                | "preproc_params"
                | "preproc_include"
                | "preproc_def"
                | "preproc_function_def"
                | "enumerator"
                | "using_declaration"
                | "namespace_definition"
                | "namespace_alias_definition"
        ) {
            return false;
        }
        let named = |f: &str| p.child_by_field_name(f).is_some_and(|d| d.id() == n.id());
        !(named("declarator") || named("name"))
    }

    // frob:ticket 01MAF11KE2J4J001N2C9YDPNGP
    /// A non-call reference to a name (a function value, or an object-like macro).
    fn reference(&mut self, id: Node<'_>) {
        let name = text(self.src, id);
        let is_lib = self.bare_entry(name).is_some();
        let bind = self.lookup(name, id);
        let out = match bind {
            Bind::Macro { hides_call: true } => Out::Computed,
            Bind::Proto | Bind::Unbound if is_lib => self.bare_library(name, None),
            _ => Out::Nothing,
        };
        self.emit(id, id, false, out);
    }

    // frob:ticket 01MAF11KE2J4J001N2C9YDPNGP
    /// A bare type name under `using namespace std;` (`thread t(f);`): the std type when its
    /// header is included and nothing in the file declares the name.
    fn type_reference(&mut self, id: Node<'_>) {
        let name = text(self.src, id);
        let Some(entry) = self.bare_entry(name).filter(|e| e.ctor) else {
            return;
        };
        if !matches!(self.lookup(name, id), Bind::Unbound) {
            return;
        }
        let out = match self.bare_library(name, None) {
            Out::Path { path, maybe: false } if !constructs(id, entry.name) => {
                Out::Path { path, maybe: true }
            }
            o => o,
        };
        self.emit(id, id, false, out);
    }

    // frob:ticket 01MAF11M462CFNMB9ZVAVCQNAG
    fn call(&mut self, call: Node<'_>) {
        let Some(f) = call.child_by_field_name("function") else {
            return;
        };
        if self.cpp && is_reinterpret_cast(self.src, f) {
            self.language_unsafe(call, "reinterpret_cast");
            return;
        }
        let out = self.callee(f, 0);
        let out = match (out, f.kind()) {
            (Some(o), _) => o,
            (None, "qualified_identifier") => {
                self.qualified(f, call, true);
                return;
            }
            (None, _) => Out::Nothing,
        };
        self.emit(f, call, true, out);
    }

    /// Resolves a call's callee expression; `None` for a qualified name (handled by the caller).
    fn callee(&self, f: Node<'_>, depth: usize) -> Option<Out> {
        Some(match f.kind() {
            "identifier" => self.call_of(f, depth),
            "qualified_identifier" => return None,
            "parenthesized_expression" | "pointer_expression" => match f.named_child(0) {
                Some(inner) if depth < MAX_ALIAS_DEPTH => {
                    return self.callee(inner, depth + 1).or(Some(Out::Computed));
                }
                _ => Out::Computed,
            },
            "subscript_expression"
            | "call_expression"
            | "conditional_expression"
            | "cast_expression"
            | "comma_expression" => Out::Computed,
            _ if !self.cpp => Out::Computed,
            _ => Out::Nothing,
        })
    }

    // frob:ticket 01MAF11KE2J4J001N2C9YDPNGP
    /// A call of a bare name, resolved through its binding.
    fn call_of(&self, id: Node<'_>, depth: usize) -> Out {
        let name = text(self.src, id);
        match self.lookup(name, id) {
            Bind::Macro { .. } => Out::Computed,
            Bind::Var(init) => self.through_pointer(init, depth),
            Bind::Proto | Bind::Unbound if self.bare_entry(name).is_some() => {
                let call = is_call_function(id).then(|| id.parent()).flatten();
                self.bare_library(name, call)
            }
            Bind::Defined | Bind::Proto | Bind::Unbound => Out::Nothing,
        }
    }

    /// A call through a variable: its initialiser's callee if that resolves (unproven, since the
    /// variable may be reassigned), else unknown.
    fn through_pointer(&self, init: Option<Node<'_>>, depth: usize) -> Out {
        let Some(init) = init else {
            return Out::Computed;
        };
        if depth >= MAX_ALIAS_DEPTH {
            return Out::Computed;
        }
        let target = match init.kind() {
            "identifier" => self.call_of(init, depth + 1),
            "pointer_expression" | "parenthesized_expression" => init
                .named_child(0)
                .filter(|n| n.kind() == "identifier")
                .map_or(Out::Computed, |n| self.call_of(n, depth + 1)),
            _ => Out::Computed,
        };
        match target {
            Out::Path { path, .. } => Out::Path { path, maybe: true },
            _ => Out::Computed,
        }
    }

    // frob:ticket 01MAF11KE2J4J001N2C9YDPNGP
    /// A `scope::name` use in C++ (`std::system`, `::system`).
    fn qualified(&mut self, q: Node<'_>, at: Node<'_>, call: bool) {
        // `a::b::f` nests as `a::(b::f)`: flatten to the scope path `a::b` and the final name
        let mut scope_text = q
            .child_by_field_name("scope")
            .map(|s| (text(self.src, s).to_owned(), s.start_byte()));
        let mut last = q;
        while let Some(inner) = last
            .child_by_field_name("name")
            .filter(|n| n.kind() == "qualified_identifier")
        {
            let seg = inner
                .child_by_field_name("scope")
                .map_or("", |s| text(self.src, s));
            if let Some((t, _)) = scope_text.as_mut() {
                t.push_str("::");
                t.push_str(seg);
            }
            last = inner;
        }
        let Some(name) = last.child_by_field_name("name") else {
            return;
        };
        if !matches!(name.kind(), "identifier" | "type_identifier") {
            return;
        }
        let spelled = text(self.src, name);
        let resolved = scope_text.map(|(t, at)| self.resolve_ns(&t, at));
        let callnode = call.then_some(at);
        if let Some(scope) = resolved.as_deref().map(|r| r.trim_start_matches("::"))
            && let Some(&(sc, _, header)) = SCOPED.iter().find(|s| s.0 == scope && s.1 == spelled)
        {
            let path = format!(
                "{header}.{}.{spelled}",
                sc.rsplit("::").next().unwrap_or(sc)
            );
            let maybe = !self.includes.contains(header);
            self.emit(name, at, call, Out::Path { path, maybe });
            return;
        }
        let Some(entry) = libc_entry(spelled) else {
            return;
        };
        let out = match resolved.as_deref() {
            Some("std" | "::std") if entry.std => {
                let supplied = entry.headers.iter().any(|h| self.includes.contains(*h));
                if self.std_defined.contains(spelled) && !supplied {
                    tracing::debug!(spelled, "c: std name defined by the file itself");
                    Out::Nothing
                } else {
                    let out = self.library(spelled, callnode);
                    // a constructible type is a use where it is built, a May use elsewhere
                    match out {
                        Out::Path { path, maybe: false }
                            if entry.ctor && !call && !constructs(q, entry.name) =>
                        {
                            Out::Path { path, maybe: true }
                        }
                        o => o,
                    }
                }
            }
            // `::system` is the global name: a file-scope function hides it, a local does not
            None if entry.bare => match self.file_scope.get(spelled) {
                Some(FileDecl::Defined | FileDecl::Var) => Out::Nothing,
                _ => self.library(spelled, callnode),
            },
            _ => Out::Nothing,
        };
        self.emit(name, at, call, out);
    }

    // frob:ticket 01MAF11KE2J4J001N2C9YDPNGP
    /// The entry an unqualified `name` can mean: a bare libc function, or a `std` name under
    /// `using namespace std;`.
    fn bare_entry(&self, name: &str) -> Option<&'static Libc> {
        libc_entry(name).filter(|e| e.bare || (self.using_std && e.std))
    }

    // frob:ticket 01MAF11KE2J4J001N2C9YDPNGP
    /// An unqualified library name; a `std`-only one counts only when its header is included.
    fn bare_library(&self, name: &str, call: Option<Node<'_>>) -> Out {
        match self.bare_entry(name) {
            Some(e) if !e.bare && !e.headers.iter().any(|h| self.includes.contains(*h)) => {
                Out::Nothing
            }
            Some(_) => self.library(name, call),
            None => Out::Nothing,
        }
    }

    // frob:ticket 01MAF11KE2J4J001N2C9YDPNGP
    /// The library function `name`, certain when a declaring header is included; a stream
    /// function called without its standard stream names nothing.
    fn library(&self, name: &str, call: Option<Node<'_>>) -> Out {
        let Some(entry) = libc_entry(name) else {
            return Out::Nothing;
        };
        if !gate_holds(self.src, entry.gate, call) {
            return Out::Nothing;
        }
        let path = format!("{}.{}", entry.headers[0], entry.name);
        let proto = matches!(self.file_scope.get(name), Some(FileDecl::Proto));
        let supplied = entry.headers.iter().any(|h| self.includes.contains(*h));
        let maybe = !supplied && (!proto || self.opaque_include);
        Out::Path { path, maybe }
    }

    // frob:ticket 01MAF11M462CFNMB9ZVAVCQNAG
    /// A construct that is unsafe by its syntax alone (inline `asm`, `reinterpret_cast`, a cast to a
    /// pointer to a `volatile` type). `path` is the pseudo-path the `unsafe` vocabulary names; it is
    /// certain, since no header or alias can change what the node is.
    fn language_unsafe(&mut self, at: Node<'_>, path: &str) {
        tracing::debug!(path, "c: language-level unsafe construct");
        self.out.push(path_use(
            at,
            path.to_owned(),
            path.to_owned(),
            true,
            false,
            Vec::new(),
        ));
    }

    fn emit(&mut self, f: Node<'_>, at: Node<'_>, call: bool, out: Out) {
        let (path, maybe, computed) = match out {
            Out::Path { path, maybe } => (path, maybe, false),
            Out::Computed => (String::new(), true, true),
            Out::Nothing => return,
        };
        tracing::debug!(%path, call, maybe, computed, "c: library use");
        let mut used = path_use(at, compact(self.src, f), path, call, maybe, Vec::new());
        used.computed = computed;
        self.out.push(used);
    }

    /// What `name` binds to at `at`: the nearest enclosing declaration, else the file scope.
    fn lookup(&self, name: &str, at: Node<'t>) -> Bind<'t> {
        if let Some(&hides_call) = self.macros.get(name) {
            return Bind::Macro { hides_call };
        }
        let mut cur = at;
        while let Some(p) = cur.parent() {
            match p.kind() {
                "compound_statement" => {
                    let mut found = None;
                    let mut c = p.walk();
                    for s in p.children(&mut c) {
                        if s.start_byte() < at.start_byte()
                            && s.kind() == "declaration"
                            && let Some((func, init)) = declares(self.src, s, name)
                        {
                            found = Some(if func { Bind::Proto } else { Bind::Var(init) });
                        }
                    }
                    if let Some(b) = found {
                        return b;
                    }
                }
                "for_statement" | "for_range_loop" | "if_statement" | "while_statement"
                | "switch_statement" => {
                    let mut c = p.walk();
                    for s in p.children(&mut c) {
                        if s.kind() == "declaration"
                            && let Some((_, init)) = declares(self.src, s, name)
                        {
                            return Bind::Var(init);
                        }
                    }
                    if let Some(d) = p.child_by_field_name("declarator")
                        && peel(d).is_some_and(|(n, _)| text(self.src, n) == name)
                    {
                        return Bind::Var(None);
                    }
                }
                "function_definition" | "lambda_expression" => {
                    if let Some(params) = params_of(p) {
                        let mut c = params.walk();
                        for prm in params.named_children(&mut c) {
                            if let Some(d) = prm.child_by_field_name("declarator")
                                && peel(d).is_some_and(|(n, _)| text(self.src, n) == name)
                            {
                                return Bind::Var(None);
                            }
                        }
                    }
                }
                _ => {}
            }
            cur = p;
        }
        match self.file_scope.get(name) {
            Some(FileDecl::Defined) => Bind::Defined,
            Some(FileDecl::Proto) => Bind::Proto,
            Some(FileDecl::Var) => Bind::Var(None),
            None => Bind::Unbound,
        }
    }
}

// frob:ticket 01MAF11KE2J4J001N2C9YDPNGP
/// Whether the type name `q` is being constructed: it is the declared type of a variable with an
/// initialiser (or any variable, for `random_device`, whose construction draws), or a `new`.
fn constructs(q: Node<'_>, name: &str) -> bool {
    let Some(p) = q.parent() else { return false };
    match p.kind() {
        "new_expression" => true,
        "declaration" | "field_declaration"
            if p.child_by_field_name("type")
                .is_some_and(|t| t.id() == q.id()) =>
        {
            let mut c = p.walk();
            p.children_by_field_name("declarator", &mut c)
                .any(|d| name == "random_device" || d.kind() != "identifier")
        }
        _ => false,
    }
}

/// The qualified path of the namespaces and classes enclosing `n` (and `n` itself when `own`).
fn scope_path(src: &str, n: Node<'_>, own: bool) -> String {
    let mut parts = Vec::new();
    let mut cur = if own { Some(n) } else { n.parent() };
    while let Some(c) = cur {
        if matches!(
            c.kind(),
            "namespace_definition" | "struct_specifier" | "class_specifier" | "union_specifier"
        ) && let Some(name) = c.child_by_field_name("name")
        {
            parts.push(text(src, name).split_whitespace().collect::<String>());
        }
        cur = c.parent();
    }
    parts.reverse();
    parts.join("::")
}

/// Whether `n` sits inside a `namespace std { ... }` body.
fn in_namespace_std(src: &str, n: Node<'_>) -> bool {
    let mut cur = n.parent();
    while let Some(c) = cur {
        if c.kind() == "namespace_definition"
            && c.child_by_field_name("name")
                .is_some_and(|nm| text(src, nm) == "std")
        {
            return true;
        }
        cur = c.parent();
    }
    false
}

/// The C library headers C++ also spells with a leading `c` and no `.h`.
const C_HEADERS: &[&str] = &[
    "assert", "complex", "ctype", "errno", "fenv", "float", "inttypes", "limits", "locale", "math",
    "setjmp", "signal", "stdarg", "stddef", "stdint", "stdio", "stdlib", "string", "tgmath",
    "time", "uchar", "wchar", "wctype",
];

// frob:ticket 01MAF11KE2J4J001N2C9YDPNGP
/// A header spelled `<cstdlib>` is C's `stdlib.h`; every other spelling is kept as written
/// (`<chrono>` and `<condition_variable>` are not C headers).
fn normalise_header(h: &str) -> String {
    match h.strip_prefix('c') {
        Some(rest) if C_HEADERS.contains(&rest) => format!("{rest}.h"),
        _ => h.to_owned(),
    }
}

#[cfg(test)]
mod tests {
    use gob_languages::{Language, ParseLimits, ParseResult, parse};

    use super::*;

    fn uses(cpp: bool, src: &str) -> Vec<PathUse> {
        let lang = if cpp { Language::Cpp } else { Language::C };
        let ParseResult::Parsed(t) = parse(lang, src, &ParseLimits::default()) else {
            panic!("parse");
        };
        scan(&t.text, t.root(), cpp)
    }

    fn paths(cpp: bool, src: &str) -> Vec<(String, bool, bool)> {
        uses(cpp, src)
            .into_iter()
            .map(|u| (u.path, u.maybe, u.computed))
            .collect()
    }

    // frob:tests crates/gob-symbols/src/c_uses.rs::scan
    #[test]
    fn resolves_a_call_through_its_include() {
        let got = paths(
            false,
            "#include <stdlib.h>\nvoid f(const char*c){ system(c); }\n",
        );
        assert_eq!(got, vec![("stdlib.h.system".to_owned(), false, false)]);
    }

    // frob:tests crates/gob-symbols/src/c_uses.rs::scan
    #[test]
    fn cpp_headers_and_std_names_resolve_alike() {
        let got = paths(
            true,
            "#include <cstdlib>\nvoid f(const char*c){ std::system(c); ::getenv(c); }\n",
        );
        assert_eq!(got.len(), 2, "{got:?}");
        assert!(got.iter().all(|(_, maybe, _)| !maybe));
    }

    // frob:tests crates/gob-symbols/src/c_uses.rs::scan
    #[test]
    fn a_local_definition_shadows_the_library() {
        let src = "int system(const char*c){return 0;}\nvoid f(){ system(\"x\"); }\n";
        assert!(uses(false, src).is_empty());
        let local = "#include <stdlib.h>\nvoid f(){ int getenv = 1; (void)getenv; }\n";
        assert!(uses(false, local).is_empty());
    }

    // frob:tests crates/gob-symbols/src/c_uses.rs::scan
    #[test]
    fn strings_and_comments_name_nothing() {
        let src = "#include <stdlib.h>\n// system(x)\nchar *s = \"system(x)\";\n/* getenv */\n";
        assert!(uses(false, src).is_empty());
    }

    // frob:tests crates/gob-symbols/src/c_uses.rs::scan
    #[test]
    fn pointers_and_macros_are_computed() {
        let src = "struct S { int (*run)(const char*); };\nvoid f(struct S *s, int (*fp)(const char*)){ s->run(\"x\"); fp(\"x\"); }\n";
        assert!(paths(false, src).iter().all(|(_, _, c)| *c));
        assert_eq!(paths(false, src).len(), 2);
    }

    // frob:tests crates/gob-symbols/src/c_uses.rs::scan
    #[test]
    fn pointers_and_macros_are_computed_part_2() {
        let mac = "#define RUN system\nvoid f(){ RUN(\"x\"); }\n";
        assert_eq!(paths(false, mac), vec![(String::new(), true, true)]);
    }

    // frob:tests crates/gob-symbols/src/c_uses.rs::scan
    #[test]
    fn an_alias_and_an_unincluded_name_are_unproven() {
        let src = "#include <stdlib.h>\nvoid f(){ int (*r)(const char*) = system; r(\"x\"); }\n";
        let got = paths(false, src);
        assert!(
            got.contains(&("stdlib.h.system".to_owned(), false, false)),
            "{got:?}"
        );
        assert!(
            got.contains(&("stdlib.h.system".to_owned(), true, false)),
            "{got:?}"
        );
    }

    // frob:tests crates/gob-symbols/src/c_uses.rs::scan
    #[test]
    fn an_alias_and_an_unincluded_name_are_unproven_part_2() {
        let bare = paths(false, "void f(){ system(\"x\"); }\n");
        assert_eq!(bare, vec![("stdlib.h.system".to_owned(), true, false)]);
    }

    // frob:ticket 01M688124N09MGJXMHXHVSKPQW
    // frob:tests crates/gob-symbols/src/c_uses.rs::scan
    #[test]
    fn namespace_aliases_resolve_to_std_and_respect_scope() {
        let hdr = "#include <cstdlib>\n";
        let got = |body: &str| paths(true, &format!("{hdr}{body}"));
        let hit = vec![("stdlib.h.system".to_owned(), false, false)];
        assert_eq!(
            got("namespace s = std;\nvoid f(){ s::system(\"x\"); }\n"),
            hit
        );
        assert_eq!(
            got("namespace a = std; namespace b = a;\nvoid f(){ b::system(\"x\"); }\n"),
            hit
        );
        assert_eq!(
            got("void f(){ namespace s = std; s::system(\"x\"); }\n"),
            hit
        );
        assert!(
            got("namespace n { int system(const char*); } namespace s = n;\nvoid f(){ s::system(\"x\"); }\n")
                .is_empty()
        );
        assert!(got("namespace s = std;\nvoid f(){ s::vector; }\n").is_empty());
    }

    // frob:ticket 01M68CKMCEMGZ5V79E8ZCE2A5G
    // frob:tests crates/gob-symbols/src/c_uses.rs::scan
    #[test]
    fn alias_siblings_resolve_like_a_file_scope_alias() {
        let hdr = "#include <cstdlib>\n";
        let got = |body: &str| paths(true, &format!("{hdr}{body}"));
        let hit = vec![("stdlib.h.system".to_owned(), false, false)];
        for body in [
            "namespace s = std; using namespace s;\nvoid f(){ system(\"x\"); }\n",
            "namespace o { namespace s = std; }\nnamespace o { void f(){ s::system(\"x\"); } }\n",
            "namespace o { inline namespace v { namespace s = std; } void f(){ s::system(\"x\"); } }\n",
            "namespace o { inline namespace v { namespace s = std; } }\nvoid f(){ o::s::system(\"x\"); }\n",
            "namespace o { namespace s = std; } using namespace o;\nvoid f(){ s::system(\"x\"); }\n",
            "struct C { namespace s = std; void f(); };\nvoid C::f(){ s::system(\"x\"); }\n",
        ] {
            assert_eq!(got(body), hit, "{body}");
        }
        for body in [
            "namespace n { int system(const char*); } namespace o { namespace s = n; }\nnamespace o { void f(){ s::system(\"x\"); } }\n",
            "namespace o { namespace s = std; }\nvoid f(){ s::system(\"x\"); }\n",
            "namespace o { namespace v { namespace s = std; } }\nvoid f(){ o::s::system(\"x\"); }\n",
        ] {
            assert!(got(body).is_empty(), "{body}");
        }
        let own = "namespace std { int system(const char*) { return 0; } }\nvoid f(){ std::system(\"x\"); }\n";
        assert!(uses(true, own).is_empty());
        assert_eq!(got(own), hit);
    }

    fn has(cpp: bool, src: &str, path: &str) -> Option<bool> {
        paths(cpp, src)
            .into_iter()
            .find(|p| p.0 == path)
            .map(|p| p.1)
    }

    // frob:ticket 01MAF11KE2J4J001N2C9YDPNGP
    // frob:tests crates/gob-symbols/src/c_uses.rs::scan
    #[test]
    fn libc_clock_rng_exit_env_write_and_thread_calls_resolve_through_their_header() {
        for (inc, body, path) in [
            ("time.h", "time(0);", "time.h.time"),
            (
                "time.h",
                "struct timespec t; clock_gettime(1, &t);",
                "time.h.clock_gettime",
            ),
            ("stdlib.h", "rand();", "stdlib.h.rand"),
            (
                "sys/random.h",
                "getrandom(0, 0, 0);",
                "sys/random.h.getrandom",
            ),
            ("stdlib.h", "exit(1);", "stdlib.h.exit"),
            ("stdlib.h", "abort();", "stdlib.h.abort"),
            ("stdlib.h", "_Exit(1);", "stdlib.h._Exit"),
            ("stdlib.h", "setenv(\"A\", \"b\", 1);", "stdlib.h.setenv"),
            ("stdlib.h", "putenv(0);", "stdlib.h.putenv"),
            (
                "pthread.h",
                "pthread_create(0, 0, 0, 0);",
                "pthread.h.pthread_create",
            ),
            ("stdio.h", "printf(\"x\");", "stdio.h.printf"),
            ("stdio.h", "puts(\"x\");", "stdio.h.puts"),
            ("stdio.h", "scanf(\"%d\", 0);", "stdio.h.scanf"),
            ("stdio.h", "getchar();", "stdio.h.getchar"),
        ] {
            let src = format!("#include <{inc}>\nvoid f(void){{ {body} }}\n");
            for cpp in [false, true] {
                assert_eq!(has(cpp, &src, path), Some(false), "{body} cpp={cpp}");
            }
        }
    }

    // frob:ticket 01MAF11KE2J4J001N2C9YDPNGP
    // frob:tests crates/gob-symbols/src/c_uses.rs::scan
    #[test]
    fn a_stream_function_is_a_use_only_on_the_standard_stream() {
        let src =
            |call: &str| format!("#include <stdio.h>\nvoid f(FILE *p, char *b){{ {call} }}\n");
        for cpp in [false, true] {
            assert_eq!(
                has(cpp, &src("fgets(b, 9, stdin);"), "stdio.h.fgets"),
                Some(false)
            );
            assert_eq!(has(cpp, &src("fgets(b, 9, p);"), "stdio.h.fgets"), None);
            assert_eq!(
                has(cpp, &src("fprintf(stderr, \"x\");"), "stdio.h.fprintf"),
                Some(false)
            );
            assert_eq!(
                has(cpp, &src("fprintf(p, \"x\");"), "stdio.h.fprintf"),
                None
            );
            assert_eq!(
                has(cpp, &src("fgets(b, 9, stdout);"), "stdio.h.fgets"),
                None
            );
        }
    }

    // frob:ticket 01MAF11KE2J4J001N2C9YDPNGP
    // frob:tests crates/gob-symbols/src/c_uses.rs::scan
    #[test]
    fn cpp_streams_clocks_and_threads_resolve_through_std() {
        let cases = [
            (
                "#include <iostream>\n",
                "std::cout << 1;",
                "iostream.cout",
                false,
            ),
            (
                "#include <iostream>\n",
                "int x; std::cin >> x;",
                "iostream.cin",
                false,
            ),
            (
                "#include <chrono>\n",
                "auto t = std::chrono::steady_clock::now();",
                "chrono.steady_clock.now",
                false,
            ),
            (
                "#include <thread>\n",
                "std::this_thread::sleep_for(d);",
                "thread.this_thread.sleep_for",
                false,
            ),
            (
                "#include <thread>\n",
                "std::thread t(g); t.join();",
                "thread.thread",
                false,
            ),
            (
                "#include <thread>\n",
                "std::thread([]{}).detach();",
                "thread.thread",
                false,
            ),
            (
                "#include <future>\n",
                "auto r = std::async(g);",
                "future.async",
                false,
            ),
            (
                "#include <random>\n",
                "std::random_device rd;",
                "random.random_device",
                false,
            ),
            (
                "#include <iostream>\nusing namespace std;\n",
                "cout << 1;",
                "iostream.cout",
                false,
            ),
            (
                "#include <thread>\nusing namespace std;\n",
                "thread t(g);",
                "thread.thread",
                false,
            ),
            // a mention that builds nothing is only a May use
            (
                "#include <thread>\n",
                "std::thread t;",
                "thread.thread",
                true,
            ),
            (
                "#include <thread>\n#include <vector>\n",
                "std::vector<std::thread> v;",
                "thread.thread",
                true,
            ),
            // no header proves it
            ("", "std::cout << 1;", "iostream.cout", true),
        ];
        for (inc, body, path, maybe) in cases {
            let src = format!("{inc}void g(); void f(int d){{ {body} }}\n");
            assert_eq!(has(true, &src, path), Some(maybe), "{body}");
        }
    }

    // frob:ticket 01MAF11KE2J4J001N2C9YDPNGP
    // frob:tests crates/gob-symbols/src/c_uses.rs::scan
    #[test]
    fn std_only_names_without_std_are_not_the_library_and_locals_hide_it() {
        let src = "#include <iostream>\n#include <thread>\nvoid f(){ int thread = 1; int cout = 2; (void)thread; (void)cout; }\n";
        assert!(paths(true, src).is_empty(), "{:?}", paths(true, src));
        let bare = "#include <iostream>\nvoid cout(); void f(){ cout(); }\n";
        assert!(paths(true, bare).is_empty());
        // a project's own namespace is not std
        let own =
            "#include <thread>\nnamespace my { struct thread{}; }\nvoid f(){ my::thread t; }\n";
        assert!(paths(true, own).is_empty());
        // a local function named like a libc call names nothing
        let local = "int time(int) { return 0; }\nvoid f(){ time(0); rand_r(0); }\n";
        assert!(!paths(false, local).iter().any(|p| p.0 == "time.h.time"));
    }

    // frob:ticket 01MAF11KE2J4J001N2C9YDPNGP
    // frob:tests crates/gob-symbols/src/c_uses.rs::normalise_header
    #[test]
    fn only_c_library_headers_lose_their_leading_c() {
        assert_eq!(normalise_header("cstdlib"), "stdlib.h");
        assert_eq!(normalise_header("ctime"), "time.h");
        assert_eq!(normalise_header("chrono"), "chrono");
        assert_eq!(normalise_header("condition_variable"), "condition_variable");
        assert_eq!(normalise_header("sys/time.h"), "sys/time.h");
    }

    // frob:ticket 01MAF11M462CFNMB9ZVAVCQNAG
    // frob:tests crates/gob-symbols/src/c_uses.rs::scan
    #[test]
    fn unsafe_constructs_are_found_by_syntax_or_header() {
        let has = |cpp: bool, src: &str, path: &str| paths(cpp, src).iter().any(|p| p.0 == path);
        for cpp in [false, true] {
            assert!(has(cpp, "void f(){ asm(\"nop\"); }", "asm"));
            assert!(has(
                cpp,
                "void f(){ __asm__ volatile(\"nop\" ::: \"memory\"); }",
                "asm"
            ));
            assert!(has(
                cpp,
                "void f(unsigned a){ *(volatile unsigned *)a = 1; }",
                "volatile_pointer_cast"
            ));
            assert!(has(
                cpp,
                "#include <setjmp.h>\njmp_buf b; void f(){ if (setjmp(b)) {} longjmp(b, 1); }",
                "setjmp.h.setjmp"
            ));
            assert!(has(
                cpp,
                "#include <setjmp.h>\njmp_buf b; void f(){ longjmp(b, 1); }",
                "setjmp.h.longjmp"
            ));
            // a plain cast, a non-volatile pointer cast, strings and comments name nothing
            assert!(paths(cpp, "void f(long a){ *(int *)a = 1; }").is_empty());
            assert!(
                paths(
                    cpp,
                    "const char *s = \"asm(x) reinterpret_cast longjmp\"; /* asm(\"x\"); */"
                )
                .is_empty()
            );
        }
        assert!(has(
            true,
            "void f(long a){ auto p = reinterpret_cast<int *>(a); }",
            "reinterpret_cast"
        ));
        assert!(has(
            true,
            "#include <csetjmp>\nstd::jmp_buf b; void f(){ std::longjmp(b, 1); }",
            "setjmp.h.longjmp"
        ));
        // C has no reinterpret_cast
        assert!(!has(
            false,
            "void f(long a){ int *p = reinterpret_cast<int *>(a); }",
            "reinterpret_cast"
        ));
        // static_cast and const_cast are not unsafe
        assert!(!has(
            true,
            "void f(long a){ auto p = static_cast<int>(a); }",
            "reinterpret_cast"
        ));
    }
}
