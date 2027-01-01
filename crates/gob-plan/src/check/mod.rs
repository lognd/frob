//! The GRL checker: typed diagnostics over a parsed rule (docs/design/shared/grl-spec.md section 7.1 and 10).
//!
//! [`check_file`] walks the syntax tree and returns [`Diagnostic`]s; [`render`] prints them in
//! the rustc-style shape the goldens under `tests/grl_errors` fix byte for byte;
//! [`compile_report`] is the whole pipeline from source text to that text.
//!
//! # Codes
//!
//! | Code | Meaning |
//! |---|---|
//! | GRL001 | unknown word: kind, field, verb, side relation, knob, function, variable |
//! | GRL002 | a tagged snippet that does not parse in its language |
//! | GRL003 | a variable used only inside `not`, `no` or `unresolved when`, bound nowhere |
//! | GRL004 | a variable bound twice |
//! | GRL005 | a type mismatch |
//! | GRL006 | a snippet not lifted with `as roles` in a `lang *` rule |
//! | GRL007 | an `as roles` snippet holding a node with no universal operator |
//! | GRL008 | a fix metavariable bound by no snippet |
//! | GRL009 | a def that calls itself or a def written after it |
//! | GRL010 | a `reaches` closure without `within` |
//! | GRL011 | a missing `fire`, `clean` or (universal rules) `notapplicable` example |
//! | GRL012 | an `explain` text without a `## Remedy` section |
//! | GRL013 | (warning) a `find` variable never used |
//! | GRL014 | a side relation read but not listed in `reads` |
//! | GRL015 | a fix without applicability, a plugin fix outside the finding's span, or a plugin `fix host` |
//! | GRL017 | `certainly` or `possibly` in a negative position |
//! | GRL018 | a word no language of the rule's `lang` answers |
//! | GRL019 | a syntax error: the text is not a rule (the span is the offending token) |
//! | GRL021 | a `some` or `no` in a `for` rule related to nothing in scope |
//! | GRL022 | the sides of an `or` introduce different variables |
//! | GRL023 | a variable used before it is introduced |
//! | GRL024 | helpers that read each other through a negation, with the path |
//! | GRL025 | a rule wider than the pack cap, without `allow_width` |
//! | GRL026 | a `lattice` header that is not a chain: fewer than two members, a repeated member or name |
//! | GRL034 | a `reaches` path that repeats a repetition (`calls+*`) or lists a branch twice (`a | a`) |
//! | GRL029 | a machine fix that is not linear, or two machine fixes that edit the same place |
//!
//! GRL017 and GRL018 are not in the spec table yet: the formal review (2026-10-08, sections 2.3
//! and 3) shows `certainly`/`possibly` are not monotone, so they are only sound in positive
//! positions, and that `NotApplicable` is a static property of a (rule, language) pair, so a rule
//! naming a word none of its languages answers is a compile error, not a runtime value.

mod cost;
mod cycles;
mod fix_linear;
mod fixes;
mod lattice;
mod names;
mod path;
mod render;
mod scope;
mod snippets;
mod strata;
mod structure;
mod vocab;
mod walk;
mod width;

pub(crate) use vocab::suggest;

use gob_text::{FileInterner, Span};

use crate::catalog::ConfigSchema;
use crate::grl::{self, ParseError};

pub use cost::{Cost, CostClass, PACK_WIDTH_CAP, cost_of, over_width_cap};
pub use lattice::{LatticeSort, sorts_of};
pub use render::render;
pub use strata::{Edge, Strata, negative_cycle, stratify};
pub use walk::{PathEdge, Reach, reach};

/// How serious a diagnostic is.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Severity {
    /// The rule does not compile.
    Error,
    /// The rule compiles; the author should look.
    Warning,
}

