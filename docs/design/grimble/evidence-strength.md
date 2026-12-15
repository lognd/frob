# Evidence strength: every promise the model makes is owed proof at the right level

> **Status:** draft | **Owner:** grimble | **Decisions:** none | **Audience:** contributor | **Implementation:** planned

One purpose: make every fact a `.grmb` model states about code (a step fact such as `idempotent`, an outcome arm, a requirement, a flow, a security claim, a fault policy) something the checker demands evidence for; make an evidence item count only when it is a real test or proof **at the level of the promise**; and make what really matters need two independent kinds of it. A proposal, built on [vmodel-v2.md](vmodel-v2.md) (six evidence states, rollup by the weakest child) and the one evidence relation of [grmb-selectors-exceptions.md](grmb-selectors-exceptions.md) 8.3. We are before v1, so it deletes as well as adds (section 8). Severities follow [shared/rules.md](../shared/rules.md) 6.1: a rule is Error, Unresolved or off, per gate (`local`, `ci`, `release`). Keyword renames are a separate page, [keyword-renames.md](keyword-renames.md); the examples here use today's words.

## 1. The gap

- **Anything counts as evidence.** PLAN005 and PLAN006 accept an evidence clause when its selector matches anything (`Cx::ok`, `own_verified` in `crates/grimble-bind/src/plan.rs`). `verified_by "api/pay.py::charge";` names the handler itself and passes. The only test predicate in grimble-bind (`eval.rs` `is_test_unit`) is path-based, so a helper under `tests/` is a "test".
- **Facts are trusted.** `step system.charges : { ok, declined } idempotent;` is read only by PLAN016 (a `retry` repeats a step that lacks the word). Writing the word silences the rule; nothing asks for proof.
- **Level is ignored.** A unit test of one function "covers" a frontend-to-backend flow or a whole scenario. PLAN050 (level mismatch) was never built.
- **Strength is flat.** A key property is covered by one test like a trivial one; forty cases of one looped runner look like forty proofs. The only scale, `proof L1..L5` on claims, has no meaning defined in the language.
- **Holes.** A `boundary` predicate cannot carry evidence (MDL000); AMB008 checks the system fault policy but not a scenario override.

## 2. Promise, obligation, evidence

A **promise** is a model fact that is true or false of the running system. The checker derives one **obligation** per promise; the author never writes one.

| Class | Decided by | Promises | Rules |
|---|---|---|---|
| A. model-decidable | the model alone | exhaustive arms, `closed` sets, `fails with`, retry has `max`, `requires` acyclic, `one_of exclusive`, label and trust lattice | MDL022-MDL034, AMB003, FLOW001-003 |
| B. code-decidable | binding and static code facts; Unresolved where opaque | a step has an impl, outcome maps cover producible errors, behaviour implies a flow, `never NODE uses ATOM`, grants, contract shape | PLAN003, PLAN041/042/044, SYS015, CLAIM004, CAP001, SYS006 |
| C. behavioural | a run or a proof tool | the table of 2.1 | this page |

A and B need no evidence clause: the verdict is recomputed on every check. `noflow` and `reach` are class A only as statements about declared flows, which says nothing about code, so each also owes class C evidence. `one_of exclusive` stays class A (a goal is not a runtime thing).

### 2.1 Class C obligations: the owner decides the level

**Level is orthogonal to the kind of obligation.** An arm, a fact or "it works" can sit at any level; a match arm inside one function is a unit claim, an arm of a scenario is a system claim. So there is no level per obligation kind. The rule is one line:

> An obligation is **owned** by the entity whose body it hangs off. Its required level is the **paired test level of the owner's V-model level** ([grmb-entities.md](grmb-entities.md) 4.5; planning entities get their level from [planning-binding-and-chains.md](planning-binding-and-chains.md) 13.3). An evidence item counts only when its derived level (4.1) is at least that level.

Obligation kinds and their owner (the complete list):

| Obligation | Owner (where the promise is written, and where its evidence goes) |
|---|---|
| "it works" | the entity itself: goal leaf, scenario, impl, waypoint, page, flow, contract, vmodel row, claim |
| arm `(step, variant)` of a `=>` or `handle` block | the **scenario** that holds the arm (`for STEP.VARIANT` on the scenario) |
| outcome-map entry `source => variant` | the **waypoint** (or flat impl) that holds the map (`for STEP.VARIANT` on it) |
| step fact `idempotent` | each **impl** of the step (`for idempotent`); a step has no level and is verified through its impls |
| fault policy | the scenario for an override; for the system policy, the scenarios it governs |
| boundary predicate | the boundary, which takes the level of its flow |

