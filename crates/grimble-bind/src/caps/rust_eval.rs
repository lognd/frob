//! Rust `code.eval` (ticket 01MAF11RCDM9Y1X36MSJ51V8XB): a string, a script file or a module image
//! handed to something that runs it as code.
//!
//! Three shapes are read, each only in a file that names the crate involved:
//!
//! * a method call on a receiver `rstype` resolves to an engine type (`rhai::Engine`,
//!   `mlua::Lua`, `pyo3::Python`, `rustpython_vm::VirtualMachine`, `wasmtime::Linker`,
//!   `boa_engine::Context`, ...) and names a running method ([`TYPED`]). A receiver whose type
//!   cannot be proven, in a file that names such a crate and calls such a method, is a May use
//!   (Unresolved, never silently clean);
//! * a function call whose import-resolved path is a running function (`PyModule::from_code`,
//!   `wasmtime::Instance::new`, `evalexpr::eval`; [`STATIC`]); an unresolved two-segment spelling is
//!   a May use;
//! * a spawn of a shell or an interpreter handed a command string
//!   (`Command::new("sh").arg("-c").arg(s)`, `python -c`, `node -e`, `cmd /c`, `powershell -Command`),
//!   followed through the builder chain and a `let`-bound builder. A literal program with a literal
//!   command flag is certain; one whose arguments cannot all be followed, or a shell with no
//!   arguments at all (it reads its script from standard input), is May; a program built at run
//!   time is May only when a literal command flag is passed to it.
//!
//! Not read, and so never reported here: a crate outside [`TYPED`] and [`STATIC`] (a call into a
//! registry dependency with no vocabulary row is already `unbounded-effect/unvouched-dependency`),
//! and a program built at run time given its command flag by a value. `libloading` and `dlopen` are
//! `ffi`, not `code.eval`: loading a library evaluates no string. The script a spawned shell runs
//! is not scanned for its own effects.

// frob:ticket 01MAF11RCDM9Y1X36MSJ51V8XB

use gob_languages::{Language, ParseLimits, ParseResult, parse};
use tree_sitter::Node;

use super::rstype::{self, TypedCall};
use super::{Use, Uses, owner_of_use, route, scan_files, unit_at};
use crate::eval::Cx;

/// The atom reported.
const ATOM: &str = "code.eval";

/// One engine type: the crate roots that may spell it, its name, and the methods that run code.
type TypedRow = (
    &'static [&'static str],
    &'static str,
    &'static [&'static str],
);

/// Engine types whose methods run source text, a script file, a compiled script or a module.
const TYPED: &[TypedRow] = &[
    (
        &["rhai"],
        "Engine",
        &[
            "eval",
            "eval_with_scope",
            "eval_expression",
            "eval_expression_with_scope",
            "eval_file",
            "eval_file_with_scope",
            "eval_ast",
            "eval_ast_with_scope",
            "run",
            "run_with_scope",
            "run_file",
            "run_file_with_scope",
            "run_ast",
            "run_ast_with_scope",
            "call_fn",
            "call_fn_with_options",
        ],
    ),
    (&["mlua"], "Lua", &["load"]),
    (
        &["mlua"],
        "Chunk",
        &[
            "exec",
            "eval",
            "call",
            "exec_async",
            "eval_async",
            "call_async",
            "into_function",
            "into_function_async",
        ],
    ),
    (&["rlua"], "Context", &["load"]),
    (&["rlua"], "Chunk", &["exec", "eval", "call"]),
    (&["hlua"], "Lua", &["execute", "execute_from_reader"]),
    (
        &["pyo3"],
        "Python",
        &["eval", "run", "eval_bound", "run_bound"],
    ),
    (
        &["rustpython_vm", "rustpython"],
        "VirtualMachine",
        &[
            "run_code_string",
            "run_simple_string",
            "run_code_obj",
            "run_script",
        ],
    ),
    (
        &["wasmtime"],
        "Linker",
        &["instantiate", "instantiate_async"],
    ),
    (
        &["wasmtime"],
        "InstancePre",
        &["instantiate", "instantiate_async"],
    ),
    (
        &["wasmi"],
        "Linker",
        &["instantiate", "instantiate_and_start"],
    ),
    (&["boa_engine"], "Context", &["eval"]),
    (
        &["deno_core"],
        "JsRuntime",
        &["execute_script", "execute_script_static"],
    ),
    (
        &["rquickjs"],
        "Ctx",
        &["eval", "eval_file", "eval_with_options"],
    ),
];

