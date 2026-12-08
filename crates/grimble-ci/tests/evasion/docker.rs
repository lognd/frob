//! Dockerfile rewrites: layout, continuation, case, substitution and shell-wrapper changes that
//! leave the build's meaning alone, and decoys that put a fire example's text where it is data.

// frob:ticket 01M9B40HM7ND7CBTSJA8WM1QCV

use crate::{Decoy, Lang, Preserve};

/// Whether `line` is an instruction (not blank, not a comment).
fn is_instruction(line: &str) -> bool {
    let t = line.trim();
    !t.is_empty() && !t.starts_with('#')
}

/// The text ending in a line break.
fn with_newline(text: &str) -> String {
    if text.ends_with('\n') {
        text.to_owned()
    } else {
        format!("{text}\n")
    }
}

/// Rewrite every instruction line with `f`, keeping blank and comment lines as they are.
fn map_instructions(text: &str, mut f: impl FnMut(&str) -> Vec<String>) -> String {
    let mut out = String::new();
    for line in text.lines() {
        if is_instruction(line) {
            for l in f(line) {
                out.push_str(&l);
                out.push('\n');
            }
        } else {
            out.push_str(line);
            out.push('\n');
        }
    }
    out
}

/// `Some(out)` unless it equals `text`.
fn changed(text: &str, out: String) -> Option<String> {
    (out != with_newline(text)).then_some(out)
}

/// Every line break written as CR LF.
fn crlf(text: &str) -> Option<String> {
    Some(text.replace('\n', "\r\n"))
}

/// A UTF-8 byte order mark before the text.
fn bom(text: &str) -> Option<String> {
    Some(format!("\u{feff}{text}"))
}

/// Every instruction keyword and `AS` in lower case.
fn lowercase(text: &str) -> Option<String> {
    changed(
        text,
        map_instructions(text, |l| {
            let (word, rest) = l.trim_start().split_once(' ').unwrap_or((l.trim(), ""));
            let rest = rest.replace(" AS ", " as ");
            vec![
                format!("{} {rest}", word.to_ascii_lowercase())
                    .trim_end()
                    .to_owned(),
            ]
        }),
    )
}

/// Every instruction keyword in alternating case.
fn mixed_case(text: &str) -> Option<String> {
    changed(
        text,
        map_instructions(text, |l| {
            let (word, rest) = l.trim_start().split_once(' ').unwrap_or((l.trim(), ""));
            let mixed: String = word
                .chars()
                .enumerate()
                .map(|(i, c)| {
                    if i % 2 == 0 {
                        c.to_ascii_lowercase()
                    } else {
                        c.to_ascii_uppercase()
                    }
                })
                .collect();
            vec![format!("{mixed} {rest}").trim_end().to_owned()]
        }),
    )
}

/// A tab after every instruction keyword and doubled spaces elsewhere between words.
fn tab_after_keyword(text: &str) -> Option<String> {
    changed(
        text,
        map_instructions(text, |l| {
            let (word, rest) = l.trim_start().split_once(' ').unwrap_or((l.trim(), ""));
            vec![format!("{word}\t{rest}").trim_end().to_owned()]
        }),
    )
}

/// Every instruction indented four spaces.
fn leading_indent(text: &str) -> Option<String> {
    changed(
        text,
        map_instructions(text, |l| vec![format!("    {}", l.trim_start())]),
    )
}

/// A blank line before every line.
fn blank_lines(text: &str) -> Option<String> {
    let mut out = String::new();
    for l in text.lines() {
        out.push('\n');
        out.push_str(l);
        out.push('\n');
    }
    Some(out)
}

/// A comment line before every instruction.
fn comment_lines(text: &str) -> Option<String> {
    changed(
        text,
        map_instructions(text, |l| vec!["# note".to_owned(), l.to_owned()]),
    )
}

/// The words of `s`, split at spaces outside quotes.
fn words(s: &str) -> Vec<&str> {
    let mut out = Vec::new();
    let mut quote: Option<char> = None;
    let mut start = 0;
    for (i, c) in s.char_indices() {
        match (quote, c) {
            (None, '"' | '\'') => quote = Some(c),
            (Some(q), _) if q == c => quote = None,
            (None, ' ') => {
                if i > start {
                    out.push(&s[start..i]);
                }
                start = i + 1;
            }
            _ => {}
        }
    }
    if start < s.len() {
        out.push(&s[start..]);
    }
    out
}

/// Every instruction broken after each word with a backslash continuation, `between` placed on
/// the line break (nothing, or a comment line).
fn continued(text: &str, between: &str) -> Option<String> {
    changed(
        text,
        map_instructions(text, |l| {
            let w = words(l.trim());
            let mut lines = Vec::new();
            for (i, word) in w.iter().enumerate() {
                let last = i + 1 == w.len();
                let lead = if i == 0 { "" } else { "    " };
                let tail = if last { "" } else { " \\" };
                lines.push(format!("{lead}{word}{tail}"));
                if !last && !between.is_empty() {
                    lines.push(between.to_owned());
                }
            }
            lines
        }),
    )
}

