//! The batch (cmd.exe) capability scanner: the command, redirection and variable uses of a `.bat`
//! / `.cmd` script, each resolved to a `bat.` path the `batch` capability vocabulary names
//! (ticket 01MA1338J7JJFF79BJ63K9ATQF). It mirrors the PowerShell scanner
//! ([`crate::powershell_uses`]) over the statements [`crate::batch_lex`] reads.
//!
//! - A command name is matched ignoring case. An internal command (`copy`, `del`, `set`, ...)
//!   matches by bare name; an external one (`xcopy`, `curl`, `reg`) also through a path and a
//!   program extension (`C:\Windows\System32\xcopy.exe`).
//! - A path or a program extension (`tools\x.exe`, `build.cmd`, `%~dp0run.bat`) or a well-known
//!   program (`git`, `npm`, `python`) is a spawn (`bat.native-program`); a shell it spawns
//!   (`cmd /c`, `powershell -Command`, `bash -c`) carries the effects of its literal script
//!   ([`crate::shell_uses::spawn_uses`]), else an `unbounded-effect/arbitrary-execution` use.
//! - `>` / `>>` to a file is a write and `<` a read (`nul`, `con` and handle duplication are not).
//! - `%name%` and `!name!` are environment reads (not `%cd%`, `%errorlevel%` and the other
//!   computed variables); `set`, `setx`, `path` and `cd` write it.
//! - `for /f` over a `('command')` runs it (`bat.for-command`, scanned in place); over a file it
//!   reads it, and `for /r` or a wildcard set lists files.
//! - `call :label` stays in the file; `call x.bat` runs another script.
//!
//! Fails closed, as an `unbounded-effect/opaque-value` use whose spelling names the reason: a
//! command the scanner does not know, a command name built at run time (`%cmd%`, `!cmd!`, a
//! `for` variable), `call` of a target built at run time or re-expanding `%%` arguments, `start`
//! of a program built at run time, a `reg` / `net` subcommand it does not map, a `date` / `time`
//! that sets the clock, a `for /f` command built at run time and a statement that does not read.
//! `set /a` is an ordinary environment write.
//!
//! Not modelled: a value carrying `&` or `|` into a command line through an expansion, labels
//! jumped to by `goto` out of order, and `doskey` macros.

// frob:ticket 01MA1338J7JJFF79BJ63K9ATQF

use crate::batch_lex::{self as lex, Cmd, Expansion, Redirect, Simple, Word};
use crate::batch_vocab as vocab;
use crate::canon::PathUse;
use crate::shell_spawn::{MAX_SPAWN_DEPTH, POISON_ARBITRARY, POISON_OPAQUE};

/// Longest text quoted in a reason.
const MAX_QUOTE: usize = 60;

/// Redirection targets that are devices, not files.
const DEVICES: &[&str] = &["nul", "con", "aux", "prn", "conin$", "conout$"];

/// Per-script facts and the uses found so far.
struct Cx<'s> {
    src: &'s str,
    /// How many spawned shell layers enclose this script (0 for the file itself).
    depth: usize,
    out: Vec<PathUse>,
}

// frob:ticket 01MA1338J7JJFF79BJ63K9ATQF
/// Scans a batch script for capability uses.
pub(crate) fn scan(src: &str) -> Vec<PathUse> {
    scan_script(src, &lex::read(src), 0)
}

// frob:ticket 01MA1338J7JJFF79BJ63K9ATQF
/// The uses of a batch script a spawn runs `depth` layers deep (`cmd /c ...`, a `for /f`
/// command), `None` when some statement of it does not read.
#[must_use]
pub fn script_uses(script: &str, depth: usize) -> Option<Vec<PathUse>> {
    let read = lex::read(script);
    (!read.is_broken()).then(|| scan_script(script, &read, depth))
}

