//! Typed shape of the `gob.sibling/1` document and the generated `docs/schemas/sibling.json`
//! (docs/design/shared/sibling-contract.md section 3, docs/design/shared/charter.md section 2.6).
//!
//! The emitter-built parts ([`SiblingDocument`], [`FindingRow`], [`RuleRecord`], ...) serialize
//! through these structs, so the schema and the document share one definition. The rows a product
//! supplies as JSON (`entities`, `bindings`, `exceptions`, `fidelity`, `packs`) stay `Value` on the
//! emitting side and carry their typed row struct only for the schema (`schemars(with)`).
//! Field order is the emission order: `serde_json` keeps insertion order, so reordering a field
//! changes the bytes of every sibling document.

use schemars::{JsonSchema, SchemaGenerator, generate::SchemaSettings};
use serde::Serialize;
use serde_json::{Value, json};

/// Half-open byte range inside the file named by the owning record.
#[derive(Debug, Clone, Copy, Serialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct Range {
    /// Byte offset of the first byte.
    pub start: u32,
    /// Byte offset one past the last byte.
    pub end: u32,
}

/// Declared polarity of a rule (universal-model.md 4.2); serialized as the symbol.
#[derive(Debug, Clone, Copy, Serialize, JsonSchema)]
pub enum MarkOfPolarity {
    /// Positive.
    #[serde(rename = "P+")]
    Plus,
    /// Negative.
    #[serde(rename = "P-")]
    Minus,
    /// Zero.
    P0,
    /// Neutral.
    Pn,
    /// Conditional.
    Pc,
}

/// The `compute` object: the `[compute]` knobs with defaults materialized (what the digest hashes).
#[derive(Debug, Serialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct ComputeKnobs {
    /// `[compute] public_signatures`.
    pub public_signatures: String,
    /// `[compute] effects`.
    pub effects: String,
    /// `[compute] dynamic_calls`.
    pub dynamic_calls: String,
    /// `[compute] expansion_steps`.
    pub expansion_steps: u64,
    /// `[compute] normalization`.
    pub normalization: String,
    /// `[compute] notebook_order`.
    pub notebook_order: String,
}

/// Echo of the arguments the product honoured, so frob can verify its request was applied.
#[derive(Debug, Serialize, JsonSchema)]
#[serde(deny_unknown_fields)]
#[schemars(extend("required" = ["verb", "root", "ticket_scope", "base"]))]
pub struct Invocation {
    /// The verb that produced the document.
    #[schemars(extend("enum" = ["check"]))]
    pub verb: String,
    /// Repository root all paths are relative to; always `.`.
    #[schemars(extend("const" = "."))]
    pub root: String,
    /// The `--ticket-scope` paths the run honoured, or null when the run was unscoped.
    pub ticket_scope: Option<Vec<String>>,
    /// The `--base` ref the run diffed against, or null when no diff-scoped rule ran.
    pub base: Option<String>,
}

/// Run timing.
#[derive(Debug, Serialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct Timing {
    /// Wall time of the run in milliseconds.
    pub elapsed_ms: u64,
}

/// Per-rule subject counts; a rule that ran with zero subjects appears with `subjects_examined` 0.
#[derive(Debug, Serialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct RuleRecord {
    /// Rule id.
    pub rule: String,
    /// Declared polarity.
    pub polarity: MarkOfPolarity,
    /// Subjects examined across the whole run.
    pub subjects_examined: u64,
    /// Live findings of this rule.
    pub findings: u64,
    /// Suppressed findings of this rule.
    pub suppressed: u64,
    /// Unresolved sites of this rule.
    pub unresolved: u64,
}

