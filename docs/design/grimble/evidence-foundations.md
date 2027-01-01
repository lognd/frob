# Evidence foundations: a first-principles review of the evidence design

> **Status:** draft | **Owner:** grimble | **Decisions:** see "Decisions recorded 2026-12-15" below | **Audience:** contributor | **Implementation:** planned

One purpose: rebuild the evidence design from what a claim is and what a static tool can honestly say about it, judge [evidence-strength.md](evidence-strength.md) (ES), [step-properties.md](step-properties.md) (SP), [reach-rules.md](reach-rules.md) (RR), [distributed-stacks.md](distributed-stacks.md) (DS) and [vmodel-v2.md](vmodel-v2.md) (V2) against that, and answer five owner requirements: named links (4), transit (5), seeding (6), skips as `sorry` (7), formalisation (8). The verdict is section 9. A review and proposal; it changes no other page. Examples use the bank of SP 7.

## Decisions recorded 2026-12-15

Owner answers to the open decisions of 9(f). Where the body below differs, this section holds.

| # | Decision | Answer |
|---|---|---|
| 1 | Transit | **Never counts**, for any tier: every function is tested on its own (section 5 as written) |
| 2 | Links | A `link` is a **model item bound to code**. The pin is the widened one of link-staleness-opinion.md (removed 2026-12; its decisions are in [links.md](links.md)) 4 and 5: a facet-wise site fingerprint, an `open-key` label, a release-time `link-unexercised` check, and `until=` **optional**. **DECIDED** (widened option B). Approval of a link is by [independent-approval.md](independent-approval.md), not a human ack per link |
| 3 | Planned evidence | Retire V2's `planned:` marker. **No new grammar**: `verified_by sorry` is the written form when the test is not written yet; it is the existing `sorry` in a fourth position (section 3). A cited test that is skipped or `xfail` is **treated as a derived `sorry` bound to that test**: its site is the test's selector (`file::name`), its reason is the marker's reason text, and it disappears with no model edit when the marker is removed and the test passes (section 7) |
| 4 | Derived sorry | **Suppresses nothing, but taints** (section 3 as written) |
| 5 | Code-level proofs | A **complete code-level proof discharges a claim alone** (it is better than a test), but **only with a proof certificate** ([code-proofs.md](code-proofs.md) 3; until its slices land, code-proofs.md 6 applies) |
| 6 | Runs, normal obligations | A recorded failing or skipped run **defeats**; the absence of a run does not. Passing recorded runs are **required only for release** |
| 7 | Bespoke evidence shapes | **Dropped** for `atomic`, `compensate`, `within` and `offers`. The keywords have teeth instead: enforced arms and code shapes (code-proofs.md 8 and 11) |
| 8 | Formalisation | **DECIDED**: the normative spec (8.1), one pure `judge(Facts) -> Verdict`, and property tests plus the cheat corpus (8.4). No proof assistant before v1 |
| 9 | Store doubles | **A model item**: `double NAME { unit ...; stands_for ...; verified_by ...; }` (6.2). There is no config form (`[evidence.store_double.NAME]` and `[evidence] store_doubles` are dropped). A test-defined double of an owned store never counts unless it is a declared `double` whose conformance evidence holds |
| 10 | Exits for an undecided verdict | One wording for every page: **an undecided verdict never passes by default; it is discharged by an ordinary direct counting test, by a written `verified_by sorry`, or by an `accept` that carries a `reason=` code and a live independent approval at its class's tier ([independent-approval.md](independent-approval.md) 4). An `accept` with no `reason=` code never parks an Unresolved finding (EXC016).** Where the gap is an invisible edge, a `link` is the declaration that removes it (section 4) |
| 11 | Critical and assumptions (MET-C, 8.1) | The item with no assumption is required **for doubles only**: at least one counting item runs on no double. A link crossing uses a per-item `accept VMOD022` at the strict tier (IA 4 `accept-critical`: `dual`). This is the interim rule A of [links.md](links.md) decision 5, which is still open |

## 1. First principles

**A claim** is a proposition about the running system that the model states and somebody could be wrong about: "`move_funds` twice equals once", "the `insufficient` arm of `transfer` ends in `err(insufficient)`". ES's three classes are the right first cut and stay: A (decided by the model), B (decided by static code facts), C (behavioural). Only class C needs evidence; this page is about class C.

**A reason to believe a class C claim** is a chain of five facts. Each link in the chain can fail on its own, and a static tool sees each one differently:

| # | Fact | What a static tool (plus frob's run events) can establish |
|---|---|---|
| R1 | an executable check E exists | yes: the adapter's test marker |
| R2 | E executes the code the claim is about, on the path the claim is about | only "may reach": a call-graph path. That the path ran is not knowable without coverage |
| R3 | E's verdict depends on that code: if the claim were false, E would fail | only necessary conditions: an assertion exists and is def-use derived from the call. Sensitivity itself is a mutation-testing question |
| R4 | the state E ran on is state the system could really be in | only necessary conditions: nothing on the path is replaced; where the state came from (section 6) |
| R5 | E ran and passed on this commit | yes, from frob's event: the test name is in the executed set, not in `failed_tests`, not in `non_passing` |

So the tool can never say "the claim is true". It can say exactly one thing: **"no known defeater applies to this evidence item"**. The design is therefore a *defeater checker*: a closed catalogue D of ways an item fails R1-R5 (not a test, dead call, mocked, assertion not derived, setup-only reach, skipped, ...), each three-valued (no / yes / undecided). Everything else in the design should be read as: which defeaters exist, which obligations they apply to, and what happens to "undecided".

**Adversaries.** The catalogue is sized by who is on the other side.

