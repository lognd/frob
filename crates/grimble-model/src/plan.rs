//! The planning AST (grmb-spec 11.1): systems, actors, goals, steps, scenarios, impls and pages.

// frob:ticket 01M4FDBAAEX7HMVM8H6VKN98M6
// frob:ticket 01M6CFZKEKAJM0YF9FB5820W3Y

use crate::ast::{Clause, Ident, Quantity, RefPath, Sel, Spanned};
use crate::span::Span;

/// The seven planning item heads, in the order `grimble fmt` prints them (grmb-spec 9.6).
pub const PLAN_HEADS: [&str; 7] = [
    "system", "actor", "goal", "step", "scenario", "impl", "page",
];

/// A planning item (grmb-spec 11.1 `plan_item`).
#[derive(Clone, PartialEq, Eq, Debug)]
pub enum PlanItem {
    /// `system NAME { ... }`
    System(System),
    /// `actor NAME : KIND ...`
    Actor(Actor),
    /// `goal PATH [as KEY] { variants }`
    Goal(GoalBlock),
    /// `step OWNER.NAME [-> { outcome }] ...`
    Step(Step),
    /// `scenario NAME ... { chain }`
    Scenario(Scenario),
    /// `impl STEP for TARGET { ... }`
    Impl(Impl),
    /// `page NAME ...`
    Page(Page),
    /// `never ACTOR uses STEP, ...;` at the top level (language-v3-exploration.md 4).
    NeverUses(TopNever),
}

impl PlanItem {
    /// The item's whole span.
    pub fn span(&self) -> Span {
        match self {
            Self::System(x) => x.span,
            Self::Actor(x) => x.span,
            Self::Goal(x) => x.span,
            Self::Step(x) => x.span,
            Self::Scenario(x) => x.span,
            Self::Impl(x) => x.span,
            Self::Page(x) => x.span,
            Self::NeverUses(x) => x.span,
        }
    }

    /// The comment-attachment id.
    pub fn id(&self) -> usize {
        match self {
            Self::System(x) => x.id,
            Self::Actor(x) => x.id,
            Self::Goal(x) => x.id,
            Self::Step(x) => x.id,
            Self::Scenario(x) => x.id,
            Self::Impl(x) => x.id,
            Self::Page(x) => x.id,
            Self::NeverUses(x) => x.id,
        }
    }

    /// The leading keyword (one of [`PLAN_HEADS`]).
    pub fn keyword(&self) -> &'static str {
        match self {
            Self::System(_) => "system",
            Self::Actor(_) => "actor",
            Self::Goal(_) => "goal",
            Self::Step(_) => "step",
            Self::Scenario(_) => "scenario",
            Self::Impl(_) => "impl",
            Self::Page(_) => "page",
            Self::NeverUses(_) => "never",
        }
    }
}

// frob:ticket 01MA3P03QZT2BR5RHHYAQGF7X2
/// `never ACTOR uses STEP, ...;` at the top level: the actor-body clause `never uses`, with the actor named.
#[derive(Clone, PartialEq, Eq, Debug)]
pub struct TopNever {
    /// The actor forbidden from the steps.
    pub actor: RefPath,
    /// The steps the actor never uses.
    pub steps: Vec<RefPath>,
    /// The whole item's span.
    pub span: Span,
    /// The comment-attachment id.
    pub id: usize,
}

/// `verified_by SEL [for STEP.VARIANT];`
#[derive(Clone, PartialEq, Eq, Debug)]
pub struct Verified {
    /// The span of the `planned` word of `verified_by planned SEL;`: the test is named before it is written.
    pub planned: Option<Span>,
    /// The acceptance-test selector.
    pub sel: Sel,
    /// The `for step.variant` pair, if any.
    pub pair: Option<RefPath>,
    /// The span of the `idempotent` word of `verified_by SEL for idempotent;`: the evidence owed by the step fact of that name (evidence-strength.md 3).
    pub idempotent: Option<Span>,
}

/// `KIND [NAME] = SELECTOR;`
#[derive(Clone, PartialEq, Eq, Debug)]
pub struct Realization {
    /// The realization kind (a pack vocabulary word).
    pub kind: Ident,
    /// The optional realization name.
    pub name: Option<Ident>,
    /// The code selector.
    pub sel: Sel,
}

