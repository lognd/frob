//! The load-time error renderer (comptime.md 6.3, slice CT0): one error of the DECL or EVAL family as a
//! headline plus labelled lines, and the same fields as JSON.
//!
//! Nothing here decides whether a model is wrong. A check builds a [`LoadTimeError`] and this module prints
//! it, so the wording rules (R4 bounded chains, R6 blocked items listed once, the `see` line on every
//! message) live in one place and a golden test can pin every byte.

// frob:ticket 01MBAGMJFXEEH3M4B271Y49SF0

mod codes;
mod json;
mod render;

pub use codes::{CODES, UnknownCode, slug_of};

/// A label of a labelled line. The declaration order is the print order, so an author cannot misorder lines.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub enum Label {
    /// The source as written, with a caret under the span.
    Here,
    /// A second source line the error is also about, with its own caret.
    And,
    /// The first of several places.
    First,
    /// The declared requirement and where it was declared.
    Wants,
    /// The actual value.
    Got,
    /// What an interface asks for and the node lacks.
    Missing,
    /// What the node has.
    Has,
    /// The bindings of the failure.
    Where,
    /// The concrete values that caused it.
    Values,
    /// The arithmetic of a budget error.
    Cost,
    /// What one step is.
    Step,
    /// The `fn` where an evaluation failed (the innermost frame).
    In,
    /// An outer frame of the evaluation chain.
    Via,
    /// A remark that is neither a cause nor a fix.
    Note,
    /// The nearest declared name.
    Closest,
    /// The rule the error protects, one sentence.
    Why,
    /// One edit; the first is the recommended one.
    Fix,
    /// A second edit, for the other answer to a question only the author can settle (R9).
    Or,
    /// An item not checked because of this error (R6).
    Blocks,
}

impl Label {
    /// The word printed and used as the JSON key.
    #[must_use]
    pub fn word(self) -> &'static str {
        match self {
            Self::Here => "here",
            Self::And => "and",
            Self::First => "first",
            Self::Wants => "wants",
            Self::Got => "got",
            Self::Missing => "missing",
            Self::Has => "has",
            Self::Where => "where",
            Self::Values => "values",
            Self::Cost => "cost",
            Self::Step => "step",
            Self::In => "in",
            Self::Via => "via",
            Self::Note => "note",
            Self::Closest => "closest",
            Self::Why => "why",
            Self::Fix => "fix",
            Self::Or => "or",
            Self::Blocks => "blocks",
        }
    }
}

/// A caret under `len` characters starting `start` characters into a line's text.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Caret {
    /// Characters from the start of the text.
    pub start: usize,
    /// Characters marked; at least 1.
    pub len: usize,
}

/// One labelled line. A text with newlines continues on following lines, indented under the text.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Line {
    /// Its label.
    pub label: Label,
    /// Its text.
    pub text: String,
    /// The caret printed under the text, when the line quotes source.
    pub caret: Option<Caret>,
}

/// One load-time error: always severity `error` (no warnings exist in this family, comptime.md 12).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct LoadTimeError {
    code: &'static str,
    file: String,
    line: usize,
    column: usize,
    statement: String,
    lines: Vec<Line>,
}

impl LoadTimeError {
    /// An error of `code` at `file:line:column`, stating `statement`. Refuses a code the registry lacks.
    ///
    /// # Errors
    /// [`UnknownCode`] when `code` is not a DECL or EVAL code of [`CODES`].
    pub fn new(
        code: &str,
        file: &str,
        (line, column): (usize, usize),
        statement: &str,
    ) -> Result<Self, UnknownCode> {
        let code = codes::find(code)?;
        Ok(Self {
            code,
            file: file.to_owned(),
            line,
            column,
            statement: statement.to_owned(),
            lines: Vec::new(),
        })
    }

    /// The code, for example `DECL003`.
    #[must_use]
    pub fn code(&self) -> &'static str {
        self.code
    }

    /// Add a line of `label` with no caret.
    #[must_use]
    pub fn with(mut self, label: Label, text: &str) -> Self {
        self.lines.push(Line {
            label,
            text: text.to_owned(),
            caret: None,
        });
        self
    }

    /// Add a source line of `label` (`Here` or `And`): line `line` (1-based) of `source`, leading blanks
    /// removed, with a caret under `len` characters from character `column` (1-based, counted in the
    /// untrimmed line; a `len` of 0 prints no caret). A line that is not in `source` is left out.
    #[must_use]
    pub fn quoting(
        mut self,
        label: Label,
        source: &str,
        line: usize,
        (column, len): (usize, usize),
    ) -> Self {
        let Some(raw) = source.lines().nth(line.saturating_sub(1)) else {
            return self;
        };
        let text = raw.trim_start();
        let trimmed = raw.chars().count() - text.chars().count();
        let start = column.saturating_sub(1).saturating_sub(trimmed);
        self.lines.push(Line {
            label,
            text: text.trim_end().to_owned(),
            caret: (len > 0).then_some(Caret { start, len }),
        });
        self
    }

    /// The lines in canonical print order (stable within one label), without `see`.
    fn ordered(&self) -> Vec<&Line> {
        let mut v: Vec<&Line> = self.lines.iter().collect();
        v.sort_by_key(|l| l.label);
        v
    }

    /// Render the text view. `verbose` lifts the 3-frame limit of the evaluation chain (R4).
    #[must_use]
    pub fn render(&self, verbose: bool) -> String {
        render::text(self, verbose)
    }

    // frob:ticket 01MBAH824487KEMWJR9PFTD2RV
    /// The text view without the `CODE error file:line:col:` prefix: the statement, the labelled lines and
    /// `see`. A checker that reports through a `Finding` uses this as the message, because the finding
    /// already carries the code and the place, so the CLI prints the same bytes as the golden text.
    #[must_use]
    pub fn message(&self, verbose: bool) -> String {
        let full = self.render(verbose);
        let prefix = format!(
            "{} error {}:{}:{}: ",
            self.code, self.file, self.line, self.column
        );
        full.strip_prefix(&prefix)
            .map_or(full.clone(), str::to_owned)
    }

    /// The same fields as a JSON object: `code`, `severity`, `file`, `line`, `column`, `anchor`, `message`,
    /// then one key per label. `fix`, `or`, `and`, `blocks` and `frames` (every `in` and `via`, innermost
    /// first, never folded) are arrays; the rest are strings. A repeated single-valued label is joined with
    /// a newline.
    #[must_use]
    pub fn to_json(&self) -> serde_json::Value {
        json::object(self)
    }
}
