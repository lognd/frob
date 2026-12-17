//! The cmd.exe batch reader (ticket 01MA1338J7JJFF79BJ63K9ATQF): a `.bat` / `.cmd` script read
//! into labels and the commands the capability scanner ([`crate::batch_uses`]) maps.
//!
//! What it reads, as cmd.exe does after percent expansion:
//!
//! - a line whose first word starts with `:` is a label (`:name`) or a comment (`::`); `rem`
//!   comments out the rest of its line, `&` included;
//! - `&`, `&&`, `||` and `|` chain commands; `( ... )` is a block, which may span lines;
//! - `^` escapes the next character outside quotes, and `^` at the end of a line joins the next
//!   line; a `"` quote runs to the next quote or the end of the line and hides every operator;
//! - `>`, `>>`, `<`, `2>`, `2>>`, `2>&1` and `>&2` are redirections, never words;
//! - a leading `@` (`@echo off`) is dropped;
//! - `if [/i] [not] exist|defined|errorlevel X cmd`, `if [/i] [not] a==b cmd`, `if a EQU b cmd`
//!   and `if ... ( ... ) else ( ... )` keep their condition apart from the command they run;
//! - `for [/d|/r [dir]|/l|/f ["opts"]] %%v in (set) do cmd` keeps its options, set and body apart.
//!
//! Expansions (`%name%`, `!name!`, `%1`, `%*`, `%~dp0`, `%%i`) are left in the word's text;
//! [`Word::expansions`] names them and [`Word::literal`] is `None` for a word holding one. A
//! statement the reader cannot follow (an unclosed block, an `if` with no command, a `for` with
//! no `in (...)` or `do`) is a [`Cmd::Broken`] naming why.

// frob:ticket 01MA1338J7JJFF79BJ63K9ATQF

/// One word of a command, as written.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct Word {
    /// The text as written: quotes, carets and expansions kept.
    pub raw: String,
    /// Byte offset of the word in the script.
    pub start: usize,
}

/// One expansion inside a word.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) enum Expansion {
    /// `%name%` (with any `:~n,m` or `:a=b` edit): an environment variable.
    Var(String),
    /// `!name!`: an environment variable read under delayed expansion.
    Delayed(String),
    /// `%0`..`%9`, `%*`, `%~1`, `%~dp0`: a script argument or the script's own path.
    Arg(String),
    /// `%%i`, `%%~nxi`: a `for` loop variable.
    ForVar(String),
}

impl Word {
    /// The value cmd.exe passes when the word holds no expansion: quotes and `^` escapes
    /// removed. `None` for a word with an expansion in it.
    pub(crate) fn literal(&self) -> Option<String> {
        if !self.expansions().is_empty() {
            return None;
        }
        Some(unquote(&self.raw))
    }

    /// Every expansion the word holds, in order.
    pub(crate) fn expansions(&self) -> Vec<Expansion> {
        expansions_of(&self.raw)
    }
}

// frob:ticket 01MA1338J7JJFF79BJ63K9ATQF
/// `raw` with its quotes and the `^` escapes outside quotes removed.
pub(crate) fn unquote(raw: &str) -> String {
    let mut out = String::with_capacity(raw.len());
    let (mut quoted, mut it) = (false, raw.chars());
    while let Some(c) = it.next() {
        match c {
            '"' => quoted = !quoted,
            '^' if !quoted => out.extend(it.next()),
            _ => out.push(c),
        }
    }
    out
}

// frob:ticket 01MA1338J7JJFF79BJ63K9ATQF
/// The expansions in `raw`, in order.
fn expansions_of(raw: &str) -> Vec<Expansion> {
    let b = raw.as_bytes();
    let (mut out, mut i) = (Vec::new(), 0);
    while i < b.len() {
        let next = match b[i] {
            b'%' => percent_at(raw, i),
            b'!' => bang_at(raw, i),
            _ => None,
        };
        match next {
            Some((e, len)) => {
                out.push(e);
                i += len;
            }
            None => i += 1,
        }
    }
    out
}

