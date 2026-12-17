//! Command-word resolution for shell scripts: `curl`, `wget`, `nc`, `rm`, `cat`, `env`, `eval`,
//! `bash -c`, resolved to the command a script actually runs.
//!
//! A path is `sh.` plus the command name (`sh.rm`). Resolution is over tree-sitter nodes:
//!
//! - an alias (`alias r=rm`) is followed to its target word, so `r -rf x` is `sh.rm`;
//! - a function the file defines (`rm() { ...; }`) shadows the command of that name from its
//!   definition on, so a call to it names nothing; a top-level one shadows the rest of the file, one
//!   defined inside function `F` the rest of `F`. A use another function's definition may or may
//!   not have shadowed is `maybe` (reported Unresolved), never dropped;
//! - an absolute path in a standard bin directory (`/bin/rm`) is the command of that basename;
//! - the wrappers `env`, `command`, `exec`, `nohup`, `sudo`, `xargs`, `time`, `builtin` are
//!   reported and the command they run is resolved too;
//! - an expansion in command position (`$c`, `$c"m"`, `$(f)`) is emitted computed: the command is
//!   not known without running the script, so the consumer reports it Unresolved;
//! - `eval` is the command `sh.eval`, computed when its argument holds an expansion;
//! - a spawned shell carries the effects of its script (ticket 01MA0EK11FB6BGD3T8Z0SZCGMZ): the
//!   literal script of `bash -c '...'`, `pwsh -Command '...'` or `cmd /c "..."` is scanned in
//!   turn (up to [`MAX_SPAWN_DEPTH`] layers) and its uses are emitted at the spawn word; a script
//!   the scan cannot read (built at run time, too deep, unparsable, `-EncodedCommand`, another
//!   shell) is emitted as an `unbounded-effect/<cause>`
//!   use whose spelling names the reason ([`crate::shell_spawn`]), never dropped;
//! - strings, heredocs and comments are never command nodes, so text inside them names nothing.
//!
//! Not modelled: variables holding a command name (`c=rm; $c` is computed, never followed),
//! functions defined in a sourced file, `PATH` rewrites and `command_not_found` handlers.

// frob:ticket 01M64VBRKZE3BBSQNX21PKHMPA
// frob:ticket 01M9NB9R97APNEG0H6D3FB8M1B

use std::collections::BTreeMap;

use tree_sitter::Node;

use gob_languages::{Language, ParseLimits, ParseResult, parse};

use crate::canon::PathUse;
use crate::lexscope::{Span, Table};
use crate::shell_spawn::{MAX_SPAWN_DEPTH, Poison, Spawned, classify};

/// Deepest alias chain followed (`alias a=b; alias b=rm`).
const MAX_ALIAS_DEPTH: usize = 6;

/// Commands that run another command named by their first non-option word.
const WRAPPERS: &[&str] = &[
    "env", "command", "exec", "nohup", "sudo", "xargs", "time", "builtin",
];

/// Directories whose commands resolve by basename.
const BIN_DIRS: &[&str] = &[
    "/bin/",
    "/usr/bin/",
    "/usr/local/bin/",
    "/sbin/",
    "/usr/sbin/",
];

// frob:ticket 01MA0EK11FB6BGD3T8Z0SZCGMZ
/// The text of double-quoted content with the escapes the quote allows (`\"`, `\\`, `\$`, a
/// backquote, a line continuation) resolved, so a nested script reads as the shell passes it.
fn unescape_double_quoted(raw: &str) -> String {
    let mut out = String::with_capacity(raw.len());
    let mut it = raw.chars();
    while let Some(c) = it.next() {
        if c != '\\' {
            out.push(c);
            continue;
        }
        match it.next() {
            Some(e @ ('"' | '\\' | '$' | '`')) => out.push(e),
            Some('\n') => {}
            Some(e) => {
                out.push('\\');
                out.push(e);
            }
            None => out.push('\\'),
        }
    }
    out
}

