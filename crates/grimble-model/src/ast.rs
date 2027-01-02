//! The typed AST of a .grmb file (grmb-spec 3 and 4): one variant per item and clause.

// frob:ticket 01M3Z713VGKF4Z0JJ3263XJMC3

use gob_walk::Selector;
use gob_walk::selector::SyntaxError;

use crate::lex::Comment;
use crate::span::{Diagnostic, Span};

/// An identifier with its span.
#[derive(Clone, PartialEq, Eq, Debug)]
pub struct Ident {
    /// The identifier text (without any `r#` escape).
    pub text: String,
    /// True when written `r#text`, the escape that keeps a keyword-named word a name (2.2, D155).
    pub raw: bool,
    /// Where it is.
    pub span: Span,
}

impl Ident {
    /// The identifier as the formatter prints it: `r#text` when it was written raw.
    pub fn written(&self) -> String {
        if self.raw {
            format!("r#{}", self.text)
        } else {
            self.text.clone()
        }
    }
}

/// A dotted reference `[::] a.b.c` (grmb-spec 2.7).
#[derive(Clone, PartialEq, Eq, Debug)]
pub struct RefPath {
    /// True when written with a leading `::` (anchored at the model root).
    pub rooted: bool,
    /// The dotted segments.
    pub segments: Vec<String>,
    /// Where it is.
    pub span: Span,
}

impl RefPath {
    /// The path as written without the root anchor: `a.b.c`.
    pub fn dotted(&self) -> String {
        self.segments.join(".")
    }

    /// The dotted path with `r#` on each keyword-named segment (what the formatter prints).
    pub fn dotted_escaped(&self) -> String {
        self.segments
            .iter()
            .map(|s| {
                if crate::keywords::is_keyword(s) {
                    format!("r#{s}")
                } else {
                    s.clone()
                }
            })
            .collect::<Vec<_>>()
            .join(".")
    }

    /// The path as written, including a leading `::`.
    pub fn written(&self) -> String {
        if self.rooted {
            format!("::{}", self.dotted_escaped())
        } else {
            self.dotted_escaped()
        }
    }
}

/// A capability atom `[pack::]a.b` (grmb-spec 2.7).
#[derive(Clone, PartialEq, Eq, Debug)]
pub struct Atom {
    /// The pack qualifier, if any.
    pub pack: Option<String>,
    /// The dotted atom name.
    pub name: String,
    /// Where it is.
    pub span: Span,
}

impl Atom {
    /// The atom as written: `pack::a.b` or `a.b`.
    pub fn written(&self) -> String {
        match &self.pack {
            Some(p) => format!("{p}::{}", self.name),
            None => self.name.clone(),
        }
    }
}

/// A quantity: a number and a unit lexeme (the unit is checked by MDL009).
#[derive(Clone, PartialEq, Eq, Debug)]
pub struct Quantity {
    /// The number as written.
    pub number: String,
    /// The unit as written.
    pub unit: String,
    /// Where it is.
    pub span: Span,
}

/// A value: the right-hand side of `attr`, of `key=value` pairs and of `versioning`.
#[derive(Clone, PartialEq, Eq, Debug)]
pub enum Value {
    /// A string (adjacent strings already joined).
    Str(String),
    /// A number as written.
    Number(String),
    /// A quantity.
    Quantity(Quantity),
    /// A date lexeme.
    Date(String),
    /// An identifier.
    Ident(String),
    /// A bracketed list.
    List(Vec<Value>),
}

/// A value with its span.
#[derive(Clone, PartialEq, Eq, Debug)]
pub struct Spanned<T> {
    /// The payload.
    pub value: T,
    /// Where it is.
    pub span: Span,
}

/// A `key=value` pair.
#[derive(Clone, PartialEq, Eq, Debug)]
pub struct KeyVal {
    /// The key.
    pub key: Ident,
    /// The value.
    pub value: Spanned<Value>,
}

/// A selector slice of the file, parsed by gob-walk.
#[derive(Clone, Debug)]
pub struct Sel {
    /// The selector text exactly as written.
    pub text: String,
    /// Where the text is in the file.
    pub span: Span,
    /// The parse result; errors keep their file-coordinate spans.
    pub parsed: Result<Selector, Vec<SyntaxError>>,
}

impl PartialEq for Sel {
    fn eq(&self, other: &Self) -> bool {
        self.text == other.text
    }
}

impl Eq for Sel {}

/// A selector of `may ... at SEL`.
#[derive(Clone, PartialEq, Eq, Debug)]
pub struct May {
    /// The granted atom.
    pub atom: Atom,
    /// Constraining string arguments. When the grant names slots (`slots`), these are the
    /// canonical patterns the slots lower to, which every checker reads.
    pub args: Vec<Spanned<String>>,
    /// Named slots as written (`host="api.example.com", port=443`); empty for positional strings.
    pub slots: Vec<GrantSlot>,
    /// The `at` selector, if any.
    pub at: Option<Sel>,
    /// Trailing `because="..."` / `ticket="..."` attributes giving the grant's reason.
    pub attrs: Vec<KeyVal>,
}

/// One named slot of a grant argument list: `host="api.example.com"`, `port=443`, `port="*"`,
/// `host="*"`. The one spelling of a named argument is `NAME=VALUE` (LANGUAGE.md 7.1).
// frob:ticket 01M9ZXK665XDC0PHKZ00X4CCPM
#[derive(Clone, PartialEq, Eq, Debug)]
pub struct GrantSlot {
    /// The slot name (`host`, `port`).
    pub name: Ident,
    /// The value as written.
    pub value: crate::args::SlotArg,
    /// Where the value is.
    pub value_span: Span,
}

/// What a `forbid ATOM except ...` carves back out.
// frob:ticket 01M9XHHH47CX34S6PP86JCHZGD
#[derive(Clone, PartialEq, Eq, Debug)]
pub enum ForbidExcept {
    /// `except via SEL`: uses written inside the selected symbols stay allowed.
    Via(Sel),
    /// `except ATOM[(ARGS)]`: a narrower atom (and, when written, its literal arguments) stays allowed.
    Atom {
        /// The narrower atom.
        atom: Atom,
        /// Its constraining arguments, positional or named.
        args: Vec<ForbidArg>,
    },
}

/// One argument of `forbid ... except ATOM(ARGS)`: a string, or a named string `NAME="..."`.
// frob:ticket 01M9Y3MYD9R3H1GYDWVBH5Q5FE
#[derive(Clone, PartialEq, Eq, Debug)]
pub struct ForbidArg {
    /// The name of a named argument (`tmp` in `tmp="**"`); `None` for a positional string.
    pub name: Option<Ident>,
    /// The string value.
    pub value: Spanned<String>,
}

/// A `forbid ATOM [except ...] [at SEL];` clause (capabilities.md 8.1): removes authority and
/// overrides every `may`.
// frob:ticket 01M9XHHH47CX34S6PP86JCHZGD
#[derive(Clone, PartialEq, Eq, Debug)]
pub struct Forbid {
    /// The forbidden atom (or parent atom).
    pub atom: Atom,
    /// The `except` carve-out, if any.
    pub except: Option<ForbidExcept>,
    /// The `at` selector narrowing the forbid's scope, if any.
    pub at: Option<Sel>,
    /// Trailing `because="..."` / `ticket="..."` attributes.
    pub attrs: Vec<KeyVal>,
}