/// The compile-time diagnostic codes of the checker.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum Code {
    /// Unknown word.
    Grl001,
    /// Snippet does not parse in its language.
    Grl002,
    /// Variable used only inside a non-binding construct and bound nowhere.
    Grl003,
    /// Variable bound twice.
    Grl004,
    /// Type mismatch.
    Grl005,
    /// Plain snippet in a rule for every language.
    Grl006,
    /// `as roles` snippet with a node that has no universal operator.
    Grl007,
    /// Fix metavariable bound by no snippet.
    Grl008,
    /// Def recursion or forward reference.
    Grl009,
    /// Closure without `within`.
    Grl010,
    /// Missing fire, clean or universal third example.
    Grl011,
    /// Explain without `## Remedy`.
    Grl012,
    /// Variable bound and never used (warning).
    Grl013,
    /// Side relation used but not in `reads`.
    Grl014,
    /// Fix without applicability, plugin fix outside its span, or plugin host fix.
    Grl015,
    /// `certainly` or `possibly` in a negative position.
    Grl017,
    /// A word no language of the rule answers.
    Grl018,
    /// The text is not a rule: a syntax error.
    Grl019,
    /// Quantifier related to nothing in scope.
    Grl021,
    /// `or` sides introduce different variables.
    Grl022,
    /// Variable used before it is introduced.
    Grl023,
    /// Negative cycle among helpers.
    Grl024,
    /// Rule wider than the pack cap.
    Grl025,
    /// Lattice header that is not a chain.
    Grl026,
    /// Path expression that repeats a repetition or a branch.
    Grl034,
    /// Machine fix that is not linear or overlaps another.
    Grl029,
}