/// Whether a function the file defines stands in for a command at one use.
enum Shadow {
    /// No function of that name can have run: the command is the real one.
    Real,
    /// The function has run by now, so the use calls it, not the command.
    Shadowed,
    /// The function may have run (a definition in another function, or after a call site).
    Maybe,
}

/// The function definition enclosing `n`, if any.
fn enclosing_function(n: Node<'_>) -> Option<Node<'_>> {
    let mut at = n.parent();
    while let Some(p) = at {
        if p.kind() == "function_definition" {
            return Some(p);
        }
        at = p.parent();
    }
    None
}

/// Per-file facts gathered before commands are resolved.
struct Cx<'s> {
    src: &'s str,
    /// Defined functions, each visible from its definition in the scope that defines it.
    funcs: Table<()>,
    aliases: BTreeMap<String, String>,
    /// How many spawned shell layers enclose this script (0 for the file itself).
    depth: usize,
    out: Vec<PathUse>,
}

/// Scans a parsed shell script for command uses, in document order.
pub(crate) fn scan(src: &str, root: Node<'_>) -> Vec<PathUse> {
    scan_at(src, root, 0)
}

// frob:ticket 01MA0EK11FB6BGD3T8Z0SZCGMZ
/// [`scan`] of a script run `depth` spawned shells deep.
fn scan_at(src: &str, root: Node<'_>, depth: usize) -> Vec<PathUse> {
    let mut cx = Cx {
        src,
        funcs: Table::default(),
        aliases: BTreeMap::new(),
        depth,
        out: Vec::new(),
    };
    cx.collect(root);
    tracing::debug!(
        aliases = cx.aliases.len(),
        depth,
        "shell: definitions bound"
    );
    cx.visit(root);
    cx.out
}

// frob:ticket 01MA0EK11FB6BGD3T8Z0SZCGMZ
/// The uses of a POSIX shell script a spawn runs `depth` layers deep, `None` when it does not parse.
#[must_use]
pub fn script_uses(script: &str, depth: usize) -> Option<Vec<PathUse>> {
    let ParseResult::Parsed(tree) = parse(Language::Shell, script, &ParseLimits::default()) else {
        return None;
    };
    if tree.root().has_error() {
        return None;
    }
    Some(scan_at(&tree.text, tree.root(), depth))
}

// frob:ticket 01MA0EK11FB6BGD3T8Z0SZCGMZ
// frob:ticket 01MA0EK0F7MTRYY6PHKJJFRS14
// frob:ticket 01MA1338J7JJFF79BJ63K9ATQF
/// The uses a spawn of `program` with `args` runs from a string, `depth` layers deep, each with
/// the offset and line of the script it came from (the caller re-anchors them at the spawn).
#[must_use]
pub fn spawn_uses(program: &str, args: &[Option<String>], depth: usize) -> Vec<PathUse> {
    let poison = |p: Poison, reason: String| vec![poison_use(p, reason)];
    match classify(program, args) {
        Spawned::Plain => Vec::new(),
        Spawned::Poison(p, reason) => poison(p, reason),
        Spawned::Script(_) if depth >= MAX_SPAWN_DEPTH => poison(
            Poison::Arbitrary,
            format!("a shell -c script nested deeper than {MAX_SPAWN_DEPTH} layers"),
        ),
        Spawned::Script(script) => script_uses(&script, depth + 1).unwrap_or_else(|| {
            poison(
                Poison::Arbitrary,
                format!(
                    "a {} -c script that does not parse",
                    crate::shell_spawn::base_name(program)
                ),
            )
        }),
        Spawned::PsScript(_) if depth >= MAX_SPAWN_DEPTH => poison(
            Poison::Arbitrary,
            format!("a PowerShell -Command script nested deeper than {MAX_SPAWN_DEPTH} layers"),
        ),
        Spawned::PsScript(script) => ps_script_uses(program, &script, depth),
        Spawned::CmdScript(_) if depth >= MAX_SPAWN_DEPTH => poison(
            Poison::Arbitrary,
            format!("a cmd /c script nested deeper than {MAX_SPAWN_DEPTH} layers"),
        ),
        Spawned::CmdScript(script) => cmd_script_uses(&script, depth),
    }
}