/// A `provides ATOM[(ARGS)] via SEL` clause: SEL is a capability boundary for the atom.
#[derive(Clone, PartialEq, Eq, Debug)]
pub struct Provides {
    /// The provided atom.
    pub atom: Atom,
    /// Constraining string arguments of the provided capability (canonical, see [`May::args`]).
    pub args: Vec<Spanned<String>>,
    /// Named slots as written; empty for positional strings.
    pub slots: Vec<GrantSlot>,
    /// The `via` selector naming the provider symbol.
    pub via: Sel,
    /// Trailing `because="..."` / `ticket="..."` attributes.
    pub attrs: Vec<KeyVal>,
}

impl May {
    /// The reason attribute `key` (`because` or `ticket`) when written with a non-blank string.
    pub fn reason(&self, key: &str) -> Option<&str> {
        self.attrs.iter().find_map(|kv| match &kv.value.value {
            Value::Str(s) if kv.key.text == key && !s.trim().is_empty() => Some(s.as_str()),
            _ => None,
        })
    }

    /// The raw `until=DATE` value, when written (frob:ticket 01M5XNNJTK08K3CB98MCT14W34).
    pub fn until(&self) -> Option<&KeyVal> {
        self.attrs.iter().find(|kv| kv.key.text == "until")
    }

    /// The `profile=` names (`profile=test` or `profile=[a,b]`); `None` when absent or malformed.
    pub fn profiles(&self) -> Option<Vec<String>> {
        let kv = self.attrs.iter().find(|kv| kv.key.text == "profile")?;
        match &kv.value.value {
            Value::Ident(n) => Some(vec![n.clone()]),
            Value::List(items) => items
                .iter()
                .map(|v| match v {
                    Value::Ident(n) => Some(n.clone()),
                    _ => None,
                })
                .collect(),
            _ => None,
        }
    }

    /// True when the grant states a reason (`because=` or `ticket=`, non-blank).
    pub fn has_reason(&self) -> bool {
        self.reason("because").is_some() || self.reason("ticket").is_some()
    }
}

/// A `callback PARAM bound ATOM {, ATOM} | none at SEL` clause: the declared effect bound of a
/// function-typed parameter (callback-bounds.md). A call through the parameter contributes exactly
/// the atoms to the function that makes the call; every creation site the checker can see must fit.
// frob:ticket 01MA47BVQD5JWEAD49N429W1R8
#[derive(Clone, PartialEq, Eq, Debug)]
pub struct Callback {
    /// The parameter's name.
    pub param: Ident,
    /// The bound's atoms; empty for `bound none` (the callback is pure).
    pub atoms: Vec<Atom>,
    /// The `at` selector naming the function (`PATH::FUNCTION`).
    pub at: Sel,
    /// Trailing `because="..."` / `ticket="..."` attributes giving the claim's reason.
    pub attrs: Vec<KeyVal>,
}

impl Callback {
    /// The reason attribute `key` when written with a non-blank string.
    pub fn reason(&self, key: &str) -> Option<&str> {
        self.attrs.iter().find_map(|kv| match &kv.value.value {
            Value::Str(s) if kv.key.text == key && !s.trim().is_empty() => Some(s.as_str()),
            _ => None,
        })
    }

    /// True when the bound states a reason (`because=` or `ticket=`, non-blank).
    pub fn has_reason(&self) -> bool {
        self.reason("because").is_some() || self.reason("ticket").is_some()
    }
}

/// An `exempt ATOM at SEL because="..."` clause of a template (grmb-spec 4.7).
///
/// `selector` and `because` are optional in the tree so a missing one is MDL008, not a syntax error.
#[derive(Clone, PartialEq, Eq, Debug)]
pub struct TemplateExcuse {
    /// The excused atom.
    pub atom: Atom,
    /// The `at` selector of the units the excuse covers, when written.
    pub selector: Option<Sel>,
    /// The `because` pairs (`because` is required).
    pub attrs: Vec<KeyVal>,
}

/// The two exception clause kinds (grmb-spec 7).
#[derive(Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Debug)]
pub enum ExcKind {
    /// `accept`
    Accept,
    /// `exempt` (rule form): permanent, so it takes no `until=` and no `ticket=`.
    Exempt,
}

impl ExcKind {
    /// The keyword.
    pub const fn keyword(self) -> &'static str {
        match self {
            Self::Accept => "accept",
            Self::Exempt => "exempt",
        }
    }
}

/// An exception clause or top-level exception.
#[derive(Clone, PartialEq, Eq, Debug)]
pub struct Exception {
    /// accept or exempt.
    pub kind: ExcKind,
    /// The rule id token.
    pub rule: Ident,
    /// `on REF`, if written.
    pub on: Option<RefPath>,
    /// The node references of `on C[X, Y]` (two) or `on C[X]` (one), naming one member of a `where` claim or of a
    /// one-variable family (claim-compaction.md 4.4, comptime.md CT5).
    pub member: Option<Vec<RefPath>>,
    /// The `key=value` attributes.
    pub attrs: Vec<KeyVal>,
}

impl Exception {
    /// The `on` target as written: `C`, `C[X]` or `C[X, Y]`.
    // frob:ticket 01MB9EGJ5QRTKTMDTMV0WG9WKN
    // frob:ticket 01MBAZN5Z3QJ7WXS9GKMZGNBV8
    #[must_use]
    pub fn on_written(&self) -> Option<String> {
        let on = self.on.as_ref()?;
        Some(match &self.member {
            Some(ends) => format!(
                "{}[{}]",
                on.written(),
                ends.iter()
                    .map(RefPath::written)
                    .collect::<Vec<_>>()
                    .join(", ")
            ),
            None => on.written(),
        })
    }
}

/// `versioning k=v ...`.
#[derive(Clone, PartialEq, Eq, Debug)]
pub struct Versioning {
    /// The pairs.
    pub attrs: Vec<KeyVal>,
}

// frob:ticket 01MBAZN5Z3QJ7WXS9GKMZGNBV8
/// What each member of a one-variable family says about its node.
#[derive(Clone, PartialEq, Eq, Debug)]
pub enum FamilyEnd {
    /// `uses ATOM`: no code the node owns uses the atom.
    Uses(Atom),
    /// `depends on REF`: no declared dependency path from the node to the fixed end `REF`.
    Depends(RefPath),
}

// frob:ticket 01MB9DQ8EEW8S9FEGP1E8R2HQ9
/// The comparison of a `where` claim (claim-compaction.md 4.1); `>` and `>=` are built in expression form (comptime.md 11.8).
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum CmpOp {
    /// `<`
    Lt,
    /// `<=`
    Le,
    /// `=`
    Eq,
    /// `!=`
    Ne,
    /// `>`
    Gt,
    /// `>=`
    Ge,
}

impl CmpOp {
    /// The spelling.
    pub const fn text(self) -> &'static str {
        match self {
            Self::Lt => "<",
            Self::Le => "<=",
            Self::Eq => "=",
            Self::Ne => "!=",
            Self::Gt => ">",
            Self::Ge => ">=",
        }
    }
}

// frob:ticket 01MBB4N4VCXQ86QY72GREHKBSY
/// The arithmetic of a `where` condition (types-quartzite.md 4.3).
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum ArithOp {
    /// `+`
    Add,
    /// `-`
    Sub,
    /// `*`
    Mul,
    /// `/`
    Div,
}

impl ArithOp {
    /// The spelling, which is also the `kind_op` operator.
    #[must_use]
    pub const fn symbol(self) -> char {
        match self {
            Self::Add => '+',
            Self::Sub => '-',
            Self::Mul => '*',
            Self::Div => '/',
        }
    }

