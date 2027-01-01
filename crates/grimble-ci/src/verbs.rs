//! CI012 verb join: the `frob` verbs a workflow's `run:` scripts invoke against the verbs frob has.
//!
//! The inventory is a static table here rather than a read of the CLI definition: the verb tree
//! lives in `frob-cli` (layer 17) and `grimble-ci` (layer 11) may not depend upward, so the table
//! is copied, and the frob-cli test `verb_table_drift` fails when it differs from the real clap tree. The scan is lexical, not a shell parser:
//! it finds simple commands (split on `|`, `&`, `;`, parentheses and backquotes), skips comments,
//! heredoc bodies, `NAME=value` prefixes and wrappers, and reads the verb path of every command
//! whose word is `frob`. Anything it cannot know (an expression or variable in the verb) is not
//! judged.

// frob:ticket 01M5F010Y998BXB67KPZ4T040N
// frob:ticket 01M5F010V5GV0B7KJ7M5QQG70Q
// frob:ticket 01M99NCHG962KS16EGCW3CQWXE
// frob:ticket 01M9YTW8451ARWN7ARN74ARNPH

use crate::shell::Env;

/// Top-level `frob` verbs and their subcommands (empty for a leaf verb), deprecated aliases included.
pub const VERBS: &[(&str, &[&str])] = &[
    ("schema", &[]),
    ("serve", &[]),
    ("check", &[]),
    ("doctor", &[]),
    ("doc", &["remap"]),
    ("init", &[]),
    ("next", &[]),
    ("config", &["show", "sync"]),
    (
        "agent",
        &[
            "sync",
            "status",
            "uninstall",
            "brief",
            "digest",
            "install",
            "hook",
            "heavy",
            "profile",
        ],
    ),
    ("lease", &["widen", "release", "rekind", "list"]),
    (
        "claim",
        &["touch", "restore", "evict", "hold", "resume", "notices"],
    ),
    ("coord", &["status"]),
    ("status", &[]),
    ("fmt", &[]),
    ("board", &["show"]),
    (
        "ticket",
        &[
            "new",
            "update",
            "link",
            "unlink",
            "comment",
            "close",
            "closeout",
            "requeue",
            "drop",
            "reopen",
            "show",
            "list",
            "plan",
            "triage",
            "proposals",
            "fragment",
            "branch",
            "migrate",
            "reindex",
            "url",
            "doctor",
            "evidence",
            "brief",
            "contention",
            "usage",
            "backfill",
        ],
    ),
    (
        "milestone",
        &["criterion", "evidence", "new", "add", "show", "list"],
    ),
    (
        "cycle",
        &[
            "new", "show", "list", "close", "assign", "unassign", "plan", "velocity",
        ],
    ),
    ("stale", &[]),
    ("remote", &["refresh", "status"]),
    ("mirror", &["show", "recreate", "alias", "list"]),
    ("profile", &["show", "set"]),
    ("refactor", &["list", "move", "rename"]),
    ("pack", &["trust"]),
    ("self", &["update"]),
    ("teach", &["reset"]),
    (
        "release",
        &["changelog", "notes", "status", "bump", "cut", "adopt"],
    ),
    (
        "rule",
        &[
            "test", "check", "word", "fmt", "new", "why", "dismiss", "fix",
        ],
    ),
    ("explain", &[]),
    ("tutorial", &["tour"]),
    ("work", &[]),
    ("test", &["fetch", "prove", "record", "run", "show"]),
    ("ack", &[]),
    ("graph", &["why", "list"]),
    ("land", &[]),
    ("migrate", &[]),
    ("baseline", &["adopt", "list", "prune"]),
    ("train", &["status", "run", "drain", "drop"]),
    ("start", &[]),
    ("ledger", &["merge"]),
    ("approve", &[]),
    ("symbol", &["list"]),
    ("help", &[]),
];

/// Global options that take the next word as their value.
const VALUE_FLAGS: [&str; 3] = ["--format", "--cwd", "--color"];

/// Words that prefix a command without being it (shell keywords).
const PREFIXES: [&str; 9] = [
    "if", "then", "elif", "else", "do", "while", "until", "!", "{",
];

/// A program that runs the command after it: its flags that take a value, and how many plain
/// words (a duration for `timeout`) precede the wrapped command.
struct Wrapper {
    /// The program's file name.
    name: &'static str,
    /// Flags whose next word is their value.
    value_flags: &'static [&'static str],
    /// Positional words before the wrapped command.
    positionals: usize,
}

/// Programs transparent to the command they run (`sudo -u x frob`, `timeout 5m frob`, `xargs frob`).
const WRAPPERS: [Wrapper; 12] = [
    Wrapper::new("time", &["-o", "-f"], 0),
    Wrapper::new("exec", &["-a"], 0),
    Wrapper::new("command", &[], 0),
    Wrapper::new(
        "sudo",
        &["-u", "-g", "-h", "-p", "-C", "-D", "-R", "-T", "-U"],
        0,
    ),
    Wrapper::new("env", &["-u", "-C", "-S"], 0),
    Wrapper::new("timeout", &["-k", "-s"], 1),
    Wrapper::new("nohup", &[], 0),
    Wrapper::new("setsid", &[], 0),
    Wrapper::new("nice", &["-n"], 0),
    Wrapper::new("ionice", &["-c", "-n", "-p"], 0),
    Wrapper::new("stdbuf", &["-i", "-o", "-e"], 0),
    Wrapper::new(
        "xargs",
        &["-I", "-n", "-P", "-L", "-d", "-E", "-s", "-a"],
        0,
    ),
];