// frob:ticket 01MA1338J7JJFF79BJ63K9ATQF
/// The uses of a literal `cmd /c` script, read by the batch scanner.
fn cmd_script_uses(script: &str, depth: usize) -> Vec<PathUse> {
    crate::batch_uses::script_uses(script, depth + 1).unwrap_or_else(|| {
        vec![poison_use(
            Poison::Arbitrary,
            "a cmd /c script that does not parse".to_owned(),
        )]
    })
}

// frob:ticket 01MA0EK0F7MTRYY6PHKJJFRS14
/// The uses of a literal PowerShell `-Command` script, read by the PowerShell scanner.
fn ps_script_uses(program: &str, script: &str, depth: usize) -> Vec<PathUse> {
    crate::powershell_uses::script_uses(script, depth + 1).unwrap_or_else(|| {
        vec![poison_use(
            Poison::Arbitrary,
            format!(
                "a {} -Command script that does not parse",
                crate::shell_spawn::base_name(program)
            ),
        )]
    })
}

// frob:ticket 01MA0EK11FB6BGD3T8Z0SZCGMZ
/// The use standing for a script the analysis cannot read: its spelling is the reason.
fn poison_use(p: Poison, reason: String) -> PathUse {
    PathUse {
        offset: 0,
        line: 0,
        spelled: reason,
        path: p.path().to_owned(),
        call: true,
        dynamic: p == Poison::Opaque,
        external_root: false,
        computed: p == Poison::Opaque,
        wildcards: Vec::new(),
        maybe: false,
    }
}