// frob:ticket 01MA1338J7JJFF79BJ63K9ATQF
/// The uses of the read script `read` of `src`, `depth` layers deep.
fn scan_script(src: &str, read: &lex::Script, depth: usize) -> Vec<PathUse> {
    let mut cx = Cx {
        src,
        depth,
        out: Vec::new(),
    };
    cx.cmds(&read.cmds);
    tracing::debug!(
        labels = read.labels.len(),
        uses = cx.out.len(),
        depth,
        "batch: script scanned"
    );
    cx.out
}

/// The first `MAX_QUOTE` characters of `s`, whitespace collapsed.
fn quote(s: &str) -> String {
    let flat = s.split_whitespace().collect::<Vec<_>>().join(" ");
    flat.chars().take(MAX_QUOTE).collect()
}

/// The text of `words` joined by spaces, as a reason quotes it.
fn shown(words: &[Word]) -> String {
    quote(
        &words
            .iter()
            .map(|w| w.raw.as_str())
            .collect::<Vec<_>>()
            .join(" "),
    )
}

/// The internal command a word names when cmd.exe reads a delimiter glued to it (`echo.`,
/// `echo(`, `cd..`, `dir/b`), else the word itself.
fn glued_internal(lower: &str) -> &str {
    for (cmd, tails) in [("echo", ".:(;,=+[]/\\"), ("cd", ".\\/"), ("dir", "/")] {
        if let Some(rest) = lower.strip_prefix(cmd) {
            if rest.starts_with(|c: char| tails.contains(c)) {
                return cmd;
            }
        }
    }
    lower
}

/// True when the command word names a program by path or program extension.
fn is_path(word: &str) -> bool {
    let lower = word.to_ascii_lowercase();
    word.contains(['/', '\\', ':']) || vocab::PROGRAM_EXTS.iter().any(|e| lower.ends_with(e))
}

/// The literal values of `words`, `None` for each that holds an expansion.
fn values(words: &[Word]) -> Vec<Option<String>> {
    words.iter().map(Word::literal).collect()
}