| Adversary | Behaviour | What stops it |
|---|---|---|
| honest but lazy author | forgets evidence; cites the nearest test; skips a flaky test "for now" | derived obligations (forgetting is a finding); VMOD014; skips are `sorry` |
| agent optimising for green | finds the cheapest text that passes: a vacuous test of the right shape, one API test cited forty times, a fixture that calls the target, a blanket `accept`, a `@skip`, deleting the promise word, re-levelling an owner to `requirements` (which owes nothing) | every escape must be (a) a visible model or config edit, (b) narrower than the honest fix is expensive, (c) counted in status; deletions and demotions are reported (V2 3.3); no escape upgrades evidence |
| reviewer skimming | reads a diff and one status line | a handful of counters that only move when debt moves: `sorry`, `assumed`, `accepted`, `transit` (section 3) |

**What the tool must be able to say**, per obligation: `met`, `met on assumptions` (which), `sorry` (what is owed), `not met` (each item and its defeater), `undecided` (first break and one next step). Per item: counts or not, kind, direct or transit, assumptions crossed. Nothing else, and never a number that looks like a probability.

## 2. Is the present decomposition right?

| Part | Verdict | Reason |
|---|---|---|
| obligations derived from the model | **keep**, the core | the only mechanism that makes silence a finding |
| owner decides where evidence sits | **keep the idea, replace the level lattice** | ES has four levels, SP orders them `component < subsystem < system < acceptance`, RR has five. A test has no level. What an obligation has is an **anchor set**: units or literals the one counting path must touch (one unit; both ends of a flow; entry plus the step's impl; an affordance literal and no direct call). "Level" is the shape of the anchor set. One predicate `reaches(item, anchors)` replaces "derive the test's level, compare with the owner's", and "a higher test counts lower" stops being a rule (it is false for acceptance and wrong for transit, section 5) |
| kinds `test`, `property`, `static`, `differential` | **keep three, demote one** | kinds are a cheap proxy for independence. `differential` serves one consumer through two config keys: keep it as config, build it last. A sound class B verdict is a decision, not an item: decided, it discharges the claim alone when it carries a proof certificate (decision 5) |
| critical needs two kinds | **keep, but redefine critical as a strictness profile** | two vacuous items of two kinds pass; "a second kind reduces the risk of a wrong assertion" (ES 6) is a hope. Critical should mean: two kinds **and** a passing run event **and** no item resting on an unaccepted assumption **and** at least one item on real, non-hand-seeded state. Tier stays orthogonal to anchors |
| store doubles (SP 3.5) | **replace** by the provenance rule of section 6 and the `double` item (decision 9) | it contradicts SP's own `atomic` and `within` shapes, which patch below the target; it is one case of a general question (what was replaced, and whose is it) |
| the reach walk (RR) | **keep, with three corrections** | one walk is right. Setup must not establish reach (6.1); transit must not count (5); the bridge is a model object, not a clause tail (4) |
| unresolved fails closed with `accept` | **keep fail-closed, narrow `accept` as an exit** (decision 10) | a bare `accept` cannot park an Unresolved finding (EXC016, grmb-selectors-exceptions 7.1), and an `accept` on the entity would silence the whole obligation. An undecided verdict is discharged by an ordinary direct counting test, by a written `verified_by sorry` (section 3), or by an `accept` that carries a `reason=` code and a live independent approval at its class's tier (IA 4). Where the gap is an invisible edge, a named `link` (`assumed`) removes it |
| bespoke evidence shapes for `atomic`, `compensate`, `within` (SP 3.2-3.4) | **dropped** (decision 7) | each is a per-language pattern recogniser (failure "after the first write", read-call-call-read) that an agent satisfies by imitation and an honest test misses by style. The two-call rule for `idempotent` goes too (code-proofs.md 13 (6): not merged). Keep all model rules (PLAN060-063) and the three code verdicts, and require only a direct counting item cited `for atomic` etc. State the limit |
| `offers` as class C obligations (DS 3.3, slice D7) | **drop** | "a write at quorum with one replica down" is statically indistinguishable from any DAO test; the obligation would add ritual, not evidence. GUAR001-004 (class A and B) carry DS's value |

## 3. One debt vocabulary

The language already has the forms; the evidence design must add none. `sorry` is the Lean-style hole (planning-ambient-faults 15.3, D180, the 2026-10-09 owner decision): it checks with PLAN015 (reported as Error: the severity model has no profile-dependent level), taints every dependent, and `grimble status --view sorry` lists what rests on it. All forms share one key set (`because`, `until`, `ticket`, `owner`).

| Form | Means | Use in evidence | Does the item count? | Gate |
|---|---|---|---|---|
| `sorry` | owed, not there | a written evidence hole (`verified_by sorry`: the test is not written yet); **derived**: a skipped or `xfail` test, bound to that test (7); an expired or failed assumption | no | PLAN015: Error |
| `assumed` | a fact the tool cannot check, asserted by an owner until a date (on a `link` the date is optional, decision 2) and approved independently (IA 4) | a `link` (4); a `double` whose conformance cannot be run (6.2) | yes for normal; for critical only with an `accept` | none when normal; VMOD022 when critical |
| `accept` | a **decided** finding stands and an owner carries it until a date; an Unresolved one only with a `reason=` code (decision 10, EXC016) | VMOD022 for one item; any decided evidence finding | unchanged: an accept never makes an item count | parks that one finding, once a live independent approval at its class's tier exists (IA 4) |
| `defer`, `hotfix` | a decided finding parked on a ticket | unchanged, and **refused on missing-evidence rules** (PLAN005, PLAN006, VMOD004, VMOD021: MDL013 "write `verified_by sorry`"), since they carry no taint | unchanged | as EXC rules |

`grimble status --sorry` is `#print axioms`: it already lists sorries; it also lists the assumptions each claim rests on. The status line is the reviewer's whole interface:
```
sorry 5 (2 written, 3 derived: 2 skipped, 1 link-expired)   assumed 4 (3 links, 1 double)   accepted 1   transit-only 6
```

**`verified_by sorry` is the written form when the test is not written yet.** It is the existing `sorry`, not new grammar: the same hole, with the same keys, PLAN015 and taint, allowed in a fourth position. D180 lists three positions (chain element, terminal, whole planning body); the evidence clause is the fourth, so the only change is one alternative in the `verified_by` production:

```
verified_by = "verified_by" ( selector | sorry ) [ "for" obligation ] ";" ;
verified_by sorry for idempotent because="needs the ledger fixture" ticket="01M9..." until=2027-02-01;
```

| | Written (`verified_by sorry ...`) | Derived (a cited test is skipped or `xfail`; an assumption lapsed) |
|---|---|---|
| where | the model; a reviewed line with debt keys | test code or a date; nobody wrote a debt. A skip-derived sorry **binds to the actual test**: its site is the test's selector (`file::name`), not a line of the model |
| effect on the obligation | fills it as a hole: PLAN005 / PLAN006 / VMOD021 for that obligation are replaced by the one PLAN015 (the whole-body rule of D189, per obligation); state `planned` | contributes no evidence and **suppresses nothing**: if no other item counts, the obligation's own Error stands. Otherwise a `@skip` would be a cheaper escape than a written debt |
| debt keys | as written; an `until` in the past makes PLAN015 an Error at every gate | `because` is the marker's reason text (`xfail(reason="...")`, `skip("...")`; the marker's name when it gives none) or `link-expired`; to give it an owner and a date, write the sorry |
| how it ends | by an edit of the model: cite a test in place of `sorry` | with **no edit of the model**: when the marker is removed the test is live again, and the sorry is gone (at release the item also needs its passing run, decision 6) |
| taint | the owner and everything that `realizes` / `satisfies` up from it | the same |