    /// True for `*` and `/`, which bind tighter than `+` and `-`.
    #[must_use]
    pub const fn is_product(self) -> bool {
        matches!(self, Self::Mul | Self::Div)
    }
}

// frob:ticket 01MBASPG0AG43JNHT831WKPCW3
/// A condition of a `where` claim (comptime.md 2.4): `and`, `or`, `not`, comparisons, `in [..]`, `has attr K of V`, the
/// reflections `name of`, `namespace of`, `kind of`, `V is I`, `attr K of V`, and constants.
#[derive(Clone, PartialEq, Eq, Debug)]
pub struct WhereExpr {
    /// Where it is written.
    pub span: Span,
    /// What it is.
    pub kind: ExprKind,
}

/// The forms of a [`WhereExpr`].
#[derive(Clone, PartialEq, Eq, Debug)]
pub enum ExprKind {
    /// `L or R`.
    Or(Box<WhereExpr>, Box<WhereExpr>),
    /// `L and R`.
    And(Box<WhereExpr>, Box<WhereExpr>),
    /// `not E`.
    Not(Box<WhereExpr>),
    /// `L < R`, `L <= R`, `L = R`, `L != R`, `L > R`, `L >= R`.
    Cmp(CmpOp, Box<WhereExpr>, Box<WhereExpr>),
    /// `-E`: the negation of a number or a quantity (comptime.md 11.8).
    Neg(Box<WhereExpr>),
    /// `L + R`, `L - R`, `L * R`, `L / R` over numbers, quantities and dates (types-quartzite.md 4.3).
    Arith(ArithOp, Box<WhereExpr>, Box<WhereExpr>),
    /// `T in [A, B, ...]`.
    In(Box<WhereExpr>, Vec<WhereExpr>),
    /// `has attr K of V`.
    Has(Ident, Ident),
    /// `V is I`.
    Is(Ident, Ident),
    /// `attr K of V`.
    Attr(Ident, Ident),
    /// `name of V`: the last segment of the node's name.
    Name(Ident),
    /// `namespace of V`: the node's name without its last segment.
    Namespace(Ident),
    /// `kind of V`: the node's `kind`, or the empty string.
    Kind(Ident),
    /// A claim variable, or a parameter of the `fn` being written.
    Var(Ident),
    // frob:ticket 01MBB1R5XYCW3NFXEGQC49F4QC
    /// `NAME(ARG, ...)`: a call of a load-time `fn`.
    Call(Ident, Vec<WhereExpr>),
    // frob:ticket 01MBB6TY2956KY7W8NCEE8MA3W
    /// `some V: I where E` or `no V: I where E`: a quantifier over the implementers of `I`, in sorted order.
    Quant(Quant, Ident, Ident, Box<WhereExpr>),
    /// A node named by path.
    Ref(RefPath),
    /// A written constant.
    Lit(Value),
    /// `true` or `false`.
    Bool(bool),
}

// frob:ticket 01MBB6TY2956KY7W8NCEE8MA3W
/// The two quantifiers of an expression (comptime.md 2.4); `count` is not built.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Quant {
    /// `some V: I where E`: at least one implementer meets `E`.
    Some,
    /// `no V: I where E`: no implementer meets `E`.
    No,
}

impl Quant {
    /// The word as written.
    #[must_use]
    pub fn word(self) -> &'static str {
        match self {
            Self::Some => "some",
            Self::No => "no",
        }
    }
}

/// What a claim proposes.
#[derive(Clone, PartialEq, Eq, Debug)]
pub enum ClaimWhat {
    /// `never A flows to B;`: no data path from A to B.
    Noflow(RefPath, RefPath),
    /// `A flows to B;`: a data path from A to B.
    Reach(RefPath, RefPath),
    /// `never A depends on B;`: no declared dependency path from A to B.
    Depends(RefPath, RefPath),
    /// `A depends on B only via C[, D];`: every declared dependency path from A to B passes a mediator, and at least one path exists (flows-v2.md 5.3).
    DependsVia(RefPath, RefPath, Vec<RefPath>),
    // frob:ticket 01MB9DQ8EEW8S9FEGP1E8R2HQ9
    /// `never A depends on B where attr K of A <= attr K of B;` (or `flows to`): one claim over every ordered pair of
    /// distinct nodes that carry `attr K` and satisfy the comparison (claim-compaction.md 4.1). The check lowers it to one
    /// `never X rel Y` member per pair, named `C[X, Y]`.
    Where {
        /// `depends on` (true) or `flows to` (false).
        depends: bool,
        /// The subject variable `A`.
        subject: Ident,
        /// The object variable `B`.
        object: Ident,
        /// The attribute key compared.
        key: Ident,
        /// The comparison.
        cmp: CmpOp,
        /// The variable of the left term.
        lhs: Ident,
        /// The variable of the right term.
        rhs: Ident,
        /// The interface the subject variable is bound to, `A: I` (comptime.md 4); `None` is the unbound form (DECL015).
        subject_iface: Option<Ident>,
        /// The interface the object variable is bound to, `B: J`.
        object_iface: Option<Ident>,
        // frob:ticket 01MBASPG0AG43JNHT831WKPCW3
        /// The condition, when it is more than one comparison of one key (comptime.md 2.4, CT4); `None` is the single
        /// comparison the fields above hold. Then `key` is empty and `lhs` and `rhs` are the two variables.
        expr: Option<Box<WhereExpr>>,
    },
    // frob:ticket 01MBAZN5Z3QJ7WXS9GKMZGNBV8
    /// `never A: I uses ATOM [where EXPR];` or `never A: I depends on REF [where EXPR];` (comptime.md 2.5, CT5): a family
    /// over one variable. The members are the implementers of `I` for which the condition holds, one `never X uses ATOM`
    /// or `never X depends on REF` each, named `C[X]`.
    Family {
        /// The variable `A`.
        var: Ident,
        /// The interface the variable is bound to.
        iface: Ident,
        /// What every member says about its node.
        end: FamilyEnd,
        /// The condition, when written; it may name only `var`.
        expr: Option<Box<WhereExpr>>,
    },
    // frob:ticket 01MA5Q7EBJYZKEX23T5HQDM8HT
    /// `G survives A, B;` or `G survives all but A, B;`: the goal or scenario `G` is met while each unit is out (the exact form: while any unit but the listed ones is out) (design-guarantees.md 6).
    Survives {
        /// The goal or scenario the claim is about.
        subject: RefPath,
        /// `all but`: the list is the allowed losses, not the survived ones.
        all_but: bool,
        /// The outage units, as written; never empty.
        units: Vec<RefPath>,
    },
    /// `never NODE uses ATOM;`: no code the node owns uses `ATOM`, directly or transitively.
    Never {
        /// The node the claim is about.
        subject: RefPath,
        /// The capability atom no owned code may use.
        atom: Atom,
        /// The optional `(ARGS)` that narrow the claim to uses passing a matching argument.
        args: Vec<Spanned<String>>,
        /// Named slots as written; empty for positional strings.
        slots: Vec<GrantSlot>,
        /// `except via SEL`: uses written inside the selected symbols are the allowed route, and
        /// every other use refutes the claim (language-v2.md 3.3, slice L6).
        // frob:ticket 01MA5FD2PHKHJ16BG6P2KZ1ZSH
        except_via: Option<Sel>,
    },
    /// `assumed "STATEMENT" [on NODE] because= owner= until=;`: an owner assumes a sentence the kernel cannot decide (debt-forms.md 4.2).
    Assumed {
        /// The name of a system-level assumption, `assumed NAME "STATEMENT" ...;` (language-v3-exploration.md 3); `None` for the unnamed statement form.
        name: Option<Ident>,
        /// The assumed statement.
        statement: Spanned<String>,
        /// The node the statement is about; the whole model when absent.
        on: Option<RefPath>,
        /// The `because`, `owner` and `until` keys; a statement pins nothing, so `until` is required.
        attrs: Vec<KeyVal>,
    },
    /// `bound METRIC TARGET <= Q;`
    Bound {
        /// The metric name.
        metric: Ident,
        /// The node or flow the bound applies to.
        target: RefPath,
        /// The bound.
        limit: Quantity,
    },
}