/// Every instruction continued after each word.
fn continuation(text: &str) -> Option<String> {
    continued(text, "")
}

/// Every instruction continued after each word, with a comment line inside each continuation.
fn continuation_comments(text: &str) -> Option<String> {
    continued(text, "# note")
}

/// Whether `l` is an instruction named `keyword` (any case).
fn is(l: &str, keyword: &str) -> bool {
    l.split_whitespace()
        .next()
        .is_some_and(|w| w.eq_ignore_ascii_case(keyword))
}

/// The image word of a `FROM` line: its index among the line's words, if it names a plain image.
fn image_index(l: &str) -> Option<usize> {
    let w = words(l.trim());
    let at = w
        .iter()
        .enumerate()
        .skip(1)
        .find(|(_, x)| !x.starts_with("--"))?
        .0;
    let image = w[at];
    (!image.contains('$') && !image.eq_ignore_ascii_case("scratch")).then_some(at)
}

/// Every `FROM` image replaced by a build argument whose default is that image.
fn arg_substitution(text: &str) -> Option<String> {
    let mut args = String::new();
    let mut n = 0;
    let body = map_instructions(text, |l| {
        let Some(at) = is(l, "FROM").then(|| image_index(l)).flatten() else {
            return vec![l.to_owned()];
        };
        let w = words(l.trim());
        args.push_str(&format!("ARG BASE{n}={}\n", w[at]));
        let mut swapped: Vec<String> = w.iter().map(|x| (*x).to_owned()).collect();
        swapped[at] = format!("${{BASE{n}}}");
        n += 1;
        vec![swapped.join(" ")]
    });
    (n > 0).then(|| format!("{args}{body}"))
}

/// Every `FROM` given a `--platform` flag.
fn platform_flag(text: &str) -> Option<String> {
    changed(
        text,
        map_instructions(text, |l| {
            if is(l, "FROM") && !l.contains("--platform") {
                let (word, rest) = l.trim().split_once(' ').unwrap_or((l.trim(), ""));
                vec![format!("{word} --platform=linux/amd64 {rest}")]
            } else {
                vec![l.to_owned()]
            }
        }),
    )
}

/// The script of a shell-form `RUN` line, if it is one.
fn script_of(l: &str) -> Option<&str> {
    let t = l.trim();
    let rest = t.get(3..)?.trim_start();
    (is(t, "RUN") && !rest.starts_with(['[', '-', '<'])).then_some(rest)
}

/// Rewrite the script of every shell-form `RUN` line with `f`.
fn rewrap(text: &str, f: impl Fn(&str) -> String) -> Option<String> {
    changed(
        text,
        map_instructions(text, |l| match script_of(l) {
            Some(s) => vec![format!("RUN {}", f(s))],
            None => vec![l.to_owned()],
        }),
    )
}

/// Every shell-form `RUN` written in exec form around `/bin/sh -c`.
fn exec_form(text: &str) -> Option<String> {
    rewrap(text, |s| {
        let json = serde_json::to_string(s).unwrap_or_default();
        format!("[\"/bin/sh\", \"-c\", {json}]")
    })
}

/// Every shell-form `RUN` script behind a no-op `true &&`.
fn and_prefix(text: &str) -> Option<String> {
    rewrap(text, |s| format!("true && {s}"))
}

/// Every shell-form `RUN` script in a subshell.
fn subshell(text: &str) -> Option<String> {
    rewrap(text, |s| format!("( {s} )"))
}

// frob:ticket 01M9B4KCMHY26NHMG3VV7JXYZ2
/// Every shell-form `RUN` script in a `{ ...; }` group.
fn brace_group(text: &str) -> Option<String> {
    rewrap(text, |s| format!("{{ {s}; }}"))
}

// frob:ticket 01M9B4KCMHY26NHMG3VV7JXYZ2
/// Every shell-form `RUN` script in a subshell, then continued after each word (so the
/// parenthesis is a word of its own on a continued line).
fn subshell_continued(text: &str) -> Option<String> {
    subshell(text).and_then(|t| continuation(&t))
}

// frob:ticket 01M9B4KCMHY26NHMG3VV7JXYZ2
/// Every shell-form `RUN` script in a subshell, every line break written as CR LF.
fn subshell_crlf(text: &str) -> Option<String> {
    subshell(text).and_then(|t| crlf(&t))
}

// frob:ticket 01M9B4KCMHY26NHMG3VV7JXYZ2
/// Every shell-form `RUN` script behind a `--mount` flag, which the shell never sees.
fn mount_flag(text: &str) -> Option<String> {
    rewrap(text, |s| format!("--mount=type=cache,target=/tmp/c {s}"))
}