// frob:ticket 01MA1338J7JJFF79BJ63K9ATQF
/// The expansion a `%` at byte `i` of `raw` starts, and its length; `None` for a literal `%`.
fn percent_at(raw: &str, i: usize) -> Option<(Expansion, usize)> {
    let rest = &raw[i + 1..];
    if let Some(after) = rest.strip_prefix('%') {
        return for_var(after).map(|(v, n)| (Expansion::ForVar(v), n + 2));
    }
    if let Some(n) = arg_ref(rest) {
        return Some((Expansion::Arg(raw[i..=i + n].to_owned()), n + 1));
    }
    let end = rest.find(['%', '\n'])?;
    if rest.as_bytes()[end] != b'%' || end == 0 {
        return None;
    }
    let name = rest[..end].split(':').next().unwrap_or("").to_owned();
    Some((Expansion::Var(name), end + 2))
}

// frob:ticket 01MA1338J7JJFF79BJ63K9ATQF
/// The length of a script-argument reference after its `%` (`1`, `*`, `~dp0`, `~$PATH:1`).
fn arg_ref(rest: &str) -> Option<usize> {
    let b = rest.as_bytes();
    match b.first()? {
        b'0'..=b'9' | b'*' => Some(1),
        b'~' => {
            let digit = b.iter().skip(1).position(u8::is_ascii_digit)?;
            let mods = &rest[1..=digit];
            mods.chars()
                .all(|c| c.is_ascii_alphabetic() || c == '$' || c == ':')
                .then_some(digit + 2)
        }
        _ => None,
    }
}

// frob:ticket 01MA1338J7JJFF79BJ63K9ATQF
/// A `for` variable after `%%` (`i`, `~nxi`, `~$PATH:i`), and its length.
fn for_var(after: &str) -> Option<(String, usize)> {
    let b = after.as_bytes();
    if b.first() == Some(&b'~') {
        let end = b
            .iter()
            .skip(1)
            .position(|c| !(c.is_ascii_alphabetic() || *c == b'$'))
            .map_or(b.len(), |p| p + 1);
        let len = if b.get(end) == Some(&b':') {
            (end + 2).min(b.len())
        } else {
            end
        };
        return (len > 1).then(|| (after[..len].to_owned(), len));
    }
    let c = *b.first()?;
    (c.is_ascii_alphanumeric() || c.is_ascii_punctuation()).then(|| (after[..1].to_owned(), 1))
}

// frob:ticket 01MA1338J7JJFF79BJ63K9ATQF
/// The delayed expansion a `!` at byte `i` of `raw` starts, and its length.
fn bang_at(raw: &str, i: usize) -> Option<(Expansion, usize)> {
    let rest = &raw[i + 1..];
    let end = rest.find('!')?;
    let name = &rest[..end];
    if name.is_empty() || name.contains([' ', '"']) {
        return None;
    }
    let name = name.split(':').next().unwrap_or("").to_owned();
    Some((Expansion::Delayed(name), end + 2))
}

/// A redirection of a command.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct Redirect {
    /// `>`, `>>`, `<`, `2>`, `2>>`, `>&`, `2>&`.
    pub op: String,
    /// The file (or handle, after `&`) redirected to or from.
    pub target: Option<Word>,
    /// Byte offset of the operator.
    pub start: usize,
}

impl Redirect {
    /// True when the redirection reads a file (`<`).
    pub(crate) fn reads(&self) -> bool {
        self.op.ends_with('<')
    }

    /// True when the redirection duplicates a handle (`2>&1`) instead of naming a file.
    pub(crate) fn duplicates(&self) -> bool {
        self.op.ends_with('&')
    }
}

/// A command with its words (the first is the command name) and redirections.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct Simple {
    pub words: Vec<Word>,
    pub redirects: Vec<Redirect>,
    pub start: usize,
}