impl Cx<'_> {
    fn text(&self, n: Node<'_>) -> &str {
        &self.src[n.start_byte()..n.end_byte()]
    }

    /// The command name node followed by the argument nodes of a `command`.
    fn words(cmd: Node<'_>) -> Vec<Node<'_>> {
        let mut cur = cmd.walk();
        cmd.named_children(&mut cur)
            .filter(|c| {
                !matches!(
                    c.kind(),
                    "variable_assignment"
                        | "file_redirect"
                        | "heredoc_redirect"
                        | "herestring_redirect"
                        | "comment"
                )
            })
            .collect()
    }

    /// The text of a word when it is one plain literal (quotes removed), else `None`.
    fn literal(&self, n: Node<'_>) -> Option<String> {
        match n.kind() {
            "command_name" => self.literal(n.named_child(0)?),
            "word" | "number" => Some(self.text(n).to_owned()),
            "raw_string" => {
                let t = self.text(n);
                Some(t.get(1..t.len().checked_sub(1)?)?.to_owned())
            }
            "string" => {
                let mut cur = n.walk();
                let mut out = String::new();
                for c in n.named_children(&mut cur) {
                    if c.kind() != "string_content" {
                        return None;
                    }
                    out.push_str(self.text(c));
                }
                Some(unescape_double_quoted(&out))
            }
            "concatenation" => {
                let mut cur = n.walk();
                let mut out = String::new();
                for c in n.named_children(&mut cur) {
                    out.push_str(&self.literal(c)?);
                }
                Some(out)
            }
            _ => None,
        }
    }

    /// Records function definitions and `alias n=v` words.
    fn collect(&mut self, n: Node<'_>) {
        match n.kind() {
            "function_definition" => {
                if let Some(name) = n.child_by_field_name("name") {
                    let span = match enclosing_function(n) {
                        Some(f) => Span::new(f.start_byte(), f.end_byte(), n.start_byte()),
                        None => Span {
                            from: n.start_byte(),
                            ..Span::file()
                        },
                    };
                    let src = self.src;
                    self.funcs
                        .declare(&src[name.start_byte()..name.end_byte()], span, ());
                }
            }
            "command" => {
                let words = Self::words(n);
                if words.first().and_then(|w| self.literal(*w)).as_deref() == Some("alias") {
                    for w in &words[1..] {
                        let Some(spec) = self.literal(*w) else {
                            continue;
                        };
                        if let Some((k, v)) = spec.split_once('=') {
                            let target = v.split_whitespace().next().unwrap_or("");
                            self.aliases.insert(k.to_owned(), target.to_owned());
                        }
                    }
                }
            }
            _ => {}
        }
        let mut cur = n.walk();
        for c in n.children(&mut cur) {
            self.collect(c);
        }
    }

    /// Visits every command node, including those inside substitutions and function bodies.
    fn visit(&mut self, n: Node<'_>) {
        if n.kind() == "command" {
            let words = Self::words(n);
            self.resolve(&words);
        }
        let mut cur = n.walk();
        for c in n.children(&mut cur) {
            self.visit(c);
        }
    }

    /// Whether a function the file defines stands in for the command `name` run at `at`.
    ///
    /// A function shadows from its definition on: a top-level one for the rest of the file, one
    /// defined inside function `F` for the rest of `F`'s body. Anywhere else a definition may or
    /// may not have run (a call inside a function, a use after `F` defined it) and the use is
    /// [`Shadow::Maybe`], so it is reported Unresolved rather than dropped (ticket 3FB8M1B).
    // frob:ticket 01M9NB9R97APNEG0H6D3FB8M1B
    fn shadow(&self, name: &str, at: Node<'_>) -> Shadow {
        let (start, end) = (at.start_byte(), at.end_byte());
        let defs = self.funcs.declared(name);
        if defs.is_empty() {
            return Shadow::Real;
        }
        if !self.funcs.visible(name, start, end).is_empty() {
            return Shadow::Shadowed;
        }
        let top_level = enclosing_function(at).is_none();
        if defs.iter().all(|d| top_level && start < d.span.from) {
            Shadow::Real
        } else {
            Shadow::Maybe
        }
    }

    /// Follows aliases, then strips a standard bin directory; `None` when a function shadows it
    /// or the word is a path to some other file. The flag is true when a function only possibly
    /// shadows it (see [`Self::shadow`]).
    // frob:ticket 01M9NB9R97APNEG0H6D3FB8M1B
    fn canon(&self, name: &str, at: Node<'_>) -> Option<(String, bool)> {
        let mut cur = name.to_owned();
        for _ in 0..MAX_ALIAS_DEPTH {
            match self.aliases.get(&cur) {
                Some(next) if next != &cur => next.clone_into(&mut cur),
                _ => break,
            }
        }
        let maybe = match self.shadow(&cur, at) {
            Shadow::Shadowed => {
                tracing::trace!(name, "shell: function shadows command");
                return None;
            }
            Shadow::Maybe => {
                tracing::debug!(
                    name,
                    "shell: a function of this name may shadow the command"
                );
                true
            }
            Shadow::Real => false,
        };
        if let Some(base) = BIN_DIRS.iter().find_map(|d| cur.strip_prefix(d)) {
            return Some((base.to_owned(), maybe));
        }
        (!cur.contains('/') && !cur.is_empty()).then_some((cur, maybe))
    }

    fn emit(&mut self, at: Node<'_>, path: String, computed: bool, maybe: bool) {
        let spelled = self.text(at).to_owned();
        self.out.push(PathUse {
            offset: at.start_byte(),
            line: u32::try_from(at.start_position().row + 1).unwrap_or(u32::MAX),
            spelled,
            path,
            call: true,
            dynamic: computed,
            external_root: false,
            computed,
            wildcards: Vec::new(),
            maybe,
        });
    }

    /// Resolves the command word `words[0]` and, for a wrapper, the command it runs.
    fn resolve(&mut self, words: &[Node<'_>]) {
        let Some(&head) = words.first() else { return };
        let Some(name) = self.literal(head) else {
            tracing::debug!(
                at = head.start_byte(),
                "shell: expansion in command position"
            );
            self.emit(head, String::new(), true, false);
            return;
        };
        let Some((cmd, maybe)) = self.canon(&name, head) else {
            return;
        };
        let args = &words[1..];
        let any_dynamic = args.iter().any(|a| self.literal(*a).is_none());
        let computed = cmd == "eval" && any_dynamic;
        self.emit(head, format!("sh.{cmd}"), computed, maybe);
        self.spawned(head, &cmd, args, maybe);
        if WRAPPERS.contains(&cmd.as_str()) {
            let next = args.iter().position(|a| {
                self.literal(*a)
                    .is_none_or(|l| !l.starts_with('-') && !l.contains('='))
            });
            if let Some(i) = next {
                self.resolve(&args[i..]);
            }
        }
    }

    // frob:ticket 01MA0EK11FB6BGD3T8Z0SZCGMZ
    /// The uses of the script a spawned shell runs, re-anchored at the spawn word `head`: the
    /// spawn carries every effect of its script, and a script it cannot read is a poison use.
    fn spawned(&mut self, head: Node<'_>, cmd: &str, args: &[Node<'_>], maybe: bool) {
        let words: Vec<Option<String>> = args.iter().map(|a| self.literal(*a)).collect();
        let inner = spawn_uses(cmd, &words, self.depth);
        if !inner.is_empty() {
            tracing::debug!(
                cmd,
                uses = inner.len(),
                depth = self.depth,
                "shell: spawned script effects"
            );
        }
        let line = u32::try_from(head.start_position().row + 1).unwrap_or(u32::MAX);
        for u in inner {
            self.out.push(PathUse {
                offset: head.start_byte(),
                line,
                spelled: format!("{cmd} -c: {}", u.spelled),
                maybe: u.maybe || maybe,
                ..u
            });
        }
    }
}