/// `verified_by SEL;`, `evidence tests SEL;` or `evidence ref "S";`.
#[derive(Clone, PartialEq, Eq, Debug)]
pub enum Evidence {
    /// Test units written with the deprecated `evidence tests SEL;` spelling (MDL012).
    Tests(Sel),
    /// Test units written `verified_by SEL;`; the same meaning as [`Evidence::Tests`].
    VerifiedBy(Sel),
    /// A document anchor or code unit symref.
    Ref(Spanned<String>),
    /// `verified_by SEL for outage;` on a `double`: the fault case that makes the fake fail the way
    /// the real end does (design-guarantees.md 10, language-v2 L18).
    // frob:ticket 01MACVB571YM1F9SA4MYJS39PD
    Outage(Sel),
}

/// The mechanisms of a `link` (links.md 3.1): one row each in the adapter table.
// frob:ticket 01MAJ03C38V4WJJQPXNN8GG3Y7
pub const LINK_MECHANISMS: [&str; 12] = [
    "http", "rpc", "queue", "event", "db", "di", "reflect", "plugin", "codegen", "spawn", "ffi",
    "other",
];

/// What a `double` stands for (`stands_for X;`): a code unit, or a flow whose object end the double plays.
// frob:ticket 01MACVB571YM1F9SA4MYJS39PD
#[derive(Clone, PartialEq, Eq, Debug)]
pub enum StandsFor {
    /// A selector literal naming the real unit (a store double, evidence-foundations.md 6.2).
    Unit(Sel),
    /// The name of a flow.
    Flow(RefPath),
}

/// The vmodel link keywords (grmb-spec 4.5).
#[derive(Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Debug)]
pub enum LinkKind {
    /// `satisfies`
    Satisfies,
    /// `decides`
    Decides,
    /// `supersedes`
    Supersedes,
}

impl LinkKind {
    /// Every link kind.
    pub const ALL: [Self; 3] = [Self::Satisfies, Self::Decides, Self::Supersedes];

    /// The keyword.
    pub const fn keyword(self) -> &'static str {
        match self {
            Self::Satisfies => "satisfies",
            Self::Decides => "decides",
            Self::Supersedes => "supersedes",
        }
    }
}

/// A vmodel link clause.
#[derive(Clone, PartialEq, Eq, Debug)]
pub struct Link {
    /// Which link.
    pub kind: LinkKind,
    /// The target vmodel.
    pub target: RefPath,
    /// `because="..."` (required for `supersedes`).
    pub because: Option<Spanned<String>>,
}

/// The keys of a scalar quantity clause.
#[derive(Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Debug)]
pub enum QuantKey {
    /// `rate`
    Rate,
    /// `age`
    Age,
    /// `size`
    Size,
}

impl QuantKey {
    /// The keyword.
    pub const fn keyword(self) -> &'static str {
        match self {
            Self::Rate => "rate",
            Self::Age => "age",
            Self::Size => "size",
        }
    }
}

/// Every clause kind of every item (the parser is item-agnostic; MDL000 checks fit).
#[derive(Clone, PartialEq, Eq, Debug)]
pub enum ClauseKind {
    /// `alias NAME;`
    Alias(Ident),
    /// `renamed_from NAME;`
    RenamedFrom(Ident),
    /// `implements INTERFACE;` on a node: the node opts in to the interface (comptime.md 4.1).
    // frob:ticket 01MBAK7H2PZJG9H7VS5H9TF1R7
    Implements(Ident),
    /// `attr KEY [= VALUE];`
    Attr {
        /// The key.
        key: Ident,
        /// The value, if any.
        value: Option<Spanned<Value>>,
    },
    /// accept, defer, hotfix.
    Exception(Exception),
    /// `kind K;`
    Kind(Ident),
    /// `clearance L;`
    Clearance(Ident),
    /// `owns SEL;`
    Owns(Sel),
    /// `surface SEL;`
    Surface(Sel),
    /// `config SEL;` on a node: the infrastructure files that hold its allow rules (language-v2 L19).
    // frob:ticket 01MAD0CKDCFCNVZ7PWS0TD864E
    Config(Sel),
    /// `from SEL;` of a `link`: the unit that holds the gap site (links.md 4.1).
    // frob:ticket 01MAJ03C38V4WJJQPXNN8GG3Y7
    LinkFrom(Sel),
    /// `to SEL;` of a `link`: the unit the site reaches.
    // frob:ticket 01MAJ03C38V4WJJQPXNN8GG3Y7
    LinkTo(Sel),
    /// `key "K";` of a `link`: the value of the mechanism's key slot, for an end that does not extract.
    // frob:ticket 01MAJ03C38V4WJJQPXNN8GG3Y7
    LinkKey(Spanned<String>),
    /// `key "K";` on a node: the name a slot value may use to name the node (language-v2 L10, A8).
    // frob:ticket 01MA5F92GVH1B44K3XGR1RXK5R
    NodeKey(Spanned<String>),
    /// `unit SEL;` on a `double`: the fake's own code.
    // frob:ticket 01MACVB571YM1F9SA4MYJS39PD
    Unit(Sel),
    /// `stands_for X;` on a `double`.
    // frob:ticket 01MACVB571YM1F9SA4MYJS39PD
    StandsFor(StandsFor),
    /// `ships with N {, N};` on a node: one deployable with each named node, so no version skew
    /// between them and one outage unit (design-guarantees.md 8.2, language-v2 L13).
    // frob:ticket 01MA781YQY7G2FHJ3T72VK0NDP
    ShipsWith(Vec<RefPath>),
    /// `only PART {, PART};` on a flow: the selectors name the units of the object node the subject
    /// may touch (language-v2 L5); each `(slot=V, ...)` group names the part of a codeless object a
    /// flow grant may reach (language-v2 L10).
    Only(Vec<Sel>, Vec<Vec<GrantSlot>>),
    /// `may ...;`
    May(May),
    /// `callback PARAM bound ATOM[, ATOM] | none at SEL;`: the effect bound of a callback parameter.
    Callback(Callback),
    /// `never uses ATOM [except ...] [at SEL];`: the enclosing item never uses the atom.
    Forbid(Box<Forbid>),
    /// `use POLICY;` applies a named `policy` block's grants to the enclosing item.
    Use(Ident),
    /// `offers ATOM via SEL;`
    Provides(Provides),
    /// `exempt ATOM at SEL because="...";` (template only).
    Excuse(TemplateExcuse),
    /// `sends LABEL [contract NAME];`: the label of the payload that moves from a flow's subject to its object.
    Sends(FlowLabel),
    /// `returns LABEL [contract NAME];`: the label of the payload that moves from a flow's object to its subject.
    Returns(FlowLabel),
    /// `rate|age|size Q;`
    Quantity(QuantKey, Quantity),
    /// `offers retention = Q;` (`backup` false) or `offers retention(backup) = Q;` on a node: how long the
    /// node keeps what it is given, the `expires` answer of FLOW013 (language-v2 L15).
    // frob:ticket 01MA7EE2T7SXFP40FYB4CKTWQG
    Retention {
        /// True for the `(backup)` form: how long the node's backups keep it.
        backup: bool,
        /// The offered retention.
        quantity: Quantity,
    },
    /// `shape SEL;`
    Shape(Sel),
    /// `versioning k=v ...;`
    Versioning(Versioning),
    /// `noflow|reach|bound ...;`
    What(ClaimWhat),
    /// `assumed owner=.. review=.. because=..;`
    Assumed(Vec<KeyVal>),
    /// `evidence ...;`
    Evidence(Evidence),
    /// `ref "S";`
    Ref(Spanned<String>),
    /// A vmodel link.
    Link(Link),
    /// `version "X.Y.Z";` of a pack.
    Version(Spanned<String>),
    /// `digest "blake3:..";` of a pack.
    Digest(Spanned<String>),
    /// `critical;` on an artifact, claim, flow or contract: the obligation needs two kinds (evidence-strength.md 5).
    Critical,
    /// A production the grammar parses and prints but no rule reads yet: check.rs refuses it as
    /// MDL000 `not-built` naming the slice that builds it (language-v2.md 8, L3).
    // frob:ticket 01MA2CWSTF9S54ACTJQ2NV3EYB
    Unbuilt(Unbuilt),
    /// A syntax error that resynchronized at `;` or `}`.
    Hole(String),
}