Owner level, paired test level and what the evidence must reach:

| Owner | V-model level (13.3, 4.5) | Paired test level | Reach level and target (4.1) |
|---|---|---|---|
| goal under an actor; `requirements` row | `requirements` | `customer_test` | none of its own: the state of the scenarios and rows under it ("via children") |
| goal under a goal; `requirement_spec` row | `requirement_spec` | `customer_test_plan` | `system`: as a scenario that realizes it; a row: a unit under every design that satisfies it |
| scenario, fault policy; `system_spec` row | `system_spec` | `system_integration_test_plan` | `system`: the scenario's entry realization and a unit of the impl of the step concerned (the arm's step; else the last step of the main chain) |
| flow, contract, page, boundary; `system_design` row; **an impl whose waypoints lie in more than one node** | `system_design` | `subsystem_integration_test_plan` | `subsystem`: both ends (producer and consumer units; units in two of the nodes or two component children) |
| impl, waypoint; `component_design` row | `component_design` | `component_unit_test` | `component`: a unit bound by the owner |
| claim | the level of what its proposition names: one node (`never`, `attests on`) is `component_design`; two nodes (`noflow`, `reach`) are `system_design`; a planning entity (`bound`) is that entity's level | its pair | as that level; `never` also gets the automatic static item (4) |

How the owner is found for an arm, concretely: the same pair `system.charges.declined` can be owed three times, each at its own level. In the scenario `checkout` it is the scenario's arm (system: a test must drive the entry and reach the impl of `charges`). In the outcome map of a waypoint of `impl system.charges` it is that waypoint's entry (component: a unit test that makes the unit produce `declined`). A `match` inside one function with no model entity is not an obligation at all; it is covered through the impl or waypoint bound to that function. Evidence written on one owner never discharges another owner's obligation, but a higher-level test may be cited on a lower-level owner (level is "at least").

Three consequences. `idempotent` on an ordinary impl is a unit claim; on an impl whose waypoints cross nodes it is a subsystem claim, because the repeat crosses a boundary. The line "an impl spanning nodes is `system_design`" is the one addition to 13.3. And nothing here changes the rollup: an owner's own state is the weakest over its obligations, and a node's state stays the weakest of own and children (section 6).

A subject with nothing bound has no reach target; that is already PLAN003/PLAN004/VMOD001. A retry's bound (`max`, `within`, `else`) is covered by its arm for now.

## 3. Mechanism: keep `verified_by`, derive the obligation

`verified_by` stays the one evidence clause. Two changes: `for` may name a step fact, and the clause is accepted in a `boundary` block. Kind, level and strength are never written. `verified_by manual` is deleted (section 8).

```
verified_by = "verified_by" selector [ "for" obligation ] ";" ;
obligation  = pair | "idempotent" ;        (* pair = step_ref "." name, as today *)
critical    = "critical" ";" ;             (* section 5 *)
```

Code side, one spelling of the reverse link, the `frob:verifies` of vmodel-v2 4.1: `// frob:verifies impl/web_app.checkout.system.charges for=idempotent`.

| Option | Verdict | Reason |
|---|---|---|
| **Derived obligation + `verified_by ... for`** | chosen | the promise is written once; forgetting evidence is a finding; reuses a clause readers guess right |
| Evidence inline on the fact (`idempotent because [tests]`) | rejected | clutters the header; a step is shared and each impl needs its own evidence |
| Author declares the obligation, or a `claim` per fact | rejected | written twice; a forgotten half is silent |
| A central obligations table | rejected | drifts. The derived list is in `grimble status --vmodel --json` |
| Written kind or level, on the clause or in a case file | rejected | a label nobody checks; copied onto hundreds of cases it passes |
| A count ("N tests") or a manual sign-off | rejected | copies satisfy a count; a sign-off is not checkable |

## 4. What makes an evidence item count

An item **counts** towards an obligation only when all of these hold. A check that cannot be decided is Unresolved and the item does not count: never guessed, never a pass, and never an Error.