impl Cx<'_> {
    /// The one-based line of byte offset `at`.
    fn line(&self, at: usize) -> u32 {
        let n = self.src.as_bytes()[..at.min(self.src.len())]
            .iter()
            .filter(|c| **c == b'\n')
            .count();
        u32::try_from(n + 1).unwrap_or(u32::MAX)
    }

    fn push(&mut self, at: usize, path: &str, spelled: String, computed: bool) {
        self.out.push(PathUse {
            offset: at,
            line: self.line(at),
            spelled,
            path: path.to_owned(),
            call: true,
            dynamic: computed,
            external_root: false,
            computed,
            wildcards: Vec::new(),
            maybe: false,
        });
    }

    fn emit(&mut self, at: usize, path: &str, spelled: String) {
        self.push(at, path, spelled, false);
    }

    /// An `unbounded-effect/opaque-value` use whose spelling is the reason.
    fn poison(&mut self, at: usize, reason: String) {
        tracing::debug!(at, %reason, "batch: fails closed");
        self.push(at, POISON_OPAQUE, reason, true);
    }

    /// An `unbounded-effect/arbitrary-execution` use whose spelling is the reason.
    fn arbitrary(&mut self, at: usize, reason: String) {
        tracing::debug!(at, %reason, "batch: arbitrary execution");
        self.push(at, POISON_ARBITRARY, reason, false);
    }

    fn cmds(&mut self, cmds: &[Cmd]) {
        for c in cmds {
            self.cmd(c);
        }
    }

    // frob:ticket 01MA1338J7JJFF79BJ63K9ATQF
    fn cmd(&mut self, c: &Cmd) {
        match c {
            Cmd::Simple(s) => self.simple(s),
            Cmd::If {
                cond,
                then,
                otherwise,
            } => {
                self.condition(cond);
                self.cmds(then);
                self.cmds(otherwise);
            }
            Cmd::For { options, set, body } => {
                self.for_loop(options, set);
                self.cmds(body);
            }
            Cmd::Block(b) => self.cmds(b),
            Cmd::Broken { start, why } => {
                self.poison(
                    *start,
                    format!("{why}, a batch statement that does not read"),
                );
            }
        }
    }

    // frob:ticket 01MA1338J7JJFF79BJ63K9ATQF
    /// The environment reads a word's expansions make.
    fn env_reads(&mut self, w: &Word) {
        for e in w.expansions() {
            let (Expansion::Var(name) | Expansion::Delayed(name)) = e else {
                continue;
            };
            if !vocab::DYNAMIC_VARS.contains(&name.to_ascii_lowercase().as_str()) {
                self.emit(w.start, "bat.%var%", format!("%{name}%"));
            }
        }
    }

    // frob:ticket 01MA1338J7JJFF79BJ63K9ATQF
    /// The file a redirection reads or writes.
    fn redirect(&mut self, r: &Redirect) {
        if let Some(t) = &r.target {
            self.env_reads(t);
        }
        if r.duplicates() {
            return;
        }
        let target = r.target.as_ref().and_then(Word::literal);
        let device = target.as_deref().is_some_and(|t| {
            DEVICES.contains(&t.trim_end_matches(':').to_ascii_lowercase().as_str())
        });
        if device {
            return;
        }
        let path = if r.reads() { "bat.<" } else { "bat.>" };
        let spelled = format!(
            "{} {}",
            r.op,
            r.target.as_ref().map_or("", |t| t.raw.as_str())
        );
        self.emit(r.start, path, spelled);
    }

    // frob:ticket 01MA1338J7JJFF79BJ63K9ATQF
    /// Maps one command.
    fn simple(&mut self, s: &Simple) {
        for r in &s.redirects {
            self.redirect(r);
        }
        for w in &s.words {
            self.env_reads(w);
        }
        let Some((name, args)) = s.words.split_first() else {
            return;
        };
        match name.literal() {
            Some(lit) => self.named(name, &lit, args),
            None => self.dynamic_name(name, args),
        }
    }

    // frob:ticket 01MA1338J7JJFF79BJ63K9ATQF
    /// A command whose name holds an expansion: `%COMSPEC%` is cmd.exe and a path whose file
    /// name is literal (`%~dp0run.bat`, `"%ProgramFiles%\Git\bin\git.exe"`) the program it
    /// names; any other name is built at run time.
    fn dynamic_name(&mut self, name: &Word, args: &[Word]) {
        let text = lex::unquote(&name.raw);
        if text.eq_ignore_ascii_case("%comspec%") {
            self.program(name, "cmd", args);
            return;
        }
        let file = file_name(&text);
        let in_file = Word {
            raw: file.to_owned(),
            start: name.start,
        };
        if file.len() < text.len() && in_file.expansions().is_empty() && !file.is_empty() {
            self.program(name, &text, args);
            return;
        }
        let delayed = name
            .expansions()
            .iter()
            .any(|e| matches!(e, Expansion::Delayed(_)));
        let how = if delayed {
            "delayed expansion in command position"
        } else {
            "a command whose name is built at run time"
        };
        self.poison(
            name.start,
            format!("{how}: {}", shown(std::slice::from_ref(name))),
        );
    }

    // frob:ticket 01MA1338J7JJFF79BJ63K9ATQF
    /// A command with a literal name.
    fn named(&mut self, name: &Word, lit: &str, args: &[Word]) {
        let lower = lit.to_ascii_lowercase();
        let internal = glued_internal(&lower);
        if internal == "cd" && internal != lower {
            // `cd..`, `cd\x`: the glued tail is the directory
            self.emit(name.start, "bat.cd", lit.to_owned());
        } else if vocab::INTERNAL.contains(&internal) {
            self.internal(name, internal, args);
        } else {
            self.program(name, lit, args);
        }
    }

    // frob:ticket 01MA1338J7JJFF79BJ63K9ATQF
    /// An internal command: the ones with their own handling, else its `bat.` path.
    fn internal(&mut self, name: &Word, cmd: &str, args: &[Word]) {
        match cmd {
            "set" => self.set(name, args),
            "call" => self.call(name, args),
            "start" => self.start(name, args),
            "path" => self.path(name, args),
            "date" | "time" => self.clock(name, cmd, args),
            "cd" | "chdir" if args.is_empty() => {}
            _ => match vocab::command_path(cmd) {
                Some(path) => self.emit(name.start, &path, cmd.to_owned()),
                None => self.unknown(name),
            },
        }
    }

    // frob:ticket 01MA1338J7JJFF79BJ63K9ATQF
    /// A command run as a program: a known external command, a well-known program, a path, or
    /// an unknown command (fails closed). A shell it spawns carries its script's effects.
    fn program(&mut self, name: &Word, program: &str, args: &[Word]) {
        let base = vocab::base_name(program);
        match base.as_str() {
            "reg" => self.reg(name, args),
            "net" | "net1" => self.net(name, args),
            _ => match vocab::command_path(&base) {
                Some(path) if !vocab::INTERNAL.contains(&base.as_str()) => {
                    self.emit(name.start, &path, program.to_owned());
                }
                _ if is_path(program) || vocab::NATIVE_PROGRAMS.contains(&base.as_str()) => {
                    self.emit(name.start, "bat.native-program", program.to_owned());
                }
                _ => return self.unknown(name),
            },
        }
        self.spawned(name, program, args);
    }

    // frob:ticket 01MA1338J7JJFF79BJ63K9ATQF
    /// The uses of the script a spawned shell runs, anchored at the spawn.
    fn spawned(&mut self, name: &Word, program: &str, args: &[Word]) {
        let base = vocab::base_name(program);
        for u in crate::shell_uses::spawn_uses(&base, &values(args), self.depth) {
            self.out.push(PathUse {
                offset: name.start,
                line: self.line(name.start),
                spelled: format!("{program}: {}", u.spelled),
                ..u
            });
        }
    }

    fn unknown(&mut self, name: &Word) {
        let reason = format!(
            "{}, a command the batch scanner does not map",
            quote(&name.raw)
        );
        self.poison(name.start, reason);
    }

    // frob:ticket 01MA1338J7JJFF79BJ63K9ATQF
    /// `set`: a write with `=`, `/a` or `/p`; a listing of the environment without.
    fn set(&mut self, name: &Word, args: &[Word]) {
        let text = args
            .iter()
            .map(|a| a.raw.as_str())
            .collect::<Vec<_>>()
            .join(" ");
        let lower = text.to_ascii_lowercase();
        let writes = text.contains('=') || lower.starts_with("/a") || lower.starts_with("/p");
        if writes {
            self.emit(name.start, "bat.set", quote(&format!("set {text}")));
        } else {
            self.emit(name.start, "bat.%var%", quote(&format!("set {text}")));
        }
    }

    // frob:ticket 01MA1338J7JJFF79BJ63K9ATQF
    /// `path`: a write with an argument, a read without.
    fn path(&mut self, name: &Word, args: &[Word]) {
        let p = if args.is_empty() {
            "bat.%var%"
        } else {
            "bat.path"
        };
        self.emit(name.start, p, "path".to_owned());
    }

    // frob:ticket 01MA1338J7JJFF79BJ63K9ATQF
    /// `date` / `time`: showing the clock has no effect; setting it is not mapped.
    fn clock(&mut self, name: &Word, cmd: &str, args: &[Word]) {
        let shows = args.is_empty() || args.iter().all(|a| a.raw.eq_ignore_ascii_case("/t"));
        if shows {
            self.emit(name.start, &format!("bat.{cmd}"), cmd.to_owned());
        } else {
            let reason = format!(
                "{cmd} {}: sets the system clock, an effect the batch scanner does not map",
                shown(args)
            );
            self.poison(name.start, reason);
        }
    }

    // frob:ticket 01MA1338J7JJFF79BJ63K9ATQF
    /// `call :label` stays in the file; `call cmd args` runs `cmd` after a second expansion,
    /// which fails closed when it re-expands `%%` text or its target is built at run time.
    fn call(&mut self, name: &Word, args: &[Word]) {
        let Some(target) = args.first() else { return };
        if args.iter().any(|a| re_expands(&a.raw)) {
            let reason = format!(
                "call {}: call re-expands its arguments, a value built at run time",
                shown(args)
            );
            self.poison(name.start, reason);
            return;
        }
        if target.raw.starts_with(':') {
            // a label of this file, whose commands are scanned where they stand
            return;
        }
        match target.literal() {
            Some(_) => self.simple(&Simple {
                words: args.to_vec(),
                redirects: Vec::new(),
                start: target.start,
            }),
            None => self.dynamic_name(target, &args[1..]),
        }
    }

    // frob:ticket 01MA1338J7JJFF79BJ63K9ATQF
    /// `start ["title"] [/options] program args`: a spawn, opaque when the program is built at
    /// run time; a shell it starts carries its script's effects.
    fn start(&mut self, name: &Word, args: &[Word]) {
        self.emit(name.start, "bat.start", "start".to_owned());
        let Some(at) = start_program(args) else {
            return;
        };
        let program = &args[at];
        match program.literal() {
            Some(p) => self.spawned(program, &p, &args[at + 1..]),
            None => {
                let reason = format!(
                    "start {}: start of a program built at run time",
                    shown(args)
                );
                self.poison(name.start, reason);
            }
        }
    }

    // frob:ticket 01MA1338J7JJFF79BJ63K9ATQF
    /// `reg <sub> ...`: a registry read or write, by subcommand.
    fn reg(&mut self, name: &Word, args: &[Word]) {
        let sub = args
            .first()
            .and_then(Word::literal)
            .map(|s| s.to_ascii_lowercase());
        let path = match sub.as_deref() {
            Some(s) if vocab::REG_READS.contains(&s) => "bat.reg-read",
            Some(s) if vocab::REG_WRITES.contains(&s) => "bat.reg-write",
            _ => {
                let reason = format!(
                    "reg {}: a reg subcommand the batch scanner does not map",
                    shown(args)
                );
                self.poison(name.start, reason);
                return;
            }
        };
        self.emit(name.start, path, format!("reg {}", sub.unwrap_or_default()));
    }

    // frob:ticket 01MA1338J7JJFF79BJ63K9ATQF
    /// `net <sub> ...`: a connection, a service start or a configuration change, by subcommand.
    fn net(&mut self, name: &Word, args: &[Word]) {
        let sub = args
            .first()
            .and_then(Word::literal)
            .map(|s| s.to_ascii_lowercase());
        let found = sub
            .as_deref()
            .and_then(|s| vocab::NET_SUBCOMMANDS.iter().find(|(n, _)| *n == s));
        match found {
            Some((_, "")) => {}
            Some((s, path)) => self.emit(name.start, path, format!("net {s}")),
            None => {
                let reason = format!(
                    "net {}: a net subcommand the batch scanner does not map",
                    shown(args)
                );
                self.poison(name.start, reason);
            }
        }
    }

    // frob:ticket 01MA1338J7JJFF79BJ63K9ATQF
    /// An `if` condition: `exist` reads a file, `defined` an environment variable.
    fn condition(&mut self, cond: &[Word]) {
        for w in cond {
            self.env_reads(w);
        }
        let Some(i) = cond
            .iter()
            .position(|w| matches!(w.raw.to_ascii_lowercase().as_str(), "exist" | "defined"))
        else {
            return;
        };
        let Some(arg) = cond.get(i + 1) else { return };
        if cond[i].raw.eq_ignore_ascii_case("exist") {
            self.emit(
                arg.start,
                "bat.if-exist",
                format!("if exist {}", quote(&arg.raw)),
            );
        } else {
            self.emit(
                arg.start,
                "bat.%var%",
                format!("if defined {}", quote(&arg.raw)),
            );
        }
    }

    // frob:ticket 01MA1338J7JJFF79BJ63K9ATQF
    /// A `for` loop's options and set: a command it runs, a file it reads, files it lists.
    fn for_loop(&mut self, options: &[Word], set: &Word) {
        for w in options {
            self.env_reads(w);
        }
        self.env_reads(set);
        let flag = |f: &str| options.iter().any(|w| w.raw.eq_ignore_ascii_case(f));
        if flag("/l") {
            return;
        }
        if flag("/f") {
            let backq = options
                .iter()
                .any(|w| w.raw.to_ascii_lowercase().contains("usebackq"));
            self.for_f(set, backq);
        } else if flag("/r") {
            self.emit(
                set.start,
                "bat.for-walk",
                format!("for /r ({})", quote(&set.raw)),
            );
        } else if set.raw.contains(['*', '?']) {
            self.emit(
                set.start,
                "bat.for-glob",
                format!("for ({})", quote(&set.raw)),
            );
        }
    }

    // frob:ticket 01MA1338J7JJFF79BJ63K9ATQF
    /// A `for /f` set: a quoted command runs (and is scanned in place), a string is text, and
    /// anything else names files it reads.
    fn for_f(&mut self, set: &Word, backq: bool) {
        let body = set.raw.trim();
        let command_quote = if backq { '`' } else { '\'' };
        let string_quote = if backq { '\'' } else { '"' };
        if let Some(cmd) = body
            .strip_prefix(command_quote)
            .and_then(|b| b.strip_suffix(command_quote))
        {
            self.emit(
                set.start,
                "bat.for-command",
                format!("for /f ({})", quote(body)),
            );
            self.for_command(set.start, cmd);
        } else if !body.starts_with(string_quote) {
            self.emit(
                set.start,
                "bat.for-file",
                format!("for /f ({})", quote(body)),
            );
        }
    }

    // frob:ticket 01MA1338J7JJFF79BJ63K9ATQF
    /// The uses of the command a `for /f` runs through `cmd /c`, anchored at the set.
    fn for_command(&mut self, at: usize, cmd: &str) {
        let probe = Word {
            raw: cmd.to_owned(),
            start: at,
        };
        if !probe.expansions().is_empty() {
            self.arbitrary(
                at,
                format!("a for /f command built at run time: {}", quote(cmd)),
            );
            return;
        }
        if self.depth >= MAX_SPAWN_DEPTH {
            self.arbitrary(
                at,
                format!("a for /f command nested deeper than {MAX_SPAWN_DEPTH} layers"),
            );
            return;
        }
        let Some(uses) = script_uses(&lex::unquote(cmd), self.depth + 1) else {
            self.arbitrary(
                at,
                format!("a for /f command that does not parse: {}", quote(cmd)),
            );
            return;
        };
        for u in uses {
            self.out.push(PathUse {
                offset: at,
                line: self.line(at),
                spelled: format!("for /f: {}", u.spelled),
                ..u
            });
        }
    }
}