/// One statement of a script.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) enum Cmd {
    /// A command.
    Simple(Simple),
    /// `if cond cmd [else cmd]`.
    If {
        cond: Vec<Word>,
        then: Vec<Cmd>,
        otherwise: Vec<Cmd>,
    },
    /// `for [options] %%v in (set) do cmd`.
    For {
        options: Vec<Word>,
        set: Word,
        body: Vec<Cmd>,
    },
    /// `( ... )`.
    Block(Vec<Cmd>),
    /// A statement the reader cannot follow, and why.
    Broken { start: usize, why: &'static str },
}

/// A `:label` line.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct Label {
    /// The label as written, without its colon.
    pub name: String,
    /// Byte offset of the colon.
    pub start: usize,
}

/// A read script: its statements and labels.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub(crate) struct Script {
    pub cmds: Vec<Cmd>,
    pub labels: Vec<Label>,
}

impl Script {
    /// True when some statement could not be read.
    pub(crate) fn is_broken(&self) -> bool {
        any_broken(&self.cmds)
    }
}

/// True when any statement in `cmds`, nested ones included, is broken.
fn any_broken(cmds: &[Cmd]) -> bool {
    cmds.iter().any(|c| match c {
        Cmd::Broken { .. } => true,
        Cmd::Simple(_) => false,
        Cmd::If {
            then, otherwise, ..
        } => any_broken(then) || any_broken(otherwise),
        Cmd::For { body, .. } => any_broken(body),
        Cmd::Block(b) => any_broken(b),
    })
}

// frob:ticket 01MA1338J7JJFF79BJ63K9ATQF
/// Reads a batch script.
pub(crate) fn read(src: &str) -> Script {
    let mut r = Reader {
        src,
        b: src.as_bytes(),
        i: 0,
        depth: 0,
        labels: Vec::new(),
    };
    let cmds = r.list();
    Script {
        cmds,
        labels: r.labels,
    }
}

/// Comparison operators of `if a OP b`.
const COMPARE_OPS: &[&str] = &["equ", "neq", "lss", "leq", "gtr", "geq"];

/// The reader's cursor over the script.
struct Reader<'s> {
    src: &'s str,
    b: &'s [u8],
    i: usize,
    /// How many `(` blocks are open.
    depth: usize,
    labels: Vec<Label>,
}