/// Functions called by path that run code: `(crate roots, type or "" for a free function, names)`.
const STATIC: &[TypedRow] = &[
    (&["pyo3"], "PyModule", &["from_code", "from_code_bound"]),
    (&["wasmtime"], "Instance", &["new", "new_async"]),
    (&["wasmer"], "Instance", &["new"]),
    (
        &["evalexpr"],
        "",
        &[
            "eval",
            "eval_with_context",
            "eval_with_context_mut",
            "eval_int",
            "eval_float",
            "eval_number",
            "eval_string",
            "eval_boolean",
            "eval_tuple",
            "eval_empty",
        ],
    ),
];

/// Every crate root the rows above name: a file mentioning none is not read.
fn roots() -> impl Iterator<Item = &'static str> {
    TYPED
        .iter()
        .chain(STATIC)
        .flat_map(|(roots, ..)| roots.iter().copied())
}

/// Programs that run the string given with a command flag, by family.
#[derive(Clone, Copy, PartialEq, Eq)]
enum Family {
    /// `sh -c`, `bash -lc`, `fish -c`, `nu -c`.
    Posix,
    /// `cmd /c`.
    Cmd,
    /// `pwsh -Command`, `powershell -EncodedCommand`.
    PowerShell,
    /// `python -c`.
    Python,
    /// `node -e`, `bun -e`, `perl -e`, `ruby -e`, `lua -e`, `Rscript -e`, `osascript -e`.
    EFlag,
    /// `php -r`.
    PhpR,
    /// `deno eval CODE`.
    DenoEval,
}

/// The family of a program name (directory, `.exe` and case ignored), `None` for any other.
fn family(program: &str) -> Option<Family> {
    let base = gob_symbols::shell_spawn::base_name(program).to_ascii_lowercase();
    Some(match base.as_str() {
        "sh" | "bash" | "zsh" | "dash" | "ksh" | "ash" | "mksh" | "fish" | "csh" | "tcsh"
        | "yash" | "nu" | "xonsh" | "elvish" | "rc" | "es" | "busybox" => Family::Posix,
        "cmd" => Family::Cmd,
        "pwsh" | "powershell" => Family::PowerShell,
        "python" | "python2" | "python3" | "py" | "pypy" | "pypy3" => Family::Python,
        "node" | "nodejs" | "bun" | "perl" | "ruby" | "lua" | "luajit" | "rscript"
        | "osascript" => Family::EFlag,
        "php" => Family::PhpR,
        "deno" => Family::DenoEval,
        _ => return None,
    })
}

/// Programs that run another program named in their arguments.
const WRAPPERS: &[&str] = &[
    "env", "sudo", "doas", "nohup", "nice", "time", "timeout", "stdbuf", "setsid", "exec", "xargs",
    "ionice", "chroot", "runas", "command",
];

/// True when `base` (a lower-case program name) is a wrapper.
fn is_wrapper(program: &str) -> bool {
    let base = gob_symbols::shell_spawn::base_name(program).to_ascii_lowercase();
    WRAPPERS.contains(&base.as_str())
}

