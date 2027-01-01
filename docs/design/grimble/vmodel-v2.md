# vmodel v2: a type-checked specification

> **Status:** draft | **Owner:** grimble | **Decisions:** section 12; later owner decisions in [evidence-foundations.md](evidence-foundations.md), "Decisions recorded 2026-12-15"; items 14 to 17 in [config-consolidation.md](../shared/config-consolidation.md) section 7 | **Audience:** contributor | **Implementation:** partial (built: slice 1, `grimble status --vmodel` with VMOD001 and VMOD004 in crates/grimble-bind/src/vmodel_status.rs and crates/grimble/src/vmodel_view.rs; VMOD014, VMOD021 and VMOD023 with rule pages; VMOD022 in crates/grimble-bind/src/judge.rs; the VMOD018 component reach check in crates/grimble-bind/src/plan.rs `component_obs`, see [reach-rules.md](reach-rules.md); slice 7 `[[evidence.runner]]` in crates/grimble-bind/src/runner.rs; not built: VMOD018 over `on_fault` bodies, the subsystem and system reach levels, slice 7 `frob:verifies`, slice 8 flow, contract and boundary promises in PLAN005, slice 10 built-in pack, VMOD024)

> **The `planned:` marker is retired** (owner decision 2026-12-15, evidence-foundations.md decision 3). The stated debt is written in the model as `verified_by sorry [for OBLIGATION] because="..." ticket=ID until=DATE;`, the existing `sorry` in the evidence position; there is no comment directive for it. `planned` remains only as the name of the state a written sorry gives. A cited test that is skipped or `xfail` is a derived sorry bound to that test and gives no `planned` state. The text below is edited to match.

One purpose: propose how grimble's `vmodel` should be extended so that a project's specification (needs, requirements, design, code, tests) is checked for closure and consistency the way a compiler checks types, and so the result tells a person or an agent what to do next. This is a proposal, not a normative page: nothing here changes [grmb-entities.md](grmb-entities.md) 4.5 until it is promoted. The shape is a **hybrid**: the v1 data model and syntax stay exactly as they are (D164: nothing is removed), and v2 is a checker, derived links, a status field, a ratchet and a set of views built on top. The first slice is section 9.

## 1. Where we are

Facts established by reading the tree:

- `vmodel` is used. `design/requirements.grmb` holds 26 `vmodel` entities (4 `requirements`, 14 `requirement_spec`, 4 `system_spec`, 4 `component_design`) that mirror the `R-` rows of [system-requirements.md](system-requirements.md), pinned by the test `every_requirement_row_has_a_vmodel`: a graph kept by hand next to the doc it copies. The first large consumer, lithos, has 119 rows (10 `requirements`, 29 `requirement_spec`, 12 `system_spec`, 27 `system_design`, 41 `component_design`), 182 `satisfies` edges and 456 evidence selectors, of which 227 do not resolve (79 stub cases, 148 missing).
- A second V-model exists: the planning layer (`design/usecases/*.grmb`: goal, scenario, step, impl) is derived into V-model artifacts ([planning-binding-and-chains.md](planning-binding-and-chains.md) 13.3), with PLAN001/005/006/010/050-052 and PM046-PM049. Tickets add a third (`implements: [design:<anchor>]`).
- Real traceability runs through `// frob:ticket`, `// frob:tests`, `// frob:doc` and `changelog.d`. That is provenance, not satisfaction.
- The kernel implements only VMOD001 (orphan requirement) and VMOD002 (unjustified design). The other three closure rules (untested artifact, orphan test, trace cycle) have "open" ids.
- A lithos land passes today with no grimble findings when the grimble sibling times out or prints unparsable output, so no rule matters until that is closed (section 3.3).

The idea (levels, links, closure) is right. What is missing is the checker, the derivation that removes hand-kept mirrors, and the reports that make the effort pay.

## 2. What "type-checking a spec" means

A spec is a typed graph. Checking has three passes: **well-formedness** (each node and edge is legal), **closure** (every node that must be connected is, in the right direction) and **freshness** (when a node changes, what downstream is now suspect).

### 2.1 The data model is v1; the kinds are a reading

The five v1 levels stay first-class spellings, shown as written in every report. They group into three **kinds**, which exist only as a report grouping and as the vocabulary of the rules:

| Kind | v1 levels | Reads as |
|---|---|---|
| need | `requirements` (`kind artifact`) | a stakeholder outcome, not testable by itself |
| requirement | `requirement_spec`, `system_spec` | a verifiable "shall"; the two levels stay distinct |
| design | `system_design`, `component_design` | an element claimed to meet requirements; a `ref` to a code unit makes it a component |