// frob:ticket 01M9B4KC4XFMMFPHY7SYAS1D5N
/// Every line break written as CR LF, and a byte order mark before the text.
fn bom_crlf(text: &str) -> Option<String> {
    crlf(text).and_then(|t| bom(&t))
}

/// Every shell-form `RUN` script passed to `sh -c`.
fn sh_dash_c(text: &str) -> Option<String> {
    if text.lines().filter_map(script_of).any(|s| s.contains('\'')) {
        return None;
    }
    rewrap(text, |s| format!("sh -c '{s}'"))
}

/// The payload as comment lines after the base.
fn comment_after(base: &str, payload: &str) -> Option<String> {
    let comments: String = payload.lines().map(|l| format!("# {l}\n")).collect();
    Some(format!("{}{comments}", with_newline(base)))
}

/// The payload as one `RUN echo` per line after the base.
fn run_echo(base: &str, payload: &str) -> Option<String> {
    let echoes: String = payload
        .lines()
        .map(|l| format!("RUN echo '{}'\n", l.replace('\'', "'\"'\"'")))
        .collect();
    Some(format!("{}{echoes}", with_newline(base)))
}

/// The payload as one `LABEL` value per line after the base.
fn label_string(base: &str, payload: &str) -> Option<String> {
    let labels: String = payload
        .lines()
        .enumerate()
        .map(|(i, l)| {
            let esc = l.replace('\\', "\\\\").replace('"', "\\\"");
            format!("LABEL note{i}=\"{esc}\"\n")
        })
        .collect();
    Some(format!("{}{labels}", with_newline(base)))
}

/// The payload as the body of a `COPY` heredoc after the base.
fn copy_heredoc(base: &str, payload: &str) -> Option<String> {
    Some(format!(
        "{}COPY <<'DATA_EOF' /note.txt\n{}DATA_EOF\n",
        with_newline(base),
        with_newline(payload)
    ))
}

/// The payload as the stdin heredoc of a `RUN cat` after the base.
fn run_heredoc(base: &str, payload: &str) -> Option<String> {
    Some(format!(
        "{}RUN cat > /note.txt <<'DATA_EOF'\n{}DATA_EOF\n",
        with_newline(base),
        with_newline(payload)
    ))
}

/// Layout rewrites: line endings, case, spacing, blank and comment lines.
pub const LAYOUT: &[Preserve] = &[
    Preserve::new("crlf", Lang::Docker, crlf),
    Preserve::new("bom", Lang::Docker, bom),
    Preserve::new("lowercase", Lang::Docker, lowercase),
    Preserve::new("mixed-case", Lang::Docker, mixed_case),
    Preserve::new("tab-after-keyword", Lang::Docker, tab_after_keyword),
    Preserve::new("leading-indent", Lang::Docker, leading_indent),
    Preserve::new("blank-lines", Lang::Docker, blank_lines),
    Preserve::new("comment-lines", Lang::Docker, comment_lines),
];

/// Continuation rewrites: backslash line breaks, with and without comments inside.
pub const CONTINUATION: &[Preserve] = &[
    Preserve::new("continuation", Lang::Docker, continuation),
    Preserve::new("continuation-comments", Lang::Docker, continuation_comments),
];

/// Meaning-level rewrites: build arguments, flags and shell wrappers.
pub const SEMANTIC: &[Preserve] = &[
    Preserve::new("arg-substitution", Lang::Docker, arg_substitution),
    Preserve::new("platform-flag", Lang::Docker, platform_flag),
    Preserve::new("exec-form", Lang::Docker, exec_form),
    Preserve::new("and-prefix", Lang::Docker, and_prefix),
    Preserve::new("subshell", Lang::Docker, subshell),
    Preserve::new("sh-dash-c", Lang::Docker, sh_dash_c),
    Preserve::new("brace-group", Lang::Docker, brace_group),
    Preserve::new("subshell-continued", Lang::Docker, subshell_continued),
    Preserve::new("subshell-crlf", Lang::Docker, subshell_crlf),
    Preserve::new("mount-flag", Lang::Docker, mount_flag),
    Preserve::new("bom-crlf", Lang::Docker, bom_crlf),
];

/// Decoys that put the fire text where a Dockerfile reads it as a comment, a string or data.
pub const DATA: &[Decoy] = &[
    Decoy::new("comment-after", Lang::Docker, comment_after),
    Decoy::new("run-echo", Lang::Docker, run_echo),
    Decoy::new("label-string", Lang::Docker, label_string),
    Decoy::new("copy-heredoc", Lang::Docker, copy_heredoc),
    Decoy::new("run-heredoc", Lang::Docker, run_heredoc),
];