/// The file-name part of a command word: after its last separator or a leading `%~dp0` (the
/// script's own directory, which ends in a separator).
fn file_name(text: &str) -> &str {
    let after_dir = text.rsplit(['\\', '/']).next().unwrap_or(text);
    if after_dir.len() < text.len() {
        return after_dir;
    }
    match text.get(..5) {
        Some(p) if p.eq_ignore_ascii_case("%~dp0") => &text[5..],
        _ => text,
    }
}

/// True when a `call` argument holds `%%name%%`, which `call`'s second expansion reads.
fn re_expands(raw: &str) -> bool {
    raw.match_indices("%%")
        .any(|(i, _)| raw[i + 2..].contains("%%") && !raw[i + 2..].starts_with(['~']))
}

/// The index of the program word of `start`'s arguments: past a quoted title and the options.
fn start_program(args: &[Word]) -> Option<usize> {
    let mut i = 0;
    if args.first().is_some_and(|a| a.raw.starts_with('"')) {
        i = 1;
    }
    while let Some(a) = args.get(i) {
        let lower = a.raw.to_ascii_lowercase();
        if !lower.starts_with('/') {
            return Some(i);
        }
        i += if lower == "/d" || lower == "/node" || lower == "/affinity" {
            2
        } else {
            1
        };
    }
    None
}

