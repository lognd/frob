# vmodel v2: a type-checked specification

> **Status:** draft | **Owner:** grimble | **Decisions:** none | **Audience:** contributor | **Implementation:** planned

One purpose: propose how the `vmodel` entity should be reworked so that a project's specification (needs, requirements, design, code, tests) is checked for closure and consistency the way a compiler checks types, and so the result tells a person or an agent what to do next. This is a proposal, not a normative page: nothing here changes [grmb-entities.md](grmb-entities.md) 4.5 until the decisions in section 12 are made. Sections 1 to 10 are the recommendation; the first slice is section 9, amended by the consumer requirements of section 11.

## 1. Where we are

Facts established by reading the tree (not by the original audit alone):

- `vmodel` is used. `design/requirements.grmb` holds 26 `vmodel` entities (4 `requirements`, 14 `requirement_spec`, 4 `system_spec`, 4 `component_design`) that mirror the `R-` rows of [system-requirements.md](system-requirements.md). A pinning test (`every_requirement_row_has_a_vmodel`) keeps the two copies equal, which is a parallel graph maintained by hand. No other part of the repository, and no frob/crunk requirement, is declared this way.
- A second V-model already exists and is better used: the planning layer (`design/usecases/*.grmb`: goal, scenario, step, impl) is derived into V-model artifacts by construction ([planning-binding-and-chains.md](planning-binding-and-chains.md) 13.3) and carries PLAN001/005/010 and PM046-PM049. So there are two ways to say "this need has a requirement with a test", and a third one in tickets (`implements: [design:<anchor>]`).
- Real traceability runs through tickets and annotations: `// frob:ticket <id>`, `// frob:tests <path>::<fn>`, a changelog fragment per ticket. That is provenance (why this code changed), not satisfaction (what this code is for).
- The kernel implements only VMOD001 (orphan requirement) and VMOD002 (unjustified design). The other three closure rules (untested artifact, orphan test, trace cycle) have ids marked "open", so most of the "type checker" does not exist.
- Surface: ten levels in five pairs plus aliases, seven link verbs, two evidence spellings, a deprecated `kind test` form (MDL012), and rule text in about 32 files. The corpus fixtures disagree with the spec (`kind requirement; level system` versus `kind artifact; level requirements`).

The idea (levels, links, closure) is right. The problem is that the user must write every node and edge by hand, the vocabulary is large, and the checks that would make the effort pay (verified, stale, impact) are not there.

## 2. What "type-checking a spec" means

A spec is a typed graph. Checking it is two passes, like a compiler: **well-formedness** (each node and edge is legal on its own) and **closure** (every node that must be connected to something is, in the right direction). A third pass, **freshness**, is the analogue of incremental recompilation: when a node changes, what downstream is now suspect.

### 2.1 The types

Four node types and one evidence clause. Tests are not nodes.

| Type | Meaning | Lives in | Level (derived, never written) |
|---|---|---|---|
| `need` | A stakeholder outcome in the user's words ("a maintainer can trust a landed change"). Not testable by itself; accepted by a demo, review or a set of requirements | `.grmb`, or a planning `goal` whose parent is an actor | 1 |
| `requirement` | A verifiable "shall" with a pass condition. Functional or not (`R-RES-3`: a read is capped) | `.grmb`, or an `R-` row of a doc table, or a planning `scenario` | 2 |
| `design` | An element that is claimed to meet requirements: a subsystem, a contract, or a component. A component is a design with a `ref` to a code unit; it needs no entity of its own when it is only annotated in code (section 4) | `.grmb`, or a code annotation, or a planning `impl`/`flow`/`contract` | 3 |
| `decision` | A recorded choice among alternatives, with a reason, that constrains design or requirements and can be superseded | `.grmb` (or an ADR doc anchor) | side node |
| evidence (clause `verified_by`) | A test unit, a document anchor, a `manual because=` attestation, or a `claim` (section 6) that discharges a node | clause on any node | derived from the node's type |