/// A finding as the landed record plus the sibling's extras.
#[derive(Debug, Serialize, JsonSchema)]
#[schemars(extend(
    "unevaluatedProperties" = false,
    "required" = ["rule", "slug", "severity", "file", "line", "column", "message", "fingerprint", "fix", "required", "polarity", "subjects_examined", "reason", "maybe", "anchor", "entity", "remedy", "range"],
    "if" = {"properties": {"severity": {"const": "unresolved"}}, "required": ["severity"]},
    "then" = {"properties": {"reason": {"type": "string"}}},
    "else" = {"properties": {
        "maybe": {"maxItems": 0}, "reason": {"type": "null"}, "required": {"type": "null"}
    }},
))]
pub struct FindingRow {
    /// The landed finding record.
    #[serde(flatten)]
    pub record: gob_diagnostics::FindingRecord,
    /// Declared polarity of the rule (universal-model.md 4.2).
    pub polarity: MarkOfPolarity,
    /// Subjects the rule examined in the scope this finding rolls up; zero only with a vacuous Unresolved.
    pub subjects_examined: u64,
    /// Unresolved reason code (kebab-case such as `vacuous`, `fidelity`); null unless severity is unresolved.
    #[schemars(regex(pattern = "^[a-z][a-z0-9-]*$"))]
    pub reason: Option<String>,
    /// For Unresolved on P+ rules: the maybe-set `hi` minus `lo`; empty otherwise.
    pub maybe: Vec<String>,
    /// Logical location such as `node/cli/owns[0]`, or null for a code location.
    #[schemars(regex(pattern = "^[a-z]+/[A-Za-z0-9_.:/\\[\\]-]+$"))]
    pub anchor: Option<String>,
    /// The `kind/name` of the entity the finding concerns, or null.
    #[schemars(regex(pattern = "^[a-z]+/[A-Za-z0-9_.:/\\[\\]-]+$"))]
    pub entity: Option<String>,
    /// The exact corrected command or edit, when one exists.
    pub remedy: Option<String>,
    /// Byte range of the span in `file`, or null.
    pub range: Option<Range>,
}

/// A finding parked by an exception.
#[derive(Debug, Serialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct SuppressedFinding {
    /// The finding as it would have been reported.
    pub finding: FindingRow,
    /// The `id` of the exception record that suppressed it.
    pub exception: String,
}

/// The `packs` array and its digest; both or neither are emitted.
#[derive(Debug, Serialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct PackRef {
    /// Pack id, `<namespace>/<name>`.
    pub name: String,
    /// Semantic version of the pack.
    pub version: String,
    /// Pack digest of packs-and-plugins.md 2.5.
    #[schemars(regex(pattern = "^blake3:[0-9a-f]{64}$"))]
    pub digest: String,
}

