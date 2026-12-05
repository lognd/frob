//! The shell forms that run a script held in a string: `eval`, `bash -c` (and its kin), and those
//! behind the `env`, `sudo`, `xargs` and `su -c` wrappers.
//!
//! [`target`] says which script such a command runs: its literal text when every word that makes
//! it up is static, or a dynamic marker when the text is built at run time. The Bash scanner
//! parses the literal and scans it with the same rules as the file it sits in.

// frob:ticket 01M92B4B15NQSQMHXJG8PPGWCD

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
                Operand::At(i + 1)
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

// frob:ticket 01M92MMKRYSXCYA9A84SBEV35N
/// Peel the prefix and wrapper words (`command`, `exec`, `env`, `sudo`, `xargs`, ...) off a
/// command: the word that really runs and the words after it, or `None` when it is not a static
/// word.
fn peel<'t>(src: &str, name: &str, words: &[Node<'t>]) -> Option<(String, Vec<Node<'t>>)> {
    let mut head = name.to_owned();
    let mut rest = words.to_vec();
    for _ in 0..MAX_PREFIXES {
        let base = head.rsplit('/').next().unwrap_or(&head).to_owned();
        let at = if PREFIXES.contains(&head.as_str()) {
            rest.iter()
                .position(|w| literal(src, *w).is_none_or(|t| !t.starts_with('-')))?
        } else if let Some(at) = wrapper_command(src, &base, &rest) {
            at
        } else {
            break;
        };
        head = literal(src, rest[at])?;
        rest.drain(..=at);
    }
    Some((head, rest))
}

// frob:ticket 01M92MMKRYSXCYA9A84SBEV35N
/// Which script the command `name words..` runs from a string. `words` are its argument nodes.
#[must_use]
pub fn target(src: &str, name: &str, words: &[Node<'_>]) -> Target {
    let Some((head, rest)) = peel(src, name, words) else {
        return Target::None;
    };
    let base = head.rsplit('/').next().unwrap_or(&head);
    if base == "eval" {
        if rest.is_empty() {
            return Target::None;
        }
        let parts: Option<Vec<String>> = rest.iter().map(|w| literal(src, *w)).collect();
        return match parts {
            Some(p) => Target::Literal {
                script: p.join(" "),
                same_shell: true,
            },
            None => Target::Dynamic("eval of a script built at run time"),
        };
    }
    if base == "su" {
        return su_script(src, &rest);
    }
    if !SHELLS.contains(&base) {
        return Target::None;
    }
    let at = match dash_c_operand(src, &rest) {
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