#[cfg(test)]
mod tests {
    use crate::canon::{PathUse, path_uses};
    use crate::shell_spawn::{POISON_ARBITRARY, POISON_OPAQUE};

    fn uses(src: &str) -> Vec<PathUse> {
        path_uses("batch", src)
    }

    /// The paths of `src`, without the known commands that have no detected effect.
    fn paths(src: &str) -> Vec<String> {
        uses(src)
            .into_iter()
            .map(|u| u.path)
            .filter(|p| {
                !p.strip_prefix("bat.")
                    .is_some_and(|c| crate::batch_vocab::NO_EFFECT.contains(&c))
            })
            .collect()
    }

    fn reasons(src: &str, poison: &str) -> Vec<String> {
        uses(src)
            .into_iter()
            .filter(|u| u.path == poison)
            .map(|u| u.spelled)
            .collect()
    }

    fn has(src: &str, want: &str) {
        let p = paths(src);
        assert!(p.iter().any(|p| p == want), "{want} in {src:?}: {p:?}");
    }

    // frob:tests crates/gob-symbols/src/batch_uses.rs::scan
    #[test]
    fn each_command_maps_to_its_path() {
        for (src, want) in [
            ("copy a b\n", "bat.copy"),
            ("MOVE a b\n", "bat.move"),
            ("del /q x\n", "bat.del"),
            ("erase x\n", "bat.erase"),
            ("rmdir /s /q d\n", "bat.rmdir"),
            ("rd d\n", "bat.rd"),
            ("mkdir d\n", "bat.mkdir"),
            ("md d\n", "bat.md"),
            ("type f\n", "bat.type"),
            ("xcopy /e a b\n", "bat.xcopy"),
            ("robocopy a b /mir\n", "bat.robocopy"),
            ("C:\\Windows\\System32\\xcopy.exe a b\n", "bat.xcopy"),
            ("curl -o x http://h\n", "bat.curl"),
            ("ping host\n", "bat.ping"),
            ("taskkill /im x.exe\n", "bat.taskkill"),
            ("shutdown /r\n", "bat.shutdown"),
            ("setx X 1\n", "bat.setx"),
            ("cd ..\n", "bat.cd"),
            ("cd..\n", "bat.cd"),
            ("pushd d\n", "bat.pushd"),
            ("dir/b\n", "bat.dir"),
        ] {
            has(src, want);
        }
    }

