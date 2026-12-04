//! The declarative rule engine over U terms (docs/design/shared/rules.md section 3, level 2).
//!
//! Decision of the `Doc`-over-U spike: U terms are matched by an in-house structural matcher,
//! not by implementing ast-grep's `Doc` trait. The U level needs `role`, `callee` and the
//! per-language vocabularies, which the tree-sitter oriented trait cannot express, and an
//! in-house matcher keeps the combinators identical for every language. Grammar-level
//! `pattern` rules (level 1) live in [`grammar`]: the pattern is parsed with the language's own
//! tree-sitter grammar, `$X` / `$$$ARGS` are metavariables, and a `fix` template rewrites the match.
//!
//! Combinators: `follows` / `precedes` hold when some earlier / later sibling satisfies the rule;
//! `regex` tests a node's name, reference spelling or literal lexeme. A `pattern` rule may add
//! `constraints = { X = { kind = "identifier", regex = "^_" } }`: a match fires only when each
//! named metavariable's capture has that grammar kind and its text matches the regex.
//!
//! [`authoring`] mints the next free `GPOLnnn` id for a rules dir and runs the `[[test]]` cases
//! embedded in a rule file (source plus expected matches and fixed output).
//!
//! A rule file is TOML (`rules/*.grl.toml`); a rule with `language = "*"` runs on terms of
//! every language and fires on each node the `rule` table matches.

// frob:ticket 01M3Z714QT3QXEAJAK9JDDEB70
// frob:ticket 01M4PPRHCTN3TZ0TJF8NRQ4KHD

pub mod authoring;
pub mod detector;
pub mod grammar;

use std::collections::BTreeMap;
use std::ops::Range;

use gob_ir::{Answer, Node, NodeId, Operator, Term, Universal, registry};
use grammar::{Edit, GrammarError, Pattern};
use regex::Regex;
use serde::Deserialize;

/// Why a rule file could not be compiled.
#[derive(Debug, thiserror::Error, PartialEq, Eq)]
pub enum PatternError {
    /// The TOML did not parse or has an unknown key.
    #[error("rule file is malformed: {0}")]
    Malformed(String),
    /// The rule id is not of the form `GPOLnnn`.
    #[error("rule id `{0}` must look like GPOL001")]
    BadId(String),
    /// A grammar-level pattern or fix did not compile.
    #[error("pattern rule: {0}")]
    Grammar(#[from] GrammarError),
    /// A `pattern` rule must name one concrete language, not `*`.
    #[error("a `pattern` rule needs a concrete `language`, not `*`")]
    PatternNeedsLanguage,
    /// A `fix` was given on a rule whose top table has no `pattern`.
    #[error("`fix` needs the rule table to set `pattern`")]
    FixWithoutPattern,
    /// A combinator table is empty or a rule table sets nothing.
    #[error("a rule table must set at least one key")]
    EmptyRule,
    /// A `regex` (in a rule or a metavariable constraint) is not a valid regular expression.
    #[error("bad regex `{pattern}`: {reason}")]
    BadRegex {
        /// The offending expression.
        pattern: String,
        /// The regex engine's complaint.
        reason: String,
    },
    /// `constraints` was set on a rule table without a `pattern`.
    #[error("`constraints` needs the rule table to set `pattern`")]
    ConstraintsWithoutPattern,
    /// A `constraints` key names a metavariable the pattern never binds, so the rule could never fire.
    #[error("constraint on `${0}` which the pattern does not bind")]
    UnboundConstraint(String),
    /// A `pattern` shares its table with another matcher or sits inside a combinator, where
    /// source matching would silently ignore the rest.
    #[error(
        "a `pattern` must be the only matcher of the top rule table (only `constraints` may join it)"
    )]
    PatternMisplaced,
}

/// A per-metavariable test on a grammar pattern: the captured node's kind and/or text.
#[derive(Debug, Clone, Default, Deserialize, PartialEq, Eq)]
#[serde(deny_unknown_fields)]
pub struct Constraint {
    /// The grammar kind the captured node must have (single `$X` captures only).
    pub kind: Option<String>,
    /// A regular expression the captured source text must match.
    pub regex: Option<String>,
}