/// What a planning body clause says.
#[derive(Clone, PartialEq, Eq, Debug)]
pub enum PClauseKind {
    /// `title "...";`
    Title(Spanned<String>),
    /// `verified_by SEL [for P];`
    Verified(Verified),
    /// `alias`, `renamed_from`, `attr` or an exception clause.
    Common(Clause),
    /// `node REF;` (actor).
    Node(RefPath),
    /// `entry;` (page).
    Entry,
    /// `from REF, ...;` (page).
    From(Vec<RefPath>),
    /// `KIND [NAME] = SEL;` (impl, page).
    Realization(Realization),
    /// `on page REF;` (impl); the legacy `requires page REF;` also lands here (MDL012).
    RequiresPage(RefPath),
    /// `in node REF;` (impl).
    InNode(RefPath),
    /// `on_fault POLICY ( ; | { verified_by ... } )` (system, scenario).
    Ambient(Ambient),
    /// `non_goal NAME;` (system).
    NonGoal(Ident),
    /// `chain { waypoint ... }` (impl).
    Chain(Vec<Waypoint>),
    // frob:ticket 01M6BYK3QNNF0WHQW2Y0Q2TMVM
    /// `sorry [because="..."] ...;` standing for a whole impl or page body.
    Sorry(Debt),
    /// `critical;` (goal variant, scenario, impl, page): its obligations need two kinds (evidence-strength.md 5).
    Critical,
    // frob:ticket 01MA2YSN7BRXCCZRNF6W2E3V5N
    /// `never uses STEP, ...;` (actor): no scenario this actor triggers may contain the step (language-v3-exploration.md 4).
    NeverUses(Vec<RefPath>),
    // frob:ticket 01MA2YSN7BRXCCZRNF6W2E3V5N
    // frob:ticket 01MA301J8PJD31S6D6Q8FCPVTG
    /// `channel KIND, ...;` (actor): the realization kinds the actor is reached through, replacing its class row of the channel table (language-v3-exploration.md 4).
    Channel(Vec<Ident>),
    // frob:ticket 01MA2YSN7BRXCCZRNF6W2E3V5N
    /// `survives REF, ...;` (goal leaf): the goal is met even when the named units are out (language-v3-exploration.md 5).
    Survives(Vec<RefPath>),
    // frob:ticket 01MA7EE2T7SXFP40FYB4CKTWQG
    /// `erases LABEL everywhere within Q;` (scenario): the scenario erases the label from every node it rests in, within the quantity (design-guarantees.md 7).
    Erases {
        /// The label that is erased.
        label: Ident,
        /// The window.
        within: Quantity,
    },
    // frob:ticket 01MA301K2VX5ZK84SRBEC77FYZ
    /// `bound METRIC <= Q;` (goal leaf): a quantity bar on every scenario that realizes the goal (language-v3-exploration.md 5).
    Bound {
        /// The metric name, a row of the unit table.
        metric: Ident,
        /// The limit, with its unit.
        limit: Quantity,
    },
    /// A clause that did not parse (MDL000 already reported).
    Hole(String),
}

/// An `on_fault` failure policy: `propagate`, `terminate` or `retry|restart [max N] [within Q] [else P]`.
#[derive(Clone, PartialEq, Eq, Debug)]
pub struct Policy {
    /// The action word (`propagate`, `terminate`, `retry` or `restart`).
    pub action: Ident,
    /// The `max` bound as written (absent is reported by a later rule).
    pub max: Option<Spanned<String>>,
    /// The `within` window.
    pub within: Option<Quantity>,
    /// The `else` fallback policy.
    pub otherwise: Option<Box<Policy>>,
}

/// `on_fault POLICY ( ; | { verified_by ... } )`
#[derive(Clone, PartialEq, Eq, Debug)]
pub struct Ambient {
    /// The policy.
    pub policy: Policy,
    /// True when written with a body.
    pub braced: bool,
    /// The body clauses (`verified_by`).
    pub clauses: Vec<PClause>,
}

