# Evidence strength: every promise the model makes is owed proof at the right level

> **Status:** draft | **Owner:** grimble | **Decisions:** section 11 (decided and folded in); later owner decisions in [evidence-foundations.md](evidence-foundations.md), "Decisions recorded 2026-12-15" | **Audience:** contributor | **Implementation:** planned

One purpose: make every fact a `.grmb` model states about code (a step fact such as `idempotent`, an outcome arm, a requirement, a flow, a security claim, a fault policy) something the checker demands evidence for; make an evidence item count only when it is a real test or proof **at the level of the promise**; and make what really matters need two independent kinds of it. A proposal, built on [vmodel-v2.md](vmodel-v2.md) (six evidence states, rollup by the weakest child) and the one evidence relation of [grmb-selectors-exceptions.md](grmb-selectors-exceptions.md) 8.3. We are before v1, so it deletes as well as adds (section 8). Everything grimble decides here is **static**: it never runs a test and never reads CI output. Severities follow [shared/rules.md](../shared/rules.md) 6.1: Error, Unresolved or off, per gate. Examples use the approved renames of [keyword-renames.md](keyword-renames.md) (`on_fault`, `propagate`).

## 1. The gap

- **Anything counts as evidence.** PLAN005 and PLAN006 accept an evidence clause when its selector matches anything (`Cx::ok`, `own_verified` in `crates/grimble-bind/src/plan.rs`). `verified_by "api/pay.py::charge";` names the handler itself and passes. The only test predicate in grimble-bind (`eval.rs` `is_test_unit`) is path-based, so a helper under `tests/` is a "test".
- **Facts are trusted.** `step system.charges : { ok, declined } idempotent;` is read only by PLAN016 (a `retry` repeats a step that lacks the word). Writing the word silences the rule; nothing asks for proof.
- **Level is ignored.** A unit test of one function "covers" a frontend-to-backend flow or a whole scenario, and a requirement is `verified` through its components' unit tests. PLAN050 (level mismatch) was never built.
- **Strength is flat.** A key property is covered by one test like a trivial one; forty cases of one looped runner look like forty proofs. The only scale, `proof L1..L5` on claims, has no meaning defined in the language.
- **Holes.** A `boundary` predicate cannot carry evidence (MDL000); AMB008 checks the system fault policy but not a scenario override.

## 2. Promise, obligation, evidence

A **promise** is a model fact that is true or false of the running system. The checker derives one **obligation** per promise; the author never writes one.

| Class | Decided by | Promises | Rules |
|---|---|---|---|
| A. model-decidable | the model alone | exhaustive arms, `closed` sets, `fails with`, retry has `max`, `requires` acyclic, `one_of exclusive`, label and trust lattice | MDL022-MDL034, AMB003, FLOW001-003 |
| B. code-decidable | binding and static code facts; Unresolved where opaque | a step has an impl, outcome maps cover producible errors, behaviour implies a flow, `never NODE uses ATOM`, grants, contract shape | PLAN003, PLAN041/042/044, SYS015, CLAIM004, CAP001, SYS006 |
| C. behavioural | a run or a proof tool | the tables of 2.1 | this page |

A and B need no evidence clause: the verdict is recomputed on every check. `noflow` and `reach` are class A only as statements about declared flows, which says nothing about code, so each also owes class C evidence.

### 2.1 Class C obligations: the owner decides the level

**Level is orthogonal to the kind of obligation.** An arm, a fact or "it works" can sit at any level. The rule is one line:

> An obligation is **owned** by the entity whose body it hangs off. Its required level is the **paired test level of the owner's V-model level** ([grmb-entities.md](grmb-entities.md) 4.5; planning entities get their level from [planning-binding-and-chains.md](planning-binding-and-chains.md) 13.3). An evidence item counts only when it reaches the owner's target at that level (4.1) **and is direct for that owner**: a test whose path enters the target through a unit another owner binds is transit, and transit never counts, for any tier (evidence-foundations.md 5, decision 1).

| Obligation | Owner (where the promise is written, and where its evidence goes) |
|---|---|
| "it works" | the entity itself: goal leaf, scenario, impl, waypoint, page, flow, contract, artifact, claim |
| arm `(step, variant)` of a `=>` or `handle` block | the **scenario** that holds the arm (`for STEP.VARIANT` on the scenario) |
| outcome-map entry `source => variant` | the **waypoint** (or flat impl) that holds the map (`for STEP.VARIANT` on it) |
| step fact `idempotent` | each **impl** of the step (`for idempotent`); a step has no level |
| fault policy | the scenario for an override; for the system policy, the scenarios it governs |
| boundary predicate | the boundary, which takes the level of its flow |

| Owner | V-model level | Paired test level | Reach level and target (4.1) |
|---|---|---|---|
| goal under an actor; `requirements` row | `requirements` | `customer_test` | owes nothing of its own: its state is that of the scenarios and rows under it. PLAN005 and VMOD004 do not apply. A `verified_by` written here is optional extra evidence, judged at `system` level like any other and joined by weakest-of |
| goal under a goal; `requirement_spec` row | `requirement_spec` | `customer_test_plan` | `acceptance` (4.1): through the actor's real affordance, for a scenario that satisfies it. **An artifact: at least one unit of every design that satisfies it**, through nesting |
| scenario, fault policy; `system_spec` row | `system_spec` | `system_integration_test_plan` | `system`: the scenario's entry realization and a unit of the impl of the step concerned (the arm's step; else the last step of the main chain); a row: as above |
| flow, contract, page, boundary; `system_design` row | `system_design` | `subsystem_integration_test_plan` | `subsystem`: both ends (producer and consumer units; units of two component children) |
| impl, waypoint; `component_design` row | `component_design` | `component_unit_test` | `component`: a unit bound by the owner (a row: its `frob:satisfies` units) |
| claim | what its proposition names: one node (`never`, `assumed "..." on`) is `component_design`; two nodes (`noflow`, `reach`) are `system_design`; a planning entity (`bound`) is that entity's level | its pair | as that level, plus the automatic static item (4) |

