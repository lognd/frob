//! The Bash scanner: `echo`, `printf` (not `-v`), the std-stream redirections (`>&2`, `2>&1`,
//! `>/dev/stderr`, `/dev/fd/N`), user wrapper functions, with captured output (command
//! substitution, pipelines, file redirects) and own functions shadowing.

// frob:ticket 01M63G1MW58WP8VBQ7T6NKDAMD
// frob:ticket 01M92B4B15NQSQMHXJG8PPGWCD

use std::collections::{BTreeMap, BTreeSet};

use gob_languages::{Language, ParseLimits, ParseResult, parse};
use tree_sitter::Node;

use super::bash_eval::{Target, reads_stdin_script, target, wrapped_run};
use super::catalogue::Args;
use super::engine::{Binding, FileScan, Hit, State, bind_named, kids, name_field, too_deep};

/// How many `eval` / `-c` layers of literal script are followed before reporting unresolved.
const MAX_EVAL_DEPTH: u8 = 4;

/// Atom ids the scanner reports itself.
const PRINTF: &str = "sh.printf";
const STDERR_REDIRECT: &str = "sh.stderr-redirect";
const STDOUT_REDIRECT: &str = "sh.stdout-redirect";
const FD_WRITE: &str = "sh.fd-write";
const DIE: &str = "sh.die";

/// Whether the stdout of the command being visited is captured, piped or redirected.
#[derive(Clone, Copy, Default)]
struct Cx {
    captured: bool,
    /// Whether the command's stdin is a pipe, heredoc or herestring.
    stdin_fed: bool,
}

/// What one redirection does, as far as output is concerned.
#[derive(Debug, PartialEq, Eq)]
enum Redirect {
    /// Writes to stderr (`>&2`, `1>&2`, `>/dev/stderr`).
    ToStderr,
    /// Names stdout (`>&1`, `>/dev/stdout`).
    ToStdout,
    /// Merges stderr into stdout (`2>&1`).
    Merge,
    /// A numbered std descriptor path (`/dev/fd/2`).
    FdPath,
    /// Sends stdout to a file or /dev/null.
    ToFile,
    /// Duplicates onto a descriptor chosen at run time (`>&$fd`, `>/dev/fd/$n`).
    Dynamic,
    /// Anything else (input redirects, other descriptors).
    Other,
}

/// Functions defined so far whose body produced output (call sites are wrapper atoms).
struct Walk {
    wrappers: BTreeSet<String>,
    /// Command-name byte offset to the command it runs when an `alias` renames it (`alias say=echo`).
    aliased: BTreeMap<usize, String>,
}

impl Walk {
    fn new(text: &str) -> Self {
        Self {
            wrappers: BTreeSet::new(),
            aliased: aliased_heads(text),
        }
    }
}

// frob:ticket 01M9Y82ESFMVZB7ZZJHAPQPMJQ
/// The command-word offsets whose written name an `alias` renames, from the import resolver
/// (`gob_symbols::path_uses`). A word the resolver cannot place (computed, or a function may shadow
/// it) is absent, so it keeps its written name and is never dropped. A use the resolver re-anchors
/// at a spawn word (`bash -c 'echo hi'` reports `echo` at `bash`) is not an alias and is skipped.
fn aliased_heads(text: &str) -> BTreeMap<usize, String> {
    let mut out = BTreeMap::new();
    for u in gob_symbols::path_uses("shell", text) {
        let Some(cmd) = u.path.strip_prefix("sh.") else {
            continue;
        };
        // a spawned shell's script effects arrive at the spawn word spelled `bash -c: echo`: not an alias
        if u.computed || u.maybe || u.spelled.contains(['/', ' ']) || u.spelled == cmd {
            continue;
        }
        out.insert(u.offset, cmd.to_owned());
    }
    out
}

/// Scan one parsed shell script.
pub fn scan(mut st: State<'_>, root: Node<'_>) -> FileScan {
    bind_named(&mut st, root, "function_definition", &name_field);
    let mut w = Walk::new(st.src);
    w.visit(&mut st, root, Cx::default());
    tracing::debug!(file = %st.ctx.path, hits = st.hits.len(), "bash scan done");
    st.finish()
}