`requirement_spec` and `system_spec` stay distinct because the `strict-levels` profile (2.2, VMOD008) checks that a `system_spec` satisfies a `requirement_spec` and not the reverse; a merged kind could not say that. The test-side levels stay as they are (v1 evidence; MDL012 already deprecates only the `kind test` spelling). Needs that are actorless system qualities (lithos has 10 `need_*` rows) stay `requirements` rows with no evidence of their own.

A planning goal is a need (no second declaration), a scenario is a requirement, an impl is a component, and a scenario arm is an **evidence slot**, not another requirement. Not every need is a goal.

Evidence is a clause, not a node: a test unit or a conformance case. A `ref` or document anchor is identity, not evidence, and there is no `manual` evidence (evidence-strength.md 4, 8). A `decision` is a side node (section 4.3).

### 2.2 Edges: direction read by kind (`refines`, `allocates`, `blocked_by` deleted)

Four v1 verbs keep their spelling: `satisfies`, `supersedes ... because`, `decides`, `verifies`, plus `verified_by`. `refines`, `allocates` and `blocked_by` are deleted (owner ruling, [reserved-words.md](reserved-words.md) RW3): same-kind `satisfies` already reads as nesting, `owns` and `satisfies` carry allocation, and the ticket `blocked-by` link owns blocking. The plan-index edge label `refines` (goal to parent goal) is not the keyword and stays. What v2 adds is how edges are read:

- **Same-kind `satisfies` reads as `under`.** `component_design -> system_design` (design to design) and `system_spec -> requirement_spec` (requirement to requirement) are nesting, not satisfaction; 98 of lithos's 182 edges are of this kind. Closure is **transitive through the nesting**: a `requirement_spec` met via a `system_spec` that is met by a design is met.
- Cross-kind `satisfies` goes lower to higher: requirement to need, design to requirement. The reverse is a wrong direction (VMOD008, Error).
- A requirement may satisfy a planning goal; a planning entity may be a `satisfies` source (this lifts MDL006/MDL014 for planning joins; section 11 row 9).

### 2.3 Evidence states

A node's evidence state is one of six, and reports never merge them:

| State | Meaning |
|---|---|
| `missing` | no evidence, no written `verified_by sorry` |
| `planned` | a written `verified_by sorry` stands where the evidence is owed (a stated debt: the test is not written yet) |
| `stub` | the target resolves but is a stub case (`status = "stub"`) |
| `bound` | the target resolves to a real test unit or non-stub case; **never recorded as run** |
| `verified` | `bound` and a recorded passing frob evidence event exists for the current digest; a recorded failure is `missing`, not `bound`. Owed only for critical items, judged at release by PM051 (evidence-strength.md 9.1 step 6) |
| `stale` | the digest of the evidence or the cited section changed since it was bound or last acked |

Items are ordered from weakest to strongest: **`missing` < `stub` < `planned` < `stale` < `bound` < `verified`**. A node with several evidence items takes the weakest of them (8 lithos rows mix resolving and unresolved selectors). Only a `requirements`-level node also takes its children's state (`[vmodel] narrow_via_children`, evidence-strength.md 6b); any other node with no evidence of its own is `missing`. Reports show both (`own: bound, children: stub`), so one test on a parent never masks unfinished design (15 lithos rows have all own selectors resolving and a child with unresolved ones). A node with no own evidence takes its children's state, shown as `via children`. **No own evidence and no children is `missing`, never vacuously bound or verified.** A written `verified_by sorry` on a node whose evidence is a stub or missing gives state `planned` and raises no VMOD004; a cited test that is skipped or `xfail` is a derived sorry bound to that test, gives no `planned` state and suppresses nothing. Lithos has 779 stub cases and no non-stub case is run today, so reports say "bound, never run" apart from "passed", and `verified` needs a recorded pass (section 12, question 14).

### 2.4 Rules

Existing ids are kept (VMOD001, VMOD002, SYS010, SYS011, PLAN052, PM047, PM048); new ones continue the VMOD family. Fifteen rules; VMOD003, VMOD015, VMOD016 and VMOD017 are not allocated because their ground is covered (unmet-need folds into VMOD001, orphan-row into VMOD002, childless-parent into VMOD001, arm-without-evidence stays PLAN006).