    // frob:tests crates/gob-symbols/src/batch_uses.rs::scan
    #[test]
    fn set_reg_and_net_map_by_form() {
        has("set X=1\n", "bat.set");
        has("set /a N=N+1\n", "bat.set");
        has("set /p NAME=Name? \n", "bat.set");
        has("set\n", "bat.%var%");
        has("path C:\\x;%PATH%\n", "bat.path");
        has("reg query HKLM\\Software\\X\n", "bat.reg-read");
        has("reg add HKCU\\Software\\X /v a /d 1\n", "bat.reg-write");
        has("net use Z: \\\\srv\\share\n", "bat.net-connect");
        has("net start svc\n", "bat.net-service");
        has("net user bob /add\n", "bat.net-config");
        assert!(reasons("set /a N=N+1\n", POISON_OPAQUE).is_empty());
    }

    // frob:tests crates/gob-symbols/src/batch_uses.rs::scan
    #[test]
    fn variables_and_redirections_are_reads_and_writes() {
        has("echo %USERPROFILE%\n", "bat.%var%");
        has(
            "setlocal enabledelayedexpansion\necho !HOME!\n",
            "bat.%var%",
        );
        has("echo hi > out.txt\n", "bat.>");
        has("echo hi >> out.txt\n", "bat.>");
        has("sort < in.txt\n", "bat.<");
        has("if exist x.txt echo y\n", "bat.if-exist");
        has("if defined CI echo y\n", "bat.%var%");
        let quiet = paths("@echo off\necho hi >nul 2>&1\necho %ERRORLEVEL% %1 %~dp0 %CD%\n");
        assert!(quiet.is_empty(), "{quiet:?}");
    }