/// The data payload of `<product> check --json`.
#[derive(Debug, Serialize, JsonSchema)]
#[serde(deny_unknown_fields)]
#[schemars(extend("dependentRequired" = {"packs": ["packs_digest"], "packs_digest": ["packs"]}))]
pub struct SiblingDocument {
    /// Contract name and major.
    #[schemars(extend("const" = "gob.sibling/1"))]
    pub schema_version: String,
    /// Producing product.
    #[schemars(extend("enum" = ["grimble", "crunk"]))]
    pub product: String,
    /// Semantic version of the producing binary.
    pub product_version: String,
    /// Short git sha the producing binary was built from; omitted when the build had none.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub build_id: Option<String>,
    /// blake3 of the canonical JSON of the `compute` object.
    #[schemars(regex(pattern = "^blake3:[0-9a-f]{64}$"))]
    pub compute_digest: String,
    /// The `[compute]` knobs with defaults materialized; what the digest hashes.
    #[schemars(with = "ComputeKnobs")]
    pub compute: Value,
    /// Echo of the arguments the product honoured.
    pub invocation: Invocation,
    /// One entry per language the run saw, sorted by language id.
    #[schemars(with = "Vec<Fidelity>")]
    pub fidelity: Vec<Value>,
    /// One entry per rule that ran, sorted by rule id.
    pub rules: Vec<RuleRecord>,
    /// Live findings, sorted by file, line, rule.
    pub findings: Vec<FindingRow>,
    /// Findings parked by an exception.
    pub suppressed: Vec<SuppressedFinding>,
    /// Every parsed exception, including those suppressing nothing.
    #[schemars(with = "Vec<ExceptionRecord>")]
    pub exceptions: Vec<Value>,
    /// Model entities; empty for a product with no model.
    #[schemars(with = "Vec<Entity>")]
    pub entities: Vec<Value>,
    /// Rows of B; empty for a product with no model.
    #[schemars(with = "Vec<Binding>")]
    pub bindings: Vec<Value>,
    /// Run timing.
    pub timing: Timing,
    /// Enabled data packs used by the run, sorted by name; omitted by products without packs.
    #[serde(skip_serializing_if = "Option::is_none")]
    #[schemars(with = "Option<Vec<PackRef>>")]
    pub packs: Option<Vec<Value>>,
    /// blake3 of the canonical JSON of the `packs` array; present exactly when `packs` is.
    #[serde(skip_serializing_if = "Option::is_none")]
    #[schemars(regex(pattern = "^blake3:[0-9a-f]{64}$"))]
    pub packs_digest: Option<String>,
    /// Matrix-build template excuses in force (grmb-spec 4.7), sorted by `(template, atom)`; omitted by products without templates.
    #[serde(skip_serializing_if = "Option::is_none")]
    #[schemars(with = "Option<Vec<TemplateExcuseRow>>")]
    pub template_excuses: Option<Vec<Value>>,
    /// Rules a tiered run left undecided; omitted by products without tiers.
    #[serde(skip_serializing_if = "Option::is_none")]
    #[schemars(with = "Option<NotRunSection>")]
    pub not_run: Option<Value>,
    /// Policy weakened from outside the model (a `[packs.severity]` demotion, a `[check] exclude` hitting owned files, a selected profile), one sentence each; omitted when nothing is weakened.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub weakened_by_config: Option<Vec<String>>,
}

/// One rule a tiered run left undecided (an entry of `not_run.rules`).
#[derive(Debug, Serialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct NotRunRow {
    /// Rule id.
    pub rule: String,
    /// Family prefix.
    pub family: String,
    /// The tier the rule declares (`T0` to `T4`).
    #[schemars(regex(pattern = "^T[0-4]$"))]
    pub tier: String,
    /// The tier the run went up to (`T0` to `T4`).
    #[schemars(regex(pattern = "^T[0-4]$"))]
    pub ran_to: String,
    /// `not_run`, or `unresolved` for a `must_measure` rule.
    #[schemars(extend("enum" = ["not_run", "unresolved"]))]
    pub status: String,
    /// One line on why.
    pub reason: String,
}

/// The `not_run` section: the tier a run went up to and the rules above it.
#[derive(Debug, Serialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct NotRunSection {
    /// The tier the run went up to (`T0` to `T4`).
    #[schemars(regex(pattern = "^T[0-4]$"))]
    pub tier: String,
    /// The rules above the tier, sorted by rule id.
    pub rules: Vec<NotRunRow>,
}

/// One entry of `template_excuses`.
#[derive(Debug, Serialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct TemplateExcuseRow {
    /// Template name.
    pub template: String,
    /// The excused atom as written.
    pub atom: String,
    /// The `for` selector as written.
    pub selector: String,
    /// The reason, verbatim.
    pub because: String,
    /// `pack:NAME@VERSION` or `model:TEMPLATE`.
    pub source: String,
}

/// Detector answer for one atom in one language: `typed` and `lexical` are precisions, `none` is
/// no detector (unknown), `not_applicable` is declared impossible.
#[derive(Debug, Serialize, JsonSchema)]
#[serde(rename_all = "snake_case")]
pub enum Capability {
    /// Typed detector.
    Typed,
    /// Lexical detector.
    Lexical,
    /// No detector.
    None,
    /// Declared impossible.
    NotApplicable,
}

/// Fidelity level of universal-model.md 3.3.
#[derive(Debug, Serialize, JsonSchema)]
pub enum Level {
    /// Opaque.
    F0,
    /// Lexical.
    F1,
    /// Structural.
    F2,
    /// Typed.
    F3,
    /// Full.
    F4,
}