/// One node test plus combinators; every key that is set must hold.
#[derive(Debug, Clone, Default, Deserialize, PartialEq)]
#[serde(deny_unknown_fields)]
pub struct Rule {
    /// Grammar-level pattern with `$X` / `$$$ARGS` metavariables; matched by [`RuleFile::find_source`].
    pub pattern: Option<String>,
    /// The operator kind (`apply` kind, `bind` kind, `unit` kind, ...).
    pub kind: Option<String>,
    /// The role: a unit's role or the `role` attribute of any node.
    pub role: Option<String>,
    /// The head of an `apply`: a spelled name or a callee vocabulary class.
    pub callee: Option<String>,
    /// All of these rules hold at the node.
    #[serde(default)]
    pub all: Vec<Rule>,
    /// At least one of these rules holds at the node.
    #[serde(default)]
    pub any: Vec<Rule>,
    /// The rule does not hold at the node.
    pub not: Option<Box<Rule>>,
    /// Some ancestor satisfies the rule.
    pub inside: Option<Box<Rule>>,
    /// Some descendant satisfies the rule.
    pub has: Option<Box<Rule>>,
    /// Some earlier sibling (same parent) satisfies the rule.
    pub follows: Option<Box<Rule>>,
    /// Some later sibling (same parent) satisfies the rule.
    pub precedes: Option<Box<Rule>>,
    /// The node's text (name, spelled reference or literal lexeme) matches this regex.
    pub regex: Option<String>,
    /// Per-metavariable tests on a `pattern` match; a match fires only if all hold.
    #[serde(default)]
    pub constraints: BTreeMap<String, Constraint>,
}

/// A compiled rule file.
#[derive(Debug, Clone, Deserialize, PartialEq)]
#[serde(deny_unknown_fields)]
pub struct RuleFile {
    /// Rule id, `GPOLnnn`.
    pub id: String,
    /// Optional slug alias.
    pub alias: Option<String>,
    /// A language tag or `*` for every language.
    pub language: String,
    /// Severity spelled in lowercase.
    pub severity: String,
    /// The message shown on a finding.
    pub message: String,
    /// The matching rule.
    pub rule: Rule,
    /// Fix template over the pattern's metavariables; needs `rule.pattern`.
    pub fix: Option<String>,
    /// Embedded test cases (`[[test]]` tables), run by [`RuleFile::run_tests`].
    #[serde(default, rename = "test")]
    pub tests: Vec<authoring::TestCase>,
}

/// One firing of a grammar-level rule over source text.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Finding {
    /// Byte range of the matched node.
    pub range: Range<usize>,
    /// The rule message.
    pub message: String,
    /// The rewrite, when the rule has a `fix`.
    pub edit: Option<Edit>,
}

impl RuleFile {
    /// Parse and validate a `*.grl.toml` document.
    ///
    /// # Errors
    ///
    /// [`PatternError`] when the TOML is malformed, the id is not `GPOLnnn`, a rule uses a
    /// grammar-level `pattern`, or a rule table sets nothing.
    pub fn parse(text: &str) -> Result<Self, PatternError> {
        let file: Self =
            toml::from_str(text).map_err(|e| PatternError::Malformed(e.message().to_owned()))?;
        let digits = file.id.strip_prefix("GPOL").unwrap_or("");
        if digits.len() < 3 || !digits.bytes().all(|b| b.is_ascii_digit()) {
            return Err(PatternError::BadId(file.id));
        }
        file.rule.validate()?;
        if file.rule.pattern.is_some() {
            file.compile_pattern()?;
            file.check_constraint_names()?;
        } else if file.fix.is_some() {
            return Err(PatternError::FixWithoutPattern);
        }
        if file.rule.pattern_misplaced() {
            return Err(PatternError::PatternMisplaced);
        }
        Ok(file)
    }

    /// Every `constraints` key must be a metavariable the top pattern binds.
    fn check_constraint_names(&self) -> Result<(), PatternError> {
        let bound = self
            .rule
            .pattern
            .as_deref()
            .map(grammar::metavariables)
            .unwrap_or_default();
        match self.rule.constraints.keys().find(|k| !bound.contains(*k)) {
            Some(name) => Err(PatternError::UnboundConstraint(name.clone())),
            None => Ok(()),
        }
    }

    /// Compile the top-level pattern for the rule's language, if there is one.
    fn compile_pattern(&self) -> Result<Option<Pattern>, PatternError> {
        let Some(text) = self.rule.pattern.as_deref() else {
            return Ok(None);
        };
        if self.language == "*" {
            return Err(PatternError::PatternNeedsLanguage);
        }
        Ok(Some(Pattern::compile(&self.language, text)?))
    }