The ten v1 levels collapse to three because the other seven were the test-side mirror (derived from the node's type) and two distinctions (`requirement_spec` versus `system_spec`, `system_design` versus `component_design`) that nothing checks. Where a project needs a finer split it nests: a `requirement` may be `under` another requirement (a tree, not a new level).

### 2.2 The edges

| Verb | Direction | Legal pairs | Declared or derived |
|---|---|---|---|
| `satisfies` | lower to higher | requirement to need; design to requirement | declared, or derived from `// frob:satisfies` (section 4) |
| `under` | child to parent, same type | requirement/need/design | declared (replaces v1 `refines`) |
| `supersedes X because="..."` | same type | any | declared |
| `about X` | decision to any node | decision | declared (replaces v1 `decides`) |
| `verified_by` | node to evidence | any non-decision | declared, or derived from `// frob:verifies` / `// frob:tests` |

Dropped: `allocates` (a design that `satisfies` a requirement is the allocation; ownership is `owner`), `blocked_by` (tickets own blocking; see the ticket `blocked-by` link), `verifies` (it was the test-side spelling of `verified_by`). Five verbs instead of seven, one spelling each.

### 2.3 Well-formedness and closure rules

Existing ids are kept where a rule already exists (VMOD001, VMOD002, SYS010, SYS011, PLAN052, PM047, PM048); new ids continue the VMOD family so one family reads as one checker. Severities are the default for an `accepted` node (section 3).

| Id | Name | Fires when | Default | Exists today |
|---|---|---|---|---|
| VMOD001 | unallocated-requirement | a `requirement` has no `design` satisfying it (and no own evidence that is a design-free check, section 2.4) | Warn | yes (as orphan-requirement over `requirements`; re-scoped) |
| VMOD002 | unjustified-design | a `design` satisfies no requirement | Warn | yes |
| VMOD003 | unmet-need | a `need` has no `requirement` satisfying it | Warn | no (v1 VMOD001 conflated it) |
| VMOD004 | unverified-requirement | a requirement has no passing-or-bound evidence of its own and not every design satisfying it is verified | Warn | no |
| VMOD005 | untested-component | a component (design with a code `ref`) has no test unit bound by `frob:tests`, the `verified_by` clause or a name match | Warn | no (was "untested artifact", id open) |
| VMOD006 | orphan-test | a `frob:verifies` or `verified_by` names a node that does not exist, or a test unit bound to no node and annotated as a trace test | Advisory | no (was "orphan test", id open) |
| VMOD007 | trace-cycle | `under`, `satisfies` or `supersedes` form a cycle | Error | no (was "trace cycle", id open) |
| VMOD008 | wrong-direction-or-skip | a `satisfies` pair not in the table of 2.2, e.g. a design satisfying a need directly | Error for wrong direction, Advisory for a skipped level | no |
| VMOD009 | unowned-node | an `accepted` need or requirement has no `owner` (a person, a team or an actor) | Advisory | no |
| VMOD010 | lifecycle-conflict | a `retired` or `superseded` node still has live `satisfies` children or passing evidence that nothing else claims; a `superseded` node with no successor; an `accepted` node whose parent is `draft` or `retired` | Warn | no |
| VMOD011 | decision-incomplete | a `decision` has no `because`, is `about` nothing, or its `supersedes` chain has two heads | Advisory | no |
| VMOD012 | duplicate-trace | two spellings of the same edge (e.g. an annotation and a declaration that agree is fine; two that disagree on the child's parent is VMOD012) | Warn | partial (MDL017) |
| SYS011 | link-broken | a `ref` or evidence names a missing anchor or test unit | Error | yes, unchanged |
| SYS010 | claim-without-evidence | a claim above L1 without evidence | Warn | yes, unchanged |
| PLAN052 | suspect-evidence | the node's digest changed since the evidence last changed or was acked (stale evidence, section 5.3) | Advisory | planned |
| PM047, PM048 | design-verified, manual-unrecorded | ticket close guard; manual evidence not run or digest drifted | Error when enabled, Advisory | yes (PM047 default off) |

SYS011 and the PLAN/PM rules are deliberately not renamed: dangling links and stale evidence are binding concerns that already have a home, and one root cause keeps one finding.

### 2.4 Verified means closed downward

A requirement is verified when it has its own evidence, or when every design that satisfies it is verified; a design is verified when its evidence, or every component under it, is. A need is verified when every requirement satisfying it is. This gives the closure a direction: coverage is a fold from code and tests up to needs, and "unverified" is the first node on a path whose fold fails, not the whole subtree.

## 3. Severity, status and which gate uses what

A global strictness switch makes a half-specified project unusable and a finished one under-checked. Types check "gradually": the node's own `status` selects how strict the checker is, as a type annotation selects checking in a gradually typed language.

| `status` | Meaning | Closure rules apply | Typical |
|---|---|---|---|
| `draft` (default for a new node) | being written | well-formedness only (VMOD007, 008, 011, SYS011); no closure | a need just captured |
| `accepted` | committed to | VMOD001, 003, 009 (is it designed and owned) | a requirement agreed in review |
| `implemented` | built | adds VMOD002, 005 (is the design justified and its component tested) | code landed |
| `verified` is never written; it is computed (2.4) and shown | | VMOD004 applies from `accepted` on, but is Advisory until `implemented` | |
| `retired` | out of scope | VMOD010 only | removed feature |

Workflow gates are profiles over those same findings, so no rule has a per-gate copy:

| Gate | What it enforces | Mechanism |
|---|---|---|
| `frob check` (edit loop, CI per push) | well-formedness always; closure findings only on nodes touched by the diff or a ticket's `implements`; severities as in 2.3 | existing changed-scope reporting |
| `frob land` (merge gate) | no new Error; no regression against the committed baseline (a ratchet: counts of unallocated/unverified may fall, not rise); a node moved to `accepted` or `implemented` in the diff must already pass its closure rules | baseline file plus the existing diff gate |
| Ticket closeout | PM047: every node the ticket `implements` is `verified`; `done` is refused for a node still `draft` | existing close guard, turned on once the dogfood slice lands |
| Release | every `accepted` or `implemented` need and requirement is `verified`; no `manual` evidence unrecorded or digest-stale (PM048); no `draft` node reachable from a release-scoped ticket; changelog lists nodes whose status changed | a release profile, Error severity |

The ratchet is the migration-friendly part: a project with 40 unverified requirements today is not blocked; it is blocked from making it 41.

## 4. Derive, do not hand-write

Principle: a fact is written where the author is already looking, once, and the other end is derived. The graph file is a cache and a place for what code cannot express.

| Link | Derived from | Rule | What stays declared |
|---|---|---|---|
| component exists | a `// frob:satisfies REQ` annotation on a code unit; or a planning `impl` | the annotated unit is an implicit `design` (kind component, `ref` = its symref, status `implemented`); no entity is written | the annotation |
| design satisfies requirement | the same annotation; or a ticket whose `implements: [design:REQ]` touched the unit through `frob:ticket` (offered as a `suggest` quick-fix, never auto-accepted) | declared wins over suggested | any non-component design, any many-to-many that code cannot show |
| code unit to its tests | existing `// frob:tests path::fn`; or a name/file match through the binding layer's test-unit recognition | already implemented | none |
| requirement verified | a test annotated `// frob:verifies REQ` (reverse of `verified_by`); an `R-` doc row's evidence column; a planning scenario's `verified_by` | both ends merge into one edge; VMOD012 if they disagree | manual evidence and its reason |
| requirement exists | an id-bearing doc table row or a heading anchor in a doc, via the existing document-anchor rules (`{#R-PLAT-1}`) | the doc row is the source; the `.grmb` node is materialized, not copied; this removes the hand-kept mirror of `system-requirements.md` | the `need`, the `status`, the `owner` |
| need exists | a planning `goal` under an actor | the goal is the need; no second declaration | non-planning needs (a compliance obligation) |
| provenance and impact | `frob:ticket` annotations, `frob:ticket` in commit trailers, `changelog.d` fragments | feeds impact and staleness (section 5), never closure | none |
| staleness | digests of the node's anchor body and of the `ref`d unit versus the lock | PLAN052 | `frob ack` to accept |

What cannot be derived and therefore stays declared: why a design meets a requirement when two designs touch the same unit; the needs themselves; ownership; the status transitions; decisions and their reasons; manual evidence. That is the human-judgement layer, and it is the smaller half.

New directive spellings: `// frob:satisfies ID` and `// frob:verifies ID`, both accepted wherever `frob:ticket` is (code comments, markdown comments). They follow the existing directive DSL ([code-model.md](../shared/code-model.md) section 8) and are one line each, so the cost of the trace is one comment, written at the moment the code is.

## 5. Reports, impact and next actions

All of these are views over the one graph, available as `--json` and text, owned by grimble (the only product that reads the model; frob consumes them through `grimble --json`).

### 5.1 Coverage and status

`grimble status --vmodel` prints, per need, the four stages as a count of requirements at each stage:

```
need                         reqs  specified  designed  built  verified
n_trust_gate                    3          3         3      2         1
n_fast_everywhere               4          4         2      2         2
  unspecified: 0   unbuilt: 3   unverified: 4   suspect: 1   draft: 2
```

`specified` means accepted and owned, `designed` means at least one design, `built` means a component with a bound code unit, `verified` means 2.4. The three headline numbers the title asks for (unspecified, unbuilt, unverified) are computed from the same fold, not separate scans.

### 5.2 Impact: what does changing this touch

`grimble vmodel impact NODE` (and `--diff BASE..HEAD` for every anchor changed in a revision range) walks down and across:

- the designs and components under it, with their code units;
- the evidence to rerun (a test list usable as `frob test --select`);
- the tickets that previously touched those units (from `frob:ticket`), so the reviewer can see who knows the area;
- the needs above it, i.e. whose outcome is at risk.

A changed requirement body marks every downstream evidence row suspect (PLAN052) until re-run or acked, which is how "stale evidence" gets a mechanical meaning.

### 5.3 Next actions

`grimble vmodel next` (consumed by `frob next` and by agent prompts) returns an ordered, typed work queue, each entry already shaped as a ticket:

| Order | State of the node | Suggested action | Ticket form |
|---|---|---|---|
| 1 | a need with no requirement | write the requirements | `frob ticket new --type story --implements design:NEED` |
| 2 | an accepted requirement with no design | design it, or mark `draft` | `--type task` |
| 3 | a design with no component | build it | `--type feature --implements design:REQ` |
| 4 | an implemented component with no test | write the test | `--type chore` |
| 5 | suspect or failing evidence | re-verify | `--type bug` |

Order is "left of the V first" because a missing requirement makes all work to its right unguided. The JSON entry carries the node id, the reason (the rule id), and the exact command, so an agent does not interpret prose.

### 5.4 Scaffolding for a new project

`frob init` (or `grimble init --vmodel`) seeds, by template, `design/needs.grmb` and `design/requirements.grmb` with a skeleton the user fills in, all `draft` so the first `frob check` is clean:

```
need n_install    { text "TODO: who installs this and what do they get"; status draft; owner "TODO"; }
requirement r_install_1 { satisfies n_install; text "TODO: a verifiable shall"; status draft; }
```

Templates per project kind (library, cli, service) pre-fill the non-functional requirements every such project has (a supported platform list, a size limit, a compatibility promise; the `R-PLAT`, `R-RES`, `R-COMPAT` rows of [system-requirements.md](system-requirements.md) are the seed). A `draft` node costs nothing; promoting it to `accepted` is the act that turns the checker on for it.

## 6. Smaller surface, and where it lives

- **Levels:** three (`need`, `requirement`, `design`), derived from the node `kind`. One canonical spelling each; no aliases. The test-side level is derived.
- **Verbs:** five (2.2). One evidence clause (`verified_by`), one inverse annotation (`frob:verifies`) that merges into it.
- **Where the rules live:** the entity syntax stays in the core grammar (a parser cannot be extended by a pack), but the closure rules and the `status`/`next`/`impact` views ship as an optional pack (`vmodel`), switched on by the first `vmodel` entity or by `[grimble] packs`. A project with no vmodel sees zero findings and pays zero cost. This is the cheapest way to make the feature optional without a second grammar. Whether it is a built-in pack or a plugin is section 12.
- **Planning entities:** a goal is a need, a scenario a requirement, an impl a component (already 13.3). v2 does not add a fourth spelling; it makes the existing derivation the first-class path and `vmodel` the escape hatch for what planning cannot say (non-functional requirements, decisions, needs with no actor). One closure checker runs over both, one finding per root cause as 13.3 already states.
- **Claims:** a `claim` (a noflow, reach or capability guarantee) is machine-checked and therefore the strongest evidence. A requirement may write `verified_by claim no_net_egress;`, and the requirement is then verified exactly when the claim's proof rung is met (SYS010 stays the finding for a claim with no evidence). A vmodel `verified_by` and a claim's `verified_by` are the same clause (8.3): one evidence grammar, two kinds of owner.

## 7. Worked example

Need, requirement, design and decision for the `frob check` exit contract, written in v2 (the first two come from a planning goal and a doc row in practice; shown as `.grmb` for clarity):

```
grimble = "2";
part of frob_repo;

need n_trust_gate {
  text "A maintainer can trust that a change which lands passed the checks.";
  owner "release_manager";
  status accepted;
}

requirement r_gate_exit {
  satisfies n_trust_gate;
  text "frob check exits 1 when an Error finding is present and 0 otherwise; --fail-on none forces 0.";
  ref "docs/design/shared/cli-contract.md#12-output-contract";   // the doc anchor is the source text
  owner "frob";
  status accepted;
  verified_by "crates/frob/tests/check_verb.rs::error_finding_exits_1_and_fail_on_none_exits_0";
}

decision d_exit_code {
  about r_gate_exit;
  because "A single numeric gate is scriptable from any CI; a finer scheme is a flag, not a new code.";
  status accepted;
}
```

and in code, where the author already is (no `design` entity written):

```rust
// frob:ticket 01M9MHQ2K1WSQENR08NBBZNM9Z   (illustrative)
// frob:satisfies r_gate_exit
fn exit_code(report: &Report, fail_on: FailOn) -> i32 { /* ... */ }

// frob:verifies r_gate_exit
#[test]
fn error_finding_exits_1_and_fail_on_none_exits_0() { /* ... */ }
```

What the checker derives: an implicit component `exit_code` (satisfying `r_gate_exit`), a verified requirement (own evidence bound and passing), a verified need (its only requirement is), and no VMOD finding. Delete the test and the requirement drops to `unverified` (VMOD004), the component to `untested` (VMOD005), and `frob land` refuses the diff because the node is `accepted` and now regresses. Edit the doc anchor text and PLAN052 marks the test suspect until it is re-run, with `grimble vmodel impact r_gate_exit` listing `exit_code`, the test, and the tickets that last touched them.

## 8. Dogfooding on frob itself

Express four real traces first; each uses material that already exists, so no new design work is needed.

| Trace | Need | Requirement | Component and evidence |
|---|---|---|---|
| Exit contract | a maintainer can trust a landed change | `cli-contract.md` 12 output contract (exit codes) | the exit-code function and `check_verb.rs::error_finding_exits_1_...` |
| Capped reads | grimble never reads unbounded input | `R-RES-3` (already a vmodel row) | `gob-fs/src/ensure.rs::read_regular_capped` and its three named tests, already in the evidence column |
| Spans in a multi-line className (crunk) | a crunk finding points at the real line | TW001/TW004 carry the class's real span | `utility_range` and the test added with ticket 01M9MHQ25W3TDT3TFVTJ0580BN (path to be confirmed when written) |
| Oversize file hint (check) | a failed read tells the user what to do | READ001 names the directory to exclude | ticket 01M9MHQ2K1WSQENR08NBBZNM9Z and its test |

Steps: (1) convert `design/requirements.grmb` to v2 and delete the hand mirror, deriving requirements from the doc rows; (2) add `frob:satisfies` to the components behind the four traces; (3) run `grimble status --vmodel` and file tickets from `grimble vmodel next` for what it finds missing. The first real finding is the point: if the checker reports nothing useful on frob, the design is wrong.

## 9. Migration and first slice

### 9.1 Mapping from v1

Amended by section 11: the five levels and `kind artifact` stay accepted unchanged; the mapping below is how they are read, and only the already-deprecated spellings warn.

| v1 | v2 |
|---|---|
| `kind artifact; level requirements` | `kind need` |
| `level requirement_spec` or `system_spec` | `kind requirement` (nest with `under` if a split was meant) |
| `level system_design` or `component_design` | `kind design` (a `ref` to a code unit makes it a component) |
| `level customer_test`, `unit`, `acceptance`, and the other test levels | removed; derived from the node type |
| `kind decision`, `decides X` | `kind decision`, `about X` |
| `satisfies`, `supersedes`, `refines` | `satisfies`, `supersedes`, `under` |
| `allocates`, `blocked_by`, `verifies` | dropped (see 2.2); `verifies` folds into `verified_by` |
| `kind test; runnable SEL; verifies X` | already MDL012; becomes `verified_by SEL` on X |
| `evidence tests`/`evidence ref` | already MDL012; `verified_by` |

Mechanism: v1 stays readable through major 2 with an MDL012 `Warn` per deprecated spelling (the existing bridge), and a `grimble fmt --migrate vmodel` that rewrites a single entity's spelling in place and emits `suggest` quick-fixes for anything that moves a clause between entities (the existing pattern, D150). v2 syntax is accepted in the same major, since it is a strict subset of new keywords and the corpus fixtures are updated in the same slice. Removal of v1 is a major-3 decision. The fixture disagreement (`kind requirement; level system` versus the spec's form) is fixed here: the migration mapping is the one table both sides cite.

### 9.2 Minimal first slice: one small PR

Ships value with no grammar change, so it cannot break anyone and has no migration:

1. `grimble status --vmodel` (and `--json`): the coverage table of 5.1 computed over the vmodel entities and derived planning artifacts that already exist, reading the v1 levels through the 9.1 mapping. About one module in `grimble-check`, plus a JSON shape documented in `grmb-rules.md`.
2. Two Advisory rules in the VMOD family, VMOD003 (unmet need) and VMOD004 (unverified requirement), over `design/requirements.grmb`. Advisory means no existing build or gate fails.
3. A corpus test that runs them over the repository's own `design/` and pins the numbers.
4. Docs: this page promoted to the normative home for the V-model rules; the other pages (grmb-entities 4.5, planning-binding-and-chains 13.3, the two `vmod00*.md` rule pages) shrink to a link here. This is the start of the 32-file consolidation.

Not in slice 1: the annotations, the ratchet, the pack, `next` and `impact`. Order after the slice: `frob:satisfies` and `frob:verifies` (largest reduction in hand-kept graph), then the status field with gradual severities, then `impact`/`next`, then the ratchet and the release profile, then scaffolding, then the v1 removal.

## 10. Trade-offs considered

- **Keep ten levels, add checks only.** Cheapest, but nothing checks the extra seven distinctions, and the surface is what keeps people from writing any. Rejected for the reason it is unused.
- **Drop `vmodel` for planning goals and tickets only.** Tickets are work, not specification; they close and are forgotten, while a requirement lives for years, and planning has no home for non-functional requirements or decisions. Rejected, but this is why v2 treats planning as the main path.
- **Derive everything from code, declare nothing.** Cannot express needs, ownership or a reason; a spec inferred only from the code is a description of the code. Rejected; the declared layer stays small instead.
- **Global strictness.** Simple, but forces all-or-nothing adoption. The per-node `status` plus a ratchet is more machinery but is what lets an existing repository adopt it.
- **Pack versus core.** A pack keeps the rule load off projects that do not model needs; the cost is a seam between grammar (core) and rules (pack) that must be tested together.

## 11. Consumer requirements (lithos)

Input from the first large consumer, lithos (119 vmodel rows, 1507 conformance cases). These are requirements on v2 and they amend sections 2 to 9 where stated. Compatibility is a hard constraint: **the current syntax is accepted unchanged** (five levels, `kind artifact`, `ref "path#anchor"`, `verified_by "path.rs::fn"` and conformance case paths, `satisfies`). The three-type model of 2.1 is therefore a reading of the five levels (the 9.1 mapping applied internally), not a rewrite a consumer must perform; v2 additions are additive, and the MDL012 Warn applies only to spellings already deprecated, never to the five levels. Section 9.1 is amended: no level is removed in major 2.

| # | Requirement | Design response |
|---|---|---|
| 1 | `// planned: <reason>` is first-class (line before or trailing); an error once the target resolves | A comment directive (code-model section 8) that records a debt, not evidence. It discharges VMOD004 and VMOD005 as `planned`. New VMOD013 stale-planned-marker (Error): the target now resolves to real evidence, so delete the marker |
| 2 | A case dir with `expect.toml` is evidence; `status = "stub"` is not; the rule is configurable | Evidence kind `case`: `[vmodel.evidence.case] marker = "expect.toml"`, `stub_when = { status = "stub" }`. A stub resolves (no SYS011) but counts as `planned`, never verified. The what-counts rule is config |
| 3 | External id schemes by config (`U-D26`, `CANON K8`), anchors and table rows as targets | `[[vmodel.ids]] scheme = "U-D", pattern = "U-D[0-9]+", defined_in = "path/or/table"`. A reference matching a scheme resolves through the defining table row (code-model 2.1 row ids) and that id is the node's name in every rule and report; no rename or alias entity |
| 4 | Honor `// frob:tests` and `// frob:doc`; derive from either side; report only disagreement; never require both | Section 4 made explicit: an edge exists if either side states it; VMOD012 fires only when the two sides disagree about the other end. `frob:doc` is the code-to-anchor spelling of the same edge as `ref` |
| 5 | Staleness by hashing the cited test fn or case and the cited anchor's section | PLAN052 digest inputs are exactly: the body of the selected test unit (or the case dir's `expect.toml` and inputs) and the section under the anchor up to the next heading of equal or higher rank. Edits elsewhere in the file do not stale it; mtime is never read |
| 6 | Stage-gated debt; adoption by baseline/ratchet | `planned: reason` may carry `ticket=ID`. Warn at `frob check` while that ticket is non-terminal; Error at `frob land` for the landing ticket's markers; Error at release for every marker left. No ticket: Warn at check, Error at release. The section 3 ratchet is the adoption path |
| 7 | Default noise policy | VMOD002 applies only to crate-level or public-contract designs (a private `ref` is exempt). VMOD004 is not raised on a parent verified through its children (2.4). A leaf at the lowest level needs no child. Tunable under `[vmodel.noise]` |
| 8 | Error set | Rule ids in the table below |
| 9 | Join vmodel rows and use-case goals | Lift the MDL006/MDL014 restriction: `satisfies`, `under`, `about` may target a planning goal, scenario or arm, and a planning entity may be a `satisfies` source. Section 6 already treats a goal as a need and a scenario as a requirement; this makes the join explicit |
| 10 | Honor `[check] exclude`; incremental, in process or streamed; 8.8 MB JSON times out | The checker reads the same exclude set as `frob check`. Views (`status --vmodel`, `next`, `impact`) run in process over the bound graph, with no `grimble --json` round trip; `--json` on a large model streams NDJSON (one node per line). Results are cached by node digest so only nodes whose cited anchor, unit or case changed are re-evaluated |
| 11 | Reports: per requirement {parents, children, evidence state}; impact from a diff | `status --vmodel --json` emits that triple per node, evidence state one of `verified`, `bound`, `planned`, `stub`, `stale`, `missing`. `impact --diff BASE..HEAD` lists rows whose `ref` section digest or evidence digest changed, then their ancestors (5.2) |