/// Fidelity of one language: level, capability precisions and the rules that do not apply.
#[derive(Debug, Serialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct Fidelity {
    /// Language id as in the adapter registry.
    pub language: String,
    /// Adapter id.
    pub adapter: String,
    /// Adapter version.
    pub adapter_version: String,
    /// Fidelity level of universal-model.md 3.3.
    pub level: Level,
    /// Detector answer per capability atom, keyed by pack-qualified atom id.
    pub capabilities: std::collections::BTreeMap<String, Capability>,
    /// Rules whose whole scope is `NotApplicable` in this language (listed once, never findings).
    pub not_applicable_rules: Vec<String>,
}

/// Exception kind (docs/design/shared/rules.md section 10.1).
#[derive(Debug, Serialize, JsonSchema)]
#[serde(rename_all = "lowercase")]
pub enum ExceptionKind {
    /// Accepted.
    Accept,
    /// Deferred.
    Defer,
    /// Hotfix.
    Hotfix,
    /// Baseline pool key.
    Baseline,
}

/// Exit state: `unresolved_exit` whenever `ticket` is set (only frob evaluates ticket-bound exits).
#[derive(Debug, Serialize, JsonSchema)]
#[serde(rename_all = "snake_case")]
pub enum ExitState {
    /// Evaluated by the product.
    Evaluated,
    /// Left to frob.
    UnresolvedExit,
}

/// Outcome of the exits the product itself evaluated (date, digest, staleness).
#[derive(Debug, Serialize, JsonSchema)]
#[serde(rename_all = "lowercase")]
pub enum ExceptionStatus {
    /// In force.
    Active,
    /// Past its digest.
    Stale,
    /// Needs reattestation.
    Reattest,
    /// Date passed.
    Expired,
}

/// One parsed exception, whether or not it currently suppresses a finding.
#[derive(Debug, Serialize, JsonSchema)]
#[serde(deny_unknown_fields)]
#[schemars(extend("required" = ["id", "kind", "rule", "on", "file", "line", "because", "until", "ticket", "exit_state", "status", "suppresses"], "allOf" = [
    {
        "if": {"properties": {"ticket": {"type": "string"}}, "required": ["ticket"]},
        "then": {"properties": {"exit_state": {"const": "unresolved_exit"}}},
        "else": {"properties": {"exit_state": {"const": "evaluated"}}},
    },
]))]
pub struct ExceptionRecord {
    /// Stable id: lowercase hex of the hash of kind, rule and site.
    #[schemars(regex(pattern = "^[0-9a-f]{16,64}$"))]
    pub id: String,
    /// Exception kind (docs/design/shared/rules.md section 10.1).
    pub kind: ExceptionKind,
    /// The excepted rule id.
    pub rule: String,
    /// Anchor, symref or glob the exception applies to.
    pub on: String,
    /// Repository-relative file holding the exception, or null for a baseline pool key.
    pub file: Option<String>,
    /// 1-based line of the exception, or null.
    pub line: Option<u32>,
    /// The reason text, verbatim.
    pub because: String,
    /// ISO date `YYYY-MM-DD` of the optional date exit, or null.
    #[schemars(regex(pattern = "^[0-9]{4}-[0-9]{2}-[0-9]{2}$"))]
    pub until: Option<String>,
    /// The `ticket=` value, verbatim and opaque: the sibling never resolves it.
    pub ticket: Option<String>,
    /// The `reason=` code (one of the shared unknown codes) of an `accept` that vouches for an Unresolved finding, or null; only such an accept may park one (EXC016).
    pub reason: Option<String>,
    /// Exit state of the exception.
    pub exit_state: ExitState,
    /// Outcome of the exits the product itself evaluated, or null when none was evaluated.
    pub status: Option<ExceptionStatus>,
    /// Number of findings this exception suppressed in this run.
    pub suppresses: u32,
}