/// A parsed production no rule reads yet (language-v2.md 8, slice L3).
// frob:ticket 01MA2CWSTF9S54ACTJQ2NV3EYB
#[derive(Clone, PartialEq, Eq, Debug)]
pub struct Unbuilt {
    /// The word the production starts with.
    pub word: &'static str,
    /// The slice of language-v2.md section 8 that builds it (`L5`), or a design page when no slice does.
    pub slice: &'static str,
    /// The canonical one-line text, no `;`: the tokens joined by the printer's single rule.
    pub text: String,
}

/// A clause with its identity for comment attachment.
#[derive(Clone, PartialEq, Eq, Debug)]
pub struct Clause {
    /// Unique id within the file (see [`Attachments`]).
    pub id: usize,
    /// The clause.
    pub kind: ClauseKind,
    /// The whole clause including `;`.
    pub span: Span,
}

/// The eight item kinds (grmb-spec 4).
#[derive(Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Debug)]
pub enum EntityKind {
    /// `node`
    Node,
    /// `flow`
    Flow,
    /// `contract`
    Contract,
    /// `claim`
    Claim,
    /// `artifact` or `decision` (evidence-strength.md 3); the internal kind keeps the old name.
    Vmodel,
    /// `boundary`
    Boundary,
    /// `pack`
    Pack,
    /// `template`
    Template,
    /// `policy` (a named, reusable bundle of grants a node applies with `use`).
    Policy,
    /// `double` (a test fake held to what it stands for; design-guarantees.md 10).
    // frob:ticket 01MACVB571YM1F9SA4MYJS39PD
    Double,
    /// `link` (an edge the call graph cannot see, declared and approved; links.md 4).
    // frob:ticket 01MAJ03C38V4WJJQPXNN8GG3Y7
    Link,
}

impl EntityKind {
    /// Every kind in canonical order (grmb-spec 9.3: node, flow, contract, claim, vmodel, boundary; pack first in files).
    pub const ALL: [Self; 11] = [
        Self::Node,
        Self::Flow,
        Self::Contract,
        Self::Claim,
        Self::Vmodel,
        Self::Boundary,
        Self::Pack,
        Self::Template,
        Self::Policy,
        Self::Double,
        Self::Link,
    ];

    /// The keyword and the U unit kind.
    pub const fn keyword(self) -> &'static str {
        match self {
            Self::Node => "node",
            Self::Flow => "flow",
            Self::Contract => "contract",
            Self::Claim => "claim",
            Self::Vmodel => "vmodel",
            Self::Boundary => "boundary",
            Self::Pack => "pack",
            Self::Template => "template",
            Self::Policy => "policy",
            Self::Double => "double",
            Self::Link => "link",
        }
    }

    /// The kind spelled by `kw`.
    ///
    /// `vmodel` is no head any more (its heads are `artifact` and `decision`), so it names no kind.
    pub fn from_keyword(kw: &str) -> Option<Self> {
        Self::ALL
            .into_iter()
            .find(|k| *k != Self::Vmodel && k.keyword() == kw)
    }
}

/// The verb of a flow head (language-v2.md 3.1). The subject always depends on the object.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum FlowVerb {
    /// `A calls B`: data moves both ways; `sends` and `returns` are both written.
    Calls,
    /// `A reads B`: data moves from B to A; `returns` is written, `sends` is not.
    Reads,
    /// `A writes B`: data moves from A to B; `sends` is written, `returns` is not.
    Writes,
}

impl FlowVerb {
    /// The verb as written.
    pub const fn keyword(self) -> &'static str {
        match self {
            Self::Calls => "calls",
            Self::Reads => "reads",
            Self::Writes => "writes",
        }
    }

    /// The verb spelled by `word`.
    pub fn from_keyword(word: &str) -> Option<Self> {
        [Self::Calls, Self::Reads, Self::Writes]
            .into_iter()
            .find(|v| v.keyword() == word)
    }

    /// True when a payload moves from the subject to the object.
    pub const fn sends(self) -> bool {
        matches!(self, Self::Calls | Self::Writes)
    }

    /// True when a payload moves from the object to the subject.
    pub const fn returns(self) -> bool {
        matches!(self, Self::Calls | Self::Reads)
    }
}

/// The label of one data direction of a flow, with the contract that shapes it.
#[derive(Clone, PartialEq, Eq, Debug)]
pub struct FlowLabel {
    /// The label of the payload.
    pub label: Ident,
    /// The contract the payload follows, when written.
    pub contract: Option<RefPath>,
}

/// The direction of a boundary.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Direction {
    /// `endorse` (trust lattice).
    Endorse,
    /// `declassify` (label lattice).
    Declassify,
}

impl Direction {
    /// The keyword.
    pub const fn keyword(self) -> &'static str {
        match self {
            Self::Endorse => "endorse",
            Self::Declassify => "declassify",
        }
    }
}

/// The header of an item beyond its name.
#[derive(Clone, PartialEq, Eq, Debug)]
pub enum Header {
    /// `: TRUST` of a node (absent is MDL008).
    Node {
        /// The trust level.
        trust: Option<Ident>,
    },
    /// `: A VERB B` of a flow (language-v2.md 3.1): the subject depends on the object.
    Flow {
        /// How the subject uses the object.
        verb: FlowVerb,
        /// The subject node reference: the side whose code names the other.
        from: RefPath,
        /// The object node reference.
        to: RefPath,
    },
    /// `endorse|declassify FLOW : A -> B [via SEL {, SEL}]` of a boundary.
    Boundary {
        /// The direction.
        direction: Direction,
        /// The flow acted on.
        flow: RefPath,
        /// `for sends` / `for returns`: the data direction of the flow the boundary acts on
        /// (language-v2.md 3, D2); parsed, refused as not built (slice L5).
        part: Option<Ident>,
        /// From element.
        from: Ident,
        /// To element.
        to: Ident,
        /// The written enforcer units (`via a, b`); empty when the enforcer is inferred.
        via: Vec<Sel>,
    },
    /// `: LEVEL` of an `artifact` (evidence-strength.md 3).
    Artifact {
        /// The level as written.
        level: Ident,
    },
    /// `: MECH` of a `link` (one of [`LINK_MECHANISMS`]).
    // frob:ticket 01MAJ03C38V4WJJQPXNN8GG3Y7
    Link {
        /// The mechanism as written.
        mechanism: Ident,
    },
    /// A `decision` has no header beyond its name.
    Decision,
    /// No header.
    None,
}