1. **It is evidence.** The selector resolves to a unit carrying the universal model's test attribute (`gob_symbols` `ATTR_TEST`, the fact grimble-lints reads), a proof harness, or a non-stub case of a declared runner (4.2). A handler, or a helper under `tests/` (`tests/conftest.py::make_order`, `tests/common/mod.rs::helper`), is VMOD014. This precedes every other rule: PLAN005, PLAN006, SYS010 and `covered` count only items that pass it.
2. **It asserts.** The evidence pass computes assertion presence itself (the TESTQ001 detector), whatever that rule's severity.
3. **It reaches the target, and nothing in the target is mocked.** Section 4.1.
4. **Its derived level is at least the obligation's level.** Section 4.1.
5. **Property items generate the input.** A generated variable must flow, inside the test function, into a call that reaches the target.
6. **`idempotent` items repeat the call.** The test or a helper in its file reaches the bound unit at two or more call sites, or at one inside a loop. A single end-to-end pass does not count.

**Kind** is detected, never written:

| Kind | Detected from |
|---|---|
| `test` | an example-based test unit; a case runner |
| `property` | a generative test (`proptest!`, `quickcheck`, `hypothesis`, `fast-check`) or a fuzz target |
| `static` | a proof harness (`#[kani::proof]` and similar); the automatic item below |
| `differential` | a case runner with a checked `oracle` (4.2) |

The one automatic item: a `never` claim that CLAIM004 proves holds one `static` item with nothing written, only while no CAP or SYS015 Unresolved touches the node. **Strength** is the number of distinct kinds among the counting items; more tests, or more cases, of one kind never add strength.

### 4.1 Reach and level: what is derived, what is recorded, what is declared

The level of a test is never written. It comes from three sources, in this order of trust:

| Source | Gives | Limits |
|---|---|---|
| **Static direct call**: the test, or a helper in its file, calls a unit of the target and the call resolves | `component`, nothing higher | a call through an unknown receiver, a pytest fixture or a `dyn Trait` is opaque: Unresolved, reported once per test. If the test file patches a symbol in the target (`mock.patch`, `jest.mock`, `mockall`) the static call does not count |
| **Per-test coverage record**: the lcov per-test sections (`TN:`) of the report frob-evidence already ingests for Python, Vitest and llvm-cov | any level: `subsystem` when one test covers both ends; `system` when it covers the entry realization and the later impl | exists only after a run; without it a level above `component` is Unresolved, not a finding |
| **Declared literal**: a test that contains the route, topic or page literal of a realization | stands for **one end only** | this is a convention, declared in the model's realization and matched as text, not derived |

Consequences, stated plainly:

- **Subsystem needs both ends.** A route or topic literal alone never makes a test `subsystem`. A contract test counts only as a pair: a consumer-side test and a provider-side verification, joined by the same literal, one reaching each end.
- **System-level E2E tests** (Playwright, Cypress) drive URLs, not impl names. They match by the entry step's page or route literal plus a later step's route literal or coverage hit. This part is declared, not derived.
- **VMOD018 is an Error only when decided**: every call resolves and none is in the target, or a coverage record exists and covers none of it.
- A unit test of the backend handler never counts for a frontend-to-backend flow or a scenario, however many there are.

### 4.2 Conformance cases and looped runners

A case directory is data; what runs is its **runner**. The first consumer has about 1,560 cases (981 stubs), almost all run by one loop with one assert and one JUnit record.

- **The runner function is the evidence unit**, and the only source of level and kind. All cases of one runner are one item. There is no case-side `level`, `verifies` or `exercises` field: a looped runner reaches everything, so a label copied onto 580 cases would pass. Cases that are cross-component get **their own runner function** (a slice runner, a differential runner), and that function's reach gives them their level.
- **A stub case never counts** (`status = "stub"`), and neither does a case no declared runner selects.
- **The subject must be inside the runner's reach** (4.1); `// frob:verifies ID` on the runner function is the reverse link.
- Runners are declared in `grimble.toml`:

  ```toml
  [[evidence.runner]]
  cases    = "conformance/differential/**/expect.toml"
  unit     = "crates/lithos-conformance/tests/differential.rs::peg_agrees"
  oracle   = "crates/lithos-peg/src/lib.rs::parse"       # optional: kind `differential`
  compares = "crates/lithos-syntax/src/lib.rs::parse"    # required with oracle
  ```

  `oracle` is checked: the runner must reach both `oracle` and `compares`, and the oracle's reach must not overlap the reach of `compares`, ignoring the standard library and `[evidence] shared` globs. The differential item fits only obligations whose reach target lies under `compares`.

