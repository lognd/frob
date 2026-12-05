//! The shell forms that run a script held in a string: `eval`, `bash -c` (and its kin), and those
//! behind the `env`, `sudo`, `xargs` and `su -c` wrappers.
//!
//! [`target`] says which script such a command runs: its literal text when every word that makes
//! it up is static, or a dynamic marker when the text is built at run time. The Bash scanner
//! parses the literal and scans it with the same rules as the file it sits in.

// frob:ticket 01M92B4B15NQSQMHXJG8PPGWCD

use gob_languages::{Language, ParseLimits, ParseResult, parse};
use tree_sitter::Node;

use super::engine::kids;

/// The shells whose `-c` argument is a script.
const SHELLS: &[&str] = &["bash", "sh", "dash", "zsh", "ksh", "ash"];

/// Words that run the command after them, and whose own words are skipped to reach it.
const PREFIXES: &[&str] = &["command", "builtin", "exec", "nohup"];

/// How many prefix words are peeled before giving up (`command command command ...`).
const MAX_PREFIXES: usize = 8;

/// The script a command runs from a string, if it is one of the forms that do.
#[derive(Debug, PartialEq, Eq)]
pub enum Target {
    /// Not an `eval` or `-c` command.
    None,
    /// The script text, fully static; `same_shell` is true for `eval`, which runs it in the
    /// calling shell (functions carry in), false for a `-c` child process.
    Literal {
        /// The script text.
        script: String,
        /// Whether the script runs in the calling shell.
        same_shell: bool,
    },
    /// A script the text of which is built at run time; the string says which form.
    Dynamic(&'static str),
}

// frob:ticket 01M92B4B15NQSQMHXJG8PPGWCD
/// The text of `raw` when it is one quote layer of static text, with the escapes the quote allows.
fn unquote_static(raw: &str) -> Option<String> {
    if let Some(inner) = raw.strip_prefix('\'').and_then(|r| r.strip_suffix('\'')) {
        return Some(inner.to_owned());
    }
    let inner = raw.strip_prefix('"').and_then(|r| r.strip_suffix('"'))?;
    let mut out = String::with_capacity(inner.len());
    let mut it = inner.chars();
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
    Some(out)
}

// frob:ticket 01M92B4B15NQSQMHXJG8PPGWCD
/// The static text of one word node, or `None` when it holds an expansion, a glob or an escape
/// the scanner does not resolve.
fn literal(src: &str, n: Node<'_>) -> Option<String> {
    let text = &src[n.byte_range()];
    match n.kind() {
        "word" => {
            (!text.contains(['$', '`', '\\', '*', '?', '[', '{', '~'])).then(|| text.to_owned())
        }
        "raw_string" => unquote_static(text),
        "string" => kids(n)
            .iter()
            .all(|c| c.kind() == "string_content")
            .then(|| unquote_static(text))
            .flatten(),
        "concatenation" => kids(n).into_iter().map(|c| literal(src, c)).collect(),
        _ => None,
    }
}

// frob:ticket 01M92MMKRYSXCYA9A84SBEV35N
/// Where the shell's `-c` script operand is among its words.
#[derive(Debug, PartialEq, Eq)]
enum Operand {
    /// The index of the script word.
    At(usize),
    /// A script file, `--` or the end comes first: no `-c` script.
    Absent,
    /// A word built at run time stands before a `-c` flag, so the flags cannot be told.
    Unknown,
}

// frob:ticket 01M92MMKRYSXCYA9A84SBEV35N
/// The shell's `-c` script operand among its words: the word after a flag cluster holding `c`.
fn dash_c_operand(src: &str, words: &[Node<'_>]) -> Operand {
    let mut dynamic = false;
    let mut i = 0;
    while let Some(w) = words.get(i) {
        let Some(flag) = literal(src, *w) else {
            dynamic = true;
            i += 1;
            continue;
        };
        if flag == "--" || flag.len() < 2 || !flag.starts_with(['-', '+']) {
            break;
        }
        if flag.starts_with('-') && !flag.starts_with("--") && flag[1..].contains('c') {
            return if dynamic {
                Operand::Unknown
            } else {
                Operand::At(script_after_options(src, words, i + 1))
            };
        }
        // `-o NAME` and `-O NAME` take the next word as their operand
        i += if matches!(flag.as_str(), "-o" | "+o" | "-O" | "+O") {
            2
        } else {
            1
        };
    }
    Operand::Absent
}

// frob:ticket 01M93J09A4D6V91ZPCETA2E00M
/// The index of the `-c` script among `words` from `from` on: past any further options and a
/// `--`, because the shell still reads options after `-c` (`bash -c -- 'cmd'`, `bash -c -x 'cmd'`).
fn script_after_options(src: &str, words: &[Node<'_>], from: usize) -> usize {
    let mut at = from;
    while let Some(w) = words.get(at) {
        let Some(flag) = literal(src, *w) else {
            break;
        };
        if flag == "--" {
            return at + 1;
        }
        if flag.len() < 2 || !flag.starts_with(['-', '+']) {
            break;
        }
        at += if matches!(flag.as_str(), "-o" | "+o" | "-O" | "+O") {
            2
        } else {
            1
        };
    }
    at
}

// frob:ticket 01M92MMKRYSXCYA9A84SBEV35N
/// How many words the option word at `at` takes, itself included: two when its last short letter
/// (or a listed long option without `=`) wants a separate operand.
fn option_width(flag: &str, short_args: &str, long_args: &[&str]) -> usize {
    if let Some(long) = flag.strip_prefix("--") {
        return if long_args.contains(&flag) && !long.contains('=') {
            2
        } else {
            1
        };
    }
    let Some(letters) = flag.strip_prefix('-') else {
        return 1;
    };
    match letters
        .char_indices()
        .find(|(_, c)| short_args.contains(*c))
    {
        Some((at, c)) if at + c.len_utf8() == letters.len() => 2,
        _ => 1,
    }
}

// frob:ticket 01M92MMKRYSXCYA9A84SBEV35N
/// The index of the command a wrapper (`env`, `sudo`, `xargs`) runs among its words, past its
/// options and, for `env` and `sudo`, its `NAME=value` words.
fn wrapped_command_at(
    src: &str,
    words: &[Node<'_>],
    short_args: &str,
    long_args: &[&str],
    assigns: bool,
) -> Option<usize> {
    let mut i = 0;
    while let Some(w) = words.get(i) {
        let raw = &src[w.byte_range()];
        if assigns && is_assignment(raw) {
            i += 1;
            continue;
        }
        let flag = literal(src, *w).unwrap_or_else(|| raw.to_owned());
        if flag == "--" {
            return (i + 1 < words.len()).then_some(i + 1);
        }
        if flag.len() < 2 || !flag.starts_with('-') {
            return Some(i);
        }
        i += option_width(&flag, short_args, long_args);
    }
    None
}

// frob:ticket 01M92MMKRYSXCYA9A84SBEV35N
/// True when `raw` is a `NAME=value` word.
fn is_assignment(raw: &str) -> bool {
    raw.split_once('=').is_some_and(|(name, _)| {
        !name.is_empty()
            && !name.starts_with(|c: char| c.is_ascii_digit())
            && name.chars().all(|c| c.is_ascii_alphanumeric() || c == '_')
    })
}

// frob:ticket 01M92MMKRYSXCYA9A84SBEV35N
/// The index of the command a known wrapper word runs among `rest`, `None` when `base` is not a
/// wrapper or runs nothing.
fn wrapper_command(src: &str, base: &str, rest: &[Node<'_>]) -> Option<usize> {
    match base {
        "env" => wrapped_command_at(
            src,
            rest,
            "uCS",
            &["--unset", "--chdir", "--split-string"],
            true,
        ),
        "sudo" | "doas" => wrapped_command_at(
            src,
            rest,
            "ughCDprtTUR",
            &[
                "--user",
                "--group",
                "--host",
                "--chdir",
                "--chroot",
                "--prompt",
                "--role",
                "--type",
                "--other-user",
                "--close-from",
            ],
            true,
        ),
        "xargs" => wrapped_command_at(
            src,
            rest,
            "IneEdLsaP",
            &[
                "--max-args",
                "--max-procs",
                "--delimiter",
                "--arg-file",
                "--eof",
                "--max-lines",
                "--max-chars",
            ],
            false,
        ),
        _ => None,
    }
}

// frob:ticket 01M92MMKRYSXCYA9A84SBEV35N
/// The script `su ... -c SCRIPT` runs: the word after `-c` or `--command`, wherever the user
/// name and other options stand.
fn su_script(src: &str, words: &[Node<'_>]) -> Target {
    let mut i = 0;
    let mut dynamic = false;
    while let Some(w) = words.get(i) {
        let Some(flag) = literal(src, *w) else {
            dynamic = true;
            i += 1;
            continue;
        };
        let is_c = flag == "--command"
            || (flag.starts_with('-') && !flag.starts_with("--") && flag[1..].contains('c'));
        if is_c {
            return match words.get(i + 1).map(|s| literal(src, *s)) {
                Some(Some(_)) if dynamic => {
                    Target::Dynamic("su -c behind a word built at run time")
                }
                Some(Some(script)) => Target::Literal {
                    script,
                    same_shell: false,
                },
                Some(None) => Target::Dynamic("a su -c script built at run time"),
                None => Target::None,
            };
        }
        i += option_width(&flag, "sgGw", &["--shell", "--group", "--supp-group"]);
    }
    Target::None
}

// frob:ticket 01M936GB3GGY4FHPHYF48GG84N
/// What peeling the wrappers off a command leaves.
enum Peeled<'t> {
    /// The command runs nothing from a string, or only queries (`command -v`).
    Nothing,
    /// The command a wrapper runs is built at run time.
    Dynamic(&'static str),
    /// `env -S` split this string (with the words after it appended) into a command.
    Split(String),
    /// The word that really runs and the words after it.
    Run(String, Vec<Node<'t>>),
}

// frob:ticket 01M936GB3GGY4FHPHYF48GG84N
/// The index of the command a prefix word (`command`, `exec`, ...) runs among its words, `None`
/// when it runs nothing or only queries (`command -v NAME`).
fn prefix_command_at(src: &str, rest: &[Node<'_>]) -> Option<usize> {
    let at = rest
        .iter()
        .position(|w| literal(src, *w).is_none_or(|t| !t.starts_with('-')))?;
    let queries = rest[..at]
        .iter()
        .filter_map(|w| literal(src, *w))
        .any(|f| !f.starts_with("--") && f.contains(['v', 'V']));
    (!queries).then_some(at)
}

// frob:ticket 01M936GAPZJ3JQATPE7JT31R4T
/// A string `env -S` splits into words, or one built at run time.
enum EnvSplit {
    /// The static text and the index of the first word after the operand.
    Text(String, usize),
    /// The operand is built at run time.
    Dynamic,
}

// frob:ticket 01M936GAPZJ3JQATPE7JT31R4T
/// The `-S` / `--split-string` operand of an `env` command, wherever its options stand.
fn env_split(src: &str, words: &[Node<'_>]) -> Option<EnvSplit> {
    let mut i = 0;
    while let Some(w) = words.get(i) {
        let raw = &src[w.byte_range()];
        if is_assignment(raw) {
            i += 1;
            continue;
        }
        let flag = literal(src, *w)?;
        if flag == "--" || flag.len() < 2 || !flag.starts_with('-') {
            return None;
        }
        let attached = match flag.strip_prefix("--") {
            Some("split-string") => Some(String::new()),
            Some(long) => long.strip_prefix("split-string=").map(str::to_owned),
            None => short_split_operand(&flag),
        };
        let Some(inline) = attached else {
            i += option_width(&flag, "uCS", &["--unset", "--chdir"]);
            continue;
        };
        if !inline.is_empty() || flag.contains('=') {
            return Some(EnvSplit::Text(inline, i + 1));
        }
        return Some(match words.get(i + 1).map(|o| literal(src, *o)) {
            Some(Some(text)) => EnvSplit::Text(text, i + 2),
            _ => EnvSplit::Dynamic,
        });
    }
    None
}

// frob:ticket 01M936GAPZJ3JQATPE7JT31R4T
/// For a short option cluster whose argument letter is `S`: the text glued after it (empty when
/// the operand is the next word). `None` when the cluster does not end in `-S`.
fn short_split_operand(flag: &str) -> Option<String> {
    let letters = flag.strip_prefix('-')?;
    let (at, _) = letters.char_indices().find(|(_, c)| "uCS".contains(*c))?;
    letters[at..].strip_prefix('S').map(str::to_owned)
}

// frob:ticket 01M936GAPZJ3JQATPE7JT31R4T
/// The script text an `env -S` operand and the words after it make, `None` when the operand has
/// a quote, expansion or operator `env` and the shell would read differently.
fn split_script(src: &str, text: &str, after: &[Node<'_>]) -> Option<String> {
    if text.contains([
        '\'', '"', '\\', '$', '`', '#', ';', '|', '&', '<', '>', '(', ')', '\n',
    ]) {
        return None;
    }
    let mut script = text.to_owned();
    for w in after {
        script.push(' ');
        script.push_str(&src[w.byte_range()]);
    }
    Some(script)
}

// frob:ticket 01M936GB3GGY4FHPHYF48GG84N
// frob:ticket 01M936GAPZJ3JQATPE7JT31R4T
/// Peel the prefix and wrapper words (`command`, `exec`, `env`, `sudo`, `xargs`, ...) off a
/// command: the word that really runs and the words after it.
fn peel<'t>(src: &str, name: &str, words: &[Node<'t>]) -> Peeled<'t> {
    let mut head = name.to_owned();
    let mut rest = words.to_vec();
    for _ in 0..MAX_PREFIXES {
        let base = head.rsplit('/').next().unwrap_or(&head).to_owned();
        if base == "env"
            && let Some(split) = env_split(src, &rest)
        {
            return match split {
                EnvSplit::Text(text, from) => split_script(src, &text, &rest[from..]).map_or(
                    Peeled::Dynamic("an env -S string the scan cannot split"),
                    Peeled::Split,
                ),
                EnvSplit::Dynamic => Peeled::Dynamic("an env -S string built at run time"),
            };
        }
        let at = if PREFIXES.contains(&head.as_str()) {
            match prefix_command_at(src, &rest) {
                Some(at) => at,
                None => return Peeled::Nothing,
            }
        } else if let Some(at) = wrapper_command(src, &base, &rest) {
            at
        } else {
            break;
        };
        let Some(next) = literal(src, rest[at]) else {
            return Peeled::Dynamic("a command word built at run time behind a wrapper");
        };
        head = next;
        rest.drain(..=at);
    }
    Peeled::Run(head, rest)
}

// frob:ticket 01M936GAPZJ3JQATPE7JT31R4T
/// Which script the command `env -S` builds from `script` runs: the script is parsed as one
/// command and judged like any other.
fn split_target(script: &str) -> Target {
    let ParseResult::Parsed(tree) = parse(Language::Shell, script, &ParseLimits::default()) else {
        return Target::Dynamic("an env -S string that does not parse");
    };
    let root = tree.root();
    if root.has_error() {
        return Target::Dynamic("an env -S string that does not parse");
    }
    let Some(cmd) = kids(root).into_iter().find(|c| c.kind() == "command") else {
        return Target::None;
    };
    let Some(name) = cmd.child_by_field_name("name") else {
        return Target::None;
    };
    if kids(name).iter().any(|c| c.kind() != "word") || name.kind() != "command_name" {
        return Target::Dynamic("an env -S command built at run time");
    }
    let args: Vec<Node<'_>> = kids(cmd)
        .into_iter()
        .filter(|c| {
            c.id() != name.id() && !matches!(c.kind(), "file_redirect" | "variable_assignment")
        })
        .collect();
    target(script, &script[name.byte_range()], &args)
}

// frob:ticket 01M93J08X6PHHGBJABJCHTT22M
/// The command a wrapper (`env`, `sudo`, `exec`, `nohup`, `xargs`, ...) really runs and its words,
/// `None` when `name` is no wrapper or the command it runs is not static.
#[must_use]
pub fn wrapped_run<'t>(
    src: &str,
    name: &str,
    words: &[Node<'t>],
) -> Option<(String, Vec<Node<'t>>)> {
    match peel(src, name, words) {
        Peeled::Run(head, rest) if head != name => Some((head, rest)),
        _ => None,
    }
}

// frob:ticket 01M93J09R6KD0SCSWP2GMJX4XV
/// True when the shell options `words` name no script file, so the shell reads its script from
/// standard input; a word built at run time is taken as a script file.
fn takes_stdin_script(src: &str, words: &[Node<'_>]) -> bool {
    let mut from_stdin = false;
    let mut i = 0;
    while let Some(w) = words.get(i) {
        let Some(flag) = literal(src, *w) else {
            return from_stdin;
        };
        if flag == "--" {
            return from_stdin || i + 1 >= words.len();
        }
        if flag.len() < 2 || !flag.starts_with(['-', '+']) {
            return from_stdin;
        }
        from_stdin |= flag.starts_with('-') && !flag.starts_with("--") && flag[1..].contains('s');
        // `-o NAME` and `-O NAME` take the next word as their operand
        i += if matches!(flag.as_str(), "-o" | "+o" | "-O" | "+O") {
            2
        } else {
            1
        };
    }
    true
}

// frob:ticket 01M93J09R6KD0SCSWP2GMJX4XV
/// True when the command `name words..` is a shell that reads its script from standard input.
#[must_use]
pub fn reads_stdin_script(src: &str, name: &str, words: &[Node<'_>]) -> bool {
    let Peeled::Run(head, rest) = peel(src, name, words) else {
        return false;
    };
    let base = head.rsplit('/').next().unwrap_or(&head);
    SHELLS.contains(&base) && takes_stdin_script(src, &rest)
}

// frob:ticket 01M92MMKRYSXCYA9A84SBEV35N
/// Which script the command `name words..` runs from a string. `words` are its argument nodes.
#[must_use]
pub fn target(src: &str, name: &str, words: &[Node<'_>]) -> Target {
    match peel(src, name, words) {
        Peeled::Nothing => Target::None,
        Peeled::Dynamic(what) => Target::Dynamic(what),
        Peeled::Split(script) => split_target(&script),
        Peeled::Run(head, rest) => run_target(src, &head, &rest),
    }
}

// frob:ticket 01M92MMKRYSXCYA9A84SBEV35N
/// The script an `eval` runs, joined from its literal words.
fn eval_target(src: &str, rest: &[Node<'_>]) -> Target {
    if rest.is_empty() {
        return Target::None;
    }
    let parts: Option<Vec<String>> = rest.iter().map(|w| literal(src, *w)).collect();
    match parts {
        Some(p) => Target::Literal {
            script: p.join(" "),
            same_shell: true,
        },
        None => Target::Dynamic("eval of a script built at run time"),
    }
}

// frob:ticket 01M93J00P4HSAHQPZE07WZ5B32
/// True when the command word is built at run time (`"$sh"`, `${SHELL:-sh}`).
fn built_at_run_time(word: &str) -> bool {
    word.contains(['$', '`'])
}

// frob:ticket 01M92MMKRYSXCYA9A84SBEV35N
// frob:ticket 01M93J00P4HSAHQPZE07WZ5B32
/// The script a shell `-c` runs, when the command is a shell at all; a command word built at run
/// time with a `-c` flag may be one, so it is unresolved.
fn shell_c_target(src: &str, base: &str, rest: &[Node<'_>]) -> Target {
    if SHELLS.contains(&base) {
        known_shell_target(src, rest)
    } else {
        unknown_word_target(base, src, rest)
    }
}

// frob:ticket 01M93J00P4HSAHQPZE07WZ5B32
/// The script a known shell's `-c` flag runs.
fn known_shell_target(src: &str, rest: &[Node<'_>]) -> Target {
    let at = match dash_c_operand(src, rest) {
        Operand::At(at) => at,
        Operand::Absent => return Target::None,
        Operand::Unknown => return Target::Dynamic("a shell -c behind a word built at run time"),
    };
    match rest.get(at).map(|w| literal(src, *w)) {
        Some(Some(script)) => Target::Literal {
            script,
            same_shell: false,
        },
        Some(None) => Target::Dynamic("a shell -c script built at run time"),
        None => Target::None,
    }
}

// frob:ticket 01M93J00P4HSAHQPZE07WZ5B32
/// A command word that is not a known shell: unresolved only when it is built at run time and carries a `-c` flag.
fn unknown_word_target(base: &str, src: &str, rest: &[Node<'_>]) -> Target {
    if !built_at_run_time(base) {
        return Target::None;
    }
    match dash_c_operand(src, rest) {
        Operand::At(_) => Target::Dynamic("a command word built at run time with a -c flag"),
        Operand::Unknown => Target::Dynamic("a shell -c behind a word built at run time"),
        Operand::Absent => Target::None,
    }
}

// frob:ticket 01M92MMKRYSXCYA9A84SBEV35N
// frob:ticket 01M93J00P4HSAHQPZE07WZ5B32
/// Which script the real command `head rest..` runs from a string.
fn run_target(src: &str, head: &str, rest: &[Node<'_>]) -> Target {
    let base = if built_at_run_time(head) {
        head
    } else {
        head.rsplit('/').next().unwrap_or(head)
    };
    match base {
        "eval" => eval_target(src, rest),
        "su" => su_script(src, rest),
        _ => shell_c_target(src, base, rest),
    }
}