/// A declared item or an `extend` part of one.
#[derive(Clone, PartialEq, Eq, Debug)]
pub struct Entity {
    /// Unique id within the file.
    pub id: usize,
    /// The kind.
    pub kind: EntityKind,
    /// True for `extend`.
    pub extension: bool,
    /// The declared name (a reference path for `extend`).
    pub name: Ident,
    /// The `extend` target path (equals `name` for declarations).
    pub target: RefPath,
    /// The header.
    pub header: Header,
    /// The body clauses.
    pub clauses: Vec<Clause>,
    /// Whole item span.
    pub span: Span,
}

impl Entity {
    /// `artifact` or `decision` for a V-model item, from its head word; `None` for every other item.
    pub fn vmodel_kind(&self) -> Option<&'static str> {
        match self.header {
            Header::Artifact { .. } => Some("artifact"),
            Header::Decision => Some("decision"),
            _ => None,
        }
    }

    /// The level written in an `artifact` header.
    pub fn vmodel_level(&self) -> Option<&Ident> {
        match &self.header {
            Header::Artifact { level } => Some(level),
            _ => None,
        }
    }
}

/// An `include` item.
#[derive(Clone, PartialEq, Eq, Debug)]
pub struct Include {
    /// Unique id within the file.
    pub id: usize,
    /// The path as written (unescaped).
    pub path: Spanned<String>,
    /// The `as` mount prefix, if any.
    pub mount: Option<RefPath>,
    /// True when the include carries the `outside` marker (it may climb out of the directory).
    pub outside: bool,
    /// True when written with the deprecated `include` word instead of `use` (MDL012); fmt keeps it.
    pub spelled_include: bool,
    /// Whole item span.
    pub span: Span,
}

/// A top-level exception (`accept RULE on REF because="...";`).
#[derive(Clone, PartialEq, Eq, Debug)]
pub struct TopException {
    /// Unique id within the file.
    pub id: usize,
    /// The exception.
    pub exception: Exception,
    /// Whole item span.
    pub span: Span,
}

/// A trust-level capability ceiling (`ceiling foreign { never uses process.spawn, fs.write; }`).
// frob:ticket 01M5XNNJMSCGPFS84V3PZQKTNC
#[derive(Clone, PartialEq, Eq, Debug)]
pub struct Ceiling {
    /// Unique id within the file.
    pub id: usize,
    /// The trust level the ceiling is declared for (nodes at or below it are bound).
    pub level: Ident,
    /// The forbidden capability atoms (every `never uses` in the block).
    pub forbids: Vec<Atom>,
    /// Whole item span.
    pub span: Span,
}

/// A unit alias (`unit rps = req/s;`, `unit sprint = 14d;`): a model-file name for a unit
/// expression, with an optional exact scale (units rank 7).
// frob:ticket 01MA302KSVSXQW35E2VKP4QY4Q
#[derive(Clone, PartialEq, Eq, Debug)]
pub struct UnitAlias {
    /// Unique id within the file.
    pub id: usize,
    /// The alias name.
    pub name: Ident,
    /// The scale as written (`14` in `14d`), or `None` for a pure alias.
    pub number: Option<String>,
    /// The unit expression as written (`d`, `req/s`, `[KiB/(req*s)]`).
    pub unit: String,
    /// Whole item span.
    pub span: Span,
}

impl UnitAlias {
    /// The canonical spelling: `unit sprint = 14d;`, `unit rps = req/s;`.
    // frob:ticket 01MBAJ4NDGAH2G26F48E8951J9
    pub fn written(&self) -> String {
        let rhs = match &self.number {
            None => self.unit.clone(),
            Some(n) => crate::unit_expr::glue(n, &self.unit),
        };
        format!("unit {} = {rhs};", self.name.written())
    }
}