    /// Fire a grammar-level rule over `source`: each match, with its rewrite when `fix` is set.
    ///
    /// A rule without `pattern` yields nothing here; run [`RuleFile::find`] on a term instead.
    ///
    /// # Errors
    ///
    /// [`PatternError::Grammar`] when the source does not parse or the fix names an unbound
    /// metavariable.
    pub fn find_source(&self, source: &str) -> Result<Vec<Finding>, PatternError> {
        let Some(pattern) = self.compile_pattern()? else {
            return Ok(Vec::new());
        };
        let mut out = Vec::new();
        for m in pattern.find(source)? {
            if !self.rule.constraints_hold(&m) {
                tracing::debug!(rule = %self.id, start = m.range.start, "constraint rejected match");
                continue;
            }
            let edit = match &self.fix {
                Some(t) => Some(Edit {
                    range: m.range.clone(),
                    text: grammar::render(t, &m.bindings)?,
                }),
                None => None,
            };
            tracing::debug!(rule = %self.id, start = m.range.start, "pattern rule fired");
            out.push(Finding {
                range: m.range,
                message: self.message.clone(),
                edit,
            });
        }
        Ok(out)
    }

    /// Every node of `term` the rule fires on, in arena order; empty when the language differs.
    pub fn find(&self, term: &Term) -> Vec<NodeId> {
        term.ids()
            .filter(|&n| {
                (self.language == "*" || term.node(n).lang() == self.language)
                    && self.rule.matches(term, n)
            })
            .collect()
    }
}

impl Rule {
    /// The rules nested directly under this table's combinators.
    fn nested(&self) -> impl Iterator<Item = &Self> {
        let boxed = [
            &self.not,
            &self.inside,
            &self.has,
            &self.follows,
            &self.precedes,
        ]
        .into_iter()
        .flatten()
        .map(|r| &**r);
        self.all.iter().chain(&self.any).chain(boxed)
    }

    /// Whether this table sets a matcher or combinator other than `pattern` and `constraints`.
    fn sets_other_matchers(&self) -> bool {
        self.kind.is_some()
            || self.role.is_some()
            || self.callee.is_some()
            || self.regex.is_some()
            || self.nested().next().is_some()
    }

    /// Whether a `pattern` is anywhere but alone in the top table; source matching would ignore
    /// the other keys and a U-term walk never holds on a nested `pattern`.
    fn pattern_misplaced(&self) -> bool {
        (self.pattern.is_some() && self.sets_other_matchers())
            || self
                .nested()
                .any(|r| r.pattern.is_some() || r.pattern_misplaced())
    }

    fn validate(&self) -> Result<(), PatternError> {
        if let Some(r) = &self.regex {
            compile_regex(r)?;
        }
        if !self.constraints.is_empty() && self.pattern.is_none() {
            return Err(PatternError::ConstraintsWithoutPattern);
        }
        for c in self.constraints.values() {
            if let Some(r) = &c.regex {
                compile_regex(r)?;
            }
        }
        let leaf = self.pattern.is_some()
            || self.regex.is_some()
            || self.kind.is_some()
            || self.role.is_some()
            || self.callee.is_some();
        if !leaf && self.nested().next().is_none() {
            return Err(PatternError::EmptyRule);
        }
        for r in self.nested() {
            r.validate()?;
        }
        Ok(())
    }

    /// Whether every metavariable constraint holds for the grammar match `m`.
    fn constraints_hold(&self, m: &grammar::Match) -> bool {
        self.constraints.iter().all(|(name, c)| {
            let Some(text) = m.bindings.get(name) else {
                return false;
            };
            c.kind
                .as_deref()
                .is_none_or(|k| m.kinds.get(name).is_some_and(|got| got == k))
                && c.regex
                    .as_deref()
                    .is_none_or(|r| cached_regex(r).is_some_and(|re| re.is_match(text)))
        })
    }

    /// Whether the rule holds at node `at`.
    pub fn matches(&self, term: &Term, at: NodeId) -> bool {
        let node = term.node(at);
        // A grammar-level pattern has no meaning on a U term; it never holds here.
        self.pattern.is_none()
            && self
                .kind
                .as_deref()
                .is_none_or(|k| kind_of(node) == Some(k))
            && self
                .role
                .as_deref()
                .is_none_or(|r| role_of(node) == Some(r))
            && self
                .callee
                .as_deref()
                .is_none_or(|c| callee_is(term, node, c))
            && self.all.iter().all(|r| r.matches(term, at))
            && (self.any.is_empty() || self.any.iter().any(|r| r.matches(term, at)))
            && self.not.as_ref().is_none_or(|r| !r.matches(term, at))
            && self.inside.as_ref().is_none_or(|r| {
                std::iter::successors(node.parent(), |&p| term.node(p).parent())
                    .any(|p| r.matches(term, p))
            })
            && self
                .has
                .as_ref()
                .is_none_or(|r| descendants(term, at).any(|d| r.matches(term, d)))
            && self
                .follows
                .as_ref()
                .is_none_or(|r| siblings(term, at, true).any(|s| r.matches(term, s)))
            && self
                .precedes
                .as_ref()
                .is_none_or(|r| siblings(term, at, false).any(|s| r.matches(term, s)))
            && self.regex.as_deref().is_none_or(|r| {
                text_of(node).is_some_and(|t| cached_regex(r).is_some_and(|re| re.is_match(t)))
            })
    }
}