/// `SOURCE { , SOURCE } => NAME;` inside a waypoint body.
#[derive(Clone, PartialEq, Eq, Debug)]
pub struct WaypointMap {
    /// The sources (an identifier, a number or `_`), as written.
    pub sources: Vec<Spanned<String>>,
    /// The step outcome variant the sources map to.
    pub target: Ident,
}

/// `KIND [NAME] = SELECTOR ( ; | { mapping | verified_by ... } )` inside an impl `chain`.
#[derive(Clone, PartialEq, Eq, Debug)]
pub struct Waypoint {
    /// Unique id within the file.
    pub id: usize,
    /// The realization head (kind, optional name, selector).
    pub real: Realization,
    /// True when written with a body.
    pub braced: bool,
    /// The outcome mappings.
    pub maps: Vec<WaypointMap>,
    /// The body clauses (`verified_by`).
    pub clauses: Vec<PClause>,
    /// Whole waypoint span.
    pub span: Span,
}

/// One `key = value` pair of a `sorry` debt.
#[derive(Clone, PartialEq, Eq, Debug)]
pub struct DebtKey {
    /// `because`, `ticket`, `until` or `owner`.
    pub key: Ident,
    /// The value as written (a string, a date or an identifier).
    pub value: Spanned<String>,
}

/// A `sorry` hole: `sorry { debt_key }`.
#[derive(Clone, PartialEq, Eq, Debug)]
pub struct Debt {
    /// The `sorry` keyword span.
    pub span: Span,
    /// The debt keys in written order.
    pub keys: Vec<DebtKey>,
}

/// One planning body clause.
#[derive(Clone, PartialEq, Eq, Debug)]
pub struct PClause {
    /// Unique id within the file.
    pub id: usize,
    /// The clause.
    pub kind: PClauseKind,
    /// Whole clause span.
    pub span: Span,
}

/// `system NAME { ... }`
#[derive(Clone, PartialEq, Eq, Debug)]
pub struct System {
    /// Unique id within the file.
    pub id: usize,
    /// The name.
    pub name: Ident,
    /// True when written with a body (`{ }`), false for `;`.
    pub braced: bool,
    /// Items inside the interior.
    pub items: Vec<crate::ast::Item>,
    /// Clauses of the system itself.
    pub clauses: Vec<PClause>,
    /// Whole item span.
    pub span: Span,
}

/// `actor NAME : KIND [{ ... }]`
#[derive(Clone, PartialEq, Eq, Debug)]
pub struct Actor {
    /// Unique id within the file.
    pub id: usize,
    /// The name.
    pub name: Ident,
    /// The actor kind word.
    pub kind: Ident,
    /// True when written with a body.
    pub braced: bool,
    /// The clauses.
    pub clauses: Vec<PClause>,
    /// Whole item span.
    pub span: Span,
}

/// One goal variant.
#[derive(Clone, PartialEq, Eq, Debug)]
pub struct Variant {
    /// Unique id within the file.
    pub id: usize,
    /// The variant name.
    pub name: Ident,
    /// `requires` preconditions.
    pub requires: Vec<RefPath>,
    /// True when written with a body.
    pub braced: bool,
    /// The clauses.
    pub clauses: Vec<PClause>,
    /// Whole variant span.
    pub span: Span,
}

/// `goal PATH [as KEY] { variants }`
#[derive(Clone, PartialEq, Eq, Debug)]
pub struct GoalBlock {
    /// Unique id within the file.
    pub id: usize,
    /// The actor or goal path the variants hang off.
    pub path: RefPath,
    /// The dimension key.
    pub key: Option<Ident>,
    /// The variants.
    pub variants: Vec<Variant>,
    /// The `one_of` groups.
    pub groups: Vec<OneOf>,
    /// Whole item span.
    pub span: Span,
}

/// `one_of [exclusive] { variant ... }` inside a goal block.
#[derive(Clone, PartialEq, Eq, Debug)]
pub struct OneOf {
    /// Unique id within the file.
    pub id: usize,
    /// True when written `one_of exclusive`.
    pub exclusive: bool,
    /// The grouped variants.
    pub variants: Vec<Variant>,
    /// Whole group span.
    pub span: Span,
}