    // frob:tests crates/gob-symbols/src/batch_uses.rs::scan
    #[test]
    fn programs_and_loops_spawn() {
        has("git status\n", "bat.native-program");
        has("tools\\build.exe\n", "bat.native-program");
        has("call other.bat\n", "bat.native-program");
        has("\"%~dp0run.cmd\" x\n", "bat.native-program");
        has(
            "\"%ProgramFiles%\\Git\\bin\\git.exe\" status\n",
            "bat.native-program",
        );
        has("start \"\" notepad\n", "bat.start");
        has("for /f %%a in ('dir /b') do echo %%a\n", "bat.for-command");
        has("for /f %%a in ('dir /b') do echo %%a\n", "bat.dir");
        has(
            "for /f \"usebackq\" %%a in (`type x`) do echo %%a\n",
            "bat.type",
        );
        has("for /f %%a in (list.txt) do echo %%a\n", "bat.for-file");
        has("for /r %%f in (*.log) do del %%f\n", "bat.for-walk");
        has("for %%f in (*.log) do del %%f\n", "bat.for-glob");
        assert!(paths("for /l %%i in (1,1,3) do echo %%i\n").is_empty());
        assert!(paths("call :sub\ngoto :eof\n:sub\nexit /b\n").is_empty());
    }

    // frob:tests crates/gob-symbols/src/batch_uses.rs::scan
    #[test]
    fn a_spawned_shell_carries_its_script() {
        has("cmd /c \"del x & curl http://h\"\n", "bat.del");
        has("cmd /c \"del x & curl http://h\"\n", "bat.curl");
        has("%COMSPEC% /c del x\n", "bat.del");
        has(
            "powershell -NoProfile -Command \"Remove-Item x\"\n",
            "ps.Remove-Item",
        );
        // cmd.exe has no single quotes: the script is the double-quoted word
        has("bash -c \"curl http://x\"\n", "sh.curl");
        for (src, why) in [
            ("cmd /c %X%\n", "built at run time"),
            ("powershell -EncodedCommand SQBFAFgA\n", "-EncodedCommand"),
            ("powershell -Command \"iex $s\"\n", "Invoke-Expression"),
            ("for /f %%a in ('%CMD%') do echo\n", "built at run time"),
        ] {
            let r = reasons(src, POISON_ARBITRARY);
            assert!(r.iter().any(|r| r.contains(why)), "{src:?}: {r:?}");
        }
    }