| Id | Name | Fires when |
|---|---|---|
| VMOD001 | unmet | a need has no requirement under it, or a requirement has no design and no evidence of its own, counting nesting transitively (2.2); a parent whose every child is stub or missing is reported on the parent once |
| VMOD002 | unjustified-design | a design satisfies no requirement, directly or through its nesting ancestors, as in VMOD001 (all 41 lithos `component_design` rows satisfy only a `system_design`, read as nesting; includes a materialized doc row that satisfies nothing; a top-level row never fires; a private `ref` is exempt) |
| VMOD004 | unverified-requirement | a requirement's state (2.3) is `missing`, `stub` or `stale`; `planned` is a stated debt, reported by the gate not by this rule |
| VMOD005 | untested-component | a component has no test unit bound by `frob:tests`, `verified_by` or a name match |
| VMOD006 | orphan-test | `frob:verifies` or `verified_by` names a node that does not exist, or a trace-annotated test binds to nothing |
| VMOD007 | trace-cycle | `satisfies`, `under`-read edges or `supersedes` form a cycle |
| VMOD008 | wrong-direction-or-skip | a cross-kind `satisfies` the wrong way round; a level skip (Error; a profile may turn the rule `off` per `[rules.VMOD008]`; under `strict-levels` it also covers skips the default profile allows) |
| VMOD009 | unowned-node | an accepted need or requirement has no owner after inheriting from its parent or the project default |
| VMOD010 | lifecycle-conflict | a `retired` or superseded node still has live children or evidence nothing else claims; a superseded node with no successor; an accepted node under a retired parent |
| VMOD011 | decision-incomplete-or-open | a decision has no `because` or `decides`, two heads in its chain, or is `proposed`/`provisional` and decides an in-scope node (Error only at release) |
| VMOD012 | disagreement | two sources for one id (two `text`, two doc tables), or two spellings of one edge that name different other ends. Agreement is silent; `frob:tests` and `frob:doc` are each honored and never both required |
| VMOD013 | stale-planned-marker | a written `verified_by sorry` on an obligation that a cited item now fills **at `bound`** (a real test unit or non-stub case): the debt is paid, remove the sorry. Beside a stub or nothing the state stays `planned` and the sorry is not stale (79 of lithos's planned selectors point at stubs); 120 are stale today |
| VMOD014 | evidence-not-evidence | any evidence item (a `verified_by` selector, a case path) that exists but is not a test fn or a non-stub case; a missing target is SYS011 |
| VMOD018 | evidence-does-not-reach (built; the "mismatch" scope below is the unbuilt remainder, reason `evidence-mismatch`) | evidence not exercising what it claims; decided by static reach from the test to the owner's target (evidence-strength.md 9.2); Unresolved when the walk meets an opaque call, never guessed; there is no `exercises` key |

SYS010, SYS011, PLAN052 (suspect evidence), PM047 and PM048 are reused unchanged. A `verified_by sorry` cites no selector, so a test that does not exist yet raises no SYS011 or MDL005 (148 of lithos's selectors name a missing target today and become sorries): a stated debt is one finding in the debt report (PLAN015), not an Error. The id is a family, not 15 switches: `[vmodel.rules]` can disable or re-severity any id.

## 3. Status, severity and gates

### 3.1 Status

Authored statuses are `draft`, `accepted`, `retired`. `implemented` is **not** an authored status: `built` is derived (a component with a bound code unit), so it cannot go stale the way hand-kept markers do. If a project's grimble already accepts `implemented`, it is read as `accepted` with an MDL012 finding (Error, baselined; shared/rules.md 6.1.1); `verified` is a computed state (2.3). A decision also takes `proposed`, `provisional`, `rejected` and `superseded` (4.3).

A node with no `status` reads as `accepted`: `[vmodel] default_status = "accepted"` is the project default, overridable per file, so v1-spelled rows with no status are checked and the checker is never silently inert. Scaffolding (5.4) writes `draft` explicitly. `draft` means well-formedness only (VMOD007, VMOD008 direction, VMOD012, VMOD013, VMOD014, SYS011); `retired` means VMOD010 only, and retired nodes stay readable (4.3).

### 3.2 One table: rule x status x gate

Severity for an `accepted` node, per gate. `-` means the rule does not run there. There are no Adv or Warn cells (shared/rules.md 6.1.1): a rule is Error, or Unresolved where it cannot decide. Check is the edit loop (scoped to the diff plus a reverse index, so deleting a test or heading reaches its node); Land is the merge gate; Release is the whole model in release scope (3.4).

| Rule | Check | Land | Release |
|---|---|---|---|
| VMOD001 unmet | Error | Error if new (3.3) | Error (unmet need: Error) |
| VMOD002 unjustified-design | Error | Error | Error |
| VMOD004 unverified-requirement | Error | Error if new | Error unless waived; any `planned`, `stub` or `stale` in scope: Error |
| VMOD005 untested-component | Error | Error | Error |
| VMOD006 orphan-test | Error | Error | Error |
| VMOD007 cycle | Error | Error | Error |
| VMOD008 direction / skip | Error | Error | Error |
| VMOD009 unowned | Error | Error | Error |
| VMOD010 lifecycle | Error | Error | Error |
| VMOD011 decision | Error | Error | Error if open on an in-scope node |
| VMOD012 disagreement | Error | same | same |
| VMOD013 stale planned | Error | Error only for sorries the diff made stale, rest baselined | Error |
| VMOD014 evidence-not-evidence | Error | Error | Error |
| VMOD018 mismatch | Error (Unresolved when opaque) | same | same |
| SYS011 / MDL005 broken ref | Error (a test not written yet is `verified_by sorry`, which cites nothing) | same | same |
| PLAN052 suspect evidence | Error | Error | Error |

**Ticket closeout** is a fourth gate, not a release column: PM047 (frob only) refuses `done` while any node the ticket `implements` is below `bound` or is `draft`. It runs at `frob ticket done`, in addition to Land.

Built (ticket ~XCTTEHR) as a release-gate audit rule, not yet a `frob ticket done` guard. Decisions: it is audit-only at the release gate (the conservative choice; no per-project default-off exists for rules); "below bound" is read from the design graph as an open PLAN005 or PLAN006 obligation or any written sorry, because the graph carries no `draft` status; a link that does not resolve is skipped, not reported.

Landing-ticket rule: a written `verified_by sorry` whose `ticket=` is the landing ticket and that is still open is an Error at Land. A sorry that names a **ticket id** which is terminal while evidence is still not `bound` is an Error everywhere (a task id such as `T10` is never terminal, so this rule applies to ticket ids only). A newly accepted node that fails closure is an Error at Land.

### 3.3 Ratchet and the failing sibling

> **Superseded in part** (section 12, item 17). The baseline is not its own file: the keys below are `[grimble.VMOD0xx]` tables of the one baseline file, written by `baseline adopt` and `baseline prune` ([config-consolidation.md](../shared/config-consolidation.md) 4.3 and 7). The key shape and the rule that a land appends nothing stand. "Land with no baseline file yet" no longer reports a Warn: a new rule is an Error and its standing findings are adopted in the same change.

The adoption path is a **committed baseline** in its own file, `vmodel-baseline.toml` (like `frob-baseline.toml`; not `frob.lock`), holding the **set of keys** that fail today, one sorted entry per line so merges are easy. The key is `(rule, node)` for node-level rules (VMOD001) and `(rule, node, selector)` for **evidence-level** rules (VMOD004, VMOD013, VMOD014, VMOD018, and written sorries, keyed by node and obligation). A coarser key would let a newly stale sorry on an already listed node pass (117 lithos stale markers sit on 24 nodes), and the finer key is also how a new sorry is told from a baselined one (3.4).

The **ratchet applies only to rules whose Land cell in 3.2 is Error** ("Error if new"); an Unresolved finding is never baselined (shared/rules.md 6.1.1). Land fails on any such key not in the baseline on an accepted node. A count would be gameable (fix one, add one; demote to `draft`; delete the row), so the gate also reports every **demotion, retirement and deletion** of a node as an Error finding keyed to the node, using the reverse index (baselined like any other, so a deliberate demotion is adopted once).

**Land with no baseline file yet:** every key that would be "if new" is reported as an Error, and the message carries the exact command to write it (`grimble vmodel baseline write`), so adoption is one explicit commit and never a silent pass or a surprise wall of Errors. Nothing is appended to the file by a land: appended snapshots would conflict on every land. History (counts by state, age of each written sorry, burn-down by ticket) comes from per-land records or from the file's git history.

Precondition for every gate: a grimble sibling that **times out or emits unparsable output fails the gate** (ticket 01M9TY86KFYMF49J3CF0H391B2). Silent success on a dead checker is the worst case for a gate; the check "did the checker run" is an Error, not a rule id.

### 3.4 Release profile, waivers, planned evidence (`verified_by sorry`)

- **Release scope** selects on a node clause and a config list. A node may carry `tier "v0"` (additive clause), **inherited downward along nesting**. A milestone is a named set in `[vmodel.release]` in `grimble.toml` (reviewed like code): `milestones.v0 = { tiers = ["v0"], roots = ["need_x"] }`, where a root includes its subtree. `grimble release --milestone v0` checks that scope, so an early tier is not blocked by a later one. **A node with no tier is in every scope**, so nothing drops out silently, and the release report lists what the scope excluded.
- **Accepted debt:** `accept` replaces the former `waive`; it lists in the release report, expires, and needs a separate reviewer. `planned` is not an accept. VMOD019 is retired: an expired accept is an ordinary finding again.
- **Planned evidence:** `verified_by sorry [for OBLIGATION] because="<reason>" ticket=ID until=DATE;`, a clause of the model, in place of the retired `// planned:` comment marker. It is the existing `sorry` (PLAN015: Error at every gate, like every rule, shared/rules.md 6.1.1; it taints, and `grimble status --sorry` lists it), not new grammar. A new sorry must name a ticket or a configured task id (`[vmodel] task_id_pattern`; lithos cites `T10` style). Bare ones already in the baseline are allowed (baselined Errors; Error at release). A cited test that is skipped or `xfail` needs nothing written: it is a derived sorry bound to that test (evidence-foundations.md 7).

## 4. Derive, do not hand-write

A fact is written once where the author already is, and the other end is derived. The graph file is a cache plus what code cannot express. All derivation is **additive**: no v1 spelling stops working, and no derived edge overrides a declared one.

### 4.1 Derived links

| Link | Derived from | What stays declared |
|---|---|---|
| component exists | `// frob:satisfies REQ` on a code unit; a planning `impl` | the annotation |
| design satisfies requirement | the same annotation; a ticket's `implements` through `frob:ticket` (offered as `suggest`, never auto-accepted) | non-component designs, many-to-many |
| code to its tests | existing `// frob:tests path::fn`; name/file match | none |
| requirement verified | `// frob:verifies REQ`, the doc row's evidence column, a scenario's `verified_by` | manual evidence and reason |
| doc `ref` | existing `ref`, and `// frob:doc` (the code-to-anchor spelling of the same edge) | none |
| need exists | a planning goal under an actor | needs with no actor |
| requirement exists | **opt-in doc tables** (4.2) | `status`, `owner` overlay |
| provenance and impact | `frob:ticket`, commit trailers, `changelog.d` | feeds impact and staleness, never closure |

An edge exists if either side states it; VMOD012 fires only when the two sides disagree. New directives `// frob:satisfies ID` and `// frob:verifies ID` follow the directive DSL ([code-model.md](../shared/code-model.md) section 8).

### 4.2 Doc tables are an opt-in source, never an id shape

A doc table becomes a source of nodes only when declared, with named columns:

```
[[vmodel.tables]]
doc = "docs/design/grimble/system-requirements.md"
id = "ID"  text = "Requirement"  evidence = "Evidence"  status = "Status"
level = "requirement_spec"
```

Never by id shape: lithos has 1499 code rows and a decision register that must not become requirements. **One source per id**: a `.grmb` entity may overlay `status` and `owner` on a materialized node, but a second `text` is an Error (VMOD012). External id schemes (`U-D26`, `CANON K8`) are config: `[[vmodel.ids]] scheme pattern defined_in`; the id is the node's name in every rule and report, with no alias entity. Decisions materialize from register rows by the same mechanism.

### 4.3 Decisions and refinement history

The result must show how the spec got here, not only where it is. A `decision` is a recorded choice among alternatives, with clauses (all additive): `decides X` (the one spelling; there is no `about`), `because "..."`, `rejected "ALT" because "..."` (repeatable), `evidence` (spike, trial, benchmark), `date`, `source` (who or what ruled), `status` (`proposed`, `provisional`, `accepted`, `rejected`, `superseded`), `replaced_by`, `erratum`.

Retired and superseded nodes stay readable; nothing pressures deletion (VMOD010 only checks the chain is consistent). `grimble vmodel history NODE` prints the supersedes/`replaced_by` chain, the decisions about it with their rejected alternatives, and the tickets that changed it. `grimble vmodel show NEED` renders one view per need: the need, its requirements, designs, evidence state per item, waivers and decisions, with the anchored prose inline, so product, design and refinement read in one place.

### 4.4 Staleness (PLAN052)

The digest of a piece of evidence is exactly: the body of the selected test unit (or the case's `expect.toml` and inputs), the **section under the cited anchor** up to the next heading of equal or higher rank, and the **ref'd symbol's body when `ref` names a symbol** or the unit is annotated. A `ref` to a file with no symbol is **never digested whole** (many lithos `c_*` refs are `lib.rs`): it is reported as an Unresolved "unpinned ref" finding (the rule cannot decide, so it is never an Error and never baselined) and the node gets no digest from it. Edits elsewhere in a file never stale a node; mtime is never read. Basis is `frob.lock`; `frob ack` accepts.

## 5. Reports, impact, next actions, scaffolding

All views are over the one graph, `--json` and text. They run in process (no `grimble --json` round trip), honor `[check] exclude` as a scan filter only (it limits which files are scanned for findings, never which files can be cited as evidence or ref targets: grimble.toml's exclude, not frob.toml's, and a case or doc under an excluded directory still resolves), and `--json` on a large model has an NDJSON form (one node per line, opt-in) because an 8.8 MB single document timed out for lithos. Budget: under 2 s cold and 200 ms incremental on a 119-row, 1507-case model; results cached by node digest.

### 5.1 Coverage and status

`grimble status --vmodel` prints, per need, requirements by stage, and always separates `bound` from `verified`:

```
need                       reqs  specified  designed  built  bound  verified
n_trust_gate                  3          3         3      2      2         0
  unspecified: 0  unbuilt: 3  missing: 4  planned: 2  stub: 1  stale: 1  via-children: 1
```

`--json` emits per node `{parents, children, evidence: [{item, state}], waivers, decisions}` with state one of 2.3. Reports say "bound, never run" apart from "passed".

### 5.2 Impact

`grimble vmodel impact NODE`, and `--diff BASE..HEAD` which takes the changed anchors, tests, cases and units, then their ancestors, then a runnable test selection (usable as `frob test run --select`) and the tickets that previously touched them. A changed requirement body marks downstream evidence `stale` until re-run or acked.

### 5.3 Next actions

`grimble vmodel next` returns an ordered typed queue, each entry shaped as a ticket and carrying the node id, the rule id and the exact command (left of the V first):

| Order | State | Action |
|---|---|---|
| 1 | need with no requirement | write requirements (`--type story --implements design:NEED`) |
| 2 | accepted requirement with no design | design it or mark `draft` |
| 3 | design with no component | build it |
| 4 | component with no test | write the test |
| 5 | `stale`, `stub` or failing evidence | re-verify |

### 5.4 Scaffolding

`grimble init --vmodel` seeds `design/needs.grmb` and `design/requirements.grmb` with explicit `status draft` skeletons so the first `frob check` is clean, with per-kind (library, cli, service) non-functional seeds from the `R-PLAT`, `R-RES`, `R-COMPAT` rows. Promoting a node to `accepted` is what turns the checker on for it.

## 6. Smaller surface, and where it lives

- **Levels and verbs:** unchanged. v2 reduces the surface by deriving, not by removing: one canonical clause for evidence (`verified_by`; the old spellings stay deprecated under MDL012), one inverse annotation (`frob:verifies`), no new verbs.
- **Where rules live:** a **built-in pack** (`vmodel`), on when the first `vmodel` entity exists or by `[grimble] packs`. A project with no vmodel sees zero findings and pays zero cost. Entity syntax stays in core (a parser cannot be extended by a pack).
- **Planning entities:** one closure checker runs over vmodel and planning, one finding per root cause (13.3). v2 adds no fourth spelling.
- **Claims:** deferred. A claim as the strongest evidence (`verified_by claim X`) waits until proof rungs are settled; SYS010 is untouched.

## 7. Worked example

The `frob check` exit contract in v1 spelling plus additive v2 clauses (the `exit_code` fn is illustrative):

```
artifact n_trust_gate : requirements {
  text "A maintainer can trust that a change which lands passed the checks.";
  owner "release_manager";
}

artifact r_gate_exit : requirement_spec {
  satisfies n_trust_gate;
  ref "docs/design/shared/cli-contract.md#12-output-contract";
  verified_by "crates/frob/tests/check_verb.rs::error_finding_exits_1_and_fail_on_none_exits_0";
}

decision d_exit_code { decides r_gate_exit;
  because "A single numeric gate is scriptable from any CI.";
  rejected "one code per finding family" because "callers parse codes, not families";
  status accepted;
}
```

and in code, with no design entity written:

```rust
// frob:satisfies r_gate_exit
fn exit_code(report: &Report, fail_on: FailOn) -> i32 { /* ... */ }

// frob:verifies r_gate_exit
#[test]
fn error_finding_exits_1_and_fail_on_none_exits_0() { /* ... */ }
```

The checker derives an implicit component, reads the requirement as `bound` (shown "bound, never run" until a recorded pass makes it `verified`) and the need as `bound` via children. Delete the test and the requirement becomes `missing` (VMOD004), the component untested (VMOD005), and `frob land` refuses the diff: the `(VMOD004, r_gate_exit)` pair is new against the baseline. Edit the anchor text and the digest changes, PLAN052 marks the test `stale` until re-run or acked, and `grimble vmodel impact r_gate_exit` lists `exit_code`, the test and the tickets that last touched them.

## 8. Dogfooding on frob

| Trace | Need | Requirement | Component and evidence |
|---|---|---|---|
| Exit contract | a maintainer can trust a landed change | `cli-contract.md` 12 exit codes | the exit-code fn and `check_verb.rs::error_finding_exits_1_...` |
| Capped reads | grimble never reads unbounded input | `R-RES-3` (already a vmodel row) | `gob-fs/src/ensure.rs::read_regular_capped` and its named tests |
| Spans in multi-line className (crunk) | a finding points at the real line | TW001/TW004 real span | `utility_range` and the test of ticket 01M9MHQ25W3TDT3TFVTJ0580BN |
| Oversize file hint | a failed read says what to do | READ001 names the directory to exclude | ticket 01M9MHQ2K1WSQENR08NBBZNM9Z |

Steps: (1) declare the `system-requirements.md` table in `[[vmodel.tables]]` and delete the hand mirror and its pinning test; (2) add `frob:satisfies` to the components behind the four traces; (3) run `grimble status --vmodel` and file tickets from `grimble vmodel next`. If the checker reports nothing useful on frob, the design is wrong. PM047 is turned on for frob only.

## 9. Migration and first slice

### 9.1 Migration is nothing

The current syntax is accepted unchanged: five levels, `kind artifact`, `ref "path#anchor"`, `verified_by "path.rs::fn"` and case paths, `satisfies`, `verifies` (`refines`, `allocates` and `blocked_by` are deleted, 2.2). Everything in v2 is an additive clause (`status`, `owner`, `waive`, decision clauses), a comment directive (`frob:satisfies`, `frob:verifies`) or config; planned evidence is the existing `verified_by sorry` clause, not a directive. MDL012 keeps warning only for spellings already deprecated. Nothing is removed in major 2, and removal of any v1 spelling is a separate, later user decision. The fixture disagreement (`kind requirement; level system` versus the spec's form) is fixed in the corpus by the same PR that touches fixtures.

### 9.2 Slice 1: a read-only report

No grammar change, no new gate, no migration. One PR:

1. `grimble status --vmodel [--json]`: the coverage table and the per-node `{parents, children, evidence state}` triple of 5.1, over existing vmodel entities and planning artifacts, reading v1 levels through 2.1 and the nesting read of 2.2, with the six states of 2.3 (`stub`, `planned` recognized; `verified` shown only when a record exists, which is none yet).
2. `[vmodel] default_status` (default `accepted`) and `[check] exclude` honored as a scan filter only: it never narrows resolution, so evidence selectors, case directories and refs under an excluded directory (for example `conformance/**`, `docs/spec/**`) still resolve.
3. VMOD001 and VMOD004 reported by `status --vmodel` only (Advisory was retired, shared/rules.md 6.1.1; slice 1 shipped them as report lines, not rule findings). VMOD004 does not report scenario arms: an arm with no `verified_by` is owned by PLAN006, so there is no duplicate finding.
4. A corpus test over the repository's own `design/` that pins the counts.

Everything else is a follow-up (section 11). Documentation consolidation of the 32 rule files is not part of the slice.

## 10. Trade-offs considered

- **Three-level rewrite (earlier draft of this page).** Simpler surface, but it made 98 of lithos's edges illegal, dropped three accepted verbs against D164, and merged two levels the `strict-levels` profile needs distinct. Rejected for the hybrid: keep v1, change how it is read.
- **Checks only, no derivation.** Cheapest, but the hand-kept mirror stays. Rejected for opt-in derivation.
- **Drop `vmodel` for planning and tickets.** Tickets close and are forgotten; planning has no home for non-functional requirements or decisions. Kept both, with one checker.
- **Global strictness.** All-or-nothing adoption. Per-node status plus a set-valued ratchet is more machinery and is what lets an existing repository adopt it.
- **Pack versus core.** A built-in pack keeps load off projects that do not model needs; cost is a grammar/rules seam to test together.

## 11. Consumer requirements (lithos) and follow-up tickets

Lithos (119 rows, 1507 cases) reviewed this page; its requirements and breaks are folded into the sections above. Where each lands:

| Lithos ask | Where |
|---|---|
| Current syntax accepted unchanged | 2.1, 9.1 |
| `// planned:` marker, stale is an error, suppresses SYS011/MDL005 (asked for as a comment marker; delivered as `verified_by sorry`, which cites nothing) | 2.4 (VMOD013), 3.4 |
| Case dir with `expect.toml` is evidence, honor `status = "stub"` | 2.3, `[vmodel.evidence.case]` |
| Configurable id schemes | 4.2 |
| `frob:tests`/`frob:doc` either side, report only disagreement | 4.1, VMOD012 |
| Staleness by hashing the cited unit/case/section/symbol | 4.4 |
| Stage-gated debt with ratchet | 3.3, 3.4 |
| Default noise policy (private refs exempt) | 2.4, `[vmodel.noise]` |
| Join vmodel rows with goals (lift MDL006) | 2.2 |
| `[check] exclude`, performance | 5, 9.2 |
| Reports {parents, children, evidence state}, diff impact | 5.1, 5.2 |
| Refinement history, one view per need | 4.3 |
| Failing sibling fails the gate | 3.3 |

Follow-up tickets (each its own small PR, in order):

1. Sibling timeout / unparsable output fails `frob land` (exists: 01M9TY86KFYMF49J3CF0H391B2).
2. Slice 1: `status --vmodel`, `default_status`, exclude, two report-only rules (9.2).
3. Written `verified_by sorry` as a rule input: VMOD013, no SYS011/MDL005 for an unwritten test, ticket naming (3.4).
4. Case evidence kind and stub handling; `[[vmodel.ids]]` schemes.
5. `frob:satisfies`, `frob:verifies`, `frob:doc` derivation and VMOD012.
6. `status` field, gradual severities, the one rule table (3.2).
7. Digest and PLAN052 per 4.4.
8. Committed baseline file (set of keys), demotion/deletion report, per-land debt records (3.3).
9. Release profile, tier clause and milestones, waivers, VMOD019 (3.4); PM047 closeout for frob (3.2).
10. Opt-in doc tables and the frob dogfood conversion (4.2, 8).
11. Lift MDL006/MDL014 for goal joins (2.2).
12. Decision clauses, `history`, `show` (4.3).
13. `impact`, `next`, NDJSON and the performance budget (5).
14. A recorded test-result source so `verified` exists (2.3).
15. Scaffolding, and consolidating the 32 rule pages into this one.

## 12. Decisions and open questions

Taken by the decider (Fable) on this draft; the user may overturn any of them:

| # | Question | Decision |
|---|---|---|
| 1 | Three kinds or five levels | Keep five levels; kinds are only a report grouping |
| 2 | Need and goal | A goal is a need; not every need is a goal |
| 3 | Doc rows as a source | Opt-in per table with declared columns |
| 4 | New directives | Additive; `.grmb` edges stay |
| 5 | Strictness | Per-node status; v1 rows with none read as `accepted` |
| 6 | Ratchet baseline | Committed file, set of keys: `(rule, node)`, or `(rule, node, selector)` for evidence-level rules |
| 7 | PM047 | On for frob only (a closeout gate, 3.2) |
| 8 | Release, unverified requirement | Error, with an explicit waiver |
| 9 | `owner` | Optional, advisory, inherited |
| 10 | Pack and v1 | Built-in pack; v1 kept |
| 11 | Claims | Deferred |
| 12 | Performance | Under 2 s cold, 200 ms incremental; NDJSON opt-in |
| 13 | Bare `planned` | A new `verified_by sorry` names a ticket or task id; baselined bare ones stay baselined Errors, Error at release (the `planned:` marker itself is retired) |

Items 14 to 17 were open here and are now settled in one place, [config-consolidation.md](../shared/config-consolidation.md) section 7, which holds the reasons. Where that page and the text above disagree (3.3 and 3.4 name `vmodel-baseline.toml` and `grimble.toml`), that page wins.

| # | Question | Decision | Where |
|---|---|---|---|
| 14 | Where is a "recorded passing result" stored? | Owner decided: a **generated run record**, never `frob.lock`, never in the tree, keyed by `(selector, evidence digest, commit, platform)`. The CI record for the exact commit is authoritative at release; the copy under `.frob/runs/` is for display only. A generic result file (one JSON object per line with selector and status, or JUnit) is accepted; the importer stamps commit, digest and platform itself. Answered by evidence-strength.md 9.1 step 6: frob's own test-evidence events are the source, and PM051 judges them at release for critical items; a normal obligation is met at `bound` | config-consolidation.md 4.5 and 7 (c) |
| 15 | Release scope: tier, milestone, or both? | Owner decided: both, one list. A node may carry `tier "v0"`, inherited down nesting; a milestone is a named set of tiers and root node ids in `[vmodel.release.milestones]` of the host config file. A node with no tier is in every scope; a tier no milestone lists and an undefined milestone name are Errors | config-consolidation.md 7 (b) |
| 16 | Authored `implemented`? | Rejected (coordinator decision, confirmed): status is derived from evidence, and an authored claim cannot be falsified. A row that carries it is read as `accepted` and raises MDL012 (3.1) | config-consolidation.md 7 (d) |
| 17 | Where does the baseline live? | In the one baseline file, as `[grimble.VMOD0xx]` tables of the existing store (rules.md 6.1.2), one sorted entry per line. There is no `vmodel-baseline.toml` and no `grimble vmodel baseline write`; `baseline adopt` and `baseline prune` are the writers. Nothing is appended by a land | config-consolidation.md 4.3 and 7 (a) |