impl Code {
    /// The code as printed, such as `GRL001`.
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::Grl001 => "GRL001",
            Self::Grl002 => "GRL002",
            Self::Grl003 => "GRL003",
            Self::Grl004 => "GRL004",
            Self::Grl005 => "GRL005",
            Self::Grl006 => "GRL006",
            Self::Grl007 => "GRL007",
            Self::Grl008 => "GRL008",
            Self::Grl009 => "GRL009",
            Self::Grl010 => "GRL010",
            Self::Grl011 => "GRL011",
            Self::Grl012 => "GRL012",
            Self::Grl013 => "GRL013",
            Self::Grl014 => "GRL014",
            Self::Grl015 => "GRL015",
            Self::Grl017 => "GRL017",
            Self::Grl018 => "GRL018",
            Self::Grl019 => "GRL019",
            Self::Grl021 => "GRL021",
            Self::Grl022 => "GRL022",
            Self::Grl023 => "GRL023",
            Self::Grl024 => "GRL024",
            Self::Grl025 => "GRL025",
            Self::Grl026 => "GRL026",
            Self::Grl034 => "GRL034",
            Self::Grl029 => "GRL029",
        }
    }

    /// Every code, in order.
    pub const ALL: [Self; 26] = [
        Self::Grl001,
        Self::Grl002,
        Self::Grl003,
        Self::Grl004,
        Self::Grl005,
        Self::Grl006,
        Self::Grl007,
        Self::Grl008,
        Self::Grl009,
        Self::Grl010,
        Self::Grl011,
        Self::Grl012,
        Self::Grl013,
        Self::Grl014,
        Self::Grl015,
        Self::Grl017,
        Self::Grl018,
        Self::Grl019,
        Self::Grl021,
        Self::Grl022,
        Self::Grl023,
        Self::Grl024,
        Self::Grl025,
        Self::Grl026,
        Self::Grl034,
        Self::Grl029,
    ];

    /// `(what the code means, what to do)`.
    #[allow(clippy::too_many_lines, reason = "one flat arm per diagnostic code")]
    const fn explanation(self) -> (&'static str, &'static str) {
        match self {
            Self::Grl001 => (
                "unknown word: a kind, field, verb, side relation, knob, function or variable the rule language does not have",
                "Fix the spelling (the diagnostic names the closest word as `= help: did you mean`), or run `grimble rule word list` to list every kind, field and relation.",
            ),
            Self::Grl002 => (
                "a tagged snippet that does not parse in its language",
                "Fix the snippet so it parses as a complete unit of the language named by its tag.",
            ),
            Self::Grl003 => (
                "a variable used only inside `not`, `no` or `unresolved when` and bound nowhere",
                "Bind the variable in a positive `find` clause.",
            ),
            Self::Grl004 => (
                "a variable bound twice",
                "Rename one of the bindings, or drop the duplicate.",
            ),
            Self::Grl005 => (
                "a type mismatch",
                "Compare values of the same type; the diagnostic names both types.",
            ),
            Self::Grl006 => (
                "a snippet not lifted with `as roles` in a `lang *` rule",
                "Write the snippet `as roles`, or give the rule a concrete `lang`.",
            ),
            Self::Grl007 => (
                "an `as roles` snippet holding a node with no universal operator",
                "Use only nodes that every language of the rule can express.",
            ),
            Self::Grl008 => (
                "a fix metavariable bound by no snippet",
                "Bind the metavariable in the matched snippet, or remove it from the fix.",
            ),
            Self::Grl009 => (
                "a def that calls itself or a def written after its use",
                "Define helpers before they are used and do not recurse.",
            ),
            Self::Grl010 => (
                "a `reaches` closure without `within`",
                "Bound the closure with `within`.",
            ),
            Self::Grl011 => (
                "a missing `fire`, `clean` or (universal rules) `notapplicable` example",
                "Add the examples; `grimble rule new` writes a skeleton.",
            ),
            Self::Grl012 => (
                "an `explain` text without a `## Remedy` section",
                "End the `explain` block with a `## Remedy` section.",
            ),
            Self::Grl013 => (
                "a `find` variable that is never used (warning)",
                "Use the variable or remove the clause.",
            ),
            Self::Grl014 => (
                "a side relation read but not listed in `reads`",
                "List the relation in the rule's `reads`.",
            ),
            Self::Grl015 => (
                "a fix without applicability, a plugin fix outside the finding's span, or a plugin `fix host`",
                "State the fix's applicability and keep plugin fixes inside the finding's span.",
            ),
            Self::Grl017 => (
                "`certainly` or `possibly` in a negative position",
                "Move the modality out of the `not`/`no` scope; it is only sound in positive positions.",
            ),
            Self::Grl018 => (
                "a word no language of the rule's `lang` answers",
                "Name a word the rule's languages define, or widen `lang`.",
            ),
            Self::Grl019 => (
                "a syntax error: the text is not a rule, so nothing in the file was checked or run",
                "Fix the construct the span points at; a misspelled header or clause word names the closest word as `= help: did you mean`, and the grammar is in the spec.",
            ),
            _ => self.explanation_v2(),
        }
    }

    /// [`Self::explanation`] for GRL021 and later.
    const fn explanation_v2(self) -> (&'static str, &'static str) {
        match self {
            Self::Grl021 => (
                "a `some` or `no` in a `for` rule that is related to nothing in scope, so it ranges over everything",
                "Relate the variable to the subject, for example `inside` it or compare one of its fields with one of the subject's.",
            ),
            Self::Grl022 => (
                "the sides of an `or` introduce different variables",
                "Introduce the same variables on every side, or move the differing one out of the `or`.",
            ),
            Self::Grl023 => (
                "a variable used before it is introduced",
                "Introduce the variable with `for` or `some` first, and use it only after that.",
            ),
            Self::Grl024 => (
                "helpers that read each other through `not`, `no` or `count`, so there is no order to compute them in",
                "Break the cycle, or merge the helpers into one; the diagnostic prints the path.",
            ),
            Self::Grl026 => (
                "a `lattice` header that is not a chain: fewer than two members, a repeated member, or a name declared twice",
                "Write each lattice once with at least two distinct members, lowest first: `lattice label { public < internal < secret }`.",
            ),
            Self::Grl034 => (
                "a `reaches` path that repeats a repetition, such as `calls+*`, or lists the same branch twice, such as `calls | calls`",
                "Write one `*`, `+` or `?` per step and each branch of an alternative once: `reaches f via calls* within 6`.",
            ),
            Self::Grl029 => (
                "a `[machine]` fix that uses one captured part twice, or two `[machine]` fixes that edit the same place of the same variable",
                "Use each captured part once and give each place one fix; mark a fix `[maybe-incorrect]` when it must stay, since only `[machine]` fixes are applied.",
            ),
            Self::Grl025 => (
                "a rule that joins more things at once than the pack width cap allows",
                "Name the middle of the join with a `def`, split the rule, or raise the cap for this rule with `allow_width N`.",
            ),
            _ => ("", ""),
        }
    }

    // frob:ticket 01M973ME9BEGE8P0W25B44SJ9X
    /// The offline `explain` page of the code written `id` (any case), or `None` when `id` is no GRL code.
    pub fn page(id: &str) -> Option<(&'static str, String)> {
        let code = Self::ALL
            .into_iter()
            .find(|c| c.as_str().eq_ignore_ascii_case(id))?;
        let (meaning, remedy) = code.explanation();
        let kind = match code.severity() {
            Severity::Error => "error",
            Severity::Warning => "warning",
        };
        let page = format!(
            "# {id}\n\nA rule-file {kind} of the GRL compiler: {meaning}.\n\n## Remedy\n\n{remedy}\n\nRun `grimble rule check` to see every diagnostic of a rule file with its `= help:` lines; the grammar is in docs/design/shared/grl-spec.md.\n",
            id = code.as_str()
        );
        Some((code.as_str(), page))
    }

    /// Whether the code is an error or a warning.
    pub const fn severity(self) -> Severity {
        match self {
            Self::Grl013 => Severity::Warning,
            _ => Severity::Error,
        }
    }
}

