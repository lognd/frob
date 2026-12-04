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

/// Top-level `frob` verbs and their subcommands (empty for a leaf verb), deprecated aliases included.
pub const VERBS: &[(&str, &[&str])] = &[
    ("schema", &[]),
    ("accept-review", &[]),
    ("serve", &[]),
    ("check", &[]),
    ("doctor", &[]),
    ("doc", &["remap"]),
    ("init", &[]),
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
    ("board", &[]),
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
            "drop",
            "reopen",
            "show",
            "list",
            "doable",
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
    ("stats", &[]),
    ("plan", &[]),
    ("refresh", &[]),
    ("mirror", &["render", "recreate", "alias", "run"]),
    ("profile", &[]),
    ("tour", &[]),
    ("trust", &[]),
    ("teach", &[]),
    (
        "release",
        &["changelog", "notes", "status", "bump", "cut", "adopt"],
    ),
    ("rule", &["test", "check", "catalog", "fmt", "new", "why"]),
    ("explain", &[]),
    ("work", &[]),
    ("requeue", &[]),
    ("test", &[]),
    ("ack", &[]),
    ("graph", &["why", "affects"]),
    ("land", &[]),
    ("migrate", &[]),
    ("baseline", &["adopt", "prune"]),
    ("dismiss", &[]),
    ("train", &["status", "run", "drain", "drop"]),
    ("start", &[]),
    ("merge-driver", &[]),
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
fn program_and_args(words: &[String]) -> Option<(&str, Vec<&str>)> {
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

/// Every simple command of `script` whose program file name is one of `programs`, looking inside
/// `sh -c '..'` scripts and `cargo run -- ..` invocations too. The flag is true when a heredoc
/// never closed, so the rest of the script was not read.
pub(crate) fn calls(script: &str, programs: &[&str]) -> (Vec<Call>, bool) {
    let mut found = Vec::new();
    let open = collect_calls(script, programs, 0, &mut found);
    (found, open)
}

/// How deep `sh -c` scripts nest before the scan stops reading them.
const MAX_NESTING: usize = 4;

/// The recursion of [`calls`]; returns true when a heredoc stayed open.
fn collect_calls(script: &str, programs: &[&str], depth: usize, found: &mut Vec<Call>) -> bool {
    let scan = scan_commands(script);
    let mut open = scan.open_heredoc;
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
                open |= collect_calls(inner, programs, depth + 1, found);
            }
        }
        if name == "cargo"
            && let Some(inner) = cargo_run(&call.args)
        {
            call = inner;
        }
        if programs.contains(&call.name().as_str()) {
            found.push(call);
        }
    }
    let nested = if depth < MAX_NESTING {
        scan.substitutions.len()
    } else {
        0
    };
    for inner in scan.substitutions.iter().take(nested) {
        open |= collect_calls(inner, programs, depth + 1, found);
    }
    open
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

/// What a scan of a script found.
struct Scan {
    /// The simple commands as word lists.
    commands: Vec<Vec<String>>,
    /// True when a heredoc opened and the script ended before its delimiter.
    open_heredoc: bool,
    /// The bodies of `$( )` and backtick substitutions inside double quotes, which the word
    /// split reads as plain text.
    substitutions: Vec<String>,
}

/// The simple commands of a script as word lists: continuations joined, heredoc bodies and
/// comments dropped, quotes removed.
fn commands(script: &str) -> Vec<Vec<String>> {
    scan_commands(script).commands
}

/// [`commands`] plus whether a heredoc was left open.
fn scan_commands(script: &str) -> Scan {
    let joined = script
        .replace(&format!("{CONTINUATION}\r\n"), "")
        .replace(&format!("{CONTINUATION}\n"), "");
    let mut out = Vec::new();
    let mut live = String::new();
    let mut heredoc: Option<String> = None;
    for line in joined.lines() {
        if let Some(delim) = &heredoc {
            if line.trim() == delim {
                heredoc = None;
            }
            continue;
        }
        out.extend(split_line(line));
        live.push_str(line);
        live.push('\n');
        heredoc = heredoc_delimiter(line);
    }
    Scan {
        commands: out,
        open_heredoc: heredoc.is_some(),
        substitutions: quoted_substitutions(&live),
    }
}

/// The bodies of the `$( )` and backtick substitutions that sit inside double quotes in `text`.
fn quoted_substitutions(text: &str) -> Vec<String> {
    let chars: Vec<char> = text.chars().collect();
    let mut found = Vec::new();
    let mut quote: Option<char> = None;
    let mut i = 0;
    while i < chars.len() {
        let c = chars[i];
        match (quote, c) {
            (Some('\''), '\'') | (Some('"'), '"') => quote = None,
            (Some('\''), _) => {}
            (_, CONTINUATION) => i += 1,
            (None, '\'' | '"') => quote = Some(c),
            (Some(_), '$') if chars.get(i + 1) == Some(&'(') => {
                let end = substitution_end(&chars, i + 2);
                found.push(chars[i + 2..end].iter().collect());
                i = end;
            }
            (Some(_), '`') => {
                let end = chars[i + 1..]
                    .iter()
                    .position(|x| *x == '`')
                    .map_or(chars.len(), |at| i + 1 + at);
                found.push(chars[i + 1..end].iter().collect());
                i = end;
            }
            _ => {}
        }
        i += 1;
    }
    found
}