The same pair `system.charges.declined` can be owed twice, each at its own level: as the scenario's arm (system: a test must drive the entry and reach the impl of `charges`) and as an entry in a waypoint's outcome map (component: a unit test that makes the unit produce `declined`). A `match` inside a function with no model entity is not an obligation; it is covered through the impl bound to that function. Evidence written on one owner never discharges another owner's obligation, and every bound unit is tested on its own: an end-to-end test cited on an impl it only passes through is listed as `supporting (transit via UNIT)` and fills no slot. An impl binds to a step, not to a scenario, so **an impl is always a unit-level owner**, whatever nodes its waypoints touch: `idempotent` on an impl needs unit evidence. Cross-component behaviour, repeat-safety across a boundary included, is the scenario's own claim at the scenario's level (its arms and "it works"). 13.3 is used as it stands.

An artifact's `ref` is its **identity** (the document anchor or code unit it describes), never evidence. A subject with nothing bound has no reach target; that is already PLAN003/PLAN004/VMOD001.

## 3. Mechanism: keep `verified_by`, derive the obligation

`verified_by` stays the one evidence clause. Two changes: `for` may name a step fact, and the clause is accepted in a `boundary` block. Kind, level and strength are never written. `verified_by manual` is deleted.

```
verified_by = "verified_by" selector [ "for" obligation ] ";" ;
obligation  = pair | "idempotent" | "atomic" | "compensate" | "within" ;   (* step properties: step-properties.md *)
critical    = "critical" ";" ;             (* section 5 *)
```

Code side, one spelling of the reverse link, the `frob:verifies` of vmodel-v2 4.1: `// frob:verifies impl/web_app.checkout.system.charges for=idempotent`.

**The `vmodel NAME { kind K; level L; }` block is replaced** (decided by the user) by one item head per kind, with the level in the header as on `node` and `actor` (`:` reads "has type"):

```
artifact = "artifact" name ":" level ( ";" | "{" { ref_cl | link | critical | verified_by | common } "}" ) ;
decision = "decision" name "{" { "decides" ref ";" | decision_cl | common } "}" ;

artifact r_gate_exit : requirement_spec {
  satisfies n_trust_gate;
  ref "docs/design/shared/cli-contract.md#12-output-contract";
  verified_by "crates/frob/tests/check_verb.rs::error_finding_exits_1_and_fail_on_none_exits_0";
}
decision d_exit_code { decides r_gate_exit; because "one numeric gate is scriptable"; }
```

`vmodel`, the `kind` clause on it and the `level L;` clause are removed, and with them the deprecated `kind test` form (`runnable`, `verifies` as evidence). A level is required for an artifact and impossible on a decision, so two MDL014 cases disappear. "Row" in this page means an `artifact`.

| Option | Verdict | Reason |
|---|---|---|
| **Derived obligation + `verified_by ... for`** | chosen | the promise is written once; forgetting evidence is a finding; reuses a clause readers guess right |
| Evidence inline on the fact (`idempotent because [tests]`) | rejected | clutters the header; a step is shared and each impl needs its own evidence |
| Author declares the obligation, or a `claim` per fact | rejected | written twice; a forgotten half is silent |
| A central obligations table | rejected | drifts. The derived list is in `grimble status --vmodel --json` |
| Written kind or level, on the clause or in a case file | rejected | a label nobody checks; copied onto hundreds of cases it passes |
| A count ("N tests") or a manual sign-off | rejected | copies satisfy a count; a sign-off is not checkable |

## 4. What makes an evidence item count

An item **counts** towards an obligation only when all of these hold. A check that cannot be decided is Unresolved and the item does not count: never guessed, never a pass, never an Error.

