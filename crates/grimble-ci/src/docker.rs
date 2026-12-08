//! A parsed Dockerfile: logical instructions with byte ranges, and the build stages.

// frob:ticket 01M3Z7157776CWEKRPG8886VJ4

/// One logical instruction (continuation lines joined, comments dropped).
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct Instruction {
    /// Upper-cased keyword (`RUN`).
    pub keyword: String,
    /// The argument text after the keyword, on one line.
    pub args: String,
    /// Byte range of the instruction in the file (first line start to last line end).
    pub range: (usize, usize),
    /// The heredocs the instruction opens, in order (`RUN <<EOF`, `COPY <<'X' /a`).
    pub heredocs: Vec<Heredoc>,
}

/// One heredoc of an instruction: its terminator word and the body lines before it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct Heredoc {
    /// The terminator word (`EOF`).
    pub word: String,
    /// The body, each line ended by a line break; the terminator line is not part of it.
    pub body: String,
}

/// One build stage: its `FROM` and the instructions after it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct Stage {
    /// The base image reference (`rust:1.80`, `builder`), with a global `ARG` default substituted.
    pub image: String,
    /// The `AS` name, lower-cased.
    pub name: Option<String>,
    /// Byte range of the `FROM` line.
    pub from_range: (usize, usize),
    /// The instructions of the stage, `FROM` excluded.
    pub body: Vec<Instruction>,
}

// frob:ticket 01M9B4KC4XFMMFPHY7SYAS1D5N
// frob:ticket 01M9B4KDJRMRRA1K79NBSB1TY8
/// Split `text` into logical instructions, honouring `\` (or the `# escape=` char) continuations,
/// `BuildKit` heredocs (`RUN <<EOF` takes the lines up to `EOF` as its body) and the blank and
/// comment lines Docker ignores inside a continuation.
pub(crate) fn instructions(text: &str) -> Vec<Instruction> {
    // Docker drops one leading UTF-8 byte order mark; the byte ranges still count it.
    let without_bom = text.strip_prefix(BOM);
    let mut offset = text.len() - without_bom.map_or(text.len(), str::len);
    let text = without_bom.unwrap_or(text);
    let escape = escape_char(text);
    let mut out = Vec::new();
    let mut current: Option<(String, (usize, usize))> = None;
    let mut lines = text.split_inclusive('\n');
    while let Some(raw) = lines.next() {
        let line = raw.trim_end_matches(['\n', '\r']);
        let range = (offset, offset + line.len());
        offset += raw.len();
        let trimmed = line.trim();
        if trimmed.starts_with('#') || trimmed.is_empty() {
            continue;
        }
        let (mut buf, start) = current
            .take()
            .map_or((String::new(), range.0), |(b, r)| (b, r.0));
        let continued = trimmed.ends_with(escape);
        let piece = if continued {
            trimmed.trim_end_matches(escape).trim_end()
        } else {
            trimmed
        };
        if !buf.is_empty() && !piece.is_empty() {
            buf.push(' ');
        }
        buf.push_str(piece);
        if continued {
            current = Some((buf, (start, range.1)));
            continue;
        }
        let mut end = range.1;
        let mut heredocs = Vec::new();
        for word in heredoc_words(&buf) {
            buf.push('\n');
            let mut body_text = String::new();
            for raw in lines.by_ref() {
                offset += raw.len();
                let body = raw.trim_end_matches(['\n', '\r']);
                end = offset - (raw.len() - body.len());
                if body.trim() == word {
                    break;
                }
                buf.push_str(body);
                buf.push('\n');
                body_text.push_str(body);
                body_text.push('\n');
            }
            heredocs.push(Heredoc {
                word,
                body: body_text,
            });
        }
        push(&mut out, &buf, (start, end), heredocs);
    }
    if let Some((buf, range)) = current {
        push(&mut out, &buf, range, Vec::new());
    }
    out
}

/// The UTF-8 byte order mark Docker strips from the start of a Dockerfile.
const BOM: char = '\u{feff}';

/// The terminator words of the heredocs an instruction line opens (`RUN <<EOF`, `COPY <<-'X' /a`),
/// in order; only `RUN`, `COPY` and `ADD` take one.
fn heredoc_words(line: &str) -> Vec<String> {
    let first = line.split_whitespace().next().unwrap_or("");
    if !["RUN", "COPY", "ADD"]
        .iter()
        .any(|k| first.eq_ignore_ascii_case(k))
    {
        return Vec::new();
    }
    line.split_whitespace().filter_map(heredoc_name).collect()
}

/// The terminator word of one `<<WORD` / `<<-'WORD'` token, or `None` for anything else (a here-string
/// `<<<` or a non-identifier word).
fn heredoc_name(word: &str) -> Option<String> {
    let rest = word.strip_prefix("<<")?;
    if rest.starts_with('<') {
        return None;
    }
    let name = rest.trim_start_matches('-').trim_matches(['\'', '"']);
    (!name.is_empty() && name.chars().all(|c| c.is_alphanumeric() || c == '_'))
        .then(|| name.to_owned())
}