/// The index of the `)` that closes a `$(` whose body starts at `from`, else the end of `chars`.
fn substitution_end(chars: &[char], from: usize) -> usize {
    let mut depth = 1_usize;
    for (offset, c) in chars[from..].iter().enumerate() {
        match c {
            '(' => depth += 1,
            ')' => depth -= 1,
            _ => {}
        }
        if depth == 0 {
            return from + offset;
        }
    }
    chars.len()
}

/// The delimiter of a `<<EOF` / `<<-'EOF'` heredoc opened on `line`. A `<<` inside quotes, a
/// comment or `(( ))` arithmetic, a `<<<` here-string and a shift such as `1<<4` open none.
fn heredoc_delimiter(line: &str) -> Option<String> {
    let chars: Vec<char> = line.chars().collect();
    let mut quote: Option<char> = None;
    let mut i = 0;
    while i < chars.len() {
        let c = chars[i];
        if let Some(q) = quote {
            if c == CONTINUATION && q == '"' {
                i += 1;
            } else if c == q {
                quote = None;
            }
            i += 1;
            continue;
        }
        match c {
            CONTINUATION => i += 1,
            '\'' | '"' => quote = Some(c),
            '#' if i == 0 || chars[i - 1].is_whitespace() => return None,
            '(' if chars.get(i + 1) == Some(&'(') => {
                let close = (i + 2..chars.len().saturating_sub(1))
                    .find(|&j| chars[j] == ')' && chars[j + 1] == ')');
                i = close.map_or(chars.len(), |j| j + 1);
            }
            '<' if chars.get(i + 1) == Some(&'<') => {
                if chars.get(i + 2) == Some(&'<') {
                    i += 2;
                } else if let Some(delim) = delimiter_at(&chars, i + 2) {
                    return Some(delim);
                } else {
                    i += 1;
                }
            }
            _ => {}
        }
        i += 1;
    }
    None
}

/// The heredoc word that starts at `at` (just after `<<`): an optional `-`, blanks, an optional
/// quote, then a word that begins with a letter or underscore.
fn delimiter_at(chars: &[char], at: usize) -> Option<String> {
    let mut j = at;
    if chars.get(j) == Some(&'-') {
        j += 1;
    }
    while chars.get(j).is_some_and(|c| c.is_whitespace()) {
        j += 1;
    }
    if matches!(chars.get(j), Some('\'' | '"')) {
        j += 1;
    }
    let word: String = chars[j.min(chars.len())..]
        .iter()
        .take_while(|c| c.is_ascii_alphanumeric() || **c == '_')
        .collect();
    word.starts_with(|c: char| c.is_ascii_alphabetic() || c == '_')
        .then_some(word)
}

/// Split one logical line into simple commands.
fn split_line(line: &str) -> Vec<Vec<String>> {
    let chars: Vec<char> = line.chars().collect();
    let mut out: Vec<Vec<String>> = Vec::new();
    let mut words: Vec<String> = Vec::new();
    let mut cur: Option<String> = None;
    let mut i = 0;
    while i < chars.len() {
        let c = chars[i];
        let peek = |n: usize| chars.get(i + n).copied();
        match c {
            '\'' => {
                let end = chars[i + 1..].iter().position(|x| *x == '\'');
                let stop = end.map_or(chars.len(), |e| i + 1 + e);
                cur.get_or_insert_with(String::new)
                    .extend(&chars[i + 1..stop]);
                i = stop;
            }
            '"' => {
                let w = cur.get_or_insert_with(String::new);
                i += 1;
                while i < chars.len() && chars[i] != '"' {
                    if chars[i] == '\\' && i + 1 < chars.len() {
                        i += 1;
                    }
                    w.push(chars[i]);
                    i += 1;
                }
            }
            '\\' => {
                if let Some(n) = peek(1) {
                    let w = cur.get_or_insert_with(String::new);
                    if n.is_alphanumeric() && is_path_prefix(w) {
                        // `.\frob` and `C:\tools\frob.exe`: a Windows path, not an escape.
                        w.push('/');
                    } else {
                        w.push(n);
                        i += 1;
                    }
                }
            }
            '$' if peek(1) == Some('{') => {
                let close = if peek(2) == Some('{') { "}}" } else { "}" };
                let close: Vec<char> = close.chars().collect();
                let end = (i..chars.len())
                    .find(|&j| chars[j..].starts_with(&close))
                    .map_or(chars.len(), |j| j + close.len());
                cur.get_or_insert_with(String::new).extend(&chars[i..end]);
                i = end - 1;
            }
            '#' if cur.is_none() => break,
            c if c.is_whitespace() => flush(&mut cur, &mut words),
            '|' | '&' | ';' | '(' | ')' | '`' => {
                flush(&mut cur, &mut words);
                if !words.is_empty() {
                    out.push(std::mem::take(&mut words));
                }
            }
            c => cur.get_or_insert_with(String::new).push(c),
        }
        i += 1;
    }
    flush(&mut cur, &mut words);
    if !words.is_empty() {
        out.push(words);
    }
    out
}

/// True when `word` so far reads as the start of a path (`.`, `..`, `C:` or one holding a `/`).
fn is_path_prefix(word: &str) -> bool {
    let mut chars = word.chars();
    let drive = matches!(
        (chars.next(), chars.next(), chars.next()),
        (Some(d), Some(':'), None) if d.is_ascii_alphabetic()
    );
    drive || word == "." || word == ".." || word.contains('/')
}

/// Move the word in progress, if any, onto `words`.
fn flush(cur: &mut Option<String>, words: &mut Vec<String>) {
    if let Some(w) = cur.take() {
        words.push(w);
    }
}