impl Wrapper {
    /// A wrapper table entry.
    const fn new(
        name: &'static str,
        value_flags: &'static [&'static str],
        positionals: usize,
    ) -> Self {
        Self {
            name,
            value_flags,
            positionals,
        }
    }
}

/// Shells whose `-c` argument is a script of its own.
const SHELLS: [&str; 6] = ["bash", "sh", "zsh", "dash", "ksh", "pwsh"];

/// The file name of a program word, lowercased, with a Windows executable suffix removed
/// (`frob` of `./target/release/frob.exe`).
pub(crate) fn program_name(program: &str) -> String {
    let base = program
        .rsplit(['/', CONTINUATION])
        .next()
        .unwrap_or(program);
    let lower = base.to_ascii_lowercase();
    for ext in [".exe", ".cmd", ".bat", ".ps1"] {
        if let Some(stem) = lower.strip_suffix(ext) {
            return stem.to_owned();
        }
    }
    lower
}

/// A `frob` invocation whose verb path is not in the inventory.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct UnknownVerb {
    /// The verb path as written (`ticket foo`, `frobnicate`).
    pub path: String,
    /// The word that is wrong (`foo`, `frobnicate`).
    pub word: String,
    /// What would have been valid at that position, comma-joined and backquoted.
    pub valid: String,
}

/// Every `frob` verb path in `script` that frob does not have.
pub(crate) fn unknown_verbs(script: &str) -> Vec<UnknownVerb> {
    let mut out = Vec::new();
    for words in commands(script) {
        if let Some(bad) = judge(&words)
            && !out.contains(&bad)
        {
            tracing::debug!(path = bad.path, "CI012 unknown frob verb");
            out.push(bad);
        }
    }
    out
}

/// The program a simple command runs and the words after it, past assignments, keywords and wrappers.
pub(crate) fn program_and_args(words: &[String]) -> Option<(&str, Vec<&str>)> {
    let mut it = words.iter().map(String::as_str).peekable();
    while let Some(w) = it.peek().copied() {
        if is_assignment(w) || PREFIXES.contains(&w) {
            it.next();
        } else if let Some(wrapper) = WRAPPERS.iter().find(|x| x.name == program_name(w)) {
            it.next();
            let mut positionals = wrapper.positionals;
            while let Some(next) = it.peek().copied() {
                if next.starts_with('-') && next.len() > 1 {
                    it.next();
                    if wrapper.value_flags.contains(&next) {
                        it.next();
                    }
                } else if positionals > 0 {
                    positionals -= 1;
                    it.next();
                } else {
                    break;
                }
            }
        } else {
            break;
        }
    }
    let program = it.next()?;
    Some((program, it.collect()))
}

/// One invocation of a tool: its program path as written and the words after it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct Call {
    /// The program word (`frob`, `./target/release/grimble`).
    pub program: String,
    /// The words after the program.
    pub args: Vec<String>,
}

impl Call {
    /// The program's file name (`grimble` of `./target/release/grimble.exe`).
    pub fn name(&self) -> String {
        program_name(&self.program)
    }

    /// True when the program word is a variable the script did not resolve (`$CARGO`), so the
    /// command may be any program.
    pub fn is_dynamic(&self) -> bool {
        self.program.contains('$')
    }

    /// The first positional word, skipping the global options that take a value.
    pub fn verb(&self) -> Option<&str> {
        let mut it = self.args.iter().map(String::as_str);
        while let Some(w) = it.next() {
            if VALUE_FLAGS.contains(&w) {
                it.next();
            } else if !w.starts_with('-') {
                return Some(w);
            }
        }
        None
    }
}

/// What reading the commands of one script found.
#[derive(Debug, Default)]
pub(crate) struct Calls {
    /// The invocations asked for.
    pub found: Vec<Call>,
    /// True when a heredoc never closed.
    pub open_heredoc: bool,
    /// True when the script could not be parsed at all, so no command was read.
    pub unparsed: bool,
}

/// Every simple command of `script` whose program file name is one of `programs` (every command
/// when `programs` is empty), looking inside `sh -c '..'` scripts and `cargo run -- ..`
/// invocations too. `env` holds the literal values `$NAME` may resolve to.
pub(crate) fn calls_in(script: &str, env: &Env, programs: &[&str]) -> Calls {
    let mut out = Calls::default();
    collect_calls(script, env, programs, 0, &mut out);
    out
}

/// [`calls_in`] with no environment, as a pair of the calls and the open-heredoc flag.
pub(crate) fn calls(script: &str, programs: &[&str]) -> (Vec<Call>, bool) {
    let c = calls_in(script, &Env::new(), programs);
    (c.found, c.open_heredoc)
}