/// True when argument `a` is a flag that makes a program of `fam` run the next word as code.
fn is_command_flag(fam: Family, a: &str) -> bool {
    let short_with = |chars: &[char]| {
        a.len() > 1
            && a.starts_with('-')
            && !a.starts_with("--")
            && a[1..].chars().all(|c| c.is_ascii_alphabetic())
            && a[1..].chars().any(|c| chars.contains(&c))
    };
    match fam {
        Family::Posix => short_with(&['c']) || a == "--command",
        Family::Cmd => {
            let l = a.to_ascii_lowercase();
            ["/c", "/k", "/r"].iter().any(|f| {
                l == *f || l.starts_with(&format!("{f} ")) || l.starts_with(&format!("{f}\""))
            })
        }
        Family::PowerShell => {
            let l = a.to_ascii_lowercase();
            let Some(name) = l.strip_prefix(['-', '/']) else {
                return false;
            };
            !name.is_empty()
                && ("command".starts_with(name)
                    || name == "e"
                    || (name.len() >= 2 && "encodedcommand".starts_with(name)))
        }
        Family::Python => short_with(&['c']),
        Family::EFlag => short_with(&['e', 'E']) || a == "--eval" || a == "--print" || a == "-p",
        Family::PhpR => a == "-r",
        Family::DenoEval => a == "eval",
    }
}

/// One argument of a spawn: a literal word or a value.
#[derive(Clone, Debug, PartialEq, Eq)]
enum Arg {
    Lit(String),
    Unknown,
}

/// What the builder chain of a spawn is known to pass.
#[derive(Default)]
struct Spawn {
    args: Vec<Arg>,
    /// False when an argument list or the builder itself could not be followed to the end.
    complete: bool,
    /// True when an argument is added under a branch or loop.
    conditional: bool,
    /// True when the builder is run (`spawn`, `status`, `output`, `exec`).
    ran: bool,
}

/// How a spawn judged: certain, or only possible.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Verdict {
    Certain,
    May,
}

/// Node kinds that make the code under them run zero or many times.
const CONDITIONAL: &[&str] = &[
    "if_expression",
    "match_expression",
    "while_expression",
    "for_expression",
    "loop_expression",
    "closure_expression",
    "async_block",
    "try_block",
];

fn text<'a>(src: &'a str, n: Node<'_>) -> &'a str {
    &src[n.start_byte()..n.end_byte()]
}

/// The value of a plain string literal node, or `None` for anything else (escapes included).
// frob:ticket 01MAF11RCDM9Y1X36MSJ51V8XB
fn literal(src: &str, n: Node<'_>) -> Option<String> {
    let t = text(src, n);
    match n.kind() {
        "string_literal" => {
            let inner = t.strip_prefix('"')?.strip_suffix('"')?;
            (!inner.contains('\\')).then(|| inner.to_owned())
        }
        "raw_string_literal" => {
            let body = t.strip_prefix('r')?;
            let hashes = body.chars().take_while(|c| *c == '#').count();
            let inner = body.get(hashes + 1..body.len().checked_sub(hashes + 1)?)?;
            Some(inner.to_owned())
        }
        "reference_expression" => literal(src, n.child_by_field_name("value")?),
        "parenthesized_expression" => {
            let mut c = n.walk();
            let inner = n.named_children(&mut c).next()?;
            literal(src, inner)
        }
        _ => None,
    }
}