/// Entity kind.
#[derive(Debug, Serialize, JsonSchema)]
#[serde(rename_all = "lowercase")]
pub enum EntityKind {
    /// A node.
    Node,
    /// A flow.
    Flow,
    /// A contract.
    Contract,
    /// A claim.
    Claim,
    /// A vmodel.
    Vmodel,
    /// A boundary.
    Boundary,
    /// A pack.
    Pack,
    /// A planning system (docs/design/grimble/grmb-spec.md section 11.2).
    System,
    /// A planning actor.
    Actor,
    /// A planning goal.
    Goal,
    /// A planning step.
    Step,
    /// A planning scenario.
    Scenario,
    /// A planning impl.
    Impl,
    /// A planning page.
    Page,
}

/// Planning status of an entity (docs/design/grimble/planning-semantics.md section 12.8), ordered `declared < bound < covered`.
#[derive(Debug, Serialize, JsonSchema)]
#[serde(rename_all = "lowercase")]
pub enum PlanStatus {
    /// Nothing resolved yet.
    Declared,
    /// Realization resolves.
    Bound,
    /// Evidence selectors resolve too; grimble never runs tests, so this is not a pass.
    Covered,
}

/// Rollup counts of planning statuses under one entity.
#[derive(Debug, Serialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct Rollup {
    /// Count at `declared`.
    pub declared: u32,
    /// Count at `bound`.
    pub bound: u32,
    /// Count at `covered`.
    pub covered: u32,
}

/// A frob directive attached to an entity by the position rule of grmb-spec 8.1.
#[derive(Debug, Serialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct Directive {
    /// Only `frob:` directives are handed over; grimble consumes its own.
    #[schemars(extend("enum" = ["frob"]))]
    pub namespace: String,
    /// Directive verb such as `ticket`, `doc`, `tests`.
    pub verb: String,
    /// Raw argument text after the verb, for frob's own directive parser.
    pub args: String,
    /// 1-based line of the comment.
    pub line: u32,
    /// Byte range of the comment.
    pub range: Range,
}

/// A model entity with its span, facet digests and attached frob directives.
#[derive(Debug, Serialize, JsonSchema)]
#[serde(deny_unknown_fields)]
#[schemars(extend("required" = ["anchor", "kind", "name", "module", "file", "line", "range", "body_digest", "doc_digest", "digest_scheme", "renamed_from", "directives"]))]
pub struct Entity {
    /// `kind/full-name`, the `design:` link target.
    #[schemars(regex(pattern = "^[a-z]+/[A-Za-z0-9_.:/\\[\\]-]+$"))]
    pub anchor: String,
    /// Entity kind.
    pub kind: EntityKind,
    /// Full name including namespace prefixes.
    pub name: String,
    /// The model module name.
    pub module: String,
    /// Repository-relative path of the declaring .grmb file.
    pub file: String,
    /// 1-based line of the declaration.
    pub line: u32,
    /// Byte range of the declaration.
    pub range: Range,
    /// Body facet digest, or null when unavailable.
    #[schemars(regex(pattern = "^blake3:[0-9a-f]{64}$"))]
    pub body_digest: Option<String>,
    /// Doc facet digest, or null when unavailable.
    #[schemars(regex(pattern = "^blake3:[0-9a-f]{64}$"))]
    pub doc_digest: Option<String>,
    /// Digest scheme version of the two digests.
    pub digest_scheme: u32,
    /// Transitional names (grmb-spec 4), so old `design:` links still resolve.
    pub renamed_from: Vec<String>,
    /// frob directives attached to this entity.
    pub directives: Vec<Directive>,
    /// Planning status from the `lo` of selector answers; planning entities only.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub status: Option<PlanStatus>,
    /// Planning status from the `hi` of selector answers; planning entities only.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub status_hi: Option<PlanStatus>,
    /// V-model level of the entity (docs/design/grimble/grmb-spec.md section 17.1), or null when it has none.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub level: Option<String>,
    /// Anchor of the owning system, for planning entities.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub system: Option<String>,
    /// Kind-specific planning payload (docs/design/grimble/grmb-spec.md section 17.1).
    #[serde(skip_serializing_if = "Option::is_none")]
    pub plan: Option<serde_json::Map<String, Value>>,
    /// Rollup counts for goals, scenarios and systems.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub rollup: Option<Rollup>,
    /// Files the entity's `realization` and `verified_by` clauses name by a literal selector (frob seeds a ticket scope from them); planning entities only.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub files: Option<Vec<String>>,
}