Rules for requirement 8 (Error for a node at `accepted` or later unless noted):

| Id | Name | Fires when |
|---|---|---|
| VMOD013 | stale-planned-marker | a `planned` marker whose target now resolves to real evidence |
| VMOD014 | evidence-not-evidence | a selector that exists but is not a `#[test]` fn or a non-stub case, and is not `planned` (SYS011 keeps a missing file or anchor) |
| VMOD004 | unverified-requirement | amended: a leaf with no evidence and no `planned`; Error from `implemented` |
| VMOD015 | orphan-row | a non-top-level row that satisfies nothing (generalizes VMOD002; a top-level row never fires) |
| VMOD016 | childless-parent | a parent with no child and no evidence of its own |
| VMOD008 | wrong-direction-or-skip | amended: a level skip is Error under profile `strict-levels`, Advisory by default |
| VMOD017 | arm-without-evidence | a use-case arm with no evidence, reported in this family once its scenario is joined to a requirement; PLAN006 is then suppressed (one root cause, one finding, 13.3) |
| VMOD018 | evidence-mismatch | evidence that does not exercise what it claims (a `check` case cited for an `update` step). Decidable only where the case format declares the exercised operation (`[vmodel.evidence.case] exercises = "key"`); otherwise Unresolved, never guessed |