## 5. Critical

Two tiers, constants: **normal** needs one kind, **critical** needs two distinct kinds.

Critical is **derived from model facts**:

| Derived critical | Why |
|---|---|
| the `idempotent` obligation of a step that a `retry` (arm or fault policy) repeats **and** whose impl reaches a state-changing capability atom (a write to a store, file or network, as CAP already computes) | a repeated write is where duplicates happen. A repeated read is normal tier; the fault policy repeats every system step, so "repeated" alone would mark everything |
| a flow whose label is `Pii` or `Secret`, and its contract | data that must not leak or corrupt |
| every `boundary` (`endorse`, `declassify`) | the only legal trust or label change |
| a `never` or `noflow` claim | a negative security guarantee |

A written `critical;` (on a goal variant, scenario, impl, page, vmodel row, claim, flow or contract) only **raises**. It is inherited along `satisfies`, nesting and `realizes`, but **only by owners of the same reach level**: a critical goal or spec row (system) makes its scenarios, their arms and policy override critical, not every impl under them.

Lowering is not possible in the model or the config. The baseline is not a back door either. **A baseline is an adoption aid, not a waiver**: it exists for dogfooding frob itself and for a consumer who upgrades frob or grimble and meets new rules, as a one-time ratchet that only shrinks (shared/rules.md 6.1.2); it is never a standing way to park a finding. So, decided by the user: **a VMOD021 finding on a critical obligation is not baselinable at the release gate** (it is at `local` and `ci`, during adoption). The one exit is `accept VMOD021 on X owner=ID until=DATE because="..."`, which has an owner and an expiry and is listed in the release report.

### 5.1 Level and criticality are two axes

**Level says where the evidence must sit; criticality says how much of it there must be.** Neither changes the other. An obligation is met iff the items that count at the owner's level (section 4) include at least one kind (normal) or two distinct kinds (critical):

| | normal: 1 kind | critical: 2 kinds |
|---|---|---|
| **component owner** | `impl system.shows_total`: one unit test that calls `compute_total` and asserts | `idempotent` on `impl system.charges` (a retried write): a unit test that calls `charge` twice, plus a property test whose generated order flows into two calls |
| **system owner** | arm `customer.pays.declined` of scenario `checkout`: one end-to-end test that drives the cart page and reaches the impl of `pays`. Unit tests of `pays` do not count | the same arm when `checkout` realizes a goal marked `critical;`: that end-to-end test plus a second kind **at system level** (a property or differential test that also drives the entry). A unit-level property test adds nothing |

The same holds at `subsystem` (9.2). A missing level is never made up by more kinds, and a missing kind never by a higher level.

## 6. Static, recorded, not checkable; and how `verified` is reached

| Check | When | By |
|---|---|---|
| the obligation exists; the item is evidence, asserts, repeats (idempotent), generates (property) | static | plan pass, VMOD014, VMOD021 |
| component-level reach; mocks | static, Unresolved where opaque | VMOD018, VMOD021 |
| reach above component | read from a per-test coverage record | VMOD021; Unresolved without a record |
| enough distinct kinds for the tier | static | VMOD021 |
| a passing result is recorded for the commit | read from a run record | VMOD022 |
| the test passes; the property holds | run time | the project's runner, never grimble (D130) |
| the assertion is the right one | not checkable | reduced by a second, different kind where it matters |

State is the vmodel-v2 2.3 ladder (`missing < stub < planned < stale < bound < verified`), unchanged. An **unfilled kind slot counts as an item in state `missing`** and an item that does not count (wrong level included) fills no slot, so a critical obligation with one counting test is `missing (1 of 2 kinds: test)`. An owner's own state is the weakest over its obligations; a node's state is the weakest of own and children, as in vmodel-v2. One tightening is needed for level to mean anything: **"no own evidence, so take the children's state" applies only to `requirements`-level nodes**. Any other node owes evidence at its own level, so a `system_spec` whose only proof is its components' unit tests is `missing`, not `verified` via children. A recorded `fail` or `error` puts the item in `missing` at every gate. `stale` needs PLAN052, which is not built: this page does not rely on it.

