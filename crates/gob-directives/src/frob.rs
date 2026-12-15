//! Directives of the `frob` namespace: work accounting (tickets, todos, bindings, exceptions).
//!
//! Claim verbs live in `grimble` (`docs/design/grimble/rule-families.md` section 2.4); their old `frob:` spellings are deprecated.

use gob_macros::Directive;
use gob_rules::RuleId;
use gob_symbols::{Symref, Target};

use crate::args::{ArgKind, FromArg, Token};

/// A markdown anchor address `path#slug` naming a documentation section.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct DocTarget(pub Symref);

impl FromArg for DocTarget {
    const KIND: ArgKind = ArgKind::Str;

    fn from_token(token: &Token) -> Result<Self, &'static str> {
        match Symref::parse(&token.value) {
            Ok(s) if matches!(s.target(), Target::Anchor(_)) => Ok(Self(s)),
            _ => Err("a `path#slug` anchor"),
        }
    }
}

/// A code symref `path::name` naming the symbol a doc section describes.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CodeTarget(pub Symref);

impl FromArg for CodeTarget {
    const KIND: ArgKind = ArgKind::Str;

    fn from_token(token: &Token) -> Result<Self, &'static str> {
        match Symref::parse(&token.value) {
            Ok(s) if !matches!(s.target(), Target::Anchor(_)) => Ok(Self(s)),
            _ => Err("a `path::name` code symref"),
        }
    }
}

/// Bind this site to one ticket by its full ULID.
#[derive(Debug, Clone, PartialEq, Eq, Directive)]
#[directive(namespace = "frob", verb = "ticket")]
pub struct Ticket {
    /// The ticket's full 26-char ULID.
    #[arg(positional, ticket_ref)]
    pub id: String,
}

/// Mark outstanding work owned by a ticket, with an optional free-text note.
#[derive(Debug, Clone, PartialEq, Eq, Directive)]
#[directive(namespace = "frob", verb = "todo")]
pub struct Todo {
    /// The owning ticket's full 26-char ULID.
    #[arg(positional, ticket_ref)]
    pub id: String,
    /// The remaining words, kept as the note.
    #[arg(list)]
    pub note: Vec<String>,
}

/// Link this site to the documentation section that describes it.
#[derive(Debug, Clone, PartialEq, Eq, Directive)]
#[directive(namespace = "frob", verb = "doc")]
pub struct Doc {
    /// The documentation anchor, `path#slug`.
    #[arg(positional)]
    pub target: DocTarget,
}

/// Doc-side half of the doc-code pair: this doc section describes a code symbol (pairs like `frob:doc`).
#[derive(Debug, Clone, PartialEq, Eq, Directive)]
#[directive(namespace = "frob", verb = "describes")]
pub struct Describes {
    /// The described code symbol, `path::name`.
    #[arg(positional)]
    pub symbol: CodeTarget,
}

/// Declare that this site tests a target (a test item names what it covers).
#[derive(Debug, Clone, PartialEq, Eq, Directive)]
#[directive(namespace = "frob", verb = "tests")]
pub struct Tests {
    /// The symref or test id covered.
    #[arg(positional)]
    pub target: String,
    /// The kind of test (`unit`, `integration`, ...).
    #[arg(key = "kind", optional)]
    pub kind: Option<String>,
}

/// Name an invariant that this site upholds.
#[derive(Debug, Clone, PartialEq, Eq, Directive)]
#[directive(namespace = "frob", verb = "invariant")]
pub struct Invariant {
    /// The invariant's name.
    #[arg(positional)]
    pub name: String,
    /// The remaining words, kept as the reason.
    #[arg(list)]
    pub reason: Vec<String>,
}

/// Accept one rule's finding at this site permanently, with a reason.
#[derive(Debug, Clone, PartialEq, Eq, Directive)]
#[directive(namespace = "frob", verb = "accept")]
pub struct Accept {
    /// The rule being accepted.
    #[arg(positional)]
    pub rule: RuleId,
    /// An ADR, a style anchor or one sentence.
    #[arg(key = "because")]
    pub because: String,
    /// An optional date or metric after which the acceptance is revisited.
    #[arg(key = "until", optional)]
    pub until: Option<String>,
    /// The kind of unknown this vouches for; with a symbol binding it parks an Unresolved finding.
    #[arg(key = "reason", optional)]
    pub reason: Option<String>,
}

/// Park one rule's finding at this site until a ticket pays it.
#[derive(Debug, Clone, PartialEq, Eq, Directive)]
#[directive(namespace = "frob", verb = "defer")]
pub struct Defer {
    /// The rule being deferred.
    #[arg(positional)]
    pub rule: RuleId,
    /// Why the finding is parked.
    #[arg(key = "because")]
    pub because: String,
    /// The ticket that will pay the debt (full ULID).
    #[arg(key = "ticket", ticket_ref)]
    pub ticket: String,
    /// An optional earlier date or metric target.
    #[arg(key = "until", optional)]
    pub until: Option<String>,
}