A written sorry and a derived one on the same obligation are **reported once**: one PLAN015 for the obligation, which prints the written keys and names the skipped test, and one entry in the `sorry` counter. The derived one never suppresses anything; only the written one replaces the obligation's missing-evidence finding.

This is also V2's `planned` state and its `// planned: reason ticket=ID` marker (V2 2.3, 3.4): the 2026-10-09 decision says `sorry` replaces the todo hole and the draft marker. One of them must go; keep `sorry`, and `planned` remains only as the name of the state a written sorry gives.

## 4. Links: a named, checked assumption at the exact gap (requirement 1)

When no static edge exists (a queue, an RPC, a DI container, reflection, a plugin table), the author declares the edge once, as a model object, and the walk uses it. It is an **assumption about the code, not a property of one test**, so it is not a tail on `verified_by`; RR 4.2's `reach explicit` is replaced.

```
link = "link" name ":" ( "queue" | "rpc" | "http" | "di" | "reflection" | "plugin" | "codegen" | "other" ) "{" "from" selector ";" "to" selector ";" [ "key" string ";" ] assumed "}" ;

link payout_queue : queue {
  from "api/ledger/withdraw.py::debit";   to "api/payout.py::send";   key "payouts";
  assumed because="debit enqueues send.delay(payout); a Celery worker runs send" owner=lognd until=2027-03-01;
}
```

| Check | Rule | Failing it |
|---|---|---|
| `from` and `to` each resolve to exactly one unit | all mechanisms | MDL006 |
| `from` holds a **gap site**: a call or reference that is not Must-resolved | all | VMOD023 `link-unfounded`: a link cannot invent a call the code does not make |
| no Must path `from` to `to` already exists | all | VMOD023: redundant, remove it (links cannot be sprinkled) |
| `key`, when written, is a literal argument at the gap site and appears at `to`'s registration (decorator, route table, subscription) | `queue`, `rpc`, `http`, `plugin` | VMOD023 |
| the gap site's receiver has a declared type that `to`'s owner implements | `di` | VMOD023 |
| the gap site spells `to`'s last name segment | `reflection`, `codegen` | VMOD023 |
| nothing beyond the first three; `because` is the only description | `other` | - |
| `assumed` has `because` and `owner`; `until` is optional; a facet-wise **site fingerprint** is pinned, not body digests (decision 2, DECIDED; links.md 5.2 as widened by link-staleness-opinion.md 4) | all | stale, unapproved or (when dated) expired: the link stops carrying evidence, and each item that crossed it is a **derived sorry** (`link-stale`, `link-expired`) |

