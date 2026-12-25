# 05. Unification with grimble lang and the standard checks

> **Status:** draft | **Owner:** grimble | **Decisions:** none | **Audience:** contributor

Interpretation note: "grimble lang" is read here as GRL plus the model-level constraints that the grimble families
(SYS, CAP, FLOW, MDL, UNIT, PLAN, VMOD, links) enforce today in Rust. The goal is one rule language, not two: a
grimble constraint is a GRL rule over a model catalog. If the owner meant a separate model-description language
(the `.grmb` surface), that is a different question; see the open questions in the README.

## 1. What the families need

The mapping table (chapter 05a) classifies all 430 standard rules: 236 expressible with relations that exist or are
planned by the expressivity audit, 132 needing a named primitive, 62 inherently procedural. This section covers the
model families.

| family | rules | needs | status |
|---|---|---|---|
| SYS | 15 | artifact, unit, node, ownership relations; stage-emitted facts for SYS002/003/010-014 | SYS001 expressible once model relations are typed (audit D6) |
| CAP | few | the `cell` relation (observed, granted, excused) | exists as engine relation; side relation inside quantifiers (audit D2) |
| FLOW | 19 | flow edges, labels, clearances, declassify boundaries, ships-with, signatures | needs lattice sorts, `AVOIDING`, signature relation |
| MDL | 35 | model graph, selectors, parse-time facts | mostly TABLE; MDL010 needs global selector satisfiability |
| UNIT | 8 | dimensioned quantities | needs `Q[dim]` sorts and NUM |
| PLAN | 25 | plan, evidence, trigger analysis | needs STAGE facts, DERIVE |
| VMOD | few | requirement, trace, evidence, waiver relations | needs the relations; rules are small |
| links | | link graph, staleness | needs a link relation and a time filter |

None of these needs a new kind of evaluation. They need (a) typed relations for the model, (b) a handful of
primitives, and (c) the language features chapter 03 already has (lattice sorts, `AVOIDING`, aggregates, `let`).

## 2. Model catalog (relations to add)

Following the audit's D6 (shared typed structs consumed by both the Rust checkers and the GRL side relations), the
model exposes these kinds. Each is a typed relation with fields; adapters fill them from the same structs the
native checkers read, so the base facts are shared (this is also the parity trust boundary, chapter 06).

| kind | key fields | edges |
|---|---|---|
| Node | id, name, kind, owner | `depends` (Node to Node), `owns` (Node to Unit) |
| Unit | id, name, file, node | `inside` (Unit in Artifact), `owned by` |
| Artifact | path, kind | |
| Flow | from, to, label, declassified | `flow` (edge on Node); `declassified` is true when a declassify boundary sits on the flow |
| Source, Sink | node, label, clearance | |
| Requirement | id, text | `Trace` (from, to) |
| Evidence | kind, test, bound_unit | |
| Link | from, to, ... | |
| Capability grant | cell: observed, granted, excused | |

The names `depends`, `flow`, `Flow`, `Trace` are proposals and must be reconciled with the grimble model schema
when slice S9 starts; the audit found the current side catalog holds only `model.nodes`, `model.selectors` and
`cell`.

## 3. Primitives

Each primitive is the smallest addition that unlocks a counted group of rules. Counts come from the mapping table
(a rule can use several).

| primitive | what it adds | rules | cost class impact |
|---|---|---|---|
| TABLE | typed `table ... from config.<key>` / file rows; side relations usable in quantifiers and counts (audit D2) | 194 | none (C0-C2) |
| NUM | numeric and dimensioned comparison, ratios, thresholds from knobs | 36 | none |
| AGG | `count/sum/min/max ... by` over typed sets | 30 | stratified; C2 |
| STAGE | facts emitted by earlier pipeline stages as relations (parse results, layout summaries, ledgers) | 27 | none; read-only |
| FS | file-system facts: exists, size, mtime, glob listing | 24 | none |
| TEXT | slug, edit distance, normalization, text predicates beyond regex | 23 | none |
| DIGEST | content hash relations (identical files, stable ids) | 23 | none |
| DERIVE | derived relations through `let` | 19 | none |
| DIFF | diff and ledger facts: changed paths, base versus head | 16 | none |
| TOOL | results of external tools as facts, with Unknown when the tool is absent | 15 | none |
| PATHRE | path-shaped `reaches ... via` over named edge labels | 15 | C4, bounded |
| SOLVE | solver or layout results as host functions | 13 | fixed-cost host call |
| TIME | clocks and ages, as a filter on the fact base | 8 | none |
| GRAPHCYCLE | `n reaches n via E+` plus canonical representative | 6 | C4 |
| DATAFLOW (new) | adapter-provided def-use facts | 6 | guess; needs adapter work |
| CLONE (new) | duplicate-code clusters | 5 | native; relation exposes the cluster |
| FINDINGS_META (new) | rules reading other rules' findings | 4 | needs stage ordering |
| DOCKERFILE (new) | Dockerfile kinds | 4 | adapter work |
| CLUSTER, FRAMEWORK_ROUTES, EXPR_PARSE, SIGNATURE, GLOBALG, EDITDIST | one rule each | 1-2 | defer; likely host functions |

Rule: any primitive that wraps heavy computation (SOLVE, CLONE, DATAFLOW, CLUSTER, GLOBALG) is exposed as a typed
relation or host function whose result carries Unknown when the engine could not run it, so a GRL rule consuming it
stays total.

## 4. The inherently-procedural remainder

62 rules keep only a native form. They fall in four groups: layout and render-ledger checks that consume solved
geometry (SLOP layout, GX002/003, STATE005); Tailwind node-runtime checks; git-history replay and reindex
comparison (TICK007-010); and checks that depend on stage code that has no declarative intermediate (some SYS and
PLAN). For these the parity requirement is relaxed to a **native-only record**: the registry says `grl = none` with
a reason and a ticket, and the rule is covered by its mdtest corpus alone. If a primitive later exposes its inputs
as facts, the rule moves to expressible.

The expectation is that this group shrinks: classifiers flagged many of them as unsure.

## 5. Lint packs in the language itself (from Regal)

GRL rules can examine GRL: a catalog kind `Rule`, `Clause`, `Example` exposes the parsed pack. Lint rules then
live in `packs/std/rules/` as ordinary rules (for example "every rule has a `clean` example", "no `.code ~`
regex on call text when a decorator relation exists"). This removes a class of Rust checks (the GRL0nn load-time
lints that are advisory rather than structural stay in Rust; only the policy lints move). It is also the cheapest
dogfood for the language.

## 6. Where grimble constraints differ from code rules

Two differences matter and both are handled by existing features. First, model rules often fire on absent
evidence ("no trace exists"); that is `require exists`, evaluated against complete model data, so Unknown arises
only when the model itself is partial (the `incomplete-universe` reason). Second, model rules have waivers; waivers
are meet-merged config rows (chapter 02, CUE) that turn Fire into CleanAssumed with the waiver id in the finding.