impl Reader<'_> {
    fn peek(&self) -> Option<u8> {
        self.b.get(self.i).copied()
    }

    /// True when the byte at `i` is the first non-blank of its line.
    fn at_line_start(&self, i: usize) -> bool {
        self.b[..i]
            .iter()
            .rev()
            .take_while(|c| **c != b'\n')
            .all(|c| matches!(c, b' ' | b'\t' | b'\r' | b'@'))
    }

    /// Skips spaces, tabs and `^`-newline continuations (not newlines).
    fn skip_spaces(&mut self) {
        while let Some(c) = self.peek() {
            match c {
                b' ' | b'\t' | b'\r' => self.i += 1,
                b'^' if self.continuation_len(self.i).is_some() => {
                    self.i += self.continuation_len(self.i).unwrap_or(1);
                }
                _ => break,
            }
        }
    }

    /// The length of a `^` line continuation at `i`, if there is one.
    fn continuation_len(&self, i: usize) -> Option<usize> {
        match (self.b.get(i + 1), self.b.get(i + 2)) {
            (Some(b'\n'), _) => Some(2),
            (Some(b'\r'), Some(b'\n')) => Some(3),
            _ => None,
        }
    }

    /// Skips to the end of the current line, the newline kept.
    fn skip_line(&mut self) {
        while let Some(c) = self.peek() {
            if c == b'\n' {
                break;
            }
            self.i += 1;
        }
    }

    // frob:ticket 01MA1338J7JJFF79BJ63K9ATQF
    /// The statements up to the end of the script, or of the open block.
    fn list(&mut self) -> Vec<Cmd> {
        let mut out = Vec::new();
        loop {
            self.skip_separators();
            match self.peek() {
                None if self.depth > 0 => {
                    out.push(broken(self.i, "a ( block that is never closed"));
                    return out;
                }
                None => return out,
                Some(b')') if self.depth > 0 => {
                    self.i += 1;
                    return out;
                }
                Some(b')') => self.skip_line(),
                Some(b':') => self.label_line(),
                Some(_) => out.push(self.command()),
            }
        }
    }

    /// Skips blanks, newlines, `@` and the chain operators between statements.
    fn skip_separators(&mut self) {
        loop {
            self.skip_spaces();
            match self.peek() {
                Some(b'\n' | b'@' | b'&' | b'|' | b';' | b',' | b'=') => self.i += 1,
                _ => return,
            }
        }
    }

    // frob:ticket 01MA1338J7JJFF79BJ63K9ATQF
    /// A `:label` (recorded when it starts its line) or a `::` comment.
    fn label_line(&mut self) {
        let start = self.i;
        self.skip_line();
        let text = &self.src[start + 1..self.i];
        let name = text
            .split(|c: char| c.is_whitespace() || matches!(c, '&' | '|' | '<' | '>' | '+' | ':'))
            .next()
            .unwrap_or("");
        if !name.is_empty() && !text.starts_with(':') && self.at_line_start(start) {
            self.labels.push(Label {
                name: name.to_owned(),
                start,
            });
        }
    }

    // frob:ticket 01MA1338J7JJFF79BJ63K9ATQF
    /// One statement at command position.
    fn command(&mut self) -> Cmd {
        self.skip_spaces();
        let start = self.i;
        if self.peek() == Some(b'(') {
            self.i += 1;
            self.depth += 1;
            let inner = self.list();
            self.depth -= 1;
            return Cmd::Block(inner);
        }
        let Some(first) = self.word() else {
            return self.simple_from(Vec::new(), start);
        };
        match unquote(&first.raw).to_ascii_lowercase().as_str() {
            "rem" => {
                self.skip_line();
                Cmd::Simple(Simple {
                    words: vec![first],
                    redirects: Vec::new(),
                    start,
                })
            }
            "if" => self.if_statement(start),
            "for" => self.for_statement(start),
            _ => self.simple_from(vec![first], start),
        }
    }

    /// True when the cursor stands at the end of a command: a newline, a chain operator, the end
    /// of the script, or the `)` of an open block.
    fn at_command_end(&self) -> bool {
        match self.peek() {
            None | Some(b'\n' | b'&' | b'|') => true,
            Some(b')') => self.depth > 0,
            _ => false,
        }
    }

    // frob:ticket 01MA1338J7JJFF79BJ63K9ATQF
    /// The rest of a command whose first words are `words`.
    fn simple_from(&mut self, mut words: Vec<Word>, start: usize) -> Cmd {
        let mut redirects = Vec::new();
        loop {
            self.skip_spaces();
            if self.at_command_end() {
                break;
            }
            if let Some(r) = self.redirect() {
                redirects.push(r);
            } else if let Some(w) = self.word() {
                words.push(w);
            } else {
                self.i += 1;
            }
        }
        Cmd::Simple(Simple {
            words,
            redirects,
            start,
        })
    }

    // frob:ticket 01MA1338J7JJFF79BJ63K9ATQF
    /// The redirection at the cursor, if one starts here.
    fn redirect(&mut self) -> Option<Redirect> {
        let start = self.i;
        let digit = self.peek().is_some_and(|c| c.is_ascii_digit());
        let at = if digit { self.i + 1 } else { self.i };
        let op_byte = *self.b.get(at).filter(|c| matches!(c, b'>' | b'<'))?;
        let mut end = at + 1;
        if op_byte == b'>' && self.b.get(end) == Some(&b'>') {
            end += 1;
        }
        if self.b.get(end) == Some(&b'&') {
            end += 1;
        }
        let op = self.src[start..end].to_owned();
        self.i = end;
        self.skip_spaces();
        let target = if self.at_command_end() {
            None
        } else {
            self.word()
        };
        Some(Redirect { op, target, start })
    }

    // frob:ticket 01MA1338J7JJFF79BJ63K9ATQF
    /// The word at the cursor: up to an unquoted blank, operator, redirection or closing `)`.
    fn word(&mut self) -> Option<Word> {
        let start = self.i;
        let mut quoted = false;
        while let Some(c) = self.peek() {
            if c == b'\n' {
                break;
            }
            if c == b'"' {
                quoted = !quoted;
            } else if !quoted && self.ends_word(c) {
                break;
            } else if !quoted && c == b'^' {
                self.i = self.after_caret();
                continue;
            }
            self.i += 1;
        }
        let raw = self.src[start..self.i].trim_end_matches('\r');
        (!raw.is_empty()).then(|| Word {
            raw: raw.to_owned(),
            start,
        })
    }

    /// The offset past the `^` at the cursor and the character it escapes (or the line break it
    /// joins), never inside a character.
    fn after_caret(&self) -> usize {
        if let Some(n) = self.continuation_len(self.i) {
            return self.i + n;
        }
        let next = self.src[self.i + 1..]
            .chars()
            .next()
            .map_or(0, char::len_utf8);
        self.i + 1 + next
    }

    /// True when the unquoted byte `c` ends a word.
    fn ends_word(&self, c: u8) -> bool {
        match c {
            b' ' | b'\t' | b'\r' | b'&' | b'|' | b'<' | b'>' => true,
            b')' => self.depth > 0,
            _ => false,
        }
    }

    /// The next word of the statement, `None` at the end of the command.
    fn next_word(&mut self) -> Option<Word> {
        self.skip_spaces();
        if self.at_command_end() {
            return None;
        }
        self.word()
    }

    // frob:ticket 01MA1338J7JJFF79BJ63K9ATQF
    /// `if [/i] [not] <condition> cmd [else cmd]`.
    fn if_statement(&mut self, start: usize) -> Cmd {
        let Some(cond) = self.if_condition() else {
            self.skip_line();
            return broken(start, "an if condition the batch scanner cannot read");
        };
        self.skip_spaces();
        if self.at_command_end() {
            return broken(start, "an if with no command");
        }
        let then = vec![self.command()];
        let otherwise = self.else_branch();
        Cmd::If {
            cond,
            then,
            otherwise,
        }
    }

    /// The `else` command after an `if` body, if any.
    fn else_branch(&mut self) -> Vec<Cmd> {
        let save = self.i;
        match self.next_word() {
            Some(w) if w.raw.eq_ignore_ascii_case("else") => vec![self.command()],
            _ => {
                self.i = save;
                Vec::new()
            }
        }
    }

    // frob:ticket 01MA1338J7JJFF79BJ63K9ATQF
    /// The words of an `if` condition, `None` when they do not form one.
    fn if_condition(&mut self) -> Option<Vec<Word>> {
        let mut cond = Vec::new();
        let mut w = self.next_word()?;
        for flag in ["/i", "not"] {
            if w.raw.eq_ignore_ascii_case(flag) {
                cond.push(w);
                w = self.next_word()?;
            }
        }
        let lower = w.raw.to_ascii_lowercase();
        cond.push(w);
        if matches!(
            lower.as_str(),
            "exist" | "defined" | "errorlevel" | "cmdextversion"
        ) {
            cond.push(self.next_word()?);
            return Some(cond);
        }
        self.comparison(&lower, cond)
    }

    /// The rest of `if a==b` / `if a EQU b` after its first word `lower`.
    fn comparison(&mut self, lower: &str, mut cond: Vec<Word>) -> Option<Vec<Word>> {
        if lower.contains("==") && !lower.ends_with("==") {
            return Some(cond);
        }
        if lower.ends_with("==") {
            cond.push(self.next_word()?);
            return Some(cond);
        }
        let op = self.next_word()?;
        let op_lower = op.raw.to_ascii_lowercase();
        let glued = op_lower.starts_with("==") && op_lower.len() > 2;
        cond.push(op);
        if !glued {
            if op_lower != "==" && !COMPARE_OPS.contains(&op_lower.as_str()) {
                return None;
            }
            cond.push(self.next_word()?);
        }
        Some(cond)
    }

    // frob:ticket 01MA1338J7JJFF79BJ63K9ATQF
    /// `for [options] %%v in (set) do cmd`.
    fn for_statement(&mut self, start: usize) -> Cmd {
        let mut options = Vec::new();
        loop {
            match self.next_word() {
                Some(w) if w.raw.eq_ignore_ascii_case("in") => break,
                Some(w) => options.push(w),
                None => return broken(start, "a for loop with no in (...) set"),
            }
        }
        let Some(set) = self.for_set() else {
            self.skip_line();
            return broken(start, "a for loop whose (set) is not closed");
        };
        match self.next_word() {
            Some(w) if w.raw.eq_ignore_ascii_case("do") => {}
            _ => return broken(start, "a for loop with no do command"),
        }
        self.skip_spaces();
        if self.at_command_end() {
            return broken(start, "a for loop with no do command");
        }
        let body = vec![self.command()];
        Cmd::For { options, set, body }
    }

    /// The text between the parentheses of a `for` set, quotes respected.
    fn for_set(&mut self) -> Option<Word> {
        self.skip_spaces();
        if self.peek() != Some(b'(') {
            return None;
        }
        self.i += 1;
        let start = self.i;
        let lead = self.src[start..].trim_start().as_bytes().first().copied();
        let mut quote: Option<u8> = None;
        let mut nest = 0usize;
        while let Some(c) = self.peek() {
            match (quote, c) {
                (None, b'"') => quote = Some(c),
                (None, b'\'' | b'`') if lead == Some(c) => quote = Some(c),
                (Some(q), _) if c == q => quote = None,
                (None, b'(') => nest += 1,
                (None, b')') if nest == 0 => {
                    let raw = self.src[start..self.i].to_owned();
                    self.i += 1;
                    return Some(Word { raw, start });
                }
                (None, b')') => nest -= 1,
                _ => {}
            }
            self.i += 1;
        }
        None
    }
}