/// One outcome variant of a step.
#[derive(Clone, PartialEq, Eq, Debug)]
pub struct Outcome {
    /// The variant name.
    pub name: Ident,
    /// The payload contract, if any.
    pub payload: Option<RefPath>,
}

/// `step OWNER.NAME [-> { outcome }] [{ ... }]`
#[derive(Clone, PartialEq, Eq, Debug)]
#[allow(clippy::struct_excessive_bools)] // one bool per written marker of the step head
pub struct Step {
    /// Unique id within the file.
    pub id: usize,
    /// The `owner.name` path as written.
    pub target: RefPath,
    /// The declared outcome set, if written.
    pub outcome: Option<Vec<Outcome>>,
    /// True when the outcome set is written `: open { .. }` (grmb-spec 11.5).
    pub open: bool,
    /// True when the trailing `idempotent` fact is written (grmb-spec 11.5).
    pub idempotent: bool,
    /// True when the trailing `atomic` fact is written (step-properties.md 1): the step's writes all happen or none do.
    pub atomic: bool,
    /// True when written with a body.
    pub braced: bool,
    /// The clauses.
    pub clauses: Vec<PClause>,
    /// Whole item span.
    pub span: Span,
}

impl Step {
    /// The step's own name (the last segment).
    pub fn name(&self) -> &str {
        self.target.segments.last().map_or("", String::as_str)
    }

    /// True for a reaction step (`system.NAME`).
    pub fn is_system(&self) -> bool {
        self.target.segments.len() == 2 && self.target.segments[0] == "system"
    }

    /// The owner path as written (`system` or an actor reference).
    pub fn owner(&self) -> RefPath {
        let n = self.target.segments.len().saturating_sub(1);
        RefPath {
            rooted: self.target.rooted,
            segments: self.target.segments[..n].to_vec(),
            span: self.target.span,
        }
    }
}

/// The link between two chain elements.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Hop {
    /// `->`
    Seq,
    /// `-!>`
    Try,
}

impl Hop {
    /// The token text.
    pub fn text(self) -> &'static str {
        match self {
            Self::Seq => "->",
            Self::Try => "-!>",
        }
    }
}

/// A chain element.
#[derive(Clone, PartialEq, Eq, Debug)]
pub enum Elem {
    /// A step use.
    Step(RefPath),
    /// `include SCENARIO`
    Include(RefPath),
}

impl Elem {
    /// The referenced path.
    pub fn path(&self) -> &RefPath {
        match self {
            Self::Step(p) | Self::Include(p) => p,
        }
    }
}

/// The end of a chain.
#[derive(Clone, PartialEq, Eq, Debug)]
pub enum Tail {
    /// `elem => { arms }`
    Match {
        /// The matched element.
        elem: Elem,
        /// The arms.
        arms: Vec<Arm>,
    },
    /// A chain that stops on an element with no terminal (reported as MDL026).
    Open(Elem),
    /// `end ok`
    EndOk(Span),
    /// `end err(v)`
    EndErr(Ident),
    /// `sorry [because="..."] ...`
    Sorry(Debt),
    /// `retry [STEP] [max N] [within Q] [else chain]`
    Retry {
        /// The step retried: the written one, or the matched element when omitted.
        step: RefPath,
        /// True when the step was written; false when `step` is the defaulted matched element.
        step_written: bool,
        /// The bound, as written (absent is MDL027).
        max: Option<Spanned<String>>,
        /// The `within` window, if written.
        within: Option<Quantity>,
        /// The `else` chain.
        otherwise: Option<Box<Chain>>,
        /// Whole tail span.
        span: Span,
    },
}

/// The arrow between an arm pattern and its chain (grmb-spec 11.1).
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum ArmArrow {
    /// `=>`
    Fat,
    /// The deprecated `->` spelling (MDL012).
    Thin,
}

impl ArmArrow {
    /// The token text.
    pub fn text(self) -> &'static str {
        match self {
            Self::Fat => "=>",
            Self::Thin => "->",
        }
    }
}