**Run records (answers vmodel-v2 question 14).** `grimble.runs/1`, NDJSON, generated: `{"unit": SYMREF or case directory, "verdict": "pass|fail|error|skip", "commit": SHA, "source": "ci|local"}`. Records are keyed by commit only: a record from another commit does not apply, so an edit after the run simply leaves the item `bound`. `grimble evidence record --junit PATH...` reads JUnit XML or bare NDJSON lines (`{"unit", "verdict"}`), maps runner ids to test units (code-model 2.2), stamps the commit and writes the file named by `[evidence] runs`. frob stores it as an evidence blob (tickets.md 6). An item is `verified` iff a `pass` record exists for the checked commit; the release gate reads only `source = ci` records of the release commit.

A looped runner has **one record**: a pass verifies every non-stub case its entry selects, a fail puts all of them in `missing` and the report says the runner cannot tell which. A runner may emit one NDJSON line per case; per-case records win. A runner CI never executes (a `lint` that only checks case shape) leaves its cases `bound`. A file can be forged by whoever controls CI: that trust boundary is the pipeline's.

## 7. Rules

Every id was checked against the code and `grmb-rules.md`. VMOD020 is taken (`vmodel_status.rs`: a planned marker that names no ticket); VMOD021 and VMOD022 are free. No slug is renamed.

| Rule | Fires when | local / ci | release |
|---|---|---|---|
| VMOD014 `evidence-not-evidence` (planned in vmodel-v2; now on every `verified_by`) | an item resolves to something that is not a test unit, proof harness or non-stub case of a declared runner | Error | Error |
| PLAN005 (subjects widened) | adds flow and contract with both ends bound, and boundary | Error | Error |
| PLAN006 (subjects widened) | adds the `idempotent` obligation, one per impl of the step; a `for` that names nothing the entity owes | Error | Error |
| AMB008 (widened) | adds scenario policy overrides | Error | Error |
| SYS010 (restated without rungs) | a claim the checker does not decide has no counting item and no unexpired `assumed`; its verdict stays CLAIM003 Unresolved | Error | Error; `assumed` on a critical claim is an Error |
| VMOD018 `evidence-mismatch` (planned in vmodel-v2) | decided: an item exercises no unit of the reach target; a runner's `oracle` overlaps what it `compares` | Error; Unresolved when opaque | same |
| VMOD021 `insufficient-evidence` (new) | items exist but the counting ones give fewer distinct kinds than the tier needs; the message lists each item and why it does not count (level, mocked, one call, no assertion, stub) | Error | Error; not baselinable when critical |
| VMOD022 `not-verified` (new) | a counting item has no passing record for the release commit | - | Error |
| PLAN016 (unchanged) | a `retry` repeats a step without `idempotent` | Error | Error |

PLAN014 is not touched. One root cause, one finding: no evidence at all is PLAN005, PLAN006, AMB008 or SYS010 and never also VMOD021; a decided miss is VMOD018 and not repeated by VMOD021; VMOD022 is silent where another fired.

## 8. Deleted, folded, counted, and the vmodel-v2 edits

| Remove | Replaced by |
|---|---|
| `verified_by manual because=`, and PM048 (never built) | nothing: acceptance rows take the state of their scenarios |
| `proof L1..L5`, `[grimble] default_proof` | the two tiers; SYS010 and CLAIM003 restated so no claim escapes |
| PLAN050 and PLAN051 (never built) | VMOD021 level check; PLAN005 subjects |
| "evidence for a pair is one fact wherever it is written" (13.2), and PLAN050's per-kind pairing | the owner rule of 2.1: evidence on a waypoint discharges the waypoint's map entry, evidence on the scenario discharges the scenario's arm |
| vmodel-v2's `waive`, VMOD019, `[vmodel.evidence.case] exercises` | `accept ... owner= until= because=`; reach (4.1) |

**Honest count.** Language: +1 clause (`critical`), +1 `for` target (`idempotent`, already a word), -2 (`manual`, `proof` with its five rungs). Config: +6 keys (`[evidence] runs`, `shared`; `[[evidence.runner]] cases`, `unit`, `oracle`, `compares`), -2 (`default_proof`, `exercises`). CLI: +1 verb (`grimble evidence record`). Rules: +2 ids (VMOD021, VMOD022); 2 planned ids built with a wider subject (VMOD014, VMOD018); 3 widened (PLAN005, PLAN006, AMB008), 1 restated (SYS010); -4 planned or unbuilt (PLAN050, PLAN051, VMOD019, PM048).