/// How deep `sh -c` scripts nest before the scan stops reading them.
const MAX_NESTING: usize = 4;

/// The recursion of [`calls_in`].
fn collect_calls(script: &str, env: &Env, programs: &[&str], depth: usize, out: &mut Calls) {
    let scan = crate::shell::parse_script(script, env);
    out.open_heredoc |= scan.open_heredoc;
    out.unparsed |= !scan.parsed;
    for words in &scan.commands {
        let Some((program, args)) = program_and_args(words) else {
            continue;
        };
        let name = program_name(program);
        let mut call = Call {
            program: program.to_owned(),
            args: args.into_iter().map(str::to_owned).collect(),
        };
        if depth < MAX_NESTING && SHELLS.contains(&name.as_str()) {
            let at = call.args.iter().position(|a| {
                let a = a.to_ascii_lowercase();
                a == "-command" || (a.starts_with('-') && !a.starts_with("--") && a.contains('c'))
            });
            if let Some(inner) = at.and_then(|i| call.args.get(i + 1)) {
                collect_calls(inner, env, programs, depth + 1, out);
            }
        }
        if name == "cargo"
            && let Some(inner) = cargo_run(&call.args)
        {
            call = inner;
        }
        if programs.is_empty() || programs.contains(&call.name().as_str()) {
            out.found.push(call);
        }
    }
}

/// The program and arguments `cargo run` hands over: `cargo run -p frob -- check` runs `frob check`.
fn cargo_run(args: &[String]) -> Option<Call> {
    let mut it = args.iter().filter(|a| !a.starts_with('+'));
    if !matches!(it.next().map(String::as_str), Some("run" | "r")) {
        return None;
    }
    let rest: Vec<&String> = it.collect();
    let (own, after) = match rest.iter().position(|a| a.as_str() == "--") {
        Some(at) => (&rest[..at], &rest[at + 1..]),
        None => (rest.as_slice(), &[][..]),
    };
    let mut bin: Option<String> = None;
    let mut own_it = own.iter();
    while let Some(a) = own_it.next() {
        if matches!(a.as_str(), "--bin" | "-p" | "--package") {
            bin = own_it.next().map(|b| (*b).clone());
        } else if let Some(v) = a
            .strip_prefix("--bin=")
            .or_else(|| a.strip_prefix("--package="))
        {
            bin = Some(v.to_owned());
        }
    }
    Some(Call {
        program: bin?,
        args: after.iter().map(|a| (*a).clone()).collect(),
    })
}

/// The verdict on one simple command, `None` when it is not `frob`, is fine or cannot be judged.
fn judge(words: &[String]) -> Option<UnknownVerb> {
    let (program, args) = program_and_args(words)?;
    if program_name(program) != "frob" {
        return None;
    }
    let mut it = args.into_iter();
    let mut positionals: Vec<&str> = Vec::new();
    let mut flag_between = false;
    while let Some(w) = it.next() {
        if matches!(w, "--help" | "-h" | "--version" | "-V") {
            return None;
        }
        if VALUE_FLAGS.contains(&w) {
            it.next();
            flag_between |= !positionals.is_empty();
        } else if w.starts_with('-') {
            flag_between |= !positionals.is_empty();
        } else if positionals.len() < 2 && !flag_between {
            positionals.push(w);
        }
        if positionals.len() == 2 {
            break;
        }
    }
    let verb = *positionals.first()?;
    if verb.contains('$') {
        return None;
    }
    let Some((_, subs)) = VERBS.iter().find(|(v, _)| *v == verb) else {
        let valid = VERBS.iter().map(|(v, _)| *v).collect::<Vec<_>>();
        return Some(UnknownVerb {
            path: verb.to_owned(),
            word: verb.to_owned(),
            valid: names(&valid),
        });
    };
    let sub = *positionals.get(1)?;
    if subs.is_empty() || sub.contains('$') || sub == "help" || subs.contains(&sub) {
        return None;
    }
    Some(UnknownVerb {
        path: format!("{verb} {sub}"),
        word: sub.to_owned(),
        valid: names(subs),
    })
}

/// Comma-joined, backquoted names.
fn names(list: &[&str]) -> String {
    list.iter()
        .map(|n| format!("`{n}`"))
        .collect::<Vec<_>>()
        .join(", ")
}

/// True for a `NAME=value` word (a leading environment assignment).
fn is_assignment(w: &str) -> bool {
    let Some((name, _)) = w.split_once('=') else {
        return false;
    };
    name.starts_with(|c: char| c.is_ascii_alphabetic() || c == '_')
        && name.chars().all(|c| c.is_ascii_alphanumeric() || c == '_')
}

/// The shell line-continuation marker.
const CONTINUATION: char = 0x5c_u8 as char;

/// The simple commands of a script as word lists (see [`crate::shell`]).
fn commands(script: &str) -> Vec<Vec<String>> {
    crate::shell::parse_script(script, &Env::new()).commands
}