/// A chain: `{ elem link } tail`.
#[derive(Clone, PartialEq, Eq, Debug)]
pub struct Chain {
    /// The leading elements with the link that follows each.
    pub links: Vec<(Elem, Hop)>,
    /// The tail.
    pub tail: Tail,
    /// `via FLOW` written after the element at that index (0-based, tail element last);
    /// read by the scenario path sum (`bound latency`); a name that is no flow is MDL006.
    pub vias: Vec<(usize, RefPath)>,
    // frob:ticket 01MA2YSN7BRXCCZRNF6W2E3V5N
    /// `verified_by SEL, ...` written after an `end ok` or `end err(v)` terminal: the system-level
    /// evidence of the path that ends there (language-v3-exploration.md 9). Each clause is a
    /// [`PClauseKind::Verified`] with no pair.
    pub end_evidence: Vec<PClause>,
    /// Whole chain span.
    pub span: Span,
}

impl Chain {
    /// True when the last token of the chain is a closing brace (no `;` is written).
    pub fn ends_with_brace(&self) -> bool {
        match &self.tail {
            Tail::Match { .. } => true,
            Tail::Retry { otherwise, .. } => {
                otherwise.as_ref().is_some_and(|c| c.ends_with_brace())
            }
            _ => false,
        }
    }
}

/// An arm pattern.
#[derive(Clone, PartialEq, Eq, Debug)]
pub enum Pattern {
    /// `_`
    Wild(Span),
    /// `variant` or `step.variant`.
    Path(RefPath),
}

impl Pattern {
    /// The pattern as printed.
    pub fn written(&self) -> String {
        match self {
            Self::Wild(_) => "_".to_owned(),
            Self::Path(p) => p.written(),
        }
    }
}

/// `pattern -> chain`
#[derive(Clone, PartialEq, Eq, Debug)]
pub struct Arm {
    /// Unique id within the file.
    pub id: usize,
    /// The pattern.
    pub pattern: Pattern,
    /// The arrow as written; fmt keeps it.
    pub arrow: ArmArrow,
    /// The arm chain.
    pub chain: Chain,
    /// Whole arm span.
    pub span: Span,
}

/// `handle { arms }`
#[derive(Clone, PartialEq, Eq, Debug)]
pub struct Handle {
    /// Unique id within the file.
    pub id: usize,
    /// The arms.
    pub arms: Vec<Arm>,
    /// Whole span.
    pub span: Span,
}

/// A member of a scenario body.
#[derive(Clone, PartialEq, Eq, Debug)]
pub enum ScMember {
    /// A chain statement, with its comment-attachment id.
    Chain(usize, Chain),
    /// `handle { arms }`
    Handle(Handle),
    /// A body clause.
    Clause(PClause),
}

/// `scenario NAME [realizes G, ...] [fails with { v, ... }] { ... }`
#[derive(Clone, PartialEq, Eq, Debug)]
pub struct Scenario {
    /// Unique id within the file.
    pub id: usize,
    /// The name.
    pub name: Ident,
    /// Goals realized.
    pub realizes: Vec<RefPath>,
    /// The declared error set.
    pub fails: Option<Vec<Ident>>,
    /// The body.
    pub members: Vec<ScMember>,
    /// Whole item span.
    pub span: Span,
}

/// The target of an impl.
#[derive(Clone, PartialEq, Eq, Debug)]
pub enum ImplTarget {
    /// `for SCENARIO`
    Scenario(RefPath),
    /// `for *`
    Any(Span),
}

/// `impl STEP for TARGET { ... }`
#[derive(Clone, PartialEq, Eq, Debug)]
pub struct Impl {
    /// Unique id within the file.
    pub id: usize,
    /// The step realized.
    pub step: RefPath,
    /// The target scenario or `*`.
    pub target: ImplTarget,
    /// The clauses.
    pub clauses: Vec<PClause>,
    /// Whole item span.
    pub span: Span,
}

/// `page NAME [{ ... }]`
#[derive(Clone, PartialEq, Eq, Debug)]
pub struct Page {
    /// Unique id within the file.
    pub id: usize,
    /// The name.
    pub name: Ident,
    /// True when written with a body.
    pub braced: bool,
    /// The clauses.
    pub clauses: Vec<PClause>,
    /// Whole item span.
    pub span: Span,
}