// frob:ticket 01M9B4KDJRMRRA1K79NBSB1TY8
/// Append the instruction spelled by `joined` when it is non-empty.
fn push(out: &mut Vec<Instruction>, joined: &str, range: (usize, usize), heredocs: Vec<Heredoc>) {
    let joined = joined.trim();
    if joined.is_empty() {
        return;
    }
    let (kw, args) = joined
        .split_once(char::is_whitespace)
        .unwrap_or((joined, ""));
    out.push(Instruction {
        keyword: kw.to_ascii_uppercase(),
        args: args.trim().to_owned(),
        range,
        heredocs,
    });
}

/// The escape character set by a leading `# escape=` parser directive (default backslash).
fn escape_char(text: &str) -> char {
    for line in text.lines() {
        let t = line.trim();
        let Some(rest) = t.strip_prefix('#') else {
            break;
        };
        let Some((k, v)) = rest.split_once('=') else {
            break;
        };
        if k.trim().eq_ignore_ascii_case("escape") {
            return v.trim().chars().next().unwrap_or('\\');
        }
    }
    '\\'
}

/// Split the instructions into build stages; instructions before the first `FROM` (ARG) are dropped.
pub(crate) fn stages(text: &str) -> Vec<Stage> {
    let mut out: Vec<Stage> = Vec::new();
    let mut args: Vec<(String, String)> = Vec::new();
    for ins in instructions(text) {
        if ins.keyword == "ARG" && out.is_empty() {
            let (name, value) = ins.args.split_once('=').unwrap_or((ins.args.as_str(), ""));
            args.push((
                name.trim().to_owned(),
                value.trim().trim_matches(['\'', '"']).to_owned(),
            ));
        } else if ins.keyword == "FROM" {
            let mut words = ins.args.split_whitespace().filter(|w| !w.starts_with("--"));
            let image = substitute(words.next().unwrap_or(""), &args);
            let name = match (words.next(), words.next()) {
                (Some(a), Some(n)) if a.eq_ignore_ascii_case("as") => Some(n.to_ascii_lowercase()),
                _ => None,
            };
            out.push(Stage {
                image,
                name,
                from_range: ins.range,
                body: Vec::new(),
            });
        } else if let Some(stage) = out.last_mut() {
            stage.body.push(ins);
        }
    }
    out
}

/// The longest image reference substitution may build; a longer one is left as the last step made it.
const MAX_IMAGE_LEN: usize = 8192;

/// `image` with each `$NAME` or `${NAME}` that a global `ARG` gives a default replaced by it; a
/// name without a default stays, so the reference is still seen as unresolved.
fn substitute(image: &str, args: &[(String, String)]) -> String {
    let mut out = image.to_owned();
    for (name, value) in args.iter().rev().filter(|(_, v)| !v.is_empty()) {
        if out.len() > MAX_IMAGE_LEN {
            // ARG defaults that name each other can double the text per ARG; stop growing.
            break;
        }
        out = out.replace(&format!("${{{name}}}"), value);
        let bare = format!("${name}");
        let mut next = String::new();
        let mut rest = out.as_str();
        while let Some(at) = rest.find(&bare) {
            let after = &rest[at + bare.len()..];
            let name_goes_on = after.starts_with(|c: char| c.is_alphanumeric() || c == '_');
            next.push_str(&rest[..at]);
            next.push_str(if name_goes_on { &bare } else { value });
            rest = after;
        }
        next.push_str(rest);
        out = next;
    }
    out
}

/// True when `image` names an earlier stage of the file or is `scratch`.
pub(crate) fn is_internal(image: &str, earlier: &[Stage]) -> bool {
    image.eq_ignore_ascii_case("scratch")
        || earlier
            .iter()
            .any(|s| s.name.as_deref() == Some(&image.to_ascii_lowercase()))
}

/// Split an image reference into (name, tag, digest); the registry port colon is not a tag.
pub(crate) fn split_ref(image: &str) -> (&str, Option<&str>, Option<&str>) {
    let (rest, digest) = match image.split_once('@') {
        Some((r, d)) => (r, Some(d)),
        None => (image, None),
    };
    let last = rest.rsplit('/').next().unwrap_or(rest);
    match last.rsplit_once(':') {
        Some((_, tag)) => (&rest[..rest.len() - tag.len() - 1], Some(tag), digest),
        None => (rest, None, digest),
    }
}

#[cfg(test)]
mod substitute_tests {
    use super::{MAX_IMAGE_LEN, substitute};

    #[test]
    fn defaults_that_double_each_other_stop_growing_at_the_cap() {
        let mut args = vec![("A0".to_owned(), "x".to_owned())];
        for i in 1..40 {
            args.push((format!("A{i}"), format!("${{A{}}}${{A{}}}", i - 1, i - 1)));
        }
        let out = substitute("${A39}", &args);
        assert!(out.len() < 4 * MAX_IMAGE_LEN, "{}", out.len());
    }

    #[test]
    fn a_plain_default_is_still_substituted() {
        let args = vec![("V".to_owned(), "1.80".to_owned())];
        assert_eq!(substitute("rust:$V", &args), "rust:1.80");
    }
}