/// The declared type of an attr key (comptime.md 3.2).
// frob:ticket 01MBAH824487KEMWJR9PFTD2RV
#[derive(Clone, PartialEq, Eq, Debug)]
pub enum AttrType {
    /// `bool`: `true` or `false`.
    Bool,
    /// `int`: a whole number.
    Int,
    /// `number`: an exact decimal.
    Number,
    /// `str`: a quoted string.
    Str,
    /// `date`: a calendar date.
    Date,
    /// `flag`: the marker form with no value.
    Flag,
    /// `[UNIT]` or `[UNIT]<KIND>`: a quantity of that unit's dimension and, when written, its kind; the unit
    /// text keeps its brackets (`[s]`). The unit fixes dimension, never scale: `[s]` and `[ms]` are one type.
    // frob:ticket 01MBAZMRBQSVVDSN8Y082BGMNS
    Unit(String, Option<String>),
    /// `list<T>`.
    List(Box<AttrType>),
    /// `node`, `contract`, `flow` or `claim`: a reference that resolves to one.
    Ref(&'static str),
    /// `"a" | "b"`: a closed set of strings.
    OneOf(Vec<String>),
}

impl AttrType {
    /// The canonical spelling, as written in a `declare attr`.
    // frob:ticket 01MBAH824487KEMWJR9PFTD2RV
    // frob:ticket 01MBB7Z2D3KP23TXNTEA7DDKN3
    #[must_use]
    pub fn written(&self) -> String {
        match self {
            Self::Bool => "bool".to_owned(),
            Self::Int => "int".to_owned(),
            Self::Number => "number".to_owned(),
            Self::Str => "str".to_owned(),
            Self::Date => "date".to_owned(),
            Self::Flag => "flag".to_owned(),
            Self::Unit(u, None) => u.clone(),
            Self::Unit(u, Some(k)) => format!("{u}<{k}>"),
            Self::List(t) => format!("list<{}>", t.written()),
            Self::Ref(w) => (*w).to_owned(),
            Self::OneOf(v) => v
                .iter()
                .map(|s| format!("\"{s}\""))
                .collect::<Vec<_>>()
                .join(" | "),
        }
    }
}

/// One end of a declared range: a number, a date or a quantity, as written.
// frob:ticket 01MBAH824487KEMWJR9PFTD2RV
#[derive(Clone, PartialEq, Eq, Debug)]
pub struct RangeEnd {
    /// The number or date text.
    pub text: String,
    /// The unit text of a quantity end (`ms`, `[req/s]`), empty for a plain number or date.
    pub unit: String,
    /// Where the end is written.
    pub span: Span,
}

impl RangeEnd {
    /// The canonical spelling: a quantity is written with its unit glued on (`500ms`).
    // frob:ticket 01MBAH824487KEMWJR9PFTD2RV
    #[must_use]
    pub fn written(&self) -> String {
        format!("{}{}", self.text, self.unit)
    }
}

/// A declared range (`in 0..=8`, `in 1..`, `in ..=100`, `in 0..8`).
// frob:ticket 01MBAH824487KEMWJR9PFTD2RV
#[derive(Clone, PartialEq, Eq, Debug)]
pub struct AttrRange {
    /// The lower end, when written.
    pub lo: Option<RangeEnd>,
    /// The upper end, when written.
    pub hi: Option<RangeEnd>,
    /// True for `..=` (the upper end is inside); false for `..` (half-open, or no upper end).
    pub closed: bool,
}

impl AttrRange {
    /// The canonical spelling, for example `0..=8`.
    // frob:ticket 01MBAH824487KEMWJR9PFTD2RV
    #[must_use]
    pub fn written(&self) -> String {
        let lo = self.lo.as_ref().map(RangeEnd::written).unwrap_or_default();
        let hi = self.hi.as_ref().map(RangeEnd::written).unwrap_or_default();
        let dots = if self.closed { "..=" } else { ".." };
        format!("{lo}{dots}{hi}")
    }
}

/// A declared attr key (`declare attr layer: int in 0..=8;`): its type, and its range when one is written.
// frob:ticket 01MBAH824487KEMWJR9PFTD2RV
#[derive(Clone, PartialEq, Eq, Debug)]
pub struct DeclareAttr {
    /// Unique id within the file.
    pub id: usize,
    /// The key.
    pub key: Ident,
    /// The declared type.
    pub ty: AttrType,
    /// The declared range, when written.
    pub range: Option<AttrRange>,
    /// A representation written after a quantity type (`[s]<u32>`): UNIT016 refuses it.
    // frob:ticket 01MBAZMRBQSVVDSN8Y082BGMNS
    pub repr: Option<Repr>,
    /// Whole item span.
    pub span: Span,
}

/// A representation word written after a quantity type, kept so the checker can refuse it (UNIT016).
// frob:ticket 01MBAZMRBQSVVDSN8Y082BGMNS
#[derive(Clone, PartialEq, Eq, Debug)]
pub struct Repr {
    /// The word as written: `u32`, `f64`, `fixed`.
    pub word: String,
    /// Where it was written.
    pub span: Span,
}

impl DeclareAttr {
    /// The canonical spelling: `declare attr layer: int in 0..=8;`.
    // frob:ticket 01MBAH824487KEMWJR9PFTD2RV
    #[must_use]
    pub fn written(&self) -> String {
        let mut out = format!("declare attr {}: {}", self.key.written(), self.ty.written());
        if let Some(r) = &self.repr {
            out.push('<');
            out.push_str(&r.word);
            out.push('>');
        }
        if let Some(r) = &self.range {
            out.push_str(" in ");
            out.push_str(&r.written());
        }
        out.push(';');
        out
    }
}

/// One member of an interface: `attr KEY: TYPE [in RANGE];` or `optional attr KEY: TYPE [in RANGE];`.
// frob:ticket 01MBAK7H2PZJG9H7VS5H9TF1R7
#[derive(Clone, PartialEq, Eq, Debug)]
pub struct InterfaceMember {
    /// The key.
    pub key: Ident,
    /// The declared type.
    pub ty: AttrType,
    /// The declared range, when written.
    pub range: Option<AttrRange>,
    /// A representation written after a quantity type (`[s]<u32>`): UNIT016 refuses it.
    pub repr: Option<Repr>,
    /// True for `optional attr`: an implementer may leave the key out.
    pub optional: bool,
    /// The member's span.
    pub span: Span,
}

impl InterfaceMember {
    /// The canonical spelling: `attr layer: int in 0..=8;`.
    // frob:ticket 01MBAK7H2PZJG9H7VS5H9TF1R7
    // frob:ticket 01MBB7Z2D3KP23TXNTEA7DDKN3
    #[must_use]
    pub fn written(&self) -> String {
        let lead = if self.optional { "optional " } else { "" };
        let mut out = format!("{lead}attr {}: {}", self.key.written(), self.ty.written());
        if let Some(r) = &self.repr {
            out.push('<');
            out.push_str(&r.word);
            out.push('>');
        }
        if let Some(r) = &self.range {
            out.push_str(" in ");
            out.push_str(&r.written());
        }
        out.push(';');
        out
    }
}

/// `interface NAME [: SUPER {, SUPER}] { member* }` (comptime.md 4.1).
// frob:ticket 01MBAK7H2PZJG9H7VS5H9TF1R7
#[derive(Clone, PartialEq, Eq, Debug)]
pub struct InterfaceDecl {
    /// Unique id within the file.
    pub id: usize,
    /// The interface name.
    pub name: Ident,
    /// The interfaces it extends, as written.
    pub supers: Vec<Ident>,
    /// Its members, in source order.
    pub members: Vec<InterfaceMember>,
    /// Whole item span.
    pub span: Span,
}

impl InterfaceDecl {
    /// The head line: `interface regolith_crate : crate_node {`.
    // frob:ticket 01MBAK7H2PZJG9H7VS5H9TF1R7
    #[must_use]
    pub fn head(&self) -> String {
        let mut out = format!("interface {}", self.name.written());
        if !self.supers.is_empty() {
            let s: Vec<String> = self.supers.iter().map(Ident::written).collect();
            out.push_str(" : ");
            out.push_str(&s.join(", "));
        }
        out.push_str(" {");
        out
    }
}

/// The type of one `fn` parameter (comptime.md 2.4).
// frob:ticket 01MBB1R5XYCW3NFXEGQC49F4QC
#[derive(Clone, PartialEq, Eq, Debug)]
pub enum ParamTy {
    /// A value type: `int`, `str`, `[s]`, `node`, ...
    Type(AttrType),
    /// An interface name: a node that implements it.
    Iface(Ident),
    /// `key<T>`: the name of an attr declared with type `T`.
    Key(AttrType),
}

impl ParamTy {
    /// The canonical spelling.
    // frob:ticket 01MBB1R5XYCW3NFXEGQC49F4QC
    #[must_use]
    pub fn written(&self) -> String {
        match self {
            Self::Type(t) => t.written(),
            Self::Iface(i) => i.written(),
            Self::Key(t) => format!("key<{}>", t.written()),
        }
    }
}

/// One parameter of a `fn`: `name: TYPE`.
// frob:ticket 01MBB1R5XYCW3NFXEGQC49F4QC
#[derive(Clone, PartialEq, Eq, Debug)]
pub struct FnParam {
    /// The parameter name.
    pub name: Ident,
    /// Its declared type.
    pub ty: ParamTy,
    /// Where the parameter is written.
    pub span: Span,
}

/// `fn NAME(p: T, ...) -> T = EXPR;`: a load-time function (comptime.md 2.4).
// frob:ticket 01MBB1R5XYCW3NFXEGQC49F4QC
#[derive(Clone, PartialEq, Eq, Debug)]
pub struct FnDecl {
    /// Unique id within the file.
    pub id: usize,
    /// The function name.
    pub name: Ident,
    /// The parameters, in order.
    pub params: Vec<FnParam>,
    /// The declared result type.
    pub ret: AttrType,
    /// The body.
    pub body: WhereExpr,
    /// Whole item span.
    pub span: Span,
}

impl FnDecl {
    /// The signature: `below(a: crate_node, b: crate_node, k: key<int>)`.
    // frob:ticket 01MBB1R5XYCW3NFXEGQC49F4QC
    #[must_use]
    pub fn signature(&self) -> String {
        let ps: Vec<String> = self
            .params
            .iter()
            .map(|p| format!("{}: {}", p.name.written(), p.ty.written()))
            .collect();
        format!("{}({})", self.name.written(), ps.join(", "))
    }