Effect on the slice plan (9.2): slice 1 gains the per-requirement `{parents, children, evidence state}` JSON, the `planned` marker (without ticket gating), stub-aware case evidence and `[check] exclude`, because those make the first report correct on lithos. Id-scheme config, ticket-gated severity and the NDJSON stream are slice 2. It stays "no grammar change", since `planned` is a comment directive.

## 12. Open questions for the user

1. Is the three-type model (need, requirement, design plus decision) right, or must a project be able to keep the finer system/subsystem/component levels of v1?
2. Should a `need` and a planning `goal` be one thing (recommended) or stay separate with an explicit link?
3. Is a doc table row (`R-` id) allowed to be the source of a requirement, with the `.grmb` node materialized from it (recommended), or must every requirement be written in `.grmb`?
4. Accept two new directives, `frob:satisfies` and `frob:verifies`, as the primary way to write trace edges, with `.grmb` edges kept for what code cannot show?
5. Per-node `status` as the strictness switch (recommended), or a single project-level maturity setting?
6. Should the ratchet baseline be committed in the repository (a lock-like file) or computed against the base branch at `frob land` time?
7. Turn the ticket close guard PM047 on by default for this repository after the dogfood slice, and turn it on by default for new projects?
8. At release, is an unverified `accepted` requirement an Error (strict, recommended for frob) or a Warn with an explicit waiver?
9. Is `owner` required on every accepted need and requirement, or optional?
10. Built-in pack or a separately installed plugin for the `vmodel` rules; and does the v1 syntax get removed in the next major or kept indefinitely behind MDL012?
11. Should "verified by a claim" (6) be in scope for v2, or deferred until claim proof rungs are settled?
12. What performance budget (wall time and memory on a lithos-size model, 119 rows and 1507 cases) must slice 1 meet, and is NDJSON an acceptable replacement for the single JSON document?
13. Must every `planned` marker name the ticket that will retire it, or is a bare marker allowed (Warn until release)?