// frob:ticket 01M9124NCWDT0SQGXNZJHGCMF0
/// Classify the text of one `file_redirect`.
fn classify(text: &str) -> Redirect {
    let t = text.trim();
    let digits = t.chars().take_while(char::is_ascii_digit).count();
    let (fd, rest) = t.split_at(digits);
    let (amp_both, rest) = match rest.strip_prefix("&>") {
        Some(r) => (true, r.trim_start_matches('>')),
        None => (false, rest),
    };
    let (dup, dest) = if amp_both {
        (false, rest)
    } else if let Some(r) = rest.strip_prefix(">&") {
        (true, r)
    } else if let Some(r) = rest
        .strip_prefix(">>")
        .or_else(|| rest.strip_prefix(">|"))
        .or_else(|| rest.strip_prefix('>'))
    {
        (false, r)
    } else {
        return Redirect::Other;
    };
    let dest = dest.trim().trim_matches(['"', '\'']);
    let to_fd1 = amp_both || fd.is_empty() || fd == "1";
    let std_fd_dir = dest.starts_with("/dev/fd/") || dest.starts_with("/proc/self/fd/");
    if dest.contains('$') && to_fd1 && (dup || std_fd_dir) {
        return Redirect::Dynamic;
    }
    // `>&word` with a non-numeric word is `&>word`; `>&2-` moves the descriptor; `>&-` closes it.
    let moved = dest.strip_suffix('-').unwrap_or(dest);
    if dup && moved.is_empty() {
        // a closed stdout writes nowhere, like a file
        return if to_fd1 {
            Redirect::ToFile
        } else {
            Redirect::Other
        };
    }
    let dup = dup && moved.bytes().all(|b| b.is_ascii_digit());
    if dup {
        return match (fd, moved) {
            ("2", "1") => Redirect::Merge,
            ("" | "1", "1") => Redirect::ToStdout,
            ("" | "1", "2") => Redirect::ToStderr,
            _ => Redirect::Other,
        };
    }
    match dest {
        "/dev/stderr" if to_fd1 => Redirect::ToStderr,
        "/dev/stdout" | "/dev/tty" | "/dev/console" | "/dev/fd/1" | "/proc/self/fd/1" if to_fd1 => {
            Redirect::ToStdout
        }
        "/dev/fd/2" | "/proc/self/fd/2" if to_fd1 => Redirect::FdPath,
        _ if to_fd1 && !dest.is_empty() => Redirect::ToFile,
        _ => Redirect::Other,
    }
}

/// Strip one layer of quoting or a leading backslash from a command word (`\echo`, `'echo'`).
fn unquote_word(raw: &str) -> &str {
    let t = raw.strip_prefix('\\').unwrap_or(raw);
    for q in ['\'', '"'] {
        if let Some(inner) = t.strip_prefix(q).and_then(|r| r.strip_suffix(q)) {
            return inner;
        }
    }
    t
}

/// The command a simple command really runs, and whether it skips function lookup. Quoting the
/// name does not change what runs; `command` and `builtin` run the next word, bypassing
/// functions (`command -v` and `-V` only query, so they run nothing).
fn resolve_name(raw: &str, args: &[&str]) -> (String, bool) {
    let name = unquote_word(raw);
    let bypass = raw.starts_with('\\');
    if !matches!(name, "command" | "builtin") {
        return (name.to_owned(), bypass);
    }
    let mut rest = args.iter().map(|a| unquote_word(a));
    let target = rest.find(|a| *a != "-p" && *a != "--");
    match target {
        Some(t) if t.starts_with('-') => (String::new(), true),
        Some(t) => (t.to_owned(), true),
        None => (name.to_owned(), bypass),
    }
}

// frob:ticket 01M9124NCWDT0SQGXNZJHGCMF0
/// The words after the command a simple command really runs: past `command` or `builtin`, they
/// follow the resolved name (`command printf -v x`), otherwise they are every word after the name.
fn command_operands<'a>(raw: &str, name: &str, words: &[&'a str]) -> Vec<&'a str> {
    if unquote_word(raw) == name {
        return words.to_vec();
    }
    let at = words.iter().position(|w| unquote_word(w) == name);
    at.map_or_else(Vec::new, |i| words[i + 1..].to_vec())
}

// frob:ticket 01M9124NCWDT0SQGXNZJHGCMF0
/// True when `printf`'s own option is `-v`, `-vNAME` as the first operand (it assigns to a
/// variable); `-v` later is the format or an argument, which still prints.
fn printf_to_variable(operands: &[&str]) -> bool {
    operands
        .first()
        .is_some_and(|w| unquote_word(w).starts_with("-v"))
}

