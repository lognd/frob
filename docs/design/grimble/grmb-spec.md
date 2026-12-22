# The .grmb language specification

> **Status:** draft | **Owner:** grimble | **Decisions:** D6, D58, D65, D70-D74, D77, D124-D133, D139-D207 | **Audience:** rule author

Related grimble specs: [GRL](../shared/grl-spec.md), [capabilities](capabilities.md), [binding](binding.md), [rule families](rule-families.md), [vet](../shared/charter.md#4231-grimble-vet-implemented).

The one normative specification of the .grmb language: the architecture
layer (G01, ticket 01M3Z712GP8XV2WEAS1VHQ7FD4) and the planning layer
(tickets ~83H49E3, ~T5VVDBY), merged into this file by the cycle 1 fix of
ticket ~MHGA5VN. Every design change since cycle 1 cites
[the evidence record](../../../notes/research/grmb-evidence/evidence.md); the
cycle log is [cycles.md](../../../notes/research/grmb-evidence/cycles.md).
Decision text lives only in [decisions.toml](../../decisions/decisions.toml);
the headings at the end of this file are its anchors. Worked mockups live
in [the corpus](../../../notes/research/grmb-corpus/README.md); this file keeps
one example (18.2). Sections 12-15 live in [planning-semantics.md](planning-semantics.md) and section 18 in [conformance.md](conformance.md), with their numbers unchanged (so a citation "12.8" or "18.3" still names the same section). Ids: `Cnn` cites an item of
notes/research/grmb-r1-synthesis.md, `Enn` and `Un` (corpus counts) a row
of the evidence record, `Dnnn` a decision.

Inputs: the model overview (sections 20-21 below),
shared/universal-model.md (sections 2, 3 and 5), shared/rules.md, shared/code-model.md
section 4 (the directive grammar), binding.md (the relation B and the SYS
rules), shared/sibling-contract.md 3.7 and 3.8, frob/tickets.md (the `implements`
link and close guards), notes/research/grmb-r1-synthesis.md and the two R2
notes (grmb-r2-faults.md, grmb-r2-verification.md).

## Contents

Normative: sections marked normative state the language or its checks; informative sections explain or record. Implementation status is per file (implemented, partial, planned).

| Sections | File | Purpose | Implementation |
|---|---|---|---|
| 2, 3 | [grmb-lexical.md](grmb-lexical.md) | Lexical structure, encodings, keywords, files, use and versioning | implemented |
| 4 | [grmb-entities.md](grmb-entities.md) | node, flow, contract, claim, vmodel, boundary and pack | implemented |
| 5 | [grmb-grammar-scoping.md](grmb-grammar-scoping.md) | template, extend, namespace, ceiling, the item EBNF and name scoping | implemented |
| 6, 7, 8 | [grmb-selectors-exceptions.md](grmb-selectors-exceptions.md) | Selector expressions, exceptions inside the model, and directives inside .grmb | implemented |
| 11 | [grmb-planning-grammar.md](grmb-planning-grammar.md) | system, actor, goal, scenario, step, impl and page | implemented |
| 16, 17 | [grmb-rules.md](grmb-rules.md) | The one place of all MDL, SYS, FLOW, CLAIM, PLAN, AMB rule tables, plus graph JSON, the frob join and renderings | implemented |
| 19, 20, 21 | [grmb-model-substrate.md](grmb-model-substrate.md) | The one open-questions list, the model overview and what frob gets from the model | partial |

## 1. Purpose and scope

A `.grmb` file declares a MODEL: a typed architecture graph of nodes,
flows, contracts, claims and V-model links, each of which binds to code
identities in any language (docs/design/grimble/binding.md section 13), and a planning layer
of systems, actors, goals, scenarios of typed steps, impls and pages
(sections 11-15). The language exists for three jobs and nothing else:

1. Declare intent and ceilings: what owns which code, what each owner
   may do, which data may move where, what is claimed about the system
   and what evidence backs it.
2. Give the kernel (docs/design/grimble/grmb-spec.md section 20.1) a closed, typed input:
   label closure over flows, claim verdicts, V-model closure.
3. Give frob and the editor a file in which a `frob:doc` or
   `frob:ticket` directive binds to an entity exactly as it binds to a
   function (docs/design/grimble/grmb-spec.md section 20.2).

Design stance, kept from v1 and the owner's direction: the grammar holds
only what v1 consumers measurably used (node, flow, boundary, claims, the
V-model, capability grants, matrix-build templates, exceptions). Everything else is a
DATA PACK.

A DATA PACK is a versioned, digest-pinned bundle of TOML under `packs/`
(packs-and-plugins.md) contributing atoms, detectors, obligations, node kinds, unit
aliases and rule parameters, referenced by a `pack` entity (4.6). A pack
NEVER contributes grammar, so the keyword table of 2.6 is the complete
input of the parser and of the editor grammar generator.

Non-goals. `.grmb` is not a programming language: no expressions beyond
selectors, no functions, no loops, no conditionals, no macros (so the
U encoding of section 9 never needs `phase`). It does not describe
runtime behaviour in general (the six-phase boundary blocks, sagas,
crash and breach scenarios, hosts, Kerberos, `refine`,
`entity/architecture`, `policy` and the `scenario` of v1 are not in the
language), because v1's behaviour constructs never reached the prover.

### 1.1 Layers

The planning layer (D124) re-admits behaviour in one checkable form: a
typed outcome per step and exhaustive handling, so that a design change
(a new failure variant) propagates like a compile error and becomes a
ticket. It does not describe timing, concurrency or state machines
(section 19).

The left arm of the V, each level more specific than the one above:

| Layer | Construct | UML analogue | Binds to |
|---|---|---|---|
| 0 | `system`, `actor` | system boundary, actors | - |
| 1 | `goal` variant tree | use cases, include, precedence | tickets (epics) |
| 2 | `scenario` of `step`s with outcome variants | activity and sequence diagrams, alternate and exception flows | tickets (stories), acceptance tests |
| 3 | `impl STEP for SCENARIO`, `page` | realization, components, navigation | code selectors, tickets (tasks), unit tests |
| 4 | code | - | symbols (binding.md) |

The V-model level of each construct is the one table of 13.3.

The right arm: every entity may carry `verified_by SELECTOR;`, the one
evidence clause (8.3, D150). The V-model level of a planning entity comes
from its construct kind, so the kernel's closure rules apply without
hand-written `vmodel` entities (13.3); `vmodel` stays for doc-anchored
artifacts.

## 9. The U encoding

Moved to [shared/code-model.md](../shared/code-model.md#11-the-u-encoding-of-grmb) section 11 so this
spec stays about the language. Subsection numbers 9.1-9.6 are kept there, so
citations of "grmb-spec 9.x" resolve by number.

## 10. The formal relation to code

Moved to [shared/code-model.md](../shared/code-model.md#12-the-formal-relation-to-code) section 12, subsections
10.1-10.3 unchanged.

## 12. Planning semantics

Moved to [planning-semantics.md](planning-semantics.md) with the numbering kept (ticket ~EBGD47R). Sections 12 to 15 live there:

- 12 Planning semantics: [12.1 sets](planning-semantics.md#121-sets), [12.2 goals](planning-semantics.md#122-goals-refinement-precedence-realization-coverage), [12.3 scenario typing](planning-semantics.md#123-scenario-typing), [12.4 error sets](planning-semantics.md#124-error-sets-handle-and-propagation), [12.5 retry](planning-semantics.md#125-retry), [12.6 paths](planning-semantics.md#126-paths-start-succession-termination), [12.7 pages](planning-semantics.md#127-pages), [12.8 status](planning-semantics.md#128-status), [12.9 the Laws](planning-semantics.md#129-the-laws-rev-2-c10).
- 13 Planning binding, verification and the V-model: [section 13](planning-binding-and-chains.md#13-planning-binding-verification-and-the-v-model) (13.1 binding to 13.5 SYS015).
- 14 Impl chains and required waypoints: [section 14](planning-binding-and-chains.md#14-impl-chains-and-required-waypoints) (14.1 syntax to 14.7 required waypoints).
- 15 Ambient faults, holes, unknown and open sets: [section 15](planning-ambient-faults.md#15-ambient-faults-holes-unknown-and-open-sets) (15.1 policy to 15.6).

## 18. Conformance, example and milestones

Moved to [conformance.md](conformance.md) with the numbering kept (ticket ~EBGD47R): [18.1 conformance corpus](conformance.md#181-conformance-corpus), [18.2 example](conformance.md#182-example), [18.3 milestones](conformance.md#183-milestones).

## Decision records

Anchors only: the decision text is in [decisions.toml](../../decisions/decisions.toml), indexed by the generated [decision log](../../decisions/README.md); evidence rows are in notes/research/grmb-evidence/evidence.md.

### D65
The .grmb language: model, entities, names, selectors, exceptions, U encoding, binding, MDL001-MDL017.
### D70
File item order in `grimble fmt` (9.3).
### D71
A top-level exception hangs on the file unit (9.2).
### D72
`///` is `attr(doc)`, never trivia; comments never merge or drop (9.2, 9.3).
### D73
A pack's `module` and `part of` use `attr(name=module)` (9.2).
### D74
The Sig facet superset; Contract is Sig with names erased (9.2).
### D77
Model roots, `use` below the using directory, `outside`, orphans (3.1, 3.2).
### D124
The planning layer is admitted as the one behaviour construct (1.1, 11).
### D125
Planning words are contextual; new tokens were lexical errors (2.2, 2.6).
### D126
Actors are the only event generators (11.3).
### D127
`impl STEP for SCENARIO` binds a step with pack realization kinds (11.7).
### D128
Goals are keyed variant sets; `requires` is acyclic precedence (11.4, 12.2).
### D129
Scenario operators with Zig/Rust semantics (12.3-12.5).
### D130
Design status is layered; grimble never runs tests (12.8).
### D131
`implements design:` is the one ticket join (17.2).
### D132
`frob ticket plan --from-design` (17.6).
### D133
Behaviour implies data flow, SYS015 (13.5).
### D139
Operator tokens `->`, `=>`, `-!>`, `*`; no `-?>` (2.2).
### D140
`_`, `unknown`, `closed` and `open` (15.4).
### D141
Goal groups `all` and `one_of [exclusive]` (15.5).
### D142
`sorry` is the one hole primitive (15.3).
### D143
Actor kind `external` (11.3).
### D144
GRL keeps its name.
### D145
No decision entity (19).
### D146
Approval gating is opt-in, default off (16.5).
### D147
No pedantic profile; ambient policies (15.1).
### D148
Impl blocks are ordered waypoint chains (14).
### D149
Required waypoints R1-R7 (14.7).
### D150
One evidence clause `verified_by` (8.3).
### D151
The rung is `covered`; exported as JSON `status` `verified` (12.8, 17.1). `covered` means verification is bound; `verified` is the frob overlay pass verdict (12.8, 17.3), so renaming the rung would give one word two meanings.
### D152
One meaning per token; `=>` arms and maps, `:` outcome types, list chains, no `via` (2.2, 11.1, 14.1).
### D153
One bounded-repeat grammar with a default target (12.5, 15.1).
### D154
No placeholder token (12.5).
### D155
One keyword table and the `r#` escape (2.6).
### D156
The file include is `use` (3.2).
### D157
System membership by marker or single top-level system (11.2).
### D158
`budget` is a `bound` claim (4.4, 15.6).
### D159
The label is `///`, not `title` (11.9).
### D160
One debt key set (7).
### D161
Small spellings: `on page`, `in node`, two-word rule (11.1).
### D162
`one_of` rolls up with the join (12.8).
### D163
Scenario and Gherkin mapping (11.6, 11.10).
### D164
Derived edges reuse surface words (13.3).
### D165
Documentation consolidation and rule renumbering (16.2).
### D166
The keyword table is complete; deprecated class (2.6).
### D167
Mount and marker precedence (11.2).
### D168
The closed deprecation bridge, through major 2 (3.4, 11.1).
### D169
PLAN016 covers every retry; AMB002 retired (16.2).
### D170
MDL014 drops level pairing; duplicates are MDL017 (4.5, 4.5.2).
### D171
The evidence ladder: planned, SYS011, evidence (8.3).
### D172
One spelling of a step-qualified variant, `pair` (11.1, 12.3).
### D173
A satisfied `one_of` has no per-alternative obligation (12.2).
### D174
PLAN013 for an unused `for *` impl (11.7).
### D175
The item grammar (4.10).
### D176
One meaning per keyword; goal dimension as `attr` (2.2, 11.4).
### D177
Ambient surface: one policy, evidence body, no node override (15.1).
### D178
Small rules: frozen U kinds, opaque ticket, retry else, non-code waypoints (9.2, 7, 12.5, 14.1).
### D179
SYS016 is Unresolved over Unknown nodes (16.3).
### D180
`sorry` is its own U sort; three positions (9.5, 15.3).
### D181
Small cycle 3 rules: `page` planning word, top-level `use`, PLAN007, `attr_value` (2.6, 3.2, 4.10, 16.2).
### D182
Ambient `retry` vs `restart` (15.1).
### D183
Waypoints bind (12.8).
### D184
One evidence fact per pair; PLAN043 retired (13.2).
### D185
PLAN041 owns the opaque error set (14.4, 16.2).
### D186
Respelled clauses take their current attr names (9.2).
### D187
PLAN014 judges refinement sets only (11.4, 16.2).
### D188
AMB004 defined (16.4).
### D189
A whole-body `sorry` stands for the body (15.3).
### D190
Small cycle 4 rules: AMB003, PLAN015, trigger, coverage subjects (12.6, 13.2, 16.2, 16.4).
### D191
`_` arms cover their pairs; `unknown` arms none (13.2).
### D192
Ambient policy of the outermost scenario; AMB004 per stack (15.1, 16.4).
### D193
PLAN017 retired into PLAN011; code-fact rules in P7 (16.2, 18.3).
### D194
Whole-body `sorry` details (15.3, 12.6).
### D195
Waypoint anchors (9.4).
### D196
Cycle 6: AMB004 per applying policy, `sorry` element typing, whole-body encoding, unique waypoint names (12.3, 15.3, 16.4).
### D197
Cycle 7: `fails with` bounds a `sorry`, Unknown outcomes make reading rules Unresolved, every scenario is triggered, `sorry` bodies on scenario, impl and page only (12.3, 12.4, 15.1, 15.3).
### D198
Cycle 8: a whole-body `sorry` scenario is `declared` and has no trigger; one encoding; `sorry` elements widen inferred sets (9.5, 12.3, 12.8, 15.3).
### D199
Cycle 9: empty scenario meet is `declared`; PLAN007 over Unknown triggers (12.6, 12.8, 15.1).
### D200
One OWN EVIDENCE test for `covered` (12.8).
### D201
The overlay rung `verified` (12.8, 17.3).
### D202
OWN EVIDENCE is the Evidence row set; manual attestation tie; trace states (12.8, 13.3).
### D203
Frob-side verification rules; anchor shape; manual status (12.8, 16.2, 18.3).
### D204
Frob-side verification rules are PM046-PM049 (16.5).
### D205
Row verdicts and the PM049 window (12.8, 16.5).
### D206
The evidence WINDOW and the semantic digest (12.8).
### D207
WINDOW commit ordering; record-field status (12.8).

### D6
The grimble model (v1 strata) keeps node/flow/boundary/claims/V-model; everything else is a data pack
### D58
grimble after the model (docs/design/grimble/grmb-spec.md section 20.2): binding is a relation between model entities and U identities with Must/May/Unknown from four ranked sources; .grmb is an F4 language with its own adapter; typed lock entries with roles and flow keys and a digest-scheme version; equality drift rules are Unresolved on partial languages; a versioned sibling JSON schema and a configured-but-absent sibling fails the gate; one capability-matrix definition with unknown reported as Unresolved and an open atom and detector registry; a shared gob-check pipeline; milestone-2 cut of 19 tickets (accepted 2026-10-04 on the owner's instruction to resume implementation after review)

Also logged against: notes/review/grimble-review.md.

## Section map

Each numbered section below lives in the file named under it; the numbers are the citation numbers of this document ("grmb-spec.md section N").

## 2 Grammar
In [capabilities.md](capabilities.md#2-grammar).

## 3 Atom vocabulary and argument types
In [capabilities.md](capabilities.md#3-atom-vocabulary-and-argument-types).

## 4 Extracting a call-site argument
In [capabilities.md](capabilities.md#4-extracting-a-call-site-argument).

## 5 Symbol-granular grants: `at`, `via`, `provides`
In [capabilities.md](capabilities.md#5-symbol-granular-grants-at-via-provides).

## 6 Effect transitivity and polymorphism
In [capabilities.md](capabilities.md#6-effect-transitivity-and-polymorphism).

## 7 Policies, composition and trust ceilings
In [capabilities.md](capabilities.md#7-policies-composition-and-trust-ceilings).

## 8 Negative guarantees
In [capabilities.md](capabilities.md#8-negative-guarantees).

## 11 Environments and profiles
In [capabilities.md](capabilities.md#11-environments-and-profiles).

## 13 New and changed rules
In [capabilities.md](capabilities.md#13-new-and-changed-rules).

## 14 Prior art and implementation split
In [capabilities.md](capabilities.md#14-prior-art-and-implementation-split).

## 15 Worked examples index
In [capabilities.md](capabilities.md#15-worked-examples-index).

## 16 Rules
In [planning-semantics.md](planning-semantics.md#16-rules).

## 17 Graph JSON, the frob join and renderings
In [planning-semantics.md](planning-semantics.md#17-graph-json-the-frob-join-and-renderings).

## 19 Open questions
In [planning-semantics.md](planning-semantics.md#19-open-questions).

## 20 The model and the substrate
In [planning-semantics.md](planning-semantics.md#20-the-model-and-the-substrate).

## 21 What frob gets from the model
In [planning-semantics.md](planning-semantics.md#21-what-frob-gets-from-the-model).

### 6.5 Specificity and owner(path)
In [grmb-selectors-exceptions.md](grmb-selectors-exceptions.md#65-specificity-and-ownerpath).

### 7.4 Legacy ticket aliases and design-first suppression (ticket ~GB502FM)
In [grmb-selectors-exceptions.md](grmb-selectors-exceptions.md#74-legacy-ticket-aliases-and-design-first-suppression-ticket-gb502fm).

### 11.2 system: an entity with an interior
In [grmb-planning-grammar.md](grmb-planning-grammar.md#112-system-an-entity-with-an-interior).

### 16.1 MDL: well-formedness (grimble-model)
In [grmb-rules.md](grmb-rules.md#161-mdl-well-formedness-grimble-model).

### 16.2 PLAN: obligations, coverage and waypoints (grimble-bind)
In [grmb-rules.md](grmb-rules.md#162-plan-obligations-coverage-and-waypoints-grimble-bind).

### 16.4 AMB: ambient faults (grimble-bind)
In [grmb-rules.md](grmb-rules.md#164-amb-ambient-faults-grimble-bind).

### 17.1 Graph JSON additions (grimble.graph/1, check --json)
In [grmb-rules.md](grmb-rules.md#171-graph-json-additions-grimblegraph1-check---json).

### 20.1 What the model is
In [grmb-model-substrate.md](grmb-model-substrate.md#201-what-the-model-is).

### 20.2 The model meets the substrate
In [grmb-model-substrate.md](grmb-model-substrate.md#202-the-model-meets-the-substrate).