/// A broken statement at `start`.
fn broken(start: usize, why: &'static str) -> Cmd {
    Cmd::Broken { start, why }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn names(src: &str) -> Vec<String> {
        let mut out = Vec::new();
        collect_names(&read(src).cmds, &mut out);
        out
    }

    fn collect_names(cmds: &[Cmd], out: &mut Vec<String>) {
        for c in cmds {
            match c {
                Cmd::Simple(s) => out.extend(s.words.first().map(|w| w.raw.clone())),
                Cmd::If {
                    then, otherwise, ..
                } => {
                    collect_names(then, out);
                    collect_names(otherwise, out);
                }
                Cmd::For { body, .. } => collect_names(body, out),
                Cmd::Block(b) => collect_names(b, out),
                Cmd::Broken { why, .. } => out.push(format!("!{why}")),
            }
        }
    }

    // frob:tests crates/gob-symbols/src/batch_lex.rs::read
    #[test]
    fn chains_blocks_and_comments_split_into_commands() {
        let src = "@echo off\r\nrem del x & copy a b\r\n:: del y\r\ndel a & copy b c && move d e || type f | find g\r\n(\r\n  md x\r\n  rd y\r\n)\r\n";
        assert_eq!(
            names(src),
            [
                "echo", "rem", "del", "copy", "move", "type", "find", "md", "rd"
            ]
        );
    }

    // frob:tests crates/gob-symbols/src/batch_lex.rs::read
    #[test]
    fn quotes_and_carets_hide_operators() {
        assert_eq!(names("echo \"a & del x\"\n"), ["echo"]);
        assert_eq!(names("echo a ^& del x\n"), ["echo"]);
        assert_eq!(names("echo a^"), ["echo"]);
        assert_eq!(names("echo ^\u{e9}t\u{e9} & del x\n"), ["echo", "del"]);
    }

    // frob:tests crates/gob-symbols/src/batch_lex.rs::read
    #[test]
    fn a_caret_continues_a_line() {
        let s = read("copy a ^\n b\n");
        let Cmd::Simple(s) = &s.cmds[0] else { panic!() };
        assert_eq!(s.words.len(), 3, "{s:?}");
    }

    // frob:tests crates/gob-symbols/src/batch_lex.rs::read
    #[test]
    fn quotes_group_a_word() {
        let s = read("copy \"a b\" c^&d\n");
        let Cmd::Simple(s) = &s.cmds[0] else { panic!() };
        assert_eq!(s.words[1].literal().as_deref(), Some("a b"));
        assert_eq!(s.words[2].literal().as_deref(), Some("c&d"));
    }

    // frob:tests crates/gob-symbols/src/batch_lex.rs::read
    #[test]
    fn redirections_are_not_words() {
        let s = read("echo hi > out.txt 2>&1 < in.txt\n");
        let Cmd::Simple(s) = &s.cmds[0] else { panic!() };
        assert_eq!(s.words.len(), 2);
        let ops: Vec<&str> = s.redirects.iter().map(|r| r.op.as_str()).collect();
        assert_eq!(ops, [">", "2>&", "<"]);
        assert_eq!(
            s.redirects[0].target.as_ref().map(|w| w.raw.as_str()),
            Some("out.txt")
        );
    }

    // frob:tests crates/gob-symbols/src/batch_lex.rs::read
    #[test]
    fn if_and_for_keep_their_command_apart() {
        assert_eq!(names("if exist x del x\n"), ["del"]);
        assert_eq!(
            names("if /i not \"%a%\"==\"b\" (copy a b) else (move c d)\n"),
            ["copy", "move"]
        );
        assert_eq!(names("if %a% EQU 1 echo one\n"), ["echo"]);
        assert_eq!(names("if errorlevel 1 goto fail\n"), ["goto"]);
        assert_eq!(names("for %%f in (*.txt) do type %%f\n"), ["type"]);
        assert_eq!(
            names("for /f \"tokens=1\" %%a in ('dir /b') do (\n  echo %%a\n  del %%a\n)\n"),
            ["echo", "del"]
        );
        let s = read("for /f %%a in ('dir /b (x)') do echo\n");
        let Cmd::For { set, .. } = &s.cmds[0] else {
            panic!()
        };
        assert_eq!(set.raw, "'dir /b (x)'");
    }

    // frob:tests crates/gob-symbols/src/batch_lex.rs::read
    #[test]
    fn labels_are_recorded_and_broken_statements_named() {
        let s = read(":main\r\ncall :sub\r\n:sub arg\r\n:: note\r\n");
        let l: Vec<&str> = s.labels.iter().map(|l| l.name.as_str()).collect();
        assert_eq!(l, ["main", "sub"]);
        assert!(!s.is_broken());
        for (src, why) in [
            ("(\n del x\n", "never closed"),
            ("if exist x\n", "no command"),
            ("for %%a do echo\n", "no in"),
            ("for %%a in (x do echo\n", "not closed"),
            ("for %%a in (x) echo\n", "no do"),
            ("if a b c\n", "cannot read"),
        ] {
            assert!(read(src).is_broken(), "{src:?}");
            assert!(
                names(src).iter().any(|n| n.contains(why)),
                "{src:?}: {:?}",
                names(src)
            );
        }
    }

    // frob:tests crates/gob-symbols/src/batch_lex.rs::Word.expansions
    #[test]
    fn expansions_are_named() {
        let w = |raw: &str| Word {
            raw: raw.to_owned(),
            start: 0,
        };
        assert_eq!(
            w("%PATH%;%~dp0x;!Y!;%1;%%i;%%~nxf;%X:~0,2%").expansions(),
            [
                Expansion::Var("PATH".into()),
                Expansion::Arg("%~dp0".into()),
                Expansion::Delayed("Y".into()),
                Expansion::Arg("%1".into()),
                Expansion::ForVar("i".into()),
                Expansion::ForVar("~nxf".into()),
                Expansion::Var("X".into()),
            ]
        );
        assert!(w("100%").expansions().is_empty());
        assert!(w("hello!").expansions().is_empty());
        assert_eq!(w("x.txt").literal().as_deref(), Some("x.txt"));
        assert_eq!(w("%X%").literal(), None);
    }
}