/// The argument nodes of call `call`.
fn call_args(call: Node<'_>) -> Vec<Node<'_>> {
    let Some(args) = call.child_by_field_name("arguments") else {
        return Vec::new();
    };
    let mut c = args.walk();
    args.named_children(&mut c)
        .filter(|n| !n.kind().ends_with("comment"))
        .collect()
}

/// Apply one builder method call to `spawn`.
// frob:ticket 01MAF11RCDM9Y1X36MSJ51V8XB
fn apply(src: &str, method: &str, call: Node<'_>, conditional: bool, spawn: &mut Spawn) {
    spawn.conditional |= conditional;
    match method {
        "spawn" | "status" | "output" | "exec" | "spawn_async" => spawn.ran = true,
        "arg" => {
            let word = call_args(call)
                .first()
                .and_then(|a| literal(src, *a))
                .map_or(Arg::Unknown, Arg::Lit);
            spawn.args.push(word);
        }
        "args" => {
            let list = call_args(call).first().copied();
            let array = list.and_then(|l| {
                let l = if l.kind() == "reference_expression" {
                    l.child_by_field_name("value")?
                } else {
                    l
                };
                (l.kind() == "array_expression").then_some(l)
            });
            if let Some(arr) = array {
                let mut c = arr.walk();
                for e in arr.named_children(&mut c) {
                    spawn
                        .args
                        .push(literal(src, e).map_or(Arg::Unknown, Arg::Lit));
                }
            } else {
                spawn.args.push(Arg::Unknown);
                spawn.complete = false;
            }
        }
        _ => {}
    }
}

/// Walk the method chain above `start`, applying each step; returns the last node of the chain.
fn walk_chain<'t>(src: &str, start: Node<'t>, conditional: bool, spawn: &mut Spawn) -> Node<'t> {
    let mut cur = start;
    loop {
        let Some(parent) = cur.parent() else {
            return cur;
        };
        let is_receiver =
            parent.kind() == "field_expression" && parent.child_by_field_name("value") == Some(cur);
        let call = parent.parent().filter(|g| {
            g.kind() == "call_expression" && g.child_by_field_name("function") == Some(parent)
        });
        let (true, Some(call)) = (is_receiver, call) else {
            return cur;
        };
        let method = parent
            .child_by_field_name("field")
            .map(|f| text(src, f))
            .unwrap_or_default();
        apply(src, method, call, conditional, spawn);
        cur = call;
    }
}

/// True when `n` sits under a construct that may run zero or many times, below `block`.
fn conditional_under(n: Node<'_>, block: Node<'_>) -> bool {
    let mut cur = n;
    while let Some(p) = cur.parent() {
        if p == block {
            return false;
        }
        if CONDITIONAL.contains(&p.kind()) {
            return true;
        }
        cur = p;
    }
    false
}

/// Every identifier named `name` under `n`, in source order.
fn idents<'t>(src: &str, n: Node<'t>, name: &str, out: &mut Vec<Node<'t>>) {
    if n.kind() == "identifier" && text(src, n) == name {
        out.push(n);
    }
    let mut c = n.walk();
    for ch in n.children(&mut c) {
        idents(src, ch, name, out);
    }
}

/// Follow a `let`-bound builder through the rest of its block; any use other than a method call
/// on it leaves the builder incomplete.
// frob:ticket 01MAF11RCDM9Y1X36MSJ51V8XB
fn follow_binding(src: &str, decl: Node<'_>, spawn: &mut Spawn) {
    let Some(pattern) = decl.child_by_field_name("pattern") else {
        spawn.complete = false;
        return;
    };
    if text(src, pattern) == "_" {
        // `let _ = ..;` drops the builder at once
        return;
    }
    let block = decl.parent().filter(|b| b.kind() == "block");
    let (Some(block), "identifier") = (block, pattern.kind()) else {
        spawn.complete = false;
        return;
    };
    let name = text(src, pattern);
    let mut found = Vec::new();
    idents(src, block, name, &mut found);
    let mut rebinds = 0usize;
    for id in found
        .into_iter()
        .filter(|i| i.start_byte() >= decl.end_byte())
    {
        let Some(p) = id.parent() else {
            spawn.complete = false;
            return;
        };
        if p.kind() == "let_declaration" && p.child_by_field_name("pattern") == Some(id) {
            rebinds += 1;
            continue;
        }
        let is_receiver =
            p.kind() == "field_expression" && p.child_by_field_name("value") == Some(id);
        let call = p.parent().filter(|g| {
            g.kind() == "call_expression" && g.child_by_field_name("function") == Some(p)
        });
        let (true, Some(call)) = (is_receiver, call) else {
            spawn.complete = false;
            continue;
        };
        let method = p
            .child_by_field_name("field")
            .map(|f| text(src, f))
            .unwrap_or_default();
        let conditional = conditional_under(id, block);
        apply(src, method, call, conditional, spawn);
        walk_chain(src, call, conditional, spawn);
    }
    if rebinds > 0 {
        spawn.complete = false;
    }
}