1. **It is evidence.** The selector resolves to a unit the universal model marks as a test (`gob_symbols` `ATTR_TEST`, set by the Rust and Python adapters, or the TypeScript adapter's `TestRole`), a proof harness, or a non-stub case. A handler, or a helper under `tests/` (`tests/conftest.py::make_order`, `tests/common/mod.rs::helper`), is VMOD014. This precedes every other rule.
2. **It asserts.** The evidence pass computes assertion presence itself (the TESTQ001 detector), whatever that rule's severity; a proof harness's own assertion counts. Two items whose only assertion is the same shared helper are one item.
3. **It reaches the target, at the owner's level, and the target is not mocked.** Section 4.1.
4. **Property items generate the input.** A generated variable must flow, inside the test function, into a call that reaches the target.
5. **Step-property items are ordinary direct items, and a test-defined store double never counts by itself.** An item cited `for idempotent`, `atomic`, `compensate` or `within` is judged by the general defeaters (the bespoke shapes of [step-properties.md](step-properties.md) 3 are dropped, [code-proofs.md](code-proofs.md) 11). An item that runs on a test-defined double of an owned store does not count (`double-undeclared`) **unless the double is a declared `double` item whose conformance evidence holds**: the same cases against the double and a real store, plus the fault case of the property cited (else `double-unverified`; evidence-foundations.md 6.2). A property the code-side check proves by certificate owes no evidence. An undecided verdict never passes by default: it is discharged by an ordinary direct counting test, by a written `verified_by sorry`, or by an `accept` that carries a `reason=` code and a live independent approval at its class's tier ([independent-approval.md](independent-approval.md) 4); an `accept` with no `reason=` code never parks an Unresolved finding (EXC016). Capability uses: CAP008.

**Kind** is detected, never written:

| Kind | Detected from |
|---|---|
| `test` | an example-based test unit; a case runner |
| `property` | a generative test (`proptest!`, `quickcheck`, `hypothesis`, `fast-check`) or a fuzz target |
| `static` | a proof harness (`#[kani::proof]` and similar); the two automatic items below |
| `differential` | a case runner with a checked `oracle` (4.2) |

Two automatic `static` items, with nothing written, each only while nothing Unresolved touches the nodes: a `never` claim that CLAIM004 proves; a `noflow A -> B` whose code dependency graph has no import or call edge, in either direction, between a unit A owns and a unit B owns. An edge either way defeats the item (decided: a call runs against the data flow it carries as often as with it, so only the absence of any edge is evidence of no code path). A declared flow between the two nodes, in either direction, withdraws the item instead: it is not issued and the claim is not marked Refuted, so the claim holds over declared flows only and CLAIM001 stays directional and unchanged; the boundary test the claim cites carries the dependency half. For a `never` claim the second kind must reach a unit on a call path the CLAIM004 walk examined (an entry of the node's owned code), not any leaf the node owns. **Strength** is the number of distinct kinds among the counting items; more tests, or more cases, of one kind never add strength.

### 4.1 Reach and level, derived statically

The level of a test is never written and never read from a run. It is derived from the calls the test (or a helper in its file) makes, where they resolve:

| Level | The test statically |
|---|---|
| `component` | calls a unit of the target |
| `subsystem` | calls a unit at **each end** (a producer-bound and a consumer-bound unit; units in two nodes) |
| `acceptance` | names the actor's affordance (page route, public route, CLI command) and calls no impl unit directly; equal to `system` for `timer` and `device` actors ([step-properties.md](step-properties.md) 5) |
| `system` | calls or names the scenario's entry realization, and the walk through resolved calls from there reaches the later impl (or the test also names that step's route) |

- **A literal stands for one end only.** A route, topic or page literal that matches a realization counts as that end, by text match: this part is a declared convention, not derived. So a literal alone never makes a test `subsystem`; a contract test counts only as a pair (a consumer-side test and a provider-side verification, joined by the same literal, one reaching each end); and an E2E test (Playwright, Cypress), which drives URLs, matches by the entry's page or route literal plus a later step's literal.
- **Opaque is Unresolved, once per test**: an unknown receiver, a pytest fixture, a `dyn Trait`. VMOD018 is an Error only when decided: every call resolves and none is in the target.
- **Mocks.** If the test file patches a symbol in the target (`mock.patch`, `jest.mock`, `mockall`) the call does not count. A store mocked or doubled *below* the target (the handler's database client) is not seen by this check; it is judged by the provenance rules of evidence-foundations.md 6.2 (`double-undeclared`, `double-unverified`, or a declared `double`).

### 4.2 Conformance cases and looped runners

A case directory is data; what runs is its **runner**. The first consumer has about 1,560 cases (981 stubs), almost all run by one loop with one assert.

- **The runner function is the evidence unit**, and the only source of level and kind. All cases of one runner are one item. There is no case-side `level`, `verifies` or `exercises` field: a looped runner reaches everything, so a label copied onto 580 cases would pass. Cross-component cases get **their own runner function**, whose reach gives them their level.
- **A stub case never counts** (`status = "stub"`); once runners exist (slice 7), neither does a case no declared runner selects.
- **The subject must be inside the runner's reach**; `// frob:verifies ID` on the runner function is the reverse link.

  ```toml
  [[evidence.runner]]
  cases    = "conformance/differential/**/expect.toml"
  unit     = "crates/lithos-conformance/tests/differential.rs::peg_agrees"
  oracle   = "crates/lithos-peg/src/lib.rs::parse"       # optional: kind `differential`
  compares = "crates/lithos-syntax/src/lib.rs::parse"    # required with oracle
  ```

  `oracle` is checked: the runner must reach both, and the oracle's reach must not overlap the reach of `compares`, ignoring the standard library and `[evidence] shared` globs. The differential item fits only obligations whose reach target lies under `compares`.

## 5. Critical, and how it combines with level

Two tiers, constants: **normal** needs one kind, **critical** needs two distinct kinds. Critical is **derived from model facts** (list approved by the user):

| Derived critical | Why |
|---|---|
| the `idempotent` obligation of a step that a `retry` (arm or fault policy) repeats **and** whose impl reaches a state-changing capability atom (a write to a store, file or network, as CAP computes) | a repeated write is where duplicates happen; the fault policy repeats every system step, so "repeated" alone would mark everything |
| a flow whose label is `Pii` or `Secret`, and its contract | data that must not leak or corrupt |
| every `boundary` (`endorse`, `declassify`) | the only legal trust or label change |
| a `never` or `noflow` claim | a negative security guarantee |

A written `critical;` (on a goal variant, scenario, impl, page, artifact, claim, flow or contract) only **raises**. Inheritance has two steps and no more: a `requirements`-level owner, which owes nothing itself, passes `critical` to the owners directly under it (the scenarios that realize it, the spec rows that satisfy it); any other owner passes it only to owners **of its own reach level** (a scenario to its arms and policy override, a spec row to spec rows nested under it). It never descends to every impl.

Lowering is not possible in the model or the config, and the baseline is not a back door. **A baseline is an adoption aid, not a waiver** (decided by the user): it exists for dogfooding frob itself and for a consumer who upgrades and meets new rules, a one-time ratchet that only shrinks (shared/rules.md 6.1.2). So a VMOD021 finding on a critical obligation is **not baselinable at the release gate**. The one exit is `accept VMOD021 on X owner=ID until=DATE because="..."`, with an owner and an expiry, listed in the release report.

**Level says where the evidence must sit; criticality says how much.** An obligation is met iff the items that count at the owner's level include one kind (normal) or two distinct kinds (critical):

| | normal: 1 kind | critical: 2 kinds |
|---|---|---|
| **component owner** | `impl system.shows_total`: one unit test that calls `compute_total` and asserts | `idempotent` on `impl system.charges` (a retried write): a unit test that calls `charge` twice with one order, plus a property test whose generated order flows into both calls |
| **system owner** | arm `customer.pays.declined` of scenario `checkout`: one end-to-end test that drives the cart page and reaches the impl of `pays`. Unit tests of `pays` do not count | the same arm when `checkout` realizes a goal marked `critical;`: that test plus a second kind **at system level** (a property or differential test that also drives the entry). A unit-level property test adds nothing |

A missing level is never made up by more kinds, and a missing kind never by a higher level.

## 6. States, gates, and `verified`

| Check | When | By |
|---|---|---|
| the obligation exists; the item is evidence, asserts, repeats, generates; its reach and level; enough kinds | static (Unresolved where opaque) | grimble: VMOD014, VMOD018, VMOD021 |
| the test passed | recorded by frob when it runs tests | frob: PM051 |
| the assertion is the right one; a declared double's conformance suite is thorough | not checkable | reduced by a second, different kind where it matters; a critical obligation needs one item on no double |

State is the vmodel-v2 2.3 ladder (`missing < stub < planned < stale < bound < verified`), unchanged. An **unfilled kind slot counts as an item in state `missing`** and an item that does not count (wrong level included) fills no slot, so a critical obligation with one counting test is `missing (1 of 2 kinds: test)`. An owner's own state is the weakest over its obligations; a node's state is the weakest of own and children, as in vmodel-v2. One tightening (accepted by the user): **"no own evidence, so take the children's state" applies only to `requirements`-level nodes**. Any other node owes evidence at its own level, so a `system_spec` whose only proof is its components' unit tests is `missing`.

**Gates.** grimble computes up to `bound`, statically. At release a **normal** obligation needs `bound`. Only a **critical** obligation needs `verified`, and `verified` comes from evidence frob already records: a measured test-evidence event (tickets.md 6; the nextest, pytest, vitest and jest providers store the executed test names and the failing subset) for the release commit that names the item's test unit and passed. frob overlays it as 12.8 already describes; grimble defines no result file, no CLI verb and reads nothing from CI. A looped runner is one test name, so its pass covers its non-stub cases. `stale` needs PLAN052, which is not built: this page does not rely on it.

## 7. Rules

Ids were checked against the code and `grmb-rules.md`: VMOD020 and PM050 are taken; VMOD021 and PM051 are free. No slug is renamed.

| Rule | Fires when | local / ci | release |
|---|---|---|---|
| VMOD014 `evidence-not-evidence` (planned in vmodel-v2; now on every `verified_by`) | an item resolves to something that is not a test unit, proof harness or non-stub case | Error | Error |
| PLAN005 (subjects changed) | adds flow and contract with both ends bound, and boundary; drops goals under an actor | Error | Error |
| PLAN006 (subjects widened) | adds the `idempotent` obligation per impl, and outcome-map entries per waypoint; scenario arms are covered only by evidence on the scenario; a `for` that names nothing the entity owes | Error | Error |
| AMB008 (widened) | adds scenario policy overrides | Error | Error |
| SYS010 (restated without rungs) | a claim the checker does not decide has no counting item and no unexpired `assumed`; verdict stays CLAIM003 Unresolved | Error | Error; `assumed` on a critical claim is an Error |
| VMOD004 (existing; own level) | a non-`requirements` row has no own evidence, even when its children are verified | Error | Error |
| VMOD001 (existing; unchanged condition) | still reports an unmet need or requirement; its "has evidence of its own" reads counting items only | Error | Error |
| VMOD018 `evidence-does-not-reach` (built, behind `[grimble] reach`; the reason `evidence-mismatch` is the planned remainder, vmodel-v2) | decided: an item calls no unit of the reach target; a runner's `oracle` overlaps what it `compares` | Error; Unresolved when opaque | same |
| VMOD021 `insufficient-evidence` (new) | items exist but the counting ones give fewer distinct kinds than the tier needs; the message lists each item and why it does not count (level, mocked, one call, no assertion, stub) | Error | Error; not baselinable when critical |
| PM051 `critical-not-verified` (new, frob) | a critical obligation's counting item has no passing frob evidence event for the release commit | - | Error |
| PLAN016 (unchanged) | a `retry` repeats a step without `idempotent` | Error | Error |

One root cause, one finding: no evidence at all is PLAN005, PLAN006, AMB008, SYS010 or VMOD004 and never also VMOD021; a decided miss is VMOD018 and not repeated by VMOD021; PM051 is silent where another fired.

## 8. Deleted, counted, expected flips, and edits to other pages

| Remove | Replaced by |
|---|---|
| `verified_by manual because=`, PM048 (never built) | nothing: `requirements`-level owners take the state of what is under them. **Built (slice 4a):** the parser refuses it with MDL000 |
| `proof L1..L5`, `[grimble] default_proof` (decided) | the two tiers; SYS010 and CLAIM003 restated so no claim escapes. **Built (slice 4a):** `proof` is MDL000 ("delete it"); the config key is gone; a claim is Satisfied by its own checker, a claim it cannot decide owes `verified_by` or `assumed` (CLAIM003); SYS010 judges a non-assumed claim that writes evidence, so that evidence must be a real test or document unit |
| PLAN050, PLAN051 (never built); vmodel-v2's `waive`, VMOD019, `exercises`, run-record file | the owner rule and VMOD021; PLAN005 subjects; `accept`; frob evidence events |
| "evidence for a pair is one fact wherever it is written" (13.2) | the owner rule: `covering_evidence` (`plan.rs`) stops merging scenario and impl clauses |

**Count.** Language: +1 clause (`critical`), +1 `for` target (`idempotent`), +2 item heads (`artifact`, `decision`); -2 (`manual`, `proof` and its rungs), -1 item head (`vmodel`), -3 clauses on it (`kind`, `level`, `runnable`). Config: +5 keys (`[evidence] shared`; `[[evidence.runner]] cases`, `unit`, `oracle`, `compares`), -2. CLI: 0. Rules: +2 ids (VMOD021, PM051); 2 planned ids built wider (VMOD014, VMOD018); 4 changed (PLAN005, PLAN006, AMB008, VMOD004), 1 restated (SYS010); -4 never built (PLAN050, PLAN051, VMOD019, PM048).

**Expected flips, measured from source, to be re-measured by slice 6.** In this repository's `design/requirements.grmb` (26 rows): all 4 `system_spec` rows, all 4 `component_design` rows and 8 of 14 `requirement_spec` rows have no `verified_by` of their own, so narrowing "via children" turns up to 16 rows `missing`. No tracked model under `design/` uses `verified_by manual`; ten `proof Ln;` clauses exist in tracked `.grmb` files and are removed. The audit estimated 12 rows in consumer models losing their only evidence when `manual` goes; that figure is not re-measured here. **Dogfood first** (decided by the user): these rows are not baselined. The narrowing ships after static reach (slice 6b), off, and goes to Error only when this repository's and the first consumer's models carry real own-level evidence or an explicit fix (the row removed, re-levelled, or an `accept` with owner and expiry). The baseline remains only for external consumers who upgrade.

Edits to other pages (slice 10):

- **vmodel-v2.md**: 2.1: a `ref` or document anchor is identity, not evidence; no `manual` evidence. 2.3: "via children" only at `requirements` level; a recorded fail is `missing`; `verified` comes from frob evidence events. 2.4: VMOD014 covers all evidence; VMOD018 is decided by static reach, Unresolved when opaque; no `exercises`. 3.2: no Adv or Warn cells. 3.3, question 17: `frob-baseline.toml`, an adoption aid. 3.4: `waive` becomes `accept`; VMOD019 retired. 5.1: evidence entries gain `kind`, `level`, `counts`. Section 11 noise policy ("children-verified parent"): removed. Question 14: answered here.
- **planning-binding-and-chains.md**: 13.2: the owner rule replaces "one fact wherever written". 13.3: the level table is unchanged; the acceptance row loses "may be `manual`"; PLAN050 removed.
- **grmb-entities.md**: 4.4: no `proof`. 4.5 and 4.5.2: `artifact NAME : LEVEL` and `decision NAME` replace `vmodel`, `kind`, `level` and the `kind test` form; no `manual`; `ref` is identity (grmb-lexical 2.6 keyword table follows). Common clauses: `verified_by` accepted on `boundary`.
- **shared/rules.md** 6.1.2: the baseline is an adoption aid; critical VMOD021 is not baselinable at release.

## 9. Worked examples

### 9.1 `idempotent`, end to end

```
system web_app { on_fault retry max 2 else propagate; }
step system.charges : { ok, declined } idempotent;
scenario checkout satisfies customer.place_order {
  customer.submits_cart -> system.charges => {
    ok => system.confirms_order -> end ok;
    declined => end err(declined);
  }
}
impl system.charges for checkout {
  handler "api/pay.py::charge";                      // reaches net.connect: a state-changing atom
  verified_by "tests/api/test_pay.py::test_charge_twice_charges_once" for idempotent;
  verified_by "tests/api/test_pay.py::test_charge_idempotent_prop" for idempotent;   // hypothesis
}
```

1. Remove `idempotent`: PLAN016 (the fault policy's `retry` repeats `system.charges`).
2. Keep it, no evidence: PLAN006 on impl `checkout.system.charges`. A second impl of the step with no evidence gets its own finding.
3. `verified_by "api/pay.py::charge" for idempotent;` or `"tests/conftest.py::make_order"`: VMOD014.
4. A test that calls `charge` once, or twice with two different orders: VMOD021 "an idempotence test must repeat the same call". Twice with one order, and an assertion: counts.
5. Only that test: VMOD021 "critical (a retry repeats a write): needs 2 kinds; has test", state `missing (1 of 2)`. With the property test: `bound`.
6. frob records the passing test run for the release commit: `verified`. No record, or a failing one: PM051 at release.

### 9.2 Level: a flow cannot be covered by a unit test

```
flow f_ui_api : frontend -> backend {
  label Pii;                                           // derived critical
  producer "src/frontend/api/orders.ts::postOrder";
  consumer "api/orders.py::create_order";
  verified_by "tests/api/test_orders.py::test_create_order";              // consumer end only
  verified_by "tests/contract/orders.consumer.test.ts::[posts an order]"; // producer end, literal "POST /orders"
  verified_by "tests/contract/test_orders_provider.py::test_verifies";    // consumer end, same literal
  verified_by "tests/contract/test_orders_prop.py::test_roundtrip";       // property: calls create_order, posts to "POST /orders"
}
```

The first item is `component`: it does not count, and ten more like it change nothing. The contract pair is one `subsystem` item of kind `test`. The property test calls the consumer and names the producer's literal, so it is `subsystem` and the second kind. With only the first item, VMOD021 says "no item at subsystem level".

### 9.3 A security claim

```
claim worker_offline {
  never worker uses net.connect;                      // derived critical
  verified_by "tests/sandbox/test_worker.rs::runs_with_network_denied";
}
```

CLAIM004 finds no use and nothing Unresolved: one automatic `static` item. The sandbox test calls the worker's entry `run`, a unit the CLAIM004 walk starts from: the second kind. A test of a leaf helper would not count. If a callee becomes opaque the `static` item disappears and VMOD021 fires.

## 10. Implementation slices

One PR each. **Slices 1 and 2 close the `idempotent` hole for the normal tier**; the critical tier needs 3 and 4. `idempotent` never waits for slice 6: an impl is always a unit-level owner.

| # | Slice | Where | Rules | Acceptance |
|---|---|---|---|---|
| 1 | **Evidence must be evidence.** Evidence clauses resolve through the universal model's test marker (`ATTR_TEST` or TypeScript `TestRole`), not "selector non-empty" and not the path-based `eval.rs` `is_test_unit`. Non-stub case paths stay valid until slice 7 | grimble-bind `plan.rs`: `Cx::ok` split into a realization form and an evidence form; `own_verified` | VMOD014 | a handler cited as evidence gives VMOD014 and the entity keeps PLAN005; a helper under `tests/` gives VMOD014; a Rust, a Python and a TS test pass; a non-stub case path still counts |
| 2 | **`for idempotent`.** `PlanClause.pair` becomes an enum; `PlanNode` (`plan_index.rs`) gains `idempotent` and the repeated set `plan_check.rs` computes for PLAN016; a new `uncovered_fact_obs`, per impl; direct-call reach with the two-call rule (two lines, shared argument binding). Assertion presence is not checked until slice 3 | grimble-model (`parse`, `plan_index.rs`, `plan_check.rs`), grimble-bind `plan.rs` | PLAN006 | no evidence fires; one call fires; two calls with different arguments fire; two with one binding pass; two impls, the unevidenced one fires |
| 3 | **Kinds and assertions.** Detection of `test`, `property`, `static`; generated-input flow; assertion presence and the shared-helper rule | gob-symbols adapters, grimble-lints `testq` detector, grimble-bind | - | proptest, hypothesis, fast-check, kani fixtures detect; an assertion-free test does not count |
| 4 | **Critical and counting, component level.** `critical;`, derivation from the CAP pass, slot counting; remove `manual`, `proof`; restate SYS010; the two automatic `static` items; release ignores the baseline for critical VMOD021 | grimble-model, grimble-bind, gob-rules | VMOD021 | 9.1 steps 4-5, 9.3; a repeated read is normal tier; a baselined critical finding fails release |
| 5 | **Owner levels.** Owner level per 2.1 in `vmodel_status.rs` (`collect_planning` maps only goal, scenario and impl and reads only `realizes` and `impl_of`: add `refines`, waypoints, pages, flows, contracts); `covering_evidence` split by owner; outcome-map entries as PLAN006 subjects; critical inheritance. "Via children" is **not** narrowed yet | grimble-bind `vmodel_status.rs`, `plan.rs` | PLAN005, PLAN006 | an actor goal with no evidence is silent; waypoint evidence no longer covers a scenario arm; `status --vmodel` shows each owner's required level |
| 6 | **Static reach above component.** A call-walk query for evidence (the only walk today is `caps.rs`; PLAN031 hop reach is not built), both-ends rule, literal matching, the pair rule, mock guard, artifact reach | grimble-bind | VMOD018, VMOD021 level check | 9.2; an opaque call is Unresolved once per test; a patched target does not count; a literal alone is one end |
| 6b | **Narrow "via children", dogfooded.** Only `requirements`-level owners take their children's state. Ships **off**; `status --vmodel` lists every row that would flip. Turned to Error in this repository and the first consumer only after each such row has own-level evidence or an explicit fix; no baseline entry for either. External consumers may baseline once on upgrade | grimble-bind `vmodel_status.rs`; this repository's `design/` | VMOD004, VMOD001 | a spec artifact with verified children and no own evidence is `missing`; this repository's model has zero such rows and zero baseline entries for VMOD004 when the rule is turned on |
| 7 | **Runners and cases; architecture promises.** `[[evidence.runner]]`, stubs, one item per runner, `oracle`/`compares`; `verified_by` in a boundary block; flow, contract, boundary in PLAN005; AMB008's evidence half and scenario overrides in grimble-bind | grimble-model, grimble-bind | VMOD014, VMOD018, PLAN005, AMB008 | 40 cases of one runner are one item; an overlapping oracle is VMOD018; a boundary and an override without evidence fire |
| 8 | **`verified` for critical.** frob overlays its test-evidence events onto critical items at the release gate | frob-pm, frob-evidence | PM051 (`gates = [release]`) | 9.1 step 6; a failing or missing event fails release; a normal obligation passes at `bound` |
| 9 | **`artifact` and `decision` item heads** (section 3): parser, formatter, keyword table; migrate the 26 rows of `design/requirements.grmb`, the corpus and fixtures in one mechanical commit; old `vmodel` is MDL000 naming the new form | grimble-model (`keywords`, `parse`, `fmt`) | MDL000 hint | repository models and corpus load with zero findings |
| 10 | **Doc edits** of section 8 | docs | - | - |

**Status of slice 1:** built. Evidence clauses (`verified_by`, a vmodel's `runnable`/`ref`/`evidence`, a boundary's evidence) resolve through the universal model's test marker (`ATTR_TEST`, TypeScript `TestRole`) in `grimble-bind` `evidence.rs`, `Cx::ok` is split into `ok` (realization) and `ok_evidence`, and the status view and SYS011 read the same marker instead of the path-based `is_test_unit`. SYS010's row-identity check still uses `is_test_unit` (rows carry no symbols).

**Status of slice 3:** built (ticket ~W2G4ECA for detection and the idempotent rule, ~JF9B0DR for counting). `grimble-bind` `assertions.rs` detects the kind (`test`; `property` from `proptest!`, `quickcheck`, `@given`/hypothesis, `fc.property`/fast-check, `fuzz_target!`; `static` from `kani::proof` and similar), assertion presence in the unit or a same-file helper (two levels; the TESTQ001 patterns), the shared-helper sites, and a property unit's generated names and constant strategies. Every cited test is judged once per clause (`evidence.rs` `counts`): it counts only when it asserts and, for a property unit, when a generated value is an argument of a call that is not the harness or an assertion. An assertion-free test, a constant strategy or an unused generated value is decided no (PLAN005, PLAN006 or the boundary's PLAN005 stays, its message names the test and why; never VMOD014, the unit is a test); an assertion helper out of sight is undecided, so the finding is Unresolved, never a pass. A TypeScript title citation is judged through its runner unit. `status --vmodel` reads a test that does not count as `missing`, and the plan graph's evidence items carry `counts` and `why`. Not in this slice: "the target" in rule 4 is any call, not the owner's reach target (slice 6); two items sharing one helper are recorded as one site but not yet merged into one item for strength (slice 4b counts kinds).

**Status of slice 4:** the removal half (4a: `proof`, `default_proof`, `verified_by manual`, SYS010 and CLAIM003 restated, the ten `proof Ln;` clauses removed from tracked models) is built. The bare `manual because=` clause went with the `vmodel` head in slice 9. 4b is built except the automatic `static` items and the claim, artifact, flow and contract obligations (ticket ~659JDHZ). `critical;` parses on a goal variant, scenario, impl and page (a planning body word) and on an artifact, claim, flow and contract (an entity clause; MDL000 elsewhere). `grimble-bind` `tier.rs` derives the tier: written; inherited from a goal under an actor by the goals that refine it and the scenarios that realize it, and by any goal from a marked goal above it (one reach level); a scenario's arms and an impl's waypoint outcome-map entries take their owner's tier; never an impl from a scenario. Derived: every boundary, and the `idempotent` obligation of an impl whose step a `retry` repeats (`plan_check` `plan_facts` exports the repeated set: arm `retry` segments, every step of a scenario with a handle-arm `retry`, every system step under `on_fault retry`; not `restart`, code-proofs.md 9.1) and whose reach may change state: the CAP pass records the units holding a `store.write`, `fs.write`, `net.connect`, `process.spawn`, `db` write or `unbounded-effect` use, and the walk from the impl's bound units over resolved calls is `Unknown` (so critical) at the first May or unresolved call, or when no call graph was read; a use in code no node owns sits in its file unit, so the whole file counts. Slots: each cited test carries its detected kind (`ClauseResult.kinds`); a non-stub case path is one `test` item. VMOD021 fires on each met critical obligation (own evidence, arm, outcome-map entry, `idempotent`, boundary) whose counting items have one kind, listing every item with its kind and why it does not count; an undecided item or May match of a missing kind makes it Unresolved. The plan graph carries `plan.critical` with the reason. `grimble check` never lets the baseline mute VMOD021 (`never_baselined`): the check has no gate input, so this holds at every gate, stricter than release-only. Slice 4c built the automatic `static` item of a `noflow` claim (`grimble-bind` `noflow.rs`, `Binding.noflow_items`: Issued, Withdrawn by a declared flow, Refuted by an edge either way, Unresolved when a node owns no code the walk reads, an owned file no adapter reads, or an edge is not decided). Not built: the `never` item (CLAIM004 proves no `never` claim yet, its certificate stays open) and VMOD021 reading claims (slice 6b); `critical;` on an artifact, claim, flow or contract is parsed and carried (`Entity.critical`) but read by no obligation: artifacts are judged only by `status --vmodel` (slice 6b), claims by SYS010 without tiers, flows and contracts have no PLAN005 (slice 7); the derived tier of a `Pii`/`Secret` flow and its contract and of a `never`/`noflow` claim waits for those obligations; the need pairs of code-proofs.md 9.1 (a critical scenario raising the keyword obligations its chain needs, slice 11 there) are not computed; two items sharing one assertion helper are not merged; `status --vmodel` does not show the tier.

**Status of slice 8:** built (ticket ~DSEJ3WP). `frob-pm` `eval/critical.rs` and rule PM051 `critical-not-verified` (`gates = [release]`, Error). The design graph entity carries `plan.critical` and its `plan.evidence` items (`frob-ledger` `design.rs`); each critical entity's counting items (`counts = yes`) must each be answered by a test name in a measured, passing, clean-tree evidence record whose head is the checked-out commit (`PmHost::passing_runs`, read by `frob-check` through `frob_evidence`). A recorded name answers a unit when its last `::` segment is the unit's fn and a module segment is the unit's file stem (`mod.rs`, `lib.rs`, `main.rs`: its directory). An unreadable evidence store or record, and a case-path item (no single test), are Unresolved, never a pass. A critical entity with no counting item is silent here (PLAN005, PLAN006, VMOD021 own it). Not built: reading the record's platform, and overlaying the status view's `verified` state.
**Status of PM047 closeout (vmodel-v2.md 3.2):** built (ticket ~XCTTEHR) as the release-gate audit rule PM047 `implements-unverified` in `frob-pm` (`eval/verified.rs`): a ticket closed done while an entity it implements has an open PLAN005 or PLAN006 obligation or a written sorry is an Error. The `frob ticket done` guard form is not built.

**Status of slice 10:** built for vmodel-v2.md (2.1, 2.3, 2.4, 3.2, 3.4, section 11 noise row, question 14), planning-binding-and-chains.md (13.2, 13.3, PLAN050), grmb-entities.md (4.4) and shared/rules.md 6.1.2; grmb-entities.md 4.5 and 4.5.2 were done with slice 9. vmodel-v2.md 3.2 replaced every Adv and Warn cell by Error (the simplest reading of "no Adv or Warn cells"), and 3.3 still describes `vmodel-baseline.toml` under its supersession note.

**Status of slice 6b:** built, narrowing off (ticket ~X5JAHSV). `[vmodel] narrow_via_children` (default `false`) makes only a `requirements`-level owner take its children's state; any other node with no evidence of its own is `missing` (`vmodel_status.rs` `takes_children`), so VMOD004 fires on a spec artifact whose children are verified. While off, `status --view vmodel` lists every node that would change state (`would_flip`, human line `would flip with narrow_via_children`). Turning it on in this repository and the first consumer, and the `design/` rows that need own-level evidence first, remain owed; no baseline entry is written for either.

**Status of slice 5:** built (ticket ~96J0W3N); critical inheritance landed with slice 4b. A goal under an actor owes nothing: no PLAN005 and no PLAN005 subject unless it writes a `verified_by`, which is judged and joined by weakest-of (`plan.rs` `goal_unverified`, `cap`). `covering_evidence` reads only the owner's clauses: a scenario arm is covered only by the scenario, so an impl or waypoint `for PAIR` no longer covers it. A waypoint's `verified_by` clauses are parsed into `PlanWaypoint` and bound under the impl with `wp[K]` anchors; each distinct `=> VARIANT` of a waypoint map is a PLAN006 subject (`uncovered_map_entry`) met only by a counting `for STEP.VARIANT` in that waypoint, a waypoint `for` naming none of its entries (or `idempotent`) is PLAN006 `unbound_evidence`, and a waypoint clause citing no test is VMOD014. `status --vmodel` gives every node `owes` (V-model level, paired test level, reach level, `none` at `requirements`) and adds `refines` (nested goals), `on_page` (impl under its page), waypoints that own an entry or carry evidence (under their impl; an unnamed entry is a `missing` item), flows and contracts (`system_design`). Not in this slice: a flat impl holds no outcome map in the grammar, so an impl-level `for PAIR` is still accepted when it names its own step's outcome but now discharges nothing; flows and contracts have no `satisfies` edge into the graph and no PLAN005 (slice 7); "via children" is not narrowed (slice 6b).

**Status of slice 9:** built (ticket ~NW3GA4X). `artifact NAME : LEVEL;` (or with a `{ ref; satisfies; verified_by; }` body) and `decision NAME { decides REF; supersedes N because=""; }` are the two heads; the level is in the header and impossible on a decision. `vmodel`, `level`, `runnable`, `verifies` and `manual` are MDL000 with the replacement named, so the deprecated `kind test` form and `grimble status` manual-test rows are gone. `artifact` and `decision` are reserved words. An `extend` of either head is refused. `critical` is slice 4b and is not on the artifact yet.

**Status of slice 7:** started (ticket ~WXTV59Q). 7a built: AMB008 also fires on a scenario's own `on_fault` override with no `verified_by` body (`plan_check.rs` `amb008`, syntactic; whether the cited test is evidence is not judged). 7b built (ticket ~W22CQZ0): `PlanNode.ambient_clauses` carries the `verified_by` clauses of a system's or scenario's `on_fault` body (anchor `{anchor}/on_fault/verified_by[n]`); grimble-bind binds them and VMOD014 fires on one that surely cites no test unit. They discharge no obligation (PLAN005 is not read from them; AMB008 stays syntactic). 7c built (ticket ~H5YVGF): `grimble-bind` `runner.rs` parses `[[evidence.runner]]` (`cases`, `unit`, `oracle` with `compares`, together or not at all; unknown keys and bad globs refused), and `group` gives each case to the first matching runner: one item per runner, stub and unselected cases never count. 7d built (ticket ~N1678V2): `grimble.toml`'s `[[evidence.runner]]` is read by `runner::load` (absent table: a non-stub case path counts as before; a refused table fails closed, no case counts). With a table declared, a case counts only when a runner selects it, in `status --view vmodel` (`case_path_state`: an unselected case is `missing`, a selected stub `stub`; each status item lists its `runners`) and in the closure (`ClauseResult.case_runners`; `slots` and the plan graph give one `test` item per runner, not one per clause). A differential runner is read as kind `test` until the oracle reach check exists, so an unchecked `oracle` widens nothing. Not built: the oracle reach check, flow and contract PLAN005, VMOD018 over `on_fault` clauses (no reach target is defined for an ambient policy), and VMOD021 over them. 7e built (ticket ~FKPF7ZV): the oracle reach check, in `grimble-bind` `evidence/oracle.rs` and `plan.rs` `oracle_obs`, behind `[grimble] reach = "component"` like the rest of VMOD018. For each differential runner an impl's `verified_by` cases run, the runner must reach its `oracle` and its `compares` (the component walk; an end it misses is an Error, a gap Unresolved), and the units the oracle reaches and the units `compares` reaches must not intersect outside `[evidence] shared` (a list of file globs in `grimble.toml`, read by `runner::load_shared`; a missing, unreadable or non-string key exempts nothing, so an overlap is never hidden). A shared unit is a decided Error naming up to three units; a gap on either walk with no overlap is Unresolved. Decided fail closed: the standard library is not in the graph, so it is ignored without a rule; the finding is once per runner per impl; the differential item still counts as kind `test` until 7g. 7f built (ticket ~BYETGBD): the fit rule, `plan.rs` `fit_ob`, behind the same `reach = "component"`: a differential runner cited by an impl whose bound units (realization matches) include none under `compares` (the same unit, a member, or the file or directory holding it) is one VMOD018 per runner and the reach walks are skipped; an impl that only possibly binds such a unit is Unresolved; an impl that binds nothing is PLAN004's. Only impl obligations are checked (no other owner level cites runners yet). 7g built (ticket ~XVKSHA): the `differential` slot kind. A case runner with an `oracle` fills the `differential` slot, not `test`, only when the 7e oracle check passes for it (`plan.rs` `oracle_independent`, memoized per runner; `tier.rs` `slots`); a failed check, `reach` not `component` (the check is off), or a runner with no oracle reads as `test` (fail closed: the decided check never widens what counts when it did not run). An undecided check (a gap or spent budget) counts as `test` and leaves the `differential` slot open, so a critical obligation that only it could satisfy is Unresolved, never a pass. The fit rule (7f) is not part of this verdict: a runner that does not fit its impl is its own VMOD018 Error, and the same runner may still fill the slot for that impl, because the verdict is per runner. VMOD021 lists the item as `(differential, runner of N cases)` or `(test, ...)`, and the plan graph's runner item carries `kind` `differential` when the check passes. A differential pass adds one kind, so a critical impl that cites a differential runner and a unit test has two. Not built: flow and contract PLAN005, VMOD018 over `on_fault`, VMOD021 over them, and `frob:verifies`.

Order: 1, 2, 3, 4, 5, 6, 6b, 7, 8. Slices 9 and 10 are independent; do 9 before 5 so the owner-level code is written against the new heads. Slice 6 is the largest and the riskiest.

## 11. Open decisions for the user

Decided and folded in: an impl is always a unit-level owner (no addition to 13.3); the derived-critical list; static levels with no CI input; `proof` deleted; `differential` kept; the renames; baseline as adoption aid for external upgrades only; normal tier at `bound`, critical at `verified` from frob evidence events; "via children" only at `requirements` level, staged behind slice 6 and dogfooded without a baseline; `artifact`/`decision` heads replace the `vmodel` block (which also removes the `kind test` form).

1. **The words `artifact` and `decision`** with the level in the header (`artifact NAME : LEVEL`). Alternative heads considered: one head per level (five new words, and the level names are long), or `requirement`/`design` (three kinds, but vmodel-v2 keeps five levels distinct). Confirm the words.