/// A source range with the words printed under it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Label {
    /// The range.
    pub span: Span,
    /// The text printed after the markers; may be empty.
    pub text: String,
}

/// One located message: what is wrong, where, and how to fix it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Diagnostic {
    /// The code; a syntax error is GRL019.
    pub code: Option<Code>,
    /// Error or warning.
    pub severity: Severity,
    /// The headline, in the author's words.
    pub message: String,
    /// The span the diagnostic is about (printed with `^`).
    pub primary: Label,
    /// Related spans (printed with `-`).
    pub secondary: Vec<Label>,
    /// `= note:` lines.
    pub notes: Vec<String>,
    /// `= help:` lines.
    pub helps: Vec<String>,
}

impl Diagnostic {
    /// A diagnostic with a code; the severity follows the code.
    pub fn new(
        code: Code,
        message: impl Into<String>,
        span: Span,
        label: impl Into<String>,
    ) -> Self {
        Self {
            code: Some(code),
            severity: code.severity(),
            message: message.into(),
            primary: Label {
                span,
                text: label.into(),
            },
            secondary: Vec::new(),
            notes: Vec::new(),
            helps: Vec::new(),
        }
    }

    /// Add a related span.
    #[must_use]
    pub fn with_secondary(mut self, span: Span, label: impl Into<String>) -> Self {
        self.secondary.push(Label {
            span,
            text: label.into(),
        });
        self
    }

    /// Add a `= note:` line.
    #[must_use]
    pub fn with_note(mut self, note: impl Into<String>) -> Self {
        self.notes.push(note.into());
        self
    }

    /// Add a `= help:` line.
    #[must_use]
    pub fn with_help(mut self, help: impl Into<String>) -> Self {
        self.helps.push(help.into());
        self
    }

    // frob:ticket 01M9BTVB6BWENY51P0GM4B9F52
    /// The diagnostic for a syntax error: GRL019, at the offending token, with the parser's help.
    pub fn syntax(err: &ParseError) -> Self {
        let mut d = Self {
            code: Some(Code::Grl019),
            severity: Severity::Error,
            message: err.to_string(),
            primary: Label {
                span: err.span,
                text: String::new(),
            },
            secondary: Vec::new(),
            notes: Vec::new(),
            helps: Vec::new(),
        };
        if let Some(h) = err.help() {
            d.helps.push(h);
        }
        d
    }
}