Edits needed in `vmodel-v2.md`, which this page resolves onto the shared Error-only gates: (1) 3.2: no Adv or Warn cells; "Error if new" becomes "Error, baselined"; (2) 3.3, question 17: `frob-baseline.toml` replaces `vmodel-baseline.toml`; (3) 3.4: `waive` becomes `accept`, VMOD019 retired; (4) 2.3: a recorded fail is `missing`; `verified` is keyed by commit; (5) 2.4: VMOD014 covers all evidence; VMOD018 is decided by reach, Unresolved when opaque; drop `exercises`; (6) 2.1, 4.1: no `manual` evidence; (7) question 14 points here (commit-keyed, no digest or platform); (8) 5.1: evidence entries gain `kind`, `level`, `counts`; (9) 2.3: "via children" only for `requirements`-level nodes; the required level of evidence is the owner's paired level (2.1 here).

## 9. Worked examples

### 9.1 `idempotent`, end to end

```
system web_app { ambient retry max 2 else escalate; }
step system.charges : { ok, declined } idempotent;
scenario checkout realizes customer.place_order {
  customer.submits_cart -> system.charges => {
    ok => system.confirms_order -> end ok;
    declined => end err(declined);
  }
}
impl system.charges for checkout {
  handler = "api/pay.py::charge";                      // reaches net.connect: a state-changing atom
  verified_by "tests/api/test_pay.py::test_charge_twice_charges_once" for idempotent;
  verified_by "tests/api/test_pay.py::test_charge_idempotent_prop" for idempotent;   // hypothesis
}
```

1. Remove `idempotent`: PLAN016 (the fault policy's `retry` repeats `system.charges`).
2. Keep it, no evidence: PLAN006 "`idempotent` on `system.charges` has no evidence in impl `checkout.system.charges`". A second impl of the step with no evidence gets its own finding.
3. `verified_by "api/pay.py::charge" for idempotent;` or `"tests/conftest.py::make_order"`: VMOD014.
4. A test that calls `charge` once: VMOD021 "one call site; an idempotence test must repeat the call". Twice, with an assertion: counts.
5. Only that test: VMOD021 "critical (a retry repeats a write): needs 2 kinds; has test". State `missing (1 of 2)`. With the property test, whose generated order flows into two `charge` calls: `bound`.
6. CI runs and records: `verified`. A `fail` record: `missing`, release fails.

### 9.2 Level: a flow cannot be covered by a unit test

```
flow f_ui_api : frontend -> backend {
  label Pii;                                           // derived critical
  producer "src/frontend/api/orders.ts::postOrder";
  consumer "api/orders.py::create_order";
  verified_by "tests/api/test_orders.py::test_create_order";            // consumer end only
  verified_by "tests/contract/orders.consumer.test.ts::[posts an order]"; // producer end, literal "POST /orders"
  verified_by "tests/contract/test_orders_provider.py::test_verifies";    // consumer end, same literal
  verified_by "tests/e2e/test_orders_prop.py::test_roundtrip";            // property; coverage hits both ends
}
```

The first item is `component`: it does not count, and ten more like it change nothing. The contract pair is one `subsystem` item of kind `test`; the property test with a coverage record over both ends is the second kind. Without the coverage record the last item's level is Unresolved and the flow stays `missing (1 of 2 kinds)`.

### 9.3 A security claim

```
claim worker_offline {
  never worker uses net.connect;                      // derived critical
  verified_by "tests/sandbox/test_worker.rs::runs_with_network_denied";
}
```

CLAIM004 finds no use and nothing Unresolved: one automatic `static` item. The sandbox test calls a unit `worker` owns: the second kind. If a callee becomes opaque the `static` item disappears and VMOD021 fires.

## 10. Implementation slices

One PR each. **Slices 1 and 2 are the minimal set that closes the `idempotent` hole.**

| # | Slice | Where | Rules | Acceptance |
|---|---|---|---|---|
| 1 | **Evidence must be evidence.** Evidence clauses resolve through the universal model's test attribute (`gob_symbols` `ATTR_TEST`; each adapter verified in the slice), not "selector non-empty" and not the path-based `eval.rs` `is_test_unit` (gob-plan's is crate-private) | grimble-bind `plan.rs`: `Cx::ok` split into a realization form and an evidence form; `own_verified`, `covering_evidence` | VMOD014; PLAN005, PLAN006, SYS010 count valid items only | a handler cited as evidence gives VMOD014 and the entity keeps PLAN005; a helper under `tests/` gives VMOD014; a test fn passes; a file selector counts its test units only |
| 2 | **`for idempotent`.** `PlanClause.pair` becomes an enum (pair or fact); `PlanNode` (`plan_index.rs`) gains `idempotent` and the repeated set that `plan_check.rs` already computes for PLAN016; a new `uncovered_fact_obs` beside `uncovered_pair_obs`, per impl (not through `covering_evidence`, which merges all impls of a step); `unbound_pair_obs` covers the new form; direct-call reach with the two-call rule | grimble-model (`parse`, `plan_index.rs`, `plan_check.rs`), grimble-bind `plan.rs` | PLAN006 | no evidence fires; one call fires; two calls pass; two impls, the unevidenced one fires; `for idempotent` on a step without the fact fires |
| 3 | **Kinds and assertions.** Detection of `test`, `property`, `static`; the generated-input flow check; assertion presence in the evidence pass | gob-symbols adapters, grimble-lints `testq` detector reused, grimble-bind | - | proptest, hypothesis, fast-check and kani fixtures detect; an assertion-free test does not count |
| 4 | **Critical and counting, component level only.** `critical;`, derivation (state-changing atom from the CAP pass), same-level inheritance, slot counting in state; remove `manual`, `proof`; restate SYS010; release ignores the baseline for critical VMOD021 | grimble-model, grimble-bind, gob-rules (baseline gate) | VMOD021 | 9.1 steps 4-5 and 9.3; a repeated read is normal tier; a baselined critical finding fails release; `accept VMOD021` passes |
| 5 | **Architecture promises.** `verified_by` in a boundary block; flow, contract, boundary in PLAN005; policy bodies exported to the plan index so AMB008's evidence half (validity, scenario overrides) runs in grimble-bind (`plan_check.rs` cannot see resolution) | grimble-model, grimble-bind | PLAN005, AMB008 | a bound flow, a boundary and a scenario override without evidence each fire |
| 6a | **Reach query and levels.** A call-walk query for evidence (the only walk today is `caps.rs`; PLAN031 hop reach is not built), mock guard, per-test coverage reader, literal matching, the pair rule | grimble-bind, frob-evidence (per-test lcov) | VMOD018, VMOD021 level check | 9.2; an opaque call is Unresolved once per test; a patched target does not count; a literal alone is one end |
| 6b | **Runners and cases.** `[[evidence.runner]]`, stubs, one item per runner, `oracle` and `compares`, kind `differential` | grimble-bind | VMOD014, VMOD018 | 40 cases of one runner are one item; a stub does not count; an overlapping oracle is VMOD018 |
| 7 | **Run records.** `grimble evidence record`, reader, `verified`, fail is `missing`, loop record and per-case lines | grimble, grimble-bind, frob-evidence, frob-land | VMOD022 (`gates = [release]`) | 9.1 step 6; release with no records fails and prints the command; a per-case line overrides the loop record |
| 8 | **Doc edits** of section 8 in vmodel-v2 and the spec pages | docs | - | - |