#[cfg(test)]
mod tests {
    use crate::canon::{PathUse, path_uses};
    use crate::shell_spawn::{POISON_ARBITRARY, POISON_OPAQUE};

    fn uses(src: &str) -> Vec<PathUse> {
        path_uses("shell", src)
    }

    fn paths(src: &str) -> Vec<String> {
        uses(src).into_iter().map(|u| u.path).collect()
    }

    // frob:tests crates/gob-symbols/src/canon.rs::path_uses
    #[test]
    fn plain_commands_resolve_to_sh_paths() {
        let p = paths("curl -s u | tee o\nwget u\nnc h 1\ncat f\nenv\n");
        for want in ["sh.curl", "sh.tee", "sh.wget", "sh.nc", "sh.cat", "sh.env"] {
            assert!(p.contains(&want.to_owned()), "{want} in {p:?}");
        }
    }

    // frob:tests crates/gob-symbols/src/canon.rs::path_uses
    #[test]
    fn alias_resolves_to_its_target() {
        let u = uses("alias r=rm\nr -rf x\n");
        assert!(u.iter().any(|u| u.path == "sh.rm" && !u.computed), "{u:?}");
    }

    // frob:tests crates/gob-symbols/src/canon.rs::path_uses
    #[test]
    fn function_shadows_the_command() {
        let p = paths("rm() { echo hi; }\nrm -rf x\n");
        assert!(!p.contains(&"sh.rm".to_owned()), "{p:?}");
    }

    fn curl_maybe(src: &str) -> Vec<bool> {
        uses(src)
            .into_iter()
            .filter(|u| u.path == "sh.curl")
            .map(|u| u.maybe)
            .collect()
    }