    // frob:tests crates/gob-symbols/src/batch_uses.rs::scan
    #[test]
    fn each_unmappable_form_fails_closed_naming_why() {
        for (src, why) in [
            ("frobnicate x\n", "does not map"),
            ("%CMD% x\n", "built at run time"),
            (
                "setlocal enabledelayedexpansion\n!TOOL! x\n",
                "delayed expansion",
            ),
            ("call %TARGET%\n", "built at run time"),
            ("call set X=%%Y%%\n", "re-expands"),
            ("for %%c in (a b) do %%c\n", "built at run time"),
            (
                "start \"\" %PROG%\n",
                "start of a program built at run time",
            ),
            ("reg %OP% HKLM\\x\n", "reg subcommand"),
            ("net frob\n", "net subcommand"),
            ("date 01-01-2030\n", "system clock"),
            ("if exist x\n", "does not read"),
            ("(\ndel x\n", "never closed"),
        ] {
            let r = reasons(src, POISON_OPAQUE);
            assert!(r.iter().any(|r| r.contains(why)), "{src:?}: {r:?}");
        }
    }

    // frob:tests crates/gob-symbols/src/batch_uses.rs::scan
    #[test]
    fn uses_carry_their_line() {
        let u = uses("@echo off\r\nrem x\r\ndel a\r\n");
        let del = u.iter().find(|u| u.path == "bat.del").expect("del");
        assert_eq!(del.line, 3);
    }
}