/// Role of a binding row (binding.md 1.2).
#[derive(Debug, Serialize, JsonSchema)]
#[serde(rename_all = "lowercase")]
pub enum Role {
    /// Owns.
    Owns,
    /// Producer.
    Producer,
    /// Consumer.
    Consumer,
    /// Shape.
    Shape,
    /// Runnable.
    Runnable,
    /// Ref.
    Ref,
    /// Evidence.
    Evidence,
    /// A planning realization clause.
    Realization,
    /// A planning `verified_by` clause.
    #[serde(rename = "verified_by")]
    VerifiedBy,
}

/// Status of a binding row.
#[derive(Debug, Serialize, JsonSchema)]
#[serde(rename_all = "lowercase")]
pub enum BindingStatus {
    /// Must.
    Must,
    /// May.
    May,
    /// Unknown.
    Unknown,
}

/// A row of the relation B, projected for display.
#[derive(Debug, Serialize, JsonSchema)]
#[serde(deny_unknown_fields)]
#[schemars(extend("required" = ["entity", "role", "identity", "rank", "status", "anchor", "reason"]))]
pub struct Binding {
    /// Anchor of the entity.
    #[schemars(regex(pattern = "^[a-z]+/[A-Za-z0-9_.:/\\[\\]-]+$"))]
    pub entity: String,
    /// Role (binding.md 1.2).
    pub role: Role,
    /// Symref of the bound identity, or null for the hidden remainder of rank 4.
    pub identity: Option<String>,
    /// Source rank (docs/design/grimble/binding.md section 2).
    #[schemars(range(min = 1, max = 4))]
    pub rank: u8,
    /// Status of the row.
    pub status: BindingStatus,
    /// Clause anchor or directive site that gave the row.
    pub anchor: Option<String>,
    /// Residual reason code for rank 4 rows, null otherwise.
    #[schemars(regex(pattern = "^[a-z][a-z0-9-]*$"))]
    pub reason: Option<String>,
    /// Realization clause kind (`ui`, `handler`, ...), for `realization` rows only.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub realization_kind: Option<String>,
}

/// Edge kind of the graph export.
#[derive(Debug, Serialize, JsonSchema)]
#[serde(rename_all = "snake_case")]
pub enum EdgeKind {
    /// Flow.
    Flow,
    /// Claim operand.
    ClaimOperand,
    /// V-model link.
    VmodelLink,
    /// Include.
    Include,
    /// Extend.
    Extend,
    /// Scenario realizes a goal.
    Realizes,
    /// Goal requires a goal.
    Requires,
    /// Goal refines a goal.
    Refines,
    /// Step succession inside a scenario chain.
    Succ,
    /// Scenario invokes a step.
    Invokes,
    /// Impl implements a step.
    ImplOf,
    /// Impl is scoped to a scenario.
    ImplFor,
    /// Impl requires a page.
    OnPage,
    /// Page navigation.
    Navigates,
    /// Actor or impl lives in a node.
    InNode,
}

/// One planning obligation (docs/design/grimble/grmb-spec.md section 16.2).
#[derive(Debug, Serialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct Obligation {
    /// PLAN rule id.
    pub rule: String,
    /// Obligation kind such as `unbound_impl`.
    pub kind: String,
    /// Anchor the obligation concerns.
    pub anchor: String,
    /// One line of detail.
    pub detail: String,
}