    /// The canonical spelling: `fn low(n: crate_node) -> bool = attr layer of n <= 1;`.
    // frob:ticket 01MBB1R5XYCW3NFXEGQC49F4QC
    #[must_use]
    pub fn written(&self) -> String {
        format!(
            "fn {} -> {} = {};",
            self.signature(),
            self.ret.written(),
            self.body.written()
        )
    }
}

// frob:ticket 01MBB6TY2956KY7W8NCEE8MA3W
/// One piece of the message of a `fail` rule.
#[derive(Clone, PartialEq, Eq, Debug)]
pub enum MsgPart {
    /// Text as written (a doubled brace stands for one).
    Text(String),
    /// `{EXPR}`: the value of a term, printed.
    Expr(WhereExpr),
}

/// `fail "message {TERM}" when EXPR;`: an error the model author raises when the condition holds (comptime.md 2.4).
// frob:ticket 01MBB6TY2956KY7W8NCEE8MA3W
#[derive(Clone, PartialEq, Eq, Debug)]
pub struct FailDecl {
    /// Unique id within the file.
    pub id: usize,
    /// The message, cut at its `{...}` interpolations.
    pub message: Vec<MsgPart>,
    /// Where the message string is written.
    pub message_span: Span,
    /// The condition.
    pub cond: WhereExpr,
    /// Whole item span.
    pub span: Span,
}

impl FailDecl {
    /// The message with each interpolation as written, braces of the text doubled.
    // frob:ticket 01MBB6TY2956KY7W8NCEE8MA3W
    #[must_use]
    pub fn message_written(&self) -> String {
        let mut raw = String::new();
        for p in &self.message {
            match p {
                MsgPart::Text(t) => raw.push_str(&t.replace('{', "{{").replace('}', "}}")),
                MsgPart::Expr(e) => {
                    raw.push('{');
                    raw.push_str(&e.written());
                    raw.push('}');
                }
            }
        }
        crate::text::value_text(&Value::Str(raw))
    }

    /// The canonical spelling: `fail "too high: {n}" when some n: crate_node where attr layer of n < 0;`.
    // frob:ticket 01MBB6TY2956KY7W8NCEE8MA3W
    #[must_use]
    pub fn written(&self) -> String {
        format!(
            "fail {} when {};",
            self.message_written(),
            self.cond.written()
        )
    }
}

/// A file-level item.
#[derive(Clone, PartialEq, Eq, Debug)]
pub enum Item {
    /// `fail "message" when EXPR;`
    Fail(FailDecl),
    /// `fn NAME(params) -> TYPE = EXPR;`
    Fn(FnDecl),
    /// `interface NAME [: SUPERS] { members }`
    Interface(InterfaceDecl),
    /// `declare attr KEY: TYPE [in RANGE];`
    Declare(DeclareAttr),
    /// `unit NAME = [NUMBER] UNIT;`
    Unit(UnitAlias),
    /// `include "p" [as P] [outside];`
    Include(Include),
    /// A declared item or an extension.
    Entity(Box<Entity>),
    /// A top-level exception.
    Exception(TopException),
    /// A trust-level capability ceiling.
    Ceiling(Ceiling),
    /// A planning item (grmb-spec 11.1).
    Plan(Box<crate::plan::PlanItem>),
    /// An item-level syntax error.
    Hole {
        /// Unique id within the file.
        id: usize,
        /// The message.
        message: String,
        /// The skipped span.
        span: Span,
    },
}

impl Item {
    /// The item's whole span.
    pub fn span(&self) -> Span {
        match self {
            Self::Fail(f) => f.span,
            Self::Fn(f) => f.span,
            Self::Interface(i) => i.span,
            Self::Declare(d) => d.span,
            Self::Unit(u) => u.span,
            Self::Include(i) => i.span,
            Self::Entity(e) => e.span,
            Self::Exception(t) => t.span,
            Self::Ceiling(c) => c.span,
            Self::Plan(p) => p.span(),
            Self::Hole { span, .. } => *span,
        }
    }

    /// The comment-attachment id.
    pub fn id(&self) -> usize {
        match self {
            Self::Fail(f) => f.id,
            Self::Fn(f) => f.id,
            Self::Interface(i) => i.id,
            Self::Declare(d) => d.id,
            Self::Unit(u) => u.id,
            Self::Include(i) => i.id,
            Self::Entity(e) => e.id,
            Self::Exception(t) => t.id,
            Self::Ceiling(c) => c.id,
            Self::Plan(p) => p.id(),
            Self::Hole { id, .. } => *id,
        }
    }
}

/// Which statement a module declaration is.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum ModuleKind {
    /// `module X;` (the root file).
    Module,
    /// `part of X;` (an included file).
    PartOf,
}

/// `module X;` or `part of X;`.
#[derive(Clone, PartialEq, Eq, Debug)]
pub struct ModuleDecl {
    /// Unique id within the file.
    pub id: usize,
    /// Which statement.
    pub kind: ModuleKind,
    /// The model name.
    pub name: Ident,
    /// Whole statement span.
    pub span: Span,
}

/// The version header `grimble = "2";`.
#[derive(Clone, PartialEq, Eq, Debug)]
pub struct VersionHeader {
    /// The value string.
    pub value: String,
    /// Whole statement span.
    pub span: Span,
}

/// Why a file is not a normal parse.
#[derive(Clone, PartialEq, Eq, Debug)]
pub enum FileStatus {
    /// Read normally (holes may exist).
    Parsed,
    /// `opaque(reason)`: nothing was read (not UTF-8, BOM, NUL, bare CR).
    Opaque(&'static str),
    /// Refused whole: missing or unsupported version header (MDL007).
    Refused(&'static str),
}

/// Comment ids attached to targets by the rules of grmb-spec 8.1.
#[derive(Clone, PartialEq, Eq, Debug, Default)]
pub struct Attachments {
    /// Comment indices bound to the file module unit.
    pub file: Vec<usize>,
    /// Comment indices per target id.
    pub by_target: std::collections::BTreeMap<usize, Vec<usize>>,
}

impl Attachments {
    /// The comments bound to target `id`, in source order.
    pub fn of(&self, id: usize) -> &[usize] {
        self.by_target.get(&id).map_or(&[], Vec::as_slice)
    }
}

/// A parsed .grmb file.
#[derive(Clone, Debug)]
pub struct ParsedFile {
    /// Repo-relative path.
    pub path: String,
    /// The source text (empty for an opaque file).
    pub text: String,
    /// The raw bytes of an opaque file (the `opaque` payload); empty otherwise.
    pub raw: Vec<u8>,
    /// Size of the file in bytes.
    pub size: usize,
    /// How the file was read.
    pub status: FileStatus,
    /// The version header, if present.
    pub version: Option<VersionHeader>,
    /// `module` or `part of`.
    pub module: Option<ModuleDecl>,
    /// The items in source order.
    pub items: Vec<Item>,
    /// Every comment in source order.
    pub comments: Vec<Comment>,
    /// Comment bindings.
    pub attachments: Attachments,
    /// Syntax and lexical diagnostics.
    pub diags: Vec<Diagnostic>,
    /// Number of `hole` nodes (syntax errors that were resynchronized, plus lexical errors).
    pub holes: usize,
    /// Spans of lexical errors, each a `hole` in the U term.
    pub lex_holes: Vec<Span>,
}

impl ParsedFile {
    /// True when the file holds a `hole` or is opaque or refused (fmt must not rewrite it).
    pub fn is_damaged(&self) -> bool {
        self.holes > 0 || self.status != FileStatus::Parsed
    }
}