/// The call node at `offset` whose callee is a path, or `None`.
fn call_at(root: Node<'_>, offset: usize) -> Option<Node<'_>> {
    let mut cur = root.descendant_for_byte_range(offset, offset)?;
    loop {
        if cur.kind() == "call_expression" && cur.start_byte() == offset {
            return Some(cur);
        }
        cur = cur.parent()?;
    }
}

/// Judge a spawn: the program (a literal or `None`) with the arguments the builder passes.
// frob:ticket 01MAF11RCDM9Y1X36MSJ51V8XB
fn judge(program: Option<&str>, spawn: &Spawn) -> Option<(Verdict, String)> {
    let unsure = |v: Verdict| {
        if spawn.conditional { Verdict::May } else { v }
    };
    let has_unknown = spawn.args.contains(&Arg::Unknown);
    let lits: Vec<&str> = spawn
        .args
        .iter()
        .filter_map(|a| match a {
            Arg::Lit(s) => Some(s.as_str()),
            Arg::Unknown => None,
        })
        .collect();
    let Some(program) = program else {
        // a program built at run time: only a literal command flag makes it a suspect
        let flag = lits.iter().find(|a| {
            [
                Family::Posix,
                Family::Cmd,
                Family::PowerShell,
                Family::Python,
                Family::EFlag,
            ]
            .iter()
            .any(|f| is_command_flag(*f, a))
        })?;
        return Some((Verdict::May, format!("(<program> {flag})")));
    };
    let (program, lits, has_unknown) = if is_wrapper(program) {
        // `env sh -c ..`: the program that runs is the first literal word that names one
        let at = lits.iter().position(|a| family(a).is_some());
        match at {
            Some(i) => (lits[i].to_owned(), lits[i + 1..].to_vec(), has_unknown),
            None if has_unknown || !spawn.complete => {
                return Some((Verdict::May, format!("({program} <program>)")));
            }
            None => return None,
        }
    } else {
        (program.to_owned(), lits, has_unknown)
    };
    let fam = family(&program)?;
    if let Some(flag) = lits.iter().find(|a| is_command_flag(fam, a)) {
        return Some((unsure(Verdict::Certain), format!("({program} {flag})")));
    }
    if has_unknown || !spawn.complete {
        return Some((Verdict::May, format!("({program} <arguments>)")));
    }
    // all words are known and none is a command flag: a script file runs, or a shell reads its
    // script from standard input
    let reads_stdin = matches!(fam, Family::Posix | Family::Cmd | Family::PowerShell)
        && lits
            .iter()
            .all(|a| a.starts_with('-') || a.starts_with('/'));
    (reads_stdin && spawn.ran).then(|| (Verdict::May, format!("({program} <standard input>)")))
}

/// The spawn started by the `Command::new` call at byte `offset` of `src`, judged.
// frob:ticket 01MAF11RCDM9Y1X36MSJ51V8XB
fn judge_spawn(src: &str, offset: usize) -> Option<(Verdict, String)> {
    let ParseResult::Parsed(tree) = parse(Language::Rust, src, &ParseLimits::default()) else {
        return None;
    };
    let ctor = call_at(tree.root(), offset)?;
    let program = call_args(ctor).first().and_then(|a| literal(src, *a));
    let mut spawn = Spawn {
        complete: true,
        ..Spawn::default()
    };
    let last = walk_chain(src, ctor, false, &mut spawn);
    match last.parent() {
        Some(decl)
            if decl.kind() == "let_declaration"
                && decl.child_by_field_name("value") == Some(last) =>
        {
            follow_binding(src, decl, &mut spawn);
        }
        // a builder returned, passed on or stored: its arguments are not all seen
        Some(p) if !is_statement_end(p) => spawn.complete = false,
        _ => {}
    }
    judge(program.as_deref(), &spawn)
}

/// True when `p` ends a chain whose value is dropped (`..;`).
fn is_statement_end(p: Node<'_>) -> bool {
    matches!(p.kind(), "expression_statement")
}

/// One use found in a file.
struct Found {
    offset: usize,
    line: u32,
    callee: String,
    certain: bool,
}

/// The crate roots of the type path `ty` match one of `roots` and its last segment is `name`.
fn type_is(ty: &str, roots: &[&str], name: &str) -> bool {
    let mut segs = ty.split("::");
    segs.next().is_some_and(|r| roots.contains(&r)) && ty.rsplit("::").next() == Some(name)
}

/// True for a type path that names a repository item rather than an external crate.
fn is_repo_path(ty: &str) -> bool {
    ty.starts_with("crate::") || ty.starts_with("self::") || ty.starts_with("super::")
}

/// The engine method calls: provable receivers are certain, unprovable ones May.
// frob:ticket 01MAF11RCDM9Y1X36MSJ51V8XB
fn method_calls(src: &str) -> Vec<Found> {
    let mut out = Vec::new();
    for c in rstype::typed_calls(src) {
        let TypedCall {
            ty,
            method,
            offset,
            line,
        } = c;
        for (roots, name, methods) in TYPED {
            if !methods.contains(&method.as_str()) {
                continue;
            }
            let certain = match ty.as_deref() {
                Some(t) if type_is(t, roots, name) => true,
                Some(t) if !is_repo_path(t) => continue,
                _ => {
                    if !roots.iter().any(|r| src.contains(r)) {
                        continue;
                    }
                    false
                }
            };
            out.push(Found {
                offset,
                line,
                callee: match (&ty, certain) {
                    (Some(t), true) => format!("{t}.{method}"),
                    _ => format!("<unresolved receiver>.{method}"),
                },
                certain,
            });
        }
    }
    // a provable use on a line hides the unprovable reading of the same line
    let certain_lines: Vec<(u32, String)> = out
        .iter()
        .filter(|f| f.certain)
        .map(|f| (f.line, f.callee.clone()))
        .collect();
    out.retain(|f| f.certain || !certain_lines.iter().any(|(l, _)| *l == f.line));
    out.sort_by_key(|f| (f.offset, !f.certain));
    out.dedup_by_key(|f| (f.offset, f.certain));
    out
}

/// The function calls by path that run code.
// frob:ticket 01MAF11RCDM9Y1X36MSJ51V8XB
fn path_calls(src: &str) -> Vec<Found> {
    let mut out = Vec::new();
    for pu in gob_symbols::path_uses("rust", src) {
        if !pu.call || pu.computed {
            continue;
        }
        let segs: Vec<&str> = pu.path.split("::").collect();
        let Some((&func, head)) = segs.split_last() else {
            continue;
        };
        for (roots, ty, names) in STATIC {
            if !names.contains(&func) {
                continue;
            }
            let (typed, free) = (!ty.is_empty(), ty.is_empty());
            let owner_ok = if typed { head.last() == Some(ty) } else { free };
            if !owner_ok {
                continue;
            }
            let root_ok = head.first().is_some_and(|r| roots.contains(r));
            if root_ok && head.len() >= if typed { 2 } else { 1 } {
                out.push(Found {
                    offset: pu.offset,
                    line: pu.line,
                    callee: pu.path.clone(),
                    certain: !pu.maybe,
                });
            } else if typed && head.len() == 1 && roots.iter().any(|r| src.contains(r)) {
                // `PyModule::from_code` spelled through a glob import: the type is not proven
                out.push(Found {
                    offset: pu.offset,
                    line: pu.line,
                    callee: pu.path.clone(),
                    certain: false,
                });
            }
        }
    }
    out
}

/// Whether a resolved path is the command constructor of a known process crate.
// frob:ticket 01MAFPGP4Z7K5JRFB9104R1529
fn is_spawn_path(path: &str) -> bool {
    let parts: Vec<&str> = path.split("::").collect();
    matches!(
        parts.as_slice(),
        [krate, "process", "Command", "new"] if matches!(*krate, "std" | "tokio")
    ) || matches!(parts.as_slice(), ["async_process", "Command", "new"])
}

/// The spawns of a shell or interpreter handed a command string.
// frob:ticket 01MAF11RCDM9Y1X36MSJ51V8XB
fn spawn_calls(src: &str) -> Vec<Found> {
    gob_symbols::path_uses("rust", src)
        .into_iter()
        .filter(|pu| pu.call && !pu.computed && is_spawn_path(&pu.path))
        .filter_map(|pu| {
            let (verdict, shown) = judge_spawn(src, pu.offset)?;
            Some(Found {
                offset: pu.offset,
                line: pu.line,
                callee: format!("{}{shown}", pu.path),
                certain: verdict == Verdict::Certain && !pu.maybe,
            })
        })
        .collect()
}

/// The Rust `code.eval` uses of every file, routed to the owner of their unit.
// frob:ticket 01MAF11RCDM9Y1X36MSJ51V8XB
pub(super) fn scan(cx: &Cx<'_>, uses: &mut Uses) {
    let mut added = 0usize;
    for path in scan_files(cx) {
        let Some(code) = cx.code.file(path) else {
            continue;
        };
        if code.language != "rust" {
            continue;
        }
        let Some(src) = code.source() else { continue };
        let engines = roots().any(|r| src.contains(r));
        if !engines && !src.contains("Command") {
            continue;
        }
        let Some(symbols) = code.symbols() else {
            continue;
        };
        let file_unit = gob_symbols::Symref::file(path).to_string();
        let mut found = Vec::new();
        if engines {
            found.extend(method_calls(&src));
            found.extend(path_calls(&src));
        }
        if src.contains("Command") {
            found.extend(spawn_calls(&src));
        }
        for f in found {
            let (unit, qual) = unit_at(cx, symbols, &file_unit, f.offset);
            let Some(owner) = owner_of_use(cx, &unit, path) else {
                tracing::debug!(file = path, unit = %unit, "rust code.eval use has no ownership unit");
                continue;
            };
            tracing::debug!(file = path, line = f.line, callee = %f.callee, certain = f.certain, "rust code.eval use");
            added += 1;
            route(
                uses,
                &owner,
                Use {
                    atom: ATOM.to_owned(),
                    file: path.to_owned(),
                    unit,
                    qual,
                    line: Some(f.line),
                    offset: Some(f.offset),
                    callee: f.callee,
                    certain: f.certain,
                    arg: None,
                    origin: None,
                    delete: false,
                },
            );
        }
    }
    tracing::info!(added, "rust code.eval uses added");
}

#[cfg(test)]
mod tests {
    use super::*;

    fn spawn_of(body: &str) -> Option<(Verdict, String)> {
        let src = format!(
            "use std::{}::Command;\nfn f(s: &str) {{\n{body}\n}}\n",
            "process"
        );
        let off = src.find("Command::new").unwrap();
        judge_spawn(&src, off)
    }

    // frob:ticket 01MAF11RCDM9Y1X36MSJ51V8XB
    #[test]
    fn a_shell_with_a_command_flag_is_certain() {
        let v = spawn_of("Command::new(\"sh\").arg(\"-c\").arg(s).status().unwrap();");
        assert_eq!(v.map(|x| x.0), Some(Verdict::Certain));
    }

    // frob:ticket 01MAG0S0H30MC18TT4WKSC7SVQ
    #[test]
    fn a_shell_with_a_combined_command_flag_is_certain() {
        let v = spawn_of(
            "let mut c = Command::new(\"bash\");\nc.args([\"-lc\", s]);\nc.spawn().unwrap();",
        );
        assert_eq!(v.map(|x| x.0), Some(Verdict::Certain));
    }

    // frob:ticket 01MAF11RCDM9Y1X36MSJ51V8XB
    #[test]
    fn a_named_program_and_a_script_file_are_not_eval() {
        assert!(spawn_of("Command::new(\"git\").arg(\"-c\").arg(s).status().unwrap();").is_none());
        assert!(spawn_of("Command::new(\"sh\").arg(\"run.sh\").status().unwrap();").is_none());
    }
}