/// A model edge for the graph export.
#[derive(Debug, Serialize, JsonSchema)]
#[serde(deny_unknown_fields)]
#[schemars(extend("required" = ["kind", "from", "to", "anchor", "contract"]))]
pub struct Edge {
    /// Edge kind.
    pub kind: EdgeKind,
    /// Anchor of the source entity or file.
    pub from: String,
    /// Anchor of the target entity or file.
    pub to: String,
    /// Clause anchor the edge was declared at.
    pub anchor: Option<String>,
    /// Anchor of the flow's contract, for `flow` edges.
    pub contract: Option<String>,
    /// The scenario a `succ` edge belongs to; omitted for every other kind.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub scenario: Option<String>,
}

/// The data payload of `grimble graph show --json`.
#[derive(Debug, Serialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct GraphDocument {
    /// Graph contract name and major.
    #[schemars(extend("const" = "grimble.graph/1"))]
    pub schema_version: String,
    /// Always grimble.
    #[schemars(extend("const" = "grimble"))]
    pub product: String,
    /// Semantic version of the producing binary.
    pub product_version: String,
    /// As in `SiblingDocument`.
    #[schemars(regex(pattern = "^blake3:[0-9a-f]{64}$"))]
    pub compute_digest: String,
    /// The model module name.
    pub module: String,
    /// Same records as SiblingDocument.entities.
    pub entities: Vec<Entity>,
    /// Same records as SiblingDocument.bindings.
    pub bindings: Vec<Binding>,
    /// Model edges.
    pub edges: Vec<Edge>,
    /// Planning obligations sorted by anchor; omitted for a model with no planning.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub obligations: Option<Vec<Obligation>>,
}

/// The strict schema of `<product> check --json` and `graph show --json` stdout.
///
/// The envelope wrapper (`SiblingOutput`) is fixed text; the two payload documents and every row
/// type come from the derives above.
pub fn schema() -> Value {
    let mut generator = SchemaGenerator::new(SchemaSettings::draft2020_12());
    let sibling = generator.subschema_for::<SiblingDocument>();
    let graph = generator.subschema_for::<GraphDocument>();
    let to = |s: schemars::Schema| serde_json::to_value(s).unwrap_or(Value::Null);
    let defs_value = Value::Object(generator.take_definitions(true));
    json!({
        "$schema": "https://json-schema.org/draft/2020-12/schema",
        "title": "SiblingOutput",
        "description": "Stdout of a sibling product's `check --json` or `graph show --json`: the envelope with the sibling document as `data`.",
        "type": "object",
        "required": ["already", "data", "error", "findings", "ok", "schema_version", "verb", "warnings"],
        "properties": {
            "already": {"type": "boolean", "description": "Always false for a read-only verb."},
            "data": {
                "description": "The verb payload; null only when ok is false.",
                "oneOf": [to(sibling), to(graph), {"type": "null"}],
            },
            "error": {
                "description": "Error body when ok is false.",
                "anyOf": [{"$ref": "envelope.json#/$defs/EnvelopeError"}, {"type": "null"}],
            },
            "findings": {
                "type": "array", "maxItems": 0,
                "description": "Always empty: the document's own `findings` is authoritative.",
            },
            "ok": {
                "type": "boolean",
                "description": "True when the product ran to completion; findings do not make it false.",
            },
            "schema_version": {"const": 1, "description": "Envelope layout version."},
            "verb": {"type": "string", "description": "Dotted verb path, `check` or `graph show`."},
            "warnings": {"type": "array", "items": {"type": "string"}, "description": "Non-fatal notices."},
        },
        "if": {"properties": {"ok": {"const": true}}, "required": ["ok"]},
        "then": {"properties": {"data": {"type": "object"}, "error": {"type": "null"}}},
        "else": {"properties": {"data": {"type": "null"}, "error": {"type": "object"}}},
        "$defs": defs_value,
    })
}

gob_config::inventory::submit! {
    gob_config::ArtifactEntry {
        path: "docs/schemas/sibling.json",
        family: gob_config::ArtifactFamily::Schemas,
        render: || gob_config::ArtifactBody::Json(schema()),
    }
}