**What it taints.** Only evidence items whose counting path crosses the link, and only with `assumed(payout_queue)`. Every other check on those items runs unchanged on both sides of the link (liveness, mocks, assertion, skip), every other item of the same obligation is untouched, and no finding on the owner is suppressed. For a normal obligation the item counts and the obligation reads `met on assumptions: payout_queue`. For a critical obligation an item crossing a link is VMOD022 `assumed-under-critical` (the generalisation of ES 7's "`assumed` on a critical claim is an Error"), and the only exit is narrow:

```
accept VMOD022  on withdraw at "tests/e2e/test_withdraw.py::test_payout_sent" owner=lognd until=2027-01-31 because="queue hop reviewed, PR 412";
```

**Findings and `explain`.** Without a link the item is undecided, does not count, and is reported once, with the declaration to paste; the checker carries on with every other item and obligation:

```
VMOD018 Unresolved[no-edge]  tests/e2e/test_withdraw.py::test_payout_sent  for scenario withdraw
  break  api/ledger/withdraw.py:41  send.delay(payout): no static edge
  next   link NAME : queue { from "api/ledger/withdraw.py::debit"; to "api/payout.py::send"; assumed because="..." owner=... until=...; }
```

With it, `grimble explain reach` prints one extra line where the hop is, and the verdict line names it:

```
  enter   api/routes.py::post_withdrawal -> api/ledger/withdraw.py::debit   [impl system.debits]  Must
  link    payout_queue (queue, key "payouts": "debit enqueues send.delay(payout); ...")  owner lognd until 2027-03-01  checked: ends, site, key
          -> api/payout.py::send   [impl system.sends_payout]
  counts: yes   kind: test   direct   assumed: payout_queue     (limit: a link is checked as possible and needed, never as delivering)
```

## 5. Transit: reach is transitive, credit is not (requirement 2)

A test that posts to the API passes through forty units. Three questions: which of them may claim it, how strongly, and what a number could add.

**The model's own granularity is the measure.** Code the model does not bind is implementation detail of whoever calls it; passing through it is neutral. A unit the model binds to an owner is something the model promises separately. So:

> An item is **direct** for obligation O when every *bound* unit on its counting path belongs to O's owner or lies between O's anchors (for a scenario: the realizations of its chain from the entry to the step concerned; for a flow: its two ends). Otherwise it is **transit**: the path enters O's target through another owner's unit.

| | Direct | Transit |
|---|---|---|
| counts for O | yes | **no**, for any tier. Listed under the obligation as `supporting (transit via UNIT)` |
| bank | `test_moves` on impl `moves_funds`; `test_total_is_conserved` on scenario `transfer` (entry `post_transfer`, then `move_funds`: both are the scenario's chain) | `test_total_is_conserved` cited on impl `moves_funds` or on artifact `c_move_funds`: the path enters through `post_transfer`, which another impl binds |

This reversed ES 2.1 ("a higher-level test may be cited on a lower-level owner") and RR 2 ("a test at a level is also at every lower one"), and answered RR open question 2; both sentences are now removed from those pages (decision 1). The cost is honest: a unit the model names as its own impl needs a test that enters at it. The exit is modelling, not annotation: a unit only meaningful through its caller is a waypoint of the caller's chain (same owner, so direct), not an impl of its own.

**Inflation inside direct.** One end-to-end test can still be cited for the scenario's "it works" and all three arms of `moves_funds`. Two rules: (1) **arms are injective**: one item fills a slot for at most one variant of a step per owner; (2) where the impl's outcome map names a source for the variant (`InsufficientFunds => insufficient`), the item's assertion or expected-raise must reference that source or the variant's literal, else `arm-not-distinguished`. With no source in the model, only (1) is checkable.

**Is an assertion-distance number needed?** No. The useful distance is "how many foreign bound units sit between the asserted call and the target", and the direct rule fixes it at zero; any larger value does not count, so a graded number would only invite thresholds per repository. What stays is RR's derivation rule, tightened: in RR 3 row 5, "a later call that ... is itself a product call" accepts any later product call as a state read. It must share an argument or receiver binding with the act call, or be a read of a store the target's owner is granted to write. **Honestly unclaimable**, and to be printed as such in `explain`: that the target ran on that path (no coverage); that its result influenced the asserted value (no product data flow); which branch of it ran; anything about units nobody cited. `status` reports `transit-only N` (bound units reached by counting items but with no direct item of their own), which is the "out of sight" list.

## 6. Setup and seeding: where the state came from (requirement 3)

### 6.1 Position: setup never establishes reach

RR 1 starts the walk at "the cited test unit plus its setup", so a fixture that calls `move_funds` to seed data makes every test using it "reach" `move_funds`, and RR's loose state-read rule then finds an assertion. Split the test into **arrange** (fixtures, hooks, autouse, and body statements before the act call), **act** (the frontier call the assertion derives from) and **assert**. Only an act-position call can be the frontier call; setup is followed solely to type values (the `client`, the factory closure). RR 3 row 7's allowance (seeding through real handlers in an acceptance test) then needs no special case.

### 6.2 Provenance of the state the act call runs on

| Provenance | Static sign | Verdict |
|---|---|---|
| literal | plain values, test-code factories that only construct | counts |
| production-seeded | arrange calls product units (`open_account`, a POST) | counts; the best case |
| self-seeded oracle | both sides of the assertion derive from calls to the target (`assert total(c) == total(c)`; `expected = move_funds(t)`) | defeater `self-oracle`, decided, except where the obligation's shape is the comparison (`idempotent`) |
| hand-inserted | a `store.write` atom whose call site is test code, before the act call, on a store the target reads | counts, reported `seed: inserted`; a critical obligation needs at least one item that is not hand-seeded |
| fabricated result | a test-code `store.write` **between the act call and the asserted read**, on the store read | defeater `fabricated-result`, decided: the test asserts what it wrote |
| target replaced | a patch or override on a unit of the counting path | defeater `mocked` (RR 3 row 4), unchanged |
| fault injected below | a patch whose replacement raises or delays and otherwise calls through, or a `side_effect` exception | allowed where the obligation is about a fault (`atomic`, `within`, a fault arm, a `timeout` variant); elsewhere as the next two rows |
| foreign dependency stubbed | the replaced symbol belongs to a `foreign` or `kind external` node, or is the `net.connect` host of one (`payments.example`) | counts: the model already says this is not ours. Not for a flow or boundary whose other end *is* that node |
| own store or queue doubled | a test-code class or patch stands for a unit of a node the system owns | counts only through a declared `double` item whose conformance evidence holds, below; otherwise `double-undeclared` or `double-unverified` |

```
double fake_ledger {
  unit "tests/fakes.py::FakeLedger";   stands_for "api/ledger/store.py::Ledger";
  verified_by "tests/contract/test_ledger_contract.py::test_contract";                 // conformance: one runner, the SAME cases against both
  verified_by "tests/contract/test_ledger_contract.py::test_replay" for idempotent;    // the fault case that admits it for `idempotent`
  verified_by "tests/contract/test_ledger_contract.py::test_fails_after_second_write" for atomic;
}
```

**A store double is a model item** (decision 9). There is no config form: `[evidence.store_double.NAME]` and `[evidence] store_doubles` do not exist. A test-defined double of an owned store never counts unless it is a declared `double` whose conformance evidence holds. The conformance idea is carried by the item's `verified_by` clauses, with no new grammar:

- **The conformance clause** (`verified_by` with no `for`) cites one runner that runs the **same cases against the double and against a real store**. It is an ordinary evidence item with anchor set {`unit`, `stands_for`}: it must reach both through the parametrized-callee rule, assert, and not be skipped. Reaching both with the same cases is what makes its kind `differential`; a case on which the two disagree fails the runner, and every item that uses the double stops counting.
- **Fault cases, per property** (`verified_by ... for PROPERTY`, the existing `for` tail). A double is admitted for a step property only when it cites that property's fault case, judged like the conformance clause (both units, same cases):

  | Property | Required fault case |
  |---|---|
  | `atomic` | fail after the Nth write |
  | `idempotent` | replay |
  | `compensate` | the original followed by its compensation |
  | `within` | stall and timeout |

- **A real store needs no declaration.** Only a double is declared. Most tests then run on the double and only the conformance cases need the real store, so the suite is fast without the double being taken on trust.

**Refusal reasons**, the same two names on every page (they replace SP's `store-double`):

| Defeater | When |
|---|---|
| `double-undeclared` | a test-code class or patch stands for a unit of an owned store and no `double` item names it as `unit` |
| `double-unverified` | the `double` is declared but its conformance evidence does not hold: no conformance clause, the runner does not count (does not reach both units, does not assert, is skipped, or has a recorded failure), or the item is cited for a property whose fault case the double does not cite. The message says which |

With conformance holding, items that use the double count without taint for normal obligations. For a critical obligation at least one counting item must use no double at all (decision 11).

**When differential testing of the double is not possible**: no real store in CI (a managed service with no local or containerised form); nondeterministic behaviour (ordering, timing, eventual consistency that cannot be compared case by case); a licensed or paid service; destructive operations; behaviour that appears only at scale or over time; external side effects (sending email, charging a card). Then the double is not admitted by conformance, and the exits are:

1. **`assumed because= owner= until=` on the `double`, in place of the conformance clause.** It is a subject of independent approval, class `double`, tier `review` (IA 4); the author never approves it. Items that use it count as `assumed(fake_ledger)` and follow section 4's rules: `met on assumptions` when normal, VMOD022 when critical. Unapproved or expired, each item that used it is a derived sorry (`double-unapproved`, `double-expired`).
2. **A contract test against a recorded fixture**, cited by the conformance clause beside that `assumed`: the double is checked against recorded responses of the real store. The runner reaches only `unit`, so the double stays `assumed`; the test is what the reviewer of exit 1 is shown, and `explain` prints the recording's age.
3. **A written `verified_by sorry` on the property**: it stays owed and taints.

An `accept` is not among them: `double-undeclared` and `double-unverified` are decided, and an accept never makes an item count (section 3).

This answers SP open decision 2 with a checked object instead of an allowlist. **Honest limits**, not checkable and stated in `explain`: that the test database is the production engine (an engine's own in-memory mode is product configuration, invisible here); that hand-inserted rows satisfy the system's invariants; that production-seeded state is the state that matters; that a conformance suite is thorough; a mock applied through a computed target (`patch-opaque`, undecided). `seed:` and the double are the reviewer's cue, not a proof.

## 7. Skips are `sorry` (requirement 4)

No new surface. A cited test that carries any skip or `xfail` marker is **treated as a derived sorry**: it contributes no evidence, PLAN015 reports it (Error at every gate), it appears in `grimble status --sorry` and in the `sorry` counter, and its owner is tainted like any dependent of a sorry.

**The derived sorry binds to the actual test.**

| | Rule |
|---|---|
| site | the test's selector, `file::name` (for a marker on a suite or module, each cited test under it). The finding's location is the marker line in the test file, not the `verified_by` line |
| reason | the marker's own reason text (`xfail(reason="flaky on CI")`, `skip("needs the ledger fixture")`, `#[ignore = "..."]`); the marker's name when it gives none |
| where it is named | `grimble explain` on the obligation and `grimble status --sorry` both print the selector and the reason: `sorry (derived, xfail)  tests/e2e/test_transfer.py::test_total_is_conserved  "flaky on CI"  for scenario transfer` |
| how it ends | **no edit of the model**: when the marker is removed the test is live again and the sorry is gone; at release the item also needs its passing recorded run (decision 6). The other ways are to stop citing the test or to write the debt |
| with a written sorry on the same obligation | reported **once**: one PLAN015 and one counter entry, printing the written keys and naming the test |
| suppression | none, ever: if no other item counts, the obligation's own Error stands (section 3) |

| Marker | Class | Counts? |
|---|---|---|
| `#[ignore]`, `@pytest.mark.skip`, `skipif(True)`, `it.skip`, `xit`, `describe.skip`, `test.todo`, `.fixme`, `@unittest.skip`, `#[cfg(any())]`, module `pytestmark = skip` | constant | never |
| any `xfail`, `it.failing`, `#[should_panic]` on a test cited for a non-failure claim | expected failure | never: an expected failure is not evidence, and an `XPASS` is not either |
| `skipif(cond)`, `importorskip`, `#[cfg(target_os = ...)]`, `#[cfg_attr(.., ignore)]`, `it.skipIf`, a `pytest.skip()` / `t.Skip()` call in a live body position | conditional | **only when redeemed**: a frob event for the commit lists the test as executed and passed (not in `non_passing`). Unredeemed it is a derived sorry `skipped(conditional)` |

This replaces RR 3 row 2, where a conditional skip counted and only PM051 on critical obligations stood behind it (RR open question 4: yes, and for every tier). The redemption is frob's overlay, as ES 6 already does for `verified`; grimble stays static and reports `conditional` until the overlay clears it. Two consequences. frob's `[tests] non_passing_counts` opt-in (build-test-ci.md) must not apply to grimble evidence: PM051 and the redemption read the executed-and-passed set only. And a skipped item cited beside a counting one still taints: the fix is to unskip it or stop citing it, which is the point. An author whose test is not written yet writes the debt: `verified_by sorry for within because="needs the slow-network harness" ticket="..." until=...;` (section 3); when a skipped test is also cited, the two are reported once. Shipping a release with a sorry uses the existing shape, `accept PLAN015 on OWNER owner=ID until=DATE because="..."` (class `accept-critical`, tier `dual`, IA 4), and the taint stays visible. `status --sorry --json` gains `source: written | skipped | xfail | skipped(conditional) | link-stale | link-expired | link-unapproved | double-expired | double-unapproved`, `item` (the test's selector) and `reason` (the marker's text).

## 8. Do we need to prove theorems? (requirement 5)

> **DECIDED 2026-12-15 (decision 8):** formalise as spec + pure `judge(Facts)` + property tests; no proof assistant before v1.

**Formalise, yes; a proof assistant, no.** What is worth being precise about is small and combinatorial: one judgement over extracted facts. What is hard and bug-prone is outside any proof: extracting the facts (call edges, fixtures, patch sites) from Python, TypeScript and Rust.

### 8.1 The core

```
Facts (extracted, three-valued where marked ?):
  test(i)                         i is a test unit, proof harness or runner            (R1)
  skip(i) in {none, const, cond}  ran(i) in {pass, fail, skipped, none}                (frob event, this commit)
  kind(i) in {test, property, static, differential}
  G: edges u -> v, each Must or Gap          L: valid links (from, to, name), unexpired
  bound(u) = owner of unit u, or none        O = (owner, what, anchors A, tier, shape S)
  d(i,p,O) in {no, yes, ?}  for each defeater d in D =
      {dead-call, mocked, not-derived, setup-only, self-oracle, fabricated-result,
       double-undeclared, double-unverified, arm-not-distinguished, shape(S)}

Paths.
  p : i ~> A      p starts at an act-position call of i, follows Must edges of G or links of L,
                  and visits every anchor in A
  asm(p)        = { l | p uses link l }  u  { b | p runs on an assumed double b }
  dbl(p)        = { b | p runs on a declared double b, verified or assumed }
  direct(p,O)  iff  for all u on p:  bound(u) = none  or  bound(u) = owner(O)  or  u between anchors of O

  test(i)   live(i)   p : i ~> A(O)   direct(p,O)   for all d in D: d(i,p,O) = no
  ------------------------------------------------------------------------------ (COUNT)
                    i counts for O with kind(i), asm(p)

  live(i)  iff  skip(i) = none  or  (skip(i) = cond and ran(i) = pass)

  not live(i)                                     no p satisfies COUNT; some candidate p has a
  ------------------- (SORRY-D)                   check = ? or a Gap edge, and none of its checks = yes
  i is a derived sorry for O                      ---------------------------------------------- (UNDECIDED)
                                                  i is undecided for O (first ? is the reason)
  otherwise: i does not count; reasons = { d | d = yes }                                 (DEFEATED)

  code check proves O, nothing ? in its scope
  ------------------------------------------- (STATIC)       code check refutes O
  an item of kind static, asm = {}, ran = pass               -------------------- (REFUTED)
                                                             O failed, whatever items exist
  i counts for O with K, a
  --------------------------------- (MET-N)   tier(O) = normal
  O met; assumptions(O) = a

  i1, i2 count for O;  kind(i1) != kind(i2);  ran(i1) = ran(i2) = pass
  for k in {1,2}, each x in asm(ik): accepted(VMOD022, O, ik) and that accept is live
  some ik has dbl = {} and is not hand-seeded
  ----------------------------------------------------------------------------------- (MET-C)  tier(O) = critical
  O met; assumptions(O) = asm(i1) u asm(i2)

  written sorry on O, no MET rule applies
  --------------------------------------- (SORRY-W)      sorry(O) or some cited i is a derived sorry for O
  O planned; PLAN015 replaces its findings               ------------------------------------------------- (TAINT)
                                                         tainted(O); tainted(X) for every X that realizes
                                                         or satisfies up from owner(O)
```

Amended by the decisions of 2026-12-15, not yet folded into the rules above. **STATIC** (decision 5) is issued only with a proof certificate whose premises all hold (code-proofs.md 3), and such an item discharges O alone: MET-C's second kind is not asked of it. **MET-N** (decision 6): an item with `ran(i)` in {fail, skipped} is defeated; `ran(i) = none` is not a defeater, except under the release profile, where MET-N also requires `ran(i) = pass`.

Folded in above (decisions 9 to 11). **MET-C**: the item with no assumption is required for doubles only (`dbl = {}`: it runs on no double, verified or assumed). A link in `asm(ik)` does not need a second, link-free item; it needs the per-item `accept VMOD022`, which is live only with an approval at the strict tier (`accept-critical`: `dual`, IA 4). This is interim rule A of links.md decision 5, which is still open; if it is settled as B, a critical obligation needs a derived edge and the accept stops being an exit. **SORRY-D** for a skip or `xfail` carries the test's selector as its site and the marker's text as its reason (section 7). **SORRY-W and SORRY-D on one obligation** are one entry: the written one decides the gate (PLAN015 replaces the missing-evidence finding), the derived one adds the test's name and never suppresses.

### 8.2 What "sound" means, and the assumptions

**Soundness is one direction only: no false accept relative to D.** If `i counts for O`, then no catalogued defeater holds of `(i, O)`, and under the assumptions a run of `i` at this commit (where `ran = pass` is required) executed its act call and passed, and that call may reach every anchor. It is *not* claimed that the anchors ran, that the assertion is sensitive, or that the claim is true (R2, R3, R4 beyond D).

| Assumption | Checked how |
|---|---|
| A1: a Must edge is real (some execution of `u` can call `v`) | adapter corpus; never proved |
| A2: gaps are complete (every call site not Must-resolved is a Gap edge), so "no path and no gap" is a decided miss | adapter corpus; the census of RR 7 item 4 |
| A3: the test marker and skip markers are complete for the supported frameworks | per-framework fixtures; an unknown framework is `no-detector`, undecided |
| A4: a frob event is faithful (listed as passed means executed and passed at that commit) | frob's own tests |
| A5: D is closed; a cheat outside D is a false accept by definition and becomes a new corpus case plus a new defeater | the cheat corpus |

### 8.3 Invariants, as property tests over the pure judgement

1. **Defeat is monotone**: turning any check from `no` to `?` or `yes`, removing a Must edge, or adding a skip marker never makes an item start counting.
2. **Assumptions are monotone**: adding a link can only move an item from undecided to `counts` with `asm` containing that link; it never yields a count with fewer assumptions, and never changes an item whose path does not cross it.
3. **Accept never upgrades**: deleting every `accept` changes no `counts`, no kind and no normal-tier verdict; it can only re-open findings and critical-tier admissions. Every live accept and assumption appears in the output.
4. **Unknown never passes**: an item with a `?` on every candidate path does not count; `met` is never derived from an undecided or sorry item.
5. **Tier and anchors are orthogonal**: changing `tier(O)` changes no item's `counts`; changing `A(O)` changes no required number of kinds.
6. **More evidence never unmeets**: adding an item never turns `met` into not met (it may add a taint). Only REFUTED overrides.
7. **Locality**: an accept keyed `(rule, owner, obligation, item)` changes the verdict of no other key.
8. **Sorry conservation**: the `sorry` counter equals written sorries plus cited items with `not live`, plus lapsed assumptions, with a written and a derived sorry on one obligation counted once; no rule removes one except unskipping, redeeming, renewing or deleting the citation. Unskipping removes a derived sorry with no edit of the model.
9. **Determinism**: the verdict is a function of the facts, independent of item and file order.

### 8.4 Recommendation and cost

Write 8.1 as the normative spec, implement the judgement as **one pure function** `judge(Facts) -> Verdict` in grimble-bind with no I/O and no graph access (the walk produces `Facts`), and make that function its own executable model: property tests (proptest over generated `Facts`) for invariants 1-9, and the cheat corpus as mutation tests in both directions (each cheat is a one-edit mutation of an honest fixture and must flip `counts`; each honest fixture must keep counting, which is the false-reject budget of RR 7).

| | Spec + pure function + property tests + corpus | Lean or Coq |
|---|---|---|
| cost | about 300 lines of judgement, 9 properties, a few days; changes with the rules in the same PR | weeks to model, and a second artefact to keep in step while the rules still move weekly before v1 |
| what it guarantees | the shipped code satisfies the invariants on generated inputs | the *spec* satisfies them; the Rust code is not what was proved |
| where the bugs are | A1-A3 (extraction), which the corpus tests | A1-A3, which the proof does not touch |

A proof assistant becomes worth it only if, after v1, the judgement is stable and an outside party must audit it. Until then it would prove the cheap part twice and the expensive part not at all.

## Staying liquid

Pre-v1 the design must stay cheap to change.

- **Trial first.** A new mechanism ships behind an experimental switch and is judged on real use before it is kept.
- **Every design page carries a kill-date line**: "what would delete this", and by when we look.
- **Pre-v1 deletion is free.** Nothing is kept for compatibility; a keyword, rule or spelling that has not earned its place is removed outright.
- **Ceremony test.** If a rule adds author ceremony (a field, a ledger entry, an approval) without preventing a finding that a cheaper check does not, it fails and goes.

## 9. Verdict

### (a) Keep

Classes A/B/C; obligations derived from model facts; `verified_by ... for OBLIGATION` and `frob:verifies`; VMOD014 (evidence must be a test); "kind, level, strength are never written"; the derived-critical list and "critical only raises, lowering is impossible"; one finding per root cause; the single walk, its fixture and helper resolution, liveness, mock and derived-assertion checks (RR 2.1, 3 rows 1, 3-6, 8); the three code verdicts and PLAN016/060-063/CAP008 (class A and B); `grimble explain reach`; no presets (RR 5); runner-as-item for looped cases; `verified` from frob events; V2's ladder, demotion report and status view; DS's `dimension`/`offers`/`needs` and GUAR001-004.

### (b) Drop or merge

| Item | Action |
|---|---|
| four or five derived test levels (ES 4.1, SP 5, RR 2) | merge into anchor sets and one `reaches` predicate; `unit` becomes "direct"; `acceptance` becomes an anchor shape |
| "a higher-level test counts on a lower owner" (ES 2.1, RR 2) | drop: transit does not count (5) |
| `reach explicit` on `verified_by` (RR 4.2) | replace by the `link` object (4) |
| a bare `accept VMOD018 on ENTITY`, `accept PLAN006` for an undecided property (RR 4.1, SP 4), "the only way past is `accept`" (DS 3.5) | replace by the one wording of decision 10: an ordinary direct counting test, a written `verified_by sorry`, or an `accept` with a `reason=` code and a live independent approval; a `link` where the gap is an invisible edge |
| `store-double` (SP 3.5), `[evidence] store_doubles` (SP open 2) and `[evidence.store_double.NAME]` | replace by provenance and the `double` item (6.2, decision 9); the reasons are `double-undeclared` and `double-unverified` |
| evidence shapes for `atomic`, `compensate`, `within` (SP 3.2-3.4) and their reasons | dropped (decision 7); a direct item cited `for X` suffices outside the code shapes of code-proofs.md 11 |
| conditional skips count (RR 3 row 2) | replace by derived sorry with redemption (7) |
| V2's `planned:` marker, `waive`, VMOD019, `vmodel-baseline.toml`, Adv/Warn cells | merge into `sorry`, `accept`, `frob-baseline.toml` (ES 8 lists most; the `planned` marker is new here) |
| `offers` as class C obligations (DS 3.3, D7); `differential` | drop the first; keep the second as config and build it last |

### (c) Contradictions found

| # | Where | Conflict |
|---|---|---|
| 1 | ES 4.1 vs SP 5 vs RR 2 | four levels listed `component, subsystem, acceptance, system`; SP orders `system < acceptance`; RR has five with `unit`. ES 2.1 says step properties need `component`, RR says depth 0 |
| 2 | ES 4.1 vs RR 2, 2.1 | ES: component means "calls a unit of the target", helpers "in its file", and a pytest fixture is opaque. RR: transitive through product code, helpers anywhere in test code within 8 hops, fixtures resolved |
| 3 | RR 4.1, DS 3.5 vs grmb-selectors-exceptions 7.1 | they `accept` an Unresolved finding; EXC016 forbids it |
| 4 | SP 3.5 vs SP 3.2, 3.4, 7.3 | patching a store-vocabulary symbol voids the item "for these four obligations", yet `atomic` evidence must make "the third `UPDATE` raise" and `within` must delay "a `net` or `store` callee" |
| 5 | ES 4.1 and 6 vs SP 3.5 | ES: a store mocked below the target is "not visible", "not checkable". SP detects it |
| 6 | RR 1 vs RR 3 row 7 | the walk starts at "test plus its setup" (so setup calls are frontier calls) while row 7 says a bound-unit call in setup is seeding and "cannot feed the assertion" |
| 7 | ES 6 vs V2 2.3 (and V2 item 4 as committed) | ES: state is "the V2 ladder, unchanged" yet a non-counting item "fills no slot". V2: a node "takes the weakest of" its items, so one stub among good items makes the node `stub`. Invariant 6 sides with ES |
| 8 | ES 3 and RR 4.4 vs RR 4.2 | "kind, level and strength are never written" vs `reach explicit`, a written reach fact |
| 9 | SP 1 vs SP 7.2 | "Proven: no evidence is owed" vs the `sends_payout` row, where proven-by-shape on a critical obligation still owes a second kind |
| 10 | ES 3, 8 vs V2 2.1, 9.1 | ES deletes `vmodel`, `manual`, `proof`; V2 says "nothing is removed in major 2" (D164) and lists `manual because=` as evidence. ES 8 plans the edit; V2 is not edited |
| 11 | ES 6 vs V2 2.3, question 14 | `verified` "for the release commit" from frob events vs "for the current digest" from a generated run record or JUnit file |
| 12 | D180 vs the 2026-10-09 decision vs V2 3.4 | `sorry` "wherever a hole is" narrowed to three positions; V2 adds a separate `planned:` marker for the same debt |
| 13 | DS 3.3 vs RR 2.2 | a managed store's end is "the literal (keyspace, topic)"; RR counts a literal only as an argument of a driver-vocabulary call, and store clients are not in that vocabulary |
| 14 | RR 3 row 2 vs build-test-ci.md | "any `xfail` does not count" vs `[tests] non_passing_counts`, which lets skipped and xfailed tests satisfy frob evidence |

### (d) Gaps

1. **Arms are not distinguished.** Nothing checks that the item cited `for moves_funds.insufficient` drives that variant; the same test passes for all three arms (5).
2. **Normal obligations never need a run.** `bound` is enough, so a normal obligation can be met by a test that has never passed; only skip redemption (7) touches this. Decided (decision 6): a recorded failure or skip defeats, and a release requires a passing recorded run.
3. **Re-levelling as an escape.** A `requirements`-level owner owes nothing; moving a row up, or deleting `critical;`, is silent unless V2's demotion report covers level and tier changes. It must.
4. **`restart` and repeats.** SP 7.2 calls `moves_funds` normal because "a `restart` re-enters at the trigger with state lost"; if the trigger replays the same transfer, that is a repeat of a write. Decide whether `restart` joins the repeated set.
5. **Ritual second kinds.** A `never` / `noflow` claim that class B fully proves still owes a test (`web_never_ledger`, `no_web_to_paynet` are "short" in SP 7.2) that can show nothing about absence. Decided (decision 5): a certificate-backed proof discharges the claim alone.
6. **Uncited code** has no obligations (`transit-only` is the only light on it; coverage is out of scope and ES 1 should say so), and nothing checks that a property item's strategy covers the claim's domain beyond "not constant".

### (e) Minimal slice order

| # | Slice (1, built: VMOD014 and depth-0 `for idempotent`) | Why now |
|---|---|---|
| 2 | **Skips as derived sorry**: skip-marker fact per adapter, PLAN015 and `status --sorry` wiring, frob redemption, `verified_by sorry` position | smallest change, closes the most common real escape, exercises the debt vocabulary |
| 3 | **Pure `judge(Facts)`** with the invariants of 8.3, fed by today's depth-0 facts | every later slice only adds facts and defeaters |
| 4 | **Direct items, properly**: act/setup split, derived assertion (tightened), `mocked`, test-code helper and fixture walk; no product-depth walk yet | honest component-level evidence without the risky slice |
| 5 | **Kinds, critical as a profile, PM051** (ES slices 3, 4, 8) | critical means something |
| 6 | **Anchors beyond one unit** (ES slice 6): driver literals, entry-plus-impl, both ends; `link`, VMOD022, VMOD023; arm injectivity | the largest slice; links arrive with the walk that needs them |
| 7 | **Provenance**: `self-oracle`, `fabricated-result`, `seed:`, foreign stubs, `double` | needs the store vocabulary (SP slice 0) |
| 8 | Owner narrowing ("via children" only at `requirements`), runners, `artifact`/`decision` heads, doc edits | as ES 6b, 7, 9, 10 |

### (f) Open decisions for the user

> Items 1 to 7 were answered by the owner on 2026-12-15: see "Decisions recorded 2026-12-15" at the top (item 2 provisionally; item 6 is A, plus a passing recorded run at release). Only item 8 remains open.

1. **Transit never counts** (5): a unit bound as its own impl needs a test that enters at it. Yes / no (no = transit counts for normal "it works" only, reported).
2. **`link` as a model item with `assumed` keys**, replacing `reach explicit`. Yes / no. If yes: A `until` required (as `assumed` today), or B digest-pinned only.
3. **Amend D180**: `verified_by sorry ...` as the fourth `sorry` position, and retire V2's `planned:` marker in its favour. Yes / no.
4. **A derived sorry suppresses nothing** (a skipped only-item leaves the obligation's Error standing; only a written sorry downgrades to PLAN015). Yes / no.
5. **A complete class B proof discharges the claim alone**; "two kinds" applies only where the static verdict is a shape heuristic or absent. Yes / no.
6. **Normal obligations and run events**: A a recorded failure or skip defeats, absence of an event does not (recommended); B normal also needs one passing event at release.
7. **Drop the bespoke evidence shapes** for `atomic`, `compensate`, `within` and DS's `offers` obligations until a consumer shows a cheat they would have caught. Yes / no.
8. **Formalisation**: spec plus pure function plus property tests, no proof assistant before v1. Yes / no.