/// Compile a rule regex, mapping the engine's error into [`PatternError::BadRegex`].
fn compile_regex(pattern: &str) -> Result<Regex, PatternError> {
    Regex::new(pattern).map_err(|e| PatternError::BadRegex {
        pattern: pattern.to_owned(),
        reason: e.to_string(),
    })
}

/// The most distinct regexes remembered per thread before the memo is emptied.
const REGEX_MEMO_CAP: usize = 256;

thread_local! {
    /// Compiled regexes by source text; `None` records one that does not compile.
    static REGEX_MEMO: std::cell::RefCell<BTreeMap<String, Option<Regex>>> =
        const { std::cell::RefCell::new(BTreeMap::new()) };
}

/// [`compile_regex`] remembered per thread, so matching many nodes compiles each regex once.
///
/// `None` when the pattern is invalid (load-time validation reports that; matching just fails).
fn cached_regex(pattern: &str) -> Option<Regex> {
    REGEX_MEMO.with(|memo| {
        let mut memo = memo.borrow_mut();
        if let Some(hit) = memo.get(pattern) {
            return hit.clone();
        }
        if memo.len() >= REGEX_MEMO_CAP {
            memo.clear();
        }
        let compiled = compile_regex(pattern).ok();
        memo.insert(pattern.to_owned(), compiled.clone());
        compiled
    })
}

/// The siblings of `at` before it (`before`) or after it, sharing its parent.
fn siblings(term: &Term, at: NodeId, before: bool) -> impl Iterator<Item = NodeId> + '_ {
    let all: &[NodeId] = term
        .node(at)
        .parent()
        .map_or(&[][..], |p| term.node(p).children());
    let pos = all.iter().position(|&s| s == at).unwrap_or(0);
    let (lo, hi) = if before {
        (0, pos)
    } else {
        ((pos + 1).min(all.len()), all.len())
    };
    all[lo..hi].iter().copied()
}

/// The spelled text a `regex` test sees: a name, a reference's name or a literal's lexeme.
fn text_of(node: &Node) -> Option<&str> {
    match node.op() {
        Operator::Universal(Universal::Ref { name }) => Some(name),
        Operator::Universal(Universal::Lit { lexeme, .. }) => Some(lexeme),
        _ => node.name(),
    }
}

fn descendants(term: &Term, at: NodeId) -> impl Iterator<Item = NodeId> + '_ {
    let mut stack: Vec<NodeId> = term.node(at).children().to_vec();
    std::iter::from_fn(move || {
        let n = stack.pop()?;
        stack.extend(term.node(n).children());
        Some(n)
    })
}

fn kind_of(node: &Node) -> Option<&str> {
    match node.op() {
        Operator::Universal(u) => match u {
            Universal::Unit { kind, .. }
            | Universal::Anon { kind }
            | Universal::Apply { kind }
            | Universal::Bind { kind, .. }
            | Universal::Lit { kind, .. }
            | Universal::Region { kind }
            | Universal::Phase { kind }
            | Universal::Hole { kind } => Some(kind),
            Universal::Group { .. } => Some("group"),
            Universal::Ref { .. } => Some("ref"),
            Universal::Attr { .. } => Some("attr"),
            Universal::Comment { .. } => Some("comment"),
            Universal::Opaque { .. } => Some("opaque"),
        },
        Operator::Adapter(_) => None,
    }
}

fn role_of(node: &Node) -> Option<&str> {
    match node.op() {
        Operator::Universal(Universal::Unit { role, .. }) => Some(role),
        _ => node.attrs().get_str("role"),
    }
}

/// The head (child 0) of an `apply` is a `ref` spelled `want`, or in the vocabulary class
/// `want` of the node's language.
fn callee_is(term: &Term, node: &Node, want: &str) -> bool {
    if !matches!(node.op(), Operator::Universal(Universal::Apply { .. })) {
        return false;
    }
    let Some(&head) = node.children().first() else {
        return false;
    };
    let Operator::Universal(Universal::Ref { name }) = term.node(head).op() else {
        return false;
    };
    name == want
        || matches!(registry::callee_vocab(node.lang(), want),
            Answer::Exact(set) if set.contains(name.as_str()))
}