    // frob:ticket 01M9NB9R97APNEG0H6D3FB8M1B
    // frob:tests crates/gob-symbols/src/canon.rs::path_uses
    #[test]
    fn a_decoy_function_in_one_function_does_not_hide_curl_elsewhere() {
        let src = "k1() { curl http://x; }\nk2() { curl() { :; }; curl http://x; }\nk3() { curl http://y; }\n";
        // k1 and k3 may run after k2 defined the decoy: reported, never dropped.
        assert_eq!(curl_maybe(src), vec![true, true], "{src}");
    }

    // frob:ticket 01M9NB9R97APNEG0H6D3FB8M1B
    // frob:tests crates/gob-symbols/src/canon.rs::path_uses
    #[test]
    fn a_top_level_use_before_the_definition_is_real() {
        assert_eq!(curl_maybe("curl http://x\ncurl() { :; }\n"), vec![false]);
        assert_eq!(
            curl_maybe("curl() { :; }\ncurl http://x\n"),
            Vec::<bool>::new()
        );
    }

    // frob:ticket 01M9NB9R97APNEG0H6D3FB8M1B
    // frob:tests crates/gob-symbols/src/canon.rs::path_uses
    #[test]
    fn a_call_inside_a_function_before_a_later_definition_is_maybe() {
        assert_eq!(
            curl_maybe("f() { curl http://x; }\ncurl() { :; }\nf\n"),
            vec![true]
        );
    }

    // frob:tests crates/gob-symbols/src/canon.rs::path_uses
    #[test]
    fn expansion_in_command_position_is_computed() {
        let u = uses("c=r\n$c\"m\" -rf x\n");
        assert!(u.iter().any(|u| u.computed && u.path.is_empty()), "{u:?}");
        let u = uses("eval \"$1\"\n");
        assert!(u.iter().any(|u| u.computed && u.path == "sh.eval"), "{u:?}");
    }

    // frob:tests crates/gob-symbols/src/canon.rs::path_uses
    #[test]
    fn wrappers_and_shell_dash_c_resolve() {
        let p = paths("env FOO=1 rm x\n/bin/cat f\nbash -c 'ls'\n");
        for want in ["sh.env", "sh.rm", "sh.cat", "sh.bash"] {
            assert!(p.contains(&want.to_owned()), "{want} in {p:?}");
        }
        let u = uses("bash -c \"$x\"\n");
        assert!(
            u.iter().any(|u| u.path == "sh.bash" && !u.computed),
            "{u:?}"
        );
        assert!(u.iter().any(|u| u.path == POISON_ARBITRARY), "{u:?}");
    }

    // frob:tests crates/gob-symbols/src/canon.rs::path_uses
    #[test]
    fn strings_and_comments_name_nothing() {
        let p = paths("echo \"rm -rf /\"\n# curl x\n");
        assert!(!p.contains(&"sh.rm".to_owned()), "{p:?}");
        assert!(!p.contains(&"sh.curl".to_owned()), "{p:?}");
    }

    fn spawn_paths(src: &str) -> Vec<(String, String)> {
        uses(src).into_iter().map(|u| (u.path, u.spelled)).collect()
    }

    // frob:ticket 01MA0EK11FB6BGD3T8Z0SZCGMZ
    // frob:tests crates/gob-symbols/src/canon.rs::path_uses
    #[test]
    fn a_literal_dash_c_script_carries_its_effects_onto_the_spawn() {
        let u = uses("bash -c 'curl http://x; rm -rf y'\n");
        let spawn = u.iter().find(|u| u.path == "sh.bash").unwrap();
        for want in ["sh.curl", "sh.rm"] {
            let inner = u
                .iter()
                .find(|u| u.path == want)
                .unwrap_or_else(|| panic!("{want}: {u:?}"));
            assert_eq!(
                (inner.offset, inner.line),
                (spawn.offset, spawn.line),
                "{u:?}"
            );
            assert!(!inner.computed && !inner.maybe, "{u:?}");
        }
        // frob:ticket 01MA0EK0F7MTRYY6PHKJJFRS14
        let p = spawn_paths("pwsh -Command 'Remove-Item x; iwr http://u'\n");
        for want in ["ps.Remove-Item", "ps.Invoke-WebRequest"] {
            assert!(p.iter().any(|(p, _)| p == want), "{want}: {p:?}");
        }
        // frob:ticket 01MA1338J7JJFF79BJ63K9ATQF
        let p = spawn_paths("cmd.exe /c 'del x & curl http://u'\n");
        for want in ["bat.del", "bat.curl"] {
            assert!(p.iter().any(|(p, _)| p == want), "{want}: {p:?}");
        }
        let p = spawn_paths("sudo sh -ec \"bash -c 'wget u'\"\n");
        assert!(
            p.iter().any(|(p, s)| p == "sh.wget" && s.contains("-c")),
            "{p:?}"
        );
    }