// frob:ticket 01M92B4B15NQSQMHXJG8PPGWCD
/// True when `name` may run the shell builtin or program: not a user function that shadows it.
fn may_run_builtin(st: &State<'_>, name: &str, bypass: bool) -> bool {
    bypass || !matches!(st.lookup(name), Some(Binding::Opaque))
}

// frob:ticket 01M92B4B15NQSQMHXJG8PPGWCD
/// The argument nodes of a simple command: everything but its name, redirects and assignments.
fn argument_nodes(n: Node<'_>) -> Vec<Node<'_>> {
    let name = n.child_by_field_name("name").map(|c| c.id());
    kids(n)
        .into_iter()
        .filter(|c| {
            Some(c.id()) != name
                && !matches!(
                    c.kind(),
                    "file_redirect"
                        | "variable_assignment"
                        | "herestring_redirect"
                        | "heredoc_redirect"
                )
        })
        .collect()
}

// frob:ticket 01M93J09R6KD0SCSWP2GMJX4XV
/// True when the statement `n` has a heredoc or herestring redirect, so its stdin is text.
fn feeds_stdin(n: Node<'_>) -> bool {
    kids(n)
        .iter()
        .any(|c| matches!(c.kind(), "heredoc_redirect" | "herestring_redirect"))
}

// frob:ticket 01M93J08X6PHHGBJABJCHTT22M
/// The command a simple command really runs (past `command`, `builtin` and the wrappers), whether
/// it skips function lookup, and the words after it.
fn real_command<'a>(
    st: &State<'a>,
    n: Node<'_>,
    raw_name: &str,
    args: &[&'a str],
) -> (String, bool, Vec<&'a str>) {
    let (name, bypass) = resolve_name(raw_name, args);
    if let Some((head, operands)) = through_wrappers(st, n, &name) {
        return (head, true, operands);
    }
    let operands = command_operands(raw_name, &name, args);
    (name, bypass, operands)
}

// frob:ticket 01M93J08X6PHHGBJABJCHTT22M
/// The command a simple command really runs once `env`, `sudo`, `exec`, `nohup` and `xargs` are
/// peeled, with its operands; these run the command itself, never a function of the same name.
fn through_wrappers<'a>(st: &State<'a>, n: Node<'_>, name: &str) -> Option<(String, Vec<&'a str>)> {
    let (head, rest) = wrapped_run(st.src, name, &argument_nodes(n))?;
    Some((head, rest.iter().map(|w| st.txt(*w)).collect()))
}

impl Walk {
    /// The context of a command substitution: its output is captured and nothing feeds its stdin.
    fn substituted() -> Cx {
        Cx {
            captured: true,
            stdin_fed: false,
        }
    }

    fn visit(&mut self, st: &mut State<'_>, n: Node<'_>, cx: Cx) {
        match n.kind() {
            "comment" | "heredoc_body" | "string" | "raw_string" | "ansi_c_string" => {
                // substitutions inside strings and heredoc bodies still run (captured)
                if matches!(n.kind(), "string" | "heredoc_body") {
                    for c in kids(n) {
                        self.visit(st, c, Self::substituted());
                    }
                }
            }
            "function_definition" => {
                let before = st.hits.len();
                st.push();
                for c in kids(n) {
                    if c.kind() != "word" {
                        self.visit(st, c, Cx::default());
                    }
                }
                st.pop();
                if st.hits.len() > before
                    && let Some(name) = n.child_by_field_name("name")
                {
                    let name = st.txt(name).to_owned();
                    tracing::debug!(func = %name, "shell function wraps direct output");
                    self.wrappers.insert(name);
                }
            }
            "command_substitution" | "process_substitution" => {
                for c in kids(n) {
                    self.visit(st, c, Self::substituted());
                }
            }
            "pipeline" => {
                let parts = kids(n);
                let last = parts.len().saturating_sub(1);
                for (i, c) in parts.into_iter().enumerate() {
                    let inner = Cx {
                        captured: cx.captured || i != last,
                        stdin_fed: cx.stdin_fed || i > 0,
                    };
                    self.visit(st, c, inner);
                }
            }
            "redirected_statement" => self.redirected(st, n, cx),
            "command" => self.command(st, n, cx, &[]),
            _ => {
                for c in kids(n) {
                    self.visit(st, c, cx);
                }
            }
        }
    }