Order: 1, 2, 3, 4, then 5, 6a, 6b, 7; 8 any time. 6a is the largest and the riskiest; nothing before it depends on reach above a direct call.

## 11. Open decisions for the user

1. **"Via children" only at `requirements` level** (recommended; without it a requirement is `verified` by its components' unit tests). It tightens vmodel-v2 2.3: rows that today rest only on their children become `missing` and need own-level evidence or a baseline entry. Also confirm the one addition to 13.3: an impl whose waypoints span nodes is `system_design`.
2. **The derived-critical list** (section 5): repeated writes, `Pii`/`Secret` flows, boundaries, `never`/`noflow` claims. Too wide or too narrow for a first release?
3. DECIDED (user): critical findings are not baselinable at release; the baseline is an adoption aid that only shrinks (section 5). shared/rules.md 6.1.2 needs that sentence added.
4. **Levels above component need per-test coverage records from CI** (recommended, the only honest source). Accept that cost, or allow static direct calls to both ends to count as `subsystem`?
5. **Delete `proof L1..L5`** (recommended). The ladder's semantics (G03) are not in the design set; confirm nothing else reads the rungs.
6. **Normal tier at release needs `verified`** (recommended), which makes slice 7 a precondition for a strict release; until then release requires `bound` and says so.
7. **Run-record trust:** a CI-generated file (recommended) or frob-signed evidence events only.
8. **`differential` as a kind** (recommended: it is the main second kind the first consumer has), or three kinds only.