/// Who wrote the rule: the standard library (compiled in) or a plugin pack.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Tier {
    /// A std rule: may use host fixes and edit outside the finding.
    Std,
    /// A plugin rule: fixes stay inside the finding's primary span and host fixes are refused.
    Plugin,
}

// frob:ticket 01M3ZX7DYR7PR1PBCZ7E8Q56WW
/// Check every rule of a parsed file as plugin rules; diagnostics come in source order.
pub fn check_file(file: &grl::ast::File) -> Vec<Diagnostic> {
    check_file_with(file, None)
}

// frob:ticket 01M3ZX7DMYNTWB3AP04CDMAECH
/// Check every rule of a parsed file as plugin rules, typing `config.<table>` paths and rows from `config`.
pub fn check_file_with(file: &grl::ast::File, config: Option<&ConfigSchema>) -> Vec<Diagnostic> {
    check_file_as(file, config, Tier::Plugin)
}

// frob:ticket 01M3ZX7ECR0R91Q5R2T16R03NG
/// Check every rule of a parsed file written at `tier`; `Std` allows host fixes and wide fixes.
pub fn check_file_as(
    file: &grl::ast::File,
    config: Option<&ConfigSchema>,
    tier: Tier,
) -> Vec<Diagnostic> {
    let mut out: Vec<Diagnostic> = file
        .rules
        .iter()
        .flat_map(|r| {
            let mut d = names::check_rule(r, config);
            d.extend(structure::check_rule(r));
            d.extend(snippets::check_rule(r));
            d.extend(fixes::check_rule(r, tier));
            d.extend(fix_linear::check_rule(r));
            d.extend(scope::check_rule(r));
            d.extend(cycles::check_rule(r));
            d.extend(width::check_rule(r));
            d.extend(lattice::check_rule(r));
            d
        })
        .collect();
    out.sort_by_key(|d| d.primary.span.range.start());
    tracing::debug!(
        rules = file.rules.len(),
        diagnostics = out.len(),
        "checked GRL file"
    );
    out
}

// frob:ticket 01M3ZX7DYR7PR1PBCZ7E8Q56WW
// frob:ticket 01M4M5CQ9529KH526299QXXFVF
/// Parse and check one rule file: syntax errors when it does not parse, else the checker's diagnostics.
pub fn compile_diagnostics(path: &str, source: &str) -> Vec<Diagnostic> {
    compile_diagnostics_with(path, source, None)
}

// frob:ticket 01M4M5CRRV5A6P5WHHVHXP981B
/// Like `compile_diagnostics`, typing `config.<table>` paths and row columns from `config` when given.
pub fn compile_diagnostics_with(
    path: &str,
    source: &str,
    config: Option<&ConfigSchema>,
) -> Vec<Diagnostic> {
    let parsed = grl::parse(FileInterner::new().intern(path), source);
    if parsed.is_ok() {
        check_file_with(&parsed.file, config)
    } else {
        parsed.errors.iter().map(Diagnostic::syntax).collect()
    }
}

// frob:ticket 01M3ZX7DYR7PR1PBCZ7E8Q56WW
/// Parse, check and render one rule file: the exact text the compiler prints for it.
pub fn compile_report(path: &str, source: &str) -> String {
    render(path, source, &compile_diagnostics(path, source))
}

// frob:ticket 01M4M5CRRV5A6P5WHHVHXP981B
/// Like `compile_report`, checking `config.<table>` paths and columns against `config` when given.
pub fn compile_report_with(path: &str, source: &str, config: Option<&ConfigSchema>) -> String {
    render(
        path,
        source,
        &compile_diagnostics_with(path, source, config),
    )
}