    /// A statement with redirections: report std-stream targets, then visit the body captured
    /// when stdout is redirected.
    fn redirected(&mut self, st: &mut State<'_>, n: Node<'_>, cx: Cx) {
        let cx = Cx {
            stdin_fed: cx.stdin_fed || feeds_stdin(n),
            ..cx
        };
        let redirects: Vec<Node<'_>> = kids(n)
            .into_iter()
            .filter(|c| c.kind() == "file_redirect")
            .collect();
        let body = n.child_by_field_name("body");
        match body {
            Some(b) if b.kind() == "command" => self.command(st, b, cx, &redirects),
            Some(b) => {
                let inner = Self::report(st, &redirects, cx, false);
                self.visit(st, b, inner);
            }
            None => {}
        }
        for c in kids(n) {
            if !matches!(c.kind(), "file_redirect") && Some(c.id()) != body.map(|b| b.id()) {
                self.visit(st, c, cx);
            }
        }
    }

    /// Report the std-stream redirections of `redirects`; the returned context says whether the
    /// command's stdout is redirected away from the terminal.
    fn report(st: &mut State<'_>, redirects: &[Node<'_>], cx: Cx, is_exec: bool) -> Cx {
        let kinds: Vec<(Node<'_>, Redirect)> = redirects
            .iter()
            .map(|r| (*r, classify(st.txt(*r))))
            .collect();
        let fd1_away = kinds.iter().any(|(_, k)| {
            matches!(
                k,
                Redirect::ToStderr | Redirect::ToStdout | Redirect::FdPath | Redirect::ToFile
            )
        });
        let to_file = kinds.iter().any(|(_, k)| *k == Redirect::ToFile);
        if !is_exec {
            for (r, k) in &kinds {
                let text = st.txt(*r).trim().to_owned();
                if *k == Redirect::Dynamic {
                    st.unres(*r, "redirect to a descriptor chosen at run time");
                }
                let atom = match k {
                    Redirect::ToStderr => Some(STDERR_REDIRECT),
                    Redirect::ToStdout if !cx.captured => Some(STDOUT_REDIRECT),
                    Redirect::Merge if !cx.captured && !to_file => Some(STDERR_REDIRECT),
                    Redirect::FdPath => Some(FD_WRITE),
                    _ => None,
                };
                if let Some(atom) = atom {
                    st.hit_atom(*r, atom, &[text]);
                }
            }
        }
        Cx {
            captured: cx.captured || fd1_away || to_file,
            ..cx
        }
    }

    /// One simple command: resolve its name, report output, then walk its arguments.
    // frob:ticket 01M92B4B15NQSQMHXJG8PPGWCD
    fn command(&mut self, st: &mut State<'_>, n: Node<'_>, cx: Cx, outer: &[Node<'_>]) {
        let name_node = n.child_by_field_name("name");
        let written = name_node.map(|c| st.txt(c)).unwrap_or_default();
        let raw_name = name_node
            .and_then(|c| self.aliased.get(&c.start_byte()))
            .map_or(written, String::as_str);
        let arg_text: Vec<&str> = kids(n)
            .into_iter()
            .filter(|c| {
                Some(c.id()) != name_node.map(|x| x.id())
                    && matches!(c.kind(), "word" | "string" | "raw_string")
            })
            .map(|c| st.txt(c))
            .collect();
        let (name, bypass, operands) = real_command(st, n, raw_name, &arg_text);
        let exec = raw_name == "exec" && name == "exec";
        let own: Vec<Node<'_>> = kids(n)
            .into_iter()
            .filter(|c| c.kind() == "file_redirect")
            .collect();
        let all: Vec<Node<'_>> = outer.iter().copied().chain(own).collect();
        let inner = Self::report(st, &all, cx, exec);
        let inner = Cx {
            stdin_fed: inner.stdin_fed || feeds_stdin(n),
            ..inner
        };
        self.follow_script(st, n, may_run_builtin(st, &name, bypass), inner);
        let plain = !name.is_empty()
            && name
                .chars()
                .all(|c| c.is_alphanumeric() || matches!(c, '_' | '-' | '.' | ':'));
        if plain && !inner.captured {
            let path = vec![name.clone()];
            match st.lookup(&name).filter(|_| !bypass) {
                Some(Binding::Opaque) => {
                    if self.wrappers.contains(&name) {
                        st.hit_atom(n, DIE, &path);
                    }
                }
                _ if name == "logger" => st.note(&path),
                _ if name == "printf" => {
                    if !printf_to_variable(&operands) {
                        st.hit_atom(n, PRINTF, &path);
                    }
                }
                _ => {
                    st.hit_call(n, &path, &Args::default());
                }
            }
        } else if plain && name == "logger" {
            st.note(&[name]);
        }
        for c in kids(n) {
            if Some(c.id()) != name_node.map(|x| x.id()) && c.kind() != "file_redirect" {
                self.visit(st, c, inner);
            }
        }
    }

    // frob:ticket 01M92B4B15NQSQMHXJG8PPGWCD
    /// Follow the script an `eval` or `sh -c` command runs: scan a literal one with the rules of
    /// the file it sits in, and report one built at run time as unresolved.
    fn follow_script(&mut self, st: &mut State<'_>, n: Node<'_>, runs: bool, cx: Cx) {
        let Some(name_node) = n.child_by_field_name("name") else {
            return;
        };
        if !runs {
            return;
        }
        let raw = unquote_word(st.txt(name_node)).to_owned();
        match Self::script_target(st, n, &raw, cx) {
            Target::None => {}
            Target::Dynamic(what) => st.unres(n, what),
            Target::Literal { script, same_shell } => {
                self.scan_script(st, n, &script, same_shell, cx);
            }
        }
    }

    // frob:ticket 01M93J09R6KD0SCSWP2GMJX4XV
    /// Which script the command runs: a shell fed its script on standard input (a pipe, heredoc
    /// or herestring) runs text the scan cannot follow, so it is unresolved.
    fn script_target(st: &State<'_>, n: Node<'_>, raw: &str, cx: Cx) -> Target {
        let words = argument_nodes(n);
        match target(st.src, raw, &words) {
            Target::None if cx.stdin_fed && reads_stdin_script(st.src, raw, &words) => {
                Target::Dynamic("a shell that reads its script from standard input")
            }
            found => found,
        }
    }

    // frob:ticket 01M936GBFZRZTYK9XE2DSMR346
    /// Keep the functions an `eval` script defined: they stay defined in the calling shell.
    fn carry_functions(st: &mut State<'_>, defined: std::collections::BTreeMap<String, Binding>) {
        if let Some(outer) = st.frames.first_mut() {
            outer.extend(defined);
        }
    }

    // frob:ticket 01M92B4B15NQSQMHXJG8PPGWCD
    // frob:ticket 01M936GBFZRZTYK9XE2DSMR346
    /// Parse `script` as shell and scan it: hits land on the `call` that ran it, and a script
    /// that does not parse or nests too deeply is reported unresolved.
    fn scan_script(
        &mut self,
        st: &mut State<'_>,
        call: Node<'_>,
        script: &str,
        same_shell: bool,
        cx: Cx,
    ) {
        if st.eval_depth >= MAX_EVAL_DEPTH {
            st.unres(call, "eval or shell -c nested too deeply to follow");
            return;
        }
        let ParseResult::Parsed(tree) = parse(Language::Shell, script, &ParseLimits::default())
        else {
            st.unres(call, "eval or shell -c of a script that does not parse");
            return;
        };
        let root = tree.root();
        if root.has_error() {
            st.unres(call, "eval or shell -c of a script that does not parse");
            return;
        }
        if too_deep(root) {
            st.unres(call, "eval or shell -c of a script that nests too deeply");
            return;
        }
        tracing::debug!(file = %st.ctx.path, depth = st.eval_depth, "following eval or shell -c script");
        let mut inner = State::new(st.group, st.ctx, script);
        inner.eval_depth = st.eval_depth + 1;
        let mut walk = Walk::new(script);
        // `eval` runs in the calling shell: lend its scope (functions shadow, wrappers wrap)
        // and take it back with the script's own bindings dropped.
        let kept = same_shell.then_some(st.frames.len());
        if same_shell {
            inner.frames = std::mem::take(&mut st.frames);
            inner.push();
            walk.wrappers.clone_from(&self.wrappers);
        }
        bind_named(&mut inner, root, "function_definition", &name_field);
        walk.visit(&mut inner, root, cx);
        if let Some(depth) = kept {
            st.frames = std::mem::take(&mut inner.frames);
            let defined = st.frames.split_off(depth).into_iter().next();
            Self::carry_functions(st, defined.unwrap_or_default());
            self.wrappers.extend(walk.wrappers);
        }
        let scan = inner.finish_nested();
        st.logging_seen |= scan.logging_seen;
        for h in scan.hits {
            st.hits.push(Hit {
                start: call.start_byte(),
                end: call.end_byte(),
                ..h
            });
        }
        for u in scan.unresolved {
            st.unres(call, &u.what);
        }
    }
}