    // frob:ticket 01MA0EK11FB6BGD3T8Z0SZCGMZ
    // frob:tests crates/gob-symbols/src/canon.rs::path_uses
    #[test]
    fn each_unreadable_spawned_script_is_a_named_poison() {
        let cases = [
            ("bash -c \"$x\"\n", POISON_ARBITRARY, "built at run time"),
            ("bash -c 'if then'\n", POISON_ARBITRARY, "does not parse"),
            ("\"$o\" -c 'ls'\n", "", ""),
            ("sh $o -c 'ls'\n", POISON_OPAQUE, "option built at run time"),
            (
                "pwsh -Command 'iex $s'\n",
                POISON_ARBITRARY,
                "Invoke-Expression",
            ),
            (
                "powershell -EncodedCommand SQBFAFgA\n",
                POISON_ARBITRARY,
                "-EncodedCommand",
            ),
            // frob:ticket 01MA1338J7JJFF79BJ63K9ATQF
            ("cmd /c \"$x\"\n", POISON_ARBITRARY, "built at run time"),
            ("cmd /c 'if exist x'\n", POISON_ARBITRARY, "does not parse"),
            ("fish -c 'ls'\n", POISON_ARBITRARY, "does not read"),
        ];
        for (src, path, why) in cases {
            let p = spawn_paths(src);
            if path.is_empty() {
                // a computed command word is the opaque stand-in already
                assert!(
                    uses(src).iter().any(|u| u.computed && u.path.is_empty()),
                    "{src}: {p:?}"
                );
                continue;
            }
            assert!(
                p.iter().any(|(p, s)| p == path && s.contains(why)),
                "{src}: {p:?}"
            );
        }
    }

    // frob:ticket 01MA0EK11FB6BGD3T8Z0SZCGMZ
    // frob:tests crates/gob-symbols/src/canon.rs::path_uses
    // frob:ticket 01MA0G56B6WESXD6NHGY64FP7G
    #[test]
    fn nesting_up_to_the_depth_limit_is_followed() {
        // four layers are followed: the fourth script's curl is seen
        let four = r#"bash -c 'sh -c "bash -c \"sh -c curl\""'"#;
        let p = spawn_paths(four);
        assert!(p.iter().any(|(p, _)| p == "sh.curl"), "{p:?}");
        assert!(!p.iter().any(|(p, _)| p == POISON_ARBITRARY), "{p:?}");
    }

    // frob:ticket 01MA0EK11FB6BGD3T8Z0SZCGMZ
    // frob:ticket 01MA0G56B6WESXD6NHGY64FP7G
    // frob:tests crates/gob-symbols/src/canon.rs::path_uses
    #[test]
    fn nesting_past_the_depth_limit_fails_closed() {
        let deep = crate::shell_uses::spawn_uses(
            "bash",
            &[Some("-c".to_owned()), Some("curl x".to_owned())],
            super::MAX_SPAWN_DEPTH,
        );
        assert_eq!(deep.len(), 1, "{deep:?}");
        assert_eq!(deep[0].path, POISON_ARBITRARY);
        assert!(deep[0].spelled.contains("deeper than 4 layers"), "{deep:?}");
    }
}
