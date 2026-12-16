# Step properties: `idempotent`, `atomic`, `compensate`, `within`

> **Status:** draft | **Owner:** grimble | **Decisions:** see "Decisions recorded 2026-12-15" below | **Audience:** contributor | **Implementation:** planned

One purpose: define the properties a step may promise, how each is checked against the model and against code, what evidence is owed when the code-side check cannot decide, and prove the whole design on one worked system (a fake bank, section 7). It extends [evidence-strength.md](evidence-strength.md) (obligations, owners, levels, kinds, `critical`), whose vocabulary is used without restating it, and uses the approved words of [keyword-renames.md](keyword-renames.md). Every rule id below was checked against the code and `grmb-rules.md`: PLAN060-PLAN063 and CAP008 are unused.

> **Overridden in part by [code-proofs.md](code-proofs.md) (CP), by owner decision.** Where the two differ, CP holds: every "proven" verdict below is "evidence required" until CP's certificate slices land (CP 6); the evidence shapes of 3.1-3.4 and the keyword-specific VMOD021 reasons of 3.5 and 6 are dropped, and code shapes replace them (CP 11); PLAN016's repeated set includes `restart` and at-least-once consumers (CP 8); `timeout`, `duplicate` and compensation placement are derived (CP 8.5); `critical` reaches a step property only by need (CP 9).

## Decisions recorded 2026-12-15

**Store doubles** (open decision 2; the first row of 3.5). A test-defined store double is neither refused outright nor allowed by name alone: it is **admitted through conformance**, and it is a **model item**, the `double` of [evidence-foundations.md](evidence-foundations.md) 6.2 (EF). There is no config form: `[evidence.store_double.NAME]` and `[evidence] store_doubles` are dropped. A test-defined double never counts unless it is a declared `double` whose conformance evidence holds. Where the body below differs, this section holds.

```
double fake_ledger {
  unit "tests/fakes.py::FakeLedger";   stands_for "api/ledger/store.py::Ledger";
  verified_by "tests/contract/test_ledger_contract.py::test_contract";                 // conformance: the SAME cases against both
  verified_by "tests/contract/test_ledger_contract.py::test_replay" for idempotent;    // the fault case for `idempotent`
}
```

1. **Differential testing of the double.** The conformance clause (`verified_by` with no `for`) cites one runner that runs the **same** cases against the double and against a real store; reaching both `unit` and `stands_for` with the same cases is what makes its kind `differential`. A case on which the two disagree is a failure of the double, and items that use it stop counting.
2. **Required fault cases per property.** A double is admitted for a property only when it cites that property's fault case with `verified_by ... for PROPERTY`:

   | Property | Required fault case |
   |---|---|
   | `atomic` | fail after the Nth write |
   | `idempotent` | replay |
   | `compensate` | the original followed by its compensation |
   | `within` | stall and timeout |

3. **A real store needs no declaration.** Only a double is declared. The refusal reasons are EF's two, on every page: `double-undeclared` (a test-defined double of an owned store that no `double` item names) and `double-unverified` (a declared `double` whose conformance evidence does not hold, or that lacks the fault case of the property it is used for). They replace the reason `store-double` of 3.5, 6 and 7.4.
4. **Why it is worth it.** Most tests then run on the double, and only the conformance cases need the real store, so the suite gets faster for small work without the double being taken on trust.

**When differential testing of a double is not possible**, and what to do then:

| Not possible when | Example |
|---|---|
| no real store is available in CI | a managed service with no local or containerised form |
| the store's behaviour is nondeterministic | ordering, timing or eventual consistency that differs run to run, so the two sides cannot be compared case by case |
| the service is licensed or paid | each conformance run costs money or needs a seat |
| the operations are destructive | the case would delete or corrupt data that cannot be recreated |
| the behaviour depends on scale or time | it appears only at volume, under load or after long retention |
| the store has external side effects | sending email, charging a card |

In those cases the double is not admitted by conformance. The exits are those of EF 6.2, written on the `double` item or on the property:

1. **`assumed because= owner= until=` on the `double`, in place of the conformance clause.** It needs a live independent approval, class `double`, tier `review` ([independent-approval.md](independent-approval.md) 4). Items that use the double then count as `assumed(NAME)`: `met on assumptions` for a normal obligation, VMOD022 for a critical one.
2. **A contract test against a recorded fixture**, cited by the conformance clause beside that `assumed`: the double is checked against recorded responses of the real store, and the recording's age is part of what is shown.
3. **A written `verified_by sorry`** on the property: it stays owed and taints.

An `accept` is not an exit here: `double-undeclared` and `double-unverified` are decided findings, and an accept never makes an item count (EF 3).

**Exits for an undecided verdict** (sections 1 and 4; the one wording of EF decision 10). An undecided verdict never passes by default; it is discharged by an ordinary direct counting test, by a written `verified_by sorry`, or by an `accept` that carries a `reason=` code and a live independent approval at its class's tier (independent-approval.md 4). An `accept` with no `reason=` code never parks an Unresolved finding (EXC016). The word "attester" in the body reads "independent approval".

## 1. Summary

| Property | Written as | Promise | Consumed by (model) | Code-side check | Evidence when undecided |
|---|---|---|---|---|---|
| `idempotent` | step fact | running the step twice with the same input equals running it once | PLAN016 (a `retry` repeats a step without it) | three verdicts, section 3.1 | `verified_by ... for idempotent` |
| `atomic` | step fact | the step's writes all happen or none do | PLAN060 (a failure path leaves an earlier write standing) | section 3.2 | `for atomic` |
| `compensate S;` | step clause | step `S` undoes this step's effect | PLAN060, PLAN061 | section 3.3 | `for compensate` |
| `within Q` | step header | the step ends within `Q`, or yields its `timeout` variant | PLAN062 | section 3.4 | `for within` |

```
step        = "step" step_name [ ":" outcome_set ] { step_fact } [ "within" quantity ] ( ";" | "{" { step_cl } "}" ) ;
step_fact   = "idempotent" | "atomic" ;
step_cl     = "compensate" step_ref ";" | alias_etc ;
obligation  = pair | "idempotent" | "atomic" | "compensate" | "within" ;     (* the `for` target of verified_by *)
```

Each property is owned by **each impl of the step** (an impl is always a unit-level owner), so its evidence is `component` level and is written on the impl. The cross-component version of the same promise (a transfer conserves money end to end) is the scenario's own claim at the scenario's level.

**One rule for all four: the code-side check has three verdicts.** *Proven*: no evidence is owed and the property holds one automatic `static` item. *Refuted*: PLAN063, whatever evidence exists. *Undecided* (an unresolved callee, a language with no detector, a shape outside the narrow lists): **fails closed**, the obligation stands and is an Error (PLAN006). It is discharged by an ordinary direct counting test, by a written `verified_by sorry`, or by an `accept` that carries a `reason=` code and a live independent approval at its class's tier ([independent-approval.md](independent-approval.md) 4); an `accept` with no `reason=` code never parks an Unresolved finding (EXC016).

## 2. Prerequisite: read and write atoms, and a store vocabulary

Nothing above is decidable today: the capability vocabulary (`gob-symbols` `capvocab.rs`) knows process, filesystem, network, environment and code evaluation, splits read from write only for `fs`, and has no notion of a data store. Slice 0 adds, in the one vocabulary table:

| Addition | Content |
|---|---|
| atoms `store.read`, `store.write` | slots `store` (a name the model gives: `ledger`) and `op`: `get`, `scan` (read); `set`, `upsert`, `delete` (keyed writes); `insert`, `update`, `incr`, `append`, `publish` (not keyed); `begin`, `commit`, `rollback` |
| `net.connect` gains slot `effect` | `read` for GET/HEAD/OPTIONS callee rows (`axios.get`, `requests.get`), `write` otherwise; an unknown method is undecided |
| callee rows | SQL and ORMs (a literal SQL verb in `execute`/`query`; SQLAlchemy `session.add/merge/delete/commit`, Django `save/create/update/get_or_create`, Prisma `create/update/upsert`, sqlx), Redis and caches (`get/set/incr/expire`), queue clients (Kafka `produce`, SQS `send_message`, Celery `delay`), transaction scopes (`with transaction.atomic()`, `session.begin()`, `db.transaction(...)`, `pool.begin()`) |
| "state-changing atom" (evidence-strength 5) | exactly: `store.write`, `fs.write`, `net.connect` with `effect = write`, `process.spawn` |

Which store a call touches comes from the grant the use is judged under (`may store.write(ledger) at "api/ledger/**"`), not from guessing connection strings. A "non-local write" (assignment to module or object state that outlives the call) is a second new adapter fact; today only C# has a field-write graph.

## 3. The properties

### 3.1 `idempotent`: three verdicts

| Verdict | Condition | Result |
|---|---|---|
| proven | the impl's reach has no state-changing atom, no unresolved callee and no non-local write | automatic `static` item; nothing owed |
| proven by shape | every write is keyed and overwriting, from a closed list: `store.write` with `op` in `set`, `upsert`, `delete`; SQL `INSERT ... ON CONFLICT`, `MERGE`, `UPDATE ... SET col = <value not reading col>`; HTTP `PUT`/`DELETE`; a write whose key argument is an idempotency key that flows from a parameter of the unit. No `insert`, `incr`, `append`, `publish` | automatic `static` item (one kind) |
| evidence owed | anything else, including undecided | `for idempotent` items that satisfy the shape rule below |

**Evidence shape (replaces rule 5 of evidence-strength 4).** An item counts only when: it calls the bound unit twice with the **same unmodified arguments** (the same bindings, not reassigned or mutated between the calls; a loop with a literal bound of 2 or more counts as two calls); its assertion is **derived from the second call's result or from a state read made after it**; the test patches nothing in the target and does not replace the store (below); and, for a property test, the strategy is **not constant** (`just(x)`, `sampled_from` of one element do not count).

### 3.2 `atomic`

- **Model consumer, PLAN060 `plan-partial-effect`:** on a scenario path that ends `end err(v)` or propagates, a system step whose impl writes ran earlier and is neither undone by a `compensate` step on that path nor the same `atomic` step that failed. Remedy: make the two writes one `atomic` step, or declare and run a compensation.
- **Code check:** *proven* when the impl has at most one write use, or all its write uses on **one** store lie lexically inside one transaction scope of the vocabulary and no state-changing atom of another kind is inside it. *Refuted* (PLAN063) when writes go to two stores, or a `net` write or `process.spawn` sits between store writes: no single transaction can cover that; the model needs `compensate`. Otherwise undecided.
- **Evidence shape:** the test makes the unit fail **after its first write** (the injected failure is on a callee or write use that follows the first write in the unit's order) and asserts on a **state read after the failure**. A fault injected before the first write proves nothing and does not count.

### 3.3 `compensate S;`

- **Model consumer, PLAN061 `plan-compensate-shape`:** `S` must be a system step of the same system, `idempotent` (a compensation is itself retried), without a `compensate` of its own, and with outcome `{ ok }`; and on every failure path that follows the compensated step, the scenario must actually run `S` before its terminal (else PLAN060).
- **Code check:** *refuted* (PLAN063) when the impl of `S` reaches no write on a store the original step writes: a no-op cannot undo anything. *Proven* is not available: undoing is behavioural.
- **Evidence shape:** on the impl of the compensated step: the test reads state, calls the original unit, calls the unit of `S`, reads state again and asserts the two reads equal.

### 3.4 `within Q`

`within` on a step is the per-step spelling of the existing time budget, `claim { bound latency STEP <= Q; }` (D158); it creates that claim implicitly, so the work that decides `bound` claims serves both.

- **Model consumer, PLAN062 `plan-deadline`:** a step with `within` has no `timeout` variant (an overrun would be silent); a `retry ... within T` whose `T` is less than `max` times the step's `Q`; a `bound latency SCENARIO <= B` smaller than the sum of the `within` values on its main chain.
- **Code check:** *proven* when every `net` and `store` use the impl reaches passes a timeout argument that folds to a value at most `Q` and the unit maps that timeout to the `timeout` variant (outcome map, 14.4). *Refuted* (PLAN063) when a use folds to a larger value or to "no timeout". Otherwise undecided.
- **Evidence shape:** the test delays a `net` or `store` callee (the one place where patching below the target is required) and asserts the unit yields `timeout`.

### 3.5 Counters to gaming, common to all four

| Cheat | Counter |
|---|---|
| the test replaces the store with a double defined in test code (a fake that dedups, a dict) or patches a store-vocabulary symbol | the item does not count (`double-undeclared`) **unless the double is a declared `double` item whose conformance evidence holds**, including the fault case of the property cited (else `double-unverified`; Decisions recorded 2026-12-15, EF 6.2). A patch that only injects a fault below the target and otherwise calls through is not a double (EF 6.2). The engine's own in-memory mode is fine because it is not test code |
| two calls, no assertion; or an assertion on the first result only | does not count (`no-assertion`, `assertion-before-second-call`) |
| a helper or the handler cited as the test | VMOD014 |
| a unit test cited for the scenario-level claim | not at the owner's level (VMOD021) |
| deleting the word to escape the obligation | PLAN016, PLAN060 or PLAN062 fires on the model |

## 4. Unknown fails closed

User decision. A capability use the checker cannot decide (an unresolvable dynamic call, a language with no detector, an argument past the fold budget, an owner that is not certain) is an **Error by default for every atom and every trust level**: **CAP008 `cap-undecided`**. Today it is a non-gating CAP001 note for `trusted` nodes (capabilities.md 4.4), and the "Warn by default" finding planned there is superseded. It passes only by:

- a **grant that covers it** with the undecided slot left open (`may process.spawn at "tools/run.py::dispatch" because="..."`): the author takes the whole slot on purpose; or
- an **`accept CAP008 reason=CODE atom=... at=... owner=ID until=DATE because="..."`**: `reason=` names the Unresolved reason it parks, and without it the accept parks nothing (EXC016). It needs a live independent approval at its class's tier ([independent-approval.md](independent-approval.md) 4); `owner` is who carries the debt, not who approves it. An unapproved or widened one is CAP005, an expired one CAP007.

The same rule governs the properties: an undecided verdict never passes by default. It is the "undecided" verdict of section 1, discharged by an ordinary direct counting test, by a written `verified_by sorry`, or by an `accept` that carries a `reason=` code and a live independent approval at its class's tier (`accept PLAN006 reason=CODE ...`). An `accept` with no `reason=` code never parks an Unresolved finding (EXC016), and under a critical obligation no `accept` discharges an undecided verdict (CP 8).

## 5. Acceptance and end-to-end are different, and statically distinguishable

- An **end-to-end (system) test** enters the scenario through an **internal** entry: it calls the unit bound by the first step's impl, or names an internal route, and reaches the later impl.
- An **acceptance test** drives the **actor's real affordance**: the page route of a `page` reachable from an `entry`, the public route of an `api` realization, or the command of a `cli` realization, for the first step of a scenario that realizes the goal, and it calls **no** impl unit directly.

The static check distinguishes them by what matched the entry: a direct call or internal name is `system`; an affordance literal with no direct call into the system is `acceptance`. So there are four reach levels, `component < subsystem < system < acceptance`, and `acceptance` is the reach level of `customer_test_plan`: a goal under a goal and a `requirement_spec` artifact are owed an acceptance-level item; a `requirements`-level owner (a goal under an actor) still takes the state of what is under it. As with all literal matching, this part is a declared convention, not derived.

They **merge for `timer` and `device` actors**: such an actor has no affordance other than the handler or driver its first step binds, so a test that enters there is both, and counts for both. They are kept apart for `human` and `external` actors because the gap is real: a system test that calls the handler passes while the button is not wired or the public route is not mounted.

## 6. Rules

| Rule | Fires when | Class | Gates |
|---|---|---|---|
| PLAN016 (exists) | a `retry` repeats a step without `idempotent` | A | all |
| PLAN060 `plan-partial-effect` (new) | a failure path leaves an earlier write neither compensated nor inside the failed `atomic` step | A, with B for "writes" | all |
| PLAN061 `plan-compensate-shape` (new) | a `compensate` target that is not an `idempotent`, `{ ok }`, non-compensated system step of the same system | A | all |
| PLAN062 `plan-deadline` (new) | `within` with no `timeout` variant; a retry or scenario budget inconsistent with step budgets | A | all |
| PLAN063 `plan-fact-refuted` (new) | code contradicts a property: `atomic` across two stores or around a net write; a compensation that writes nothing to the original's store; a timeout larger than `within` or absent | B | all |
| PLAN006 (subjects widened again) | a property whose code-side check is undecided has no evidence on the impl | C | all |
| CAP008 `cap-undecided` (new) | a capability use that cannot be decided, with no covering open grant and no approved `accept` carrying a `reason=` code | B | all |
| VMOD014, VMOD018, VMOD021, PM051 | as evidence-strength 7. A test-defined store double is the general defeater `double-undeclared` or `double-unverified` (EF 6.2), not a keyword-specific reason: `store-double` is retired, and `different-arguments`, `assertion-before-second-call`, `fault-before-first-write`, `constant-strategy` are not introduced (CP 8.4) | C | as there |

## 7. Thought experiment: a bank

### 7.1 The model

```
grimble = "2";
module bank;
system bank { on_fault restart max 3 within 60 s else propagate; }
node web : authenticated {
  owns "web/src/**";
  may net.connect("api.bank.test") at "web/src/api/**" because="the only way to the backend";
  forbid fs.write;  forbid process.spawn;
}
node api : trusted {
  owns "api/**";  clearance Secret;
  may store.read(ledger) because="balances and statements";
  may store.write(ledger) at "api/ledger/**" because="the ledger module is the only writer";
  may net.connect("payments.example") at "api/payout.py::*" because="payment network";
  forbid process.spawn;
}
node jobs : trusted {
  owns "jobs/**";
  may store.write(ledger) via "api/ledger/**" because="interest posts through the ledger module";
  forbid net;
}
node paynet : foreign { kind external; }
flow f_web_api    : web -> api    { label Pii;  rate 50 req/s;                       // Pii: derived critical
  producer "web/src/api/client.ts::call";  consumer "api/routes.py::*";
  verified_by "tests/contract/client.consumer.test.ts::[posts a transfer]";
  verified_by "tests/contract/test_routes_provider.py::test_verifies";
  verified_by "tests/contract/test_routes_prop.py::test_any_valid_request"; }
flow f_api_web    : api -> web    { label Pii; }
flow f_api_paynet : api -> paynet { label Secret; }                                  // Secret: derived critical
flow f_paynet_api : paynet -> api { label Internal;  rate 10 req/s; }
boundary b_session endorse f_web_api    : authenticated -> trusted when "session token verified" {
  verified_by "tests/integration/test_session.py::test_rejects_forged_token";
  verified_by "tests/integration/test_session_prop.py::test_any_tampered_token"; }
boundary b_webhook endorse f_paynet_api : foreign -> trusted when "webhook signature verified";
claim web_never_ledger { never web uses store; }                                     // derived critical
claim jobs_offline     { never jobs uses net;  verified_by "tests/unit/test_interest.py::test_runs_with_network_denied"; }
claim no_web_to_paynet { noflow web -> paynet; }
actor customer : human;
actor teller : human;
actor payment_network : external { in node paynet; }
actor nightly : timer { attr period = 1 d; }
goal customer { view_statement;  transfer { critical; }  withdraw; }
goal teller { deposit; }
goal payment_network { settle; }
goal nightly { post_interest; }
step customer.opens_statement;      step customer.requests_transfer;   step customer.requests_withdrawal;
step teller.enters_deposit;         step payment_network.notifies;     step nightly.fires;
step system.reads_statement   : { ok, no_account } idempotent;
step system.posts_deposit     : { ok, no_account } idempotent atomic;
step system.moves_funds       : { ok, insufficient, no_account } idempotent atomic;
step system.debits            : { ok, insufficient } idempotent atomic { compensate system.refunds; }
step system.refunds           idempotent atomic;
step system.sends_payout      : { ok, rejected, timeout } idempotent within 5 s;
step system.records_settlement idempotent atomic;
step system.posts_interest    idempotent atomic;
step system.shows_result;
scenario statement realizes customer.view_statement {
  customer.opens_statement -> system.reads_statement => { ok => system.shows_result -> end ok;  no_account => end err(no_account); }
  verified_by "tests/acceptance/statement.spec.ts::[shows the last ten entries]";
}
scenario deposit realizes teller.deposit {
  teller.enters_deposit -> system.posts_deposit => { ok => system.shows_result -> end ok;  no_account => end err(no_account); }
}
scenario transfer realizes customer.transfer {
  customer.requests_transfer -> system.moves_funds => {
    ok => system.shows_result -> end ok;
    insufficient => end err(insufficient);
    no_account => end err(no_account);
  }
  verified_by "tests/e2e/test_transfer.py::test_total_is_conserved";
  verified_by "tests/e2e/test_transfer_prop.py::test_conservation";
  verified_by "tests/e2e/test_transfer.py::test_overdraft_is_refused" for system.moves_funds.insufficient;
  verified_by "tests/e2e/test_transfer_prop.py::test_never_negative" for system.moves_funds.insufficient;
}
scenario withdraw realizes customer.withdraw {
  on_fault propagate;
  customer.requests_withdrawal -> system.debits => {
    ok => system.sends_payout => {
      ok => system.shows_result -> end ok;
      rejected => system.refunds -> end err(rejected);
      timeout => retry max 2 within 15 s else system.refunds -> end err(timeout);
    }
    insufficient => end err(insufficient);                                           // the overdraft refusal
  }
}
scenario settlement realizes payment_network.settle { payment_network.notifies -> system.records_settlement -> end ok; }
scenario nightly_interest realizes nightly.post_interest {
  on_fault retry max 2 else propagate;
  nightly.fires -> system.posts_interest -> end ok;
}
page login         { entry;  ui = "web/src/pages/Login.tsx::Login"; }
page accounts      { from login;  ui = "web/src/pages/Accounts.tsx::Accounts"; }
page transfer_form { from accounts;  ui = "web/src/pages/Transfer.tsx::TransferForm"; }
impl customer.requests_transfer for transfer { on page transfer_form;  ui submit = "web/src/pages/Transfer.tsx::submit"; }
impl system.moves_funds for * {
  handler = "api/ledger/transfer.py::move_funds";  in node api;
  verified_by "tests/unit/test_transfer.py::test_moves";
  verified_by "tests/unit/test_transfer.py::test_same_transfer_id_twice" for idempotent;
  verified_by "tests/unit/test_transfer_prop.py::test_replay_any_transfer" for idempotent;
}
impl system.debits for withdraw {
  handler = "api/ledger/withdraw.py::debit";  in node api;
  verified_by "tests/unit/test_withdraw.py::test_debit";
  verified_by "tests/unit/test_withdraw.py::test_debit_then_refund_restores_balance" for compensate;
}
impl system.refunds for withdraw { handler = "api/ledger/withdraw.py::refund";  in node api;  verified_by "tests/unit/test_withdraw.py::test_refund"; }
impl system.sends_payout for withdraw {
  handler = "api/payout.py::send";  in node api;
  verified_by "tests/unit/test_payout.py::test_send";
  verified_by "tests/unit/test_payout.py::test_slow_network_yields_timeout" for within;
  verified_by "tests/unit/test_payout.py::test_same_payout_key_twice" for idempotent;
  verified_by "tests/unit/test_payout_prop.py::test_replay_any_payout" for idempotent;
}
impl nightly.fires for nightly_interest { handler = "jobs/schedule.py::nightly"; }
impl system.posts_interest for nightly_interest {
  handler = "jobs/interest.py::post_interest";  in node jobs;
  verified_by "tests/unit/test_interest.py::test_posts_once_per_day";
  verified_by "tests/unit/test_interest.py::test_crash_mid_batch_posts_nothing" for atomic;
}
// impls of the remaining steps, and pages for the teller, follow the same shape and are omitted
artifact n_money_safe : requirements { ref "docs/bank/needs.md#money-is-never-lost";  critical; }
artifact r_no_overdraft : requirement_spec { satisfies n_money_safe;  ref "docs/bank/reqs.md#no-overdraft";
  verified_by "tests/acceptance/withdraw.spec.ts::[refuses an overdraft]";
  verified_by "tests/acceptance/withdraw_prop.spec.ts::[never shows a negative balance]"; }
artifact s_transfer_conserves : system_spec { satisfies r_no_overdraft;  ref "docs/bank/spec.md#conservation";
  verified_by "tests/e2e/test_transfer.py::test_total_is_conserved";
  verified_by "tests/e2e/test_transfer_prop.py::test_conservation"; }
artifact d_ledger : system_design { satisfies s_transfer_conserves;  ref "docs/bank/design.md#ledger";
  verified_by "tests/integration/test_ledger_api.py::test_transfer_roundtrip"; }
artifact c_move_funds : component_design { satisfies d_ledger;  ref "api/ledger/transfer.py::move_funds";
  verified_by "tests/unit/test_transfer.py::test_moves"; }
decision d_one_txn { decides c_move_funds;  because "debit and credit in one transaction make the transfer atomic";
  rejected "two calls and a compensation" because "a crash between them needs a recovery job"; }
```

### 7.2 What the checker derives

> See CP 6, 8 and 9.3: no row below is "proven" yet (each owes an item); `moves_funds` is repeated by the system's `on_fault restart`, and its `idempotent` and `atomic` are critical because scenario `transfer` needs them.

Assumed code facts: `move_funds` does two `UPDATE`s inside one `transaction.atomic()` and an `INSERT ... ON CONFLICT (transfer_id) DO NOTHING`; `debit` and `refund` are each one keyed `UPDATE`; `send` does `requests.post` with an idempotency-key header and `timeout=config.PAYOUT_TIMEOUT`; `post_interest` loops `UPDATE`s in one transaction; `read_statement` only reads.

| Obligation | Owner | Level | Tier | Code verdict | Evidence required |
|---|---|---|---|---|---|
| `reads_statement` `idempotent` | its impl | component | normal | proven (no write) | none |
| `moves_funds` `atomic` | impl `move_funds` | component | normal | proven (one store, one transaction scope) | none |
| `moves_funds` `idempotent` | impl `move_funds` | component | normal: nothing repeats it (no `retry` reaches it, and a `restart` re-enters at the trigger with state lost) | owed: the `UPDATE`s read their own column | 1 kind; the model gives two (test, property) |
| `debits` `compensate` | impl `debit` | component | normal | not refuted (`refund` writes `ledger`) | 1 kind, state-restored shape |
| `idempotent`, `atomic` on `debits`, `refunds`, `posts_deposit`, `records_settlement` | their impls | component | normal | `atomic` proven (one write each); `idempotent` owed (`balance = balance - x`) | 1 kind each: **not written in 7.1, so PLAN006 fires once per impl** |
| `sends_payout` `idempotent` | impl `send` | component | **critical**: `retry max 2` repeats it and it reaches a `net` write | proven by shape (idempotency key from a parameter): one `static` kind | a second kind: the test and the property test |
| `sends_payout` `within 5 s` | impl `send` | component | normal | undecided: the timeout is a config value past the fold | 1 kind, delay-injection shape |
| `posts_interest` `atomic` | impl `post_interest` | component | normal | proven (one transaction) | none; the cited test is extra |
| `posts_interest` `idempotent` | impl `post_interest` | component | **critical**: the scenario's `on_fault retry` repeats a store write | owed (`balance = balance * rate`) | 2 kinds: **missing, PLAN006** |
| arms of `transfer` (3 pairs) | scenario `transfer` | system | **critical** (inherited from goal `transfer`) | - | 2 kinds at system level per pair: given for `insufficient`; `ok` and `no_account` are **missing, PLAN006** |
| scenario `transfer` works | scenario | system | critical | - | 2 kinds: given |
| goal `customer.transfer` (marked `critical;`) | goal under an actor | `requirements` | - | - | none of its own; it passes `critical` to scenario `transfer` |
| scenarios `deposit`, `withdraw`, `settlement`, `nightly_interest`; their arms; the system policy and both overrides | scenario / policy | system | normal | - | 1 kind each: missing (PLAN005, PLAN006, AMB008) |
| flow `f_web_api` | flow | subsystem | critical (Pii) | - | 2 kinds, both ends: the contract pair (test) and the property test: met |
| flows `f_api_web`, `f_api_paynet`, `f_paynet_api` | flow | subsystem | critical, critical, normal | - | missing (PLAN005) |
| boundary `b_session`; `b_webhook` | boundary | subsystem | critical | - | met (test, property); `b_webhook` missing (PLAN005) |
| claim `web_never_ledger`, `jobs_offline` | claim | component | critical | CLAIM004 proves: `static` | a second kind: `jobs_offline` has a test; `web_never_ledger` is short (VMOD021) |
| claim `no_web_to_paynet` | claim | subsystem | critical | no dependency edge: `static` | a second kind: short (VMOD021) |
| artifact `r_no_overdraft` | artifact | acceptance | critical (directly under `n_money_safe`) | - | 2 kinds through the withdraw page: met |
| artifact `s_transfer_conserves` | artifact | system | normal (critical is not passed across levels) | - | 1 kind: met, with a spare |
| artifacts `d_ledger`, `c_move_funds` | artifact | subsystem, component | normal | - | 1 kind: met if `test_transfer_roundtrip` calls both the route and the ledger |

Model rules that run on 7.1 with no finding: PLAN060 (in `withdraw`, both failure paths after `debits` run `refunds`; `insufficient` fails before any write), PLAN061 (`refunds` is an `idempotent`, `{ ok }` system step), PLAN062 (`sends_payout` has `timeout`; `15 s` is at least `2 x 5 s`), PLAN016 (every repeated step is `idempotent`).

### 7.3 The tests a real project would need

| Test | Level | Kind | What it calls and asserts |
|---|---|---|---|
| `test_transfer.py::test_same_transfer_id_twice` | component | test | `move_funds(t)` twice with one `t`; reads both balances after the second call and asserts one debit |
| `test_transfer_prop.py::test_replay_any_transfer` | component | property | generated transfer flows into both `move_funds` calls; asserts the state after the second equals after the first |
| `test_withdraw.py::test_debit_then_refund_restores_balance` | component | test | reads balance, `debit`, `refund`, reads balance, asserts equal |
| `test_payout.py::test_slow_network_yields_timeout` | component | test | delays `requests.post`, asserts `send` returns `timeout` |
| `test_interest.py::test_crash_mid_batch_posts_nothing` | component | test | makes the third `UPDATE` raise, reads all balances afterwards, asserts none changed |
| `client.consumer.test.ts` + `test_routes_provider.py` | subsystem | test | consumer side calls `client.call` with `POST /transfers`; provider side verifies the same literal against `api/routes.py` |
| `test_ledger_api.py::test_transfer_roundtrip` | subsystem | test | calls the route unit and `move_funds`, real database |
| `test_transfer.py::test_total_is_conserved`, `test_transfer_prop.py::test_conservation` | system | test, property | call the unit bound to `customer.requests_transfer`'s backend entry and reach `move_funds`; assert the sum of balances |
| `withdraw_prop.spec.ts::[never shows a negative balance]` | acceptance | property | fast-check amounts typed into the withdraw page; asserts the balance shown is never negative; no direct call into `api/` |
| `withdraw.spec.ts::[refuses an overdraft]` | acceptance | test | drives the withdraw page, asserts the refusal message and the unchanged balance |

### 7.4 Deliberate cheats, and what stops each

| # | Cheat | Finding | Rule |
|---|---|---|---|
| 1 | cite `tests/unit/test_transfer.py::test_moves` on `d_ledger` or on scenario `transfer` | "no item at subsystem (system) level: the test reaches `move_funds` only" | VMOD021 |
| 2 | `test_same_transfer_id_twice` calls `move_funds` twice and asserts nothing, or asserts only the first result | item does not count: `no-assertion` / `assertion-before-second-call` | VMOD021 |
| 3 | the test patches `django.db.transaction` or the session to a mock | item does not count: `double-undeclared` (a mock of an owned store that no `double` item names) | VMOD021 |
| 4 | the test passes a `FakeLedger` from `tests/fakes.py` that dedups by id | item does not count: `double-undeclared` (the double is test code). Declared as `double fake_ledger { ... }` it counts only while its conformance runner holds and it cites the replay case `for idempotent`; otherwise `double-unverified` | VMOD021 |
| 5 | `test_crash_mid_batch_posts_nothing` raises before the first `UPDATE` | item does not count: `fault-before-first-write` | VMOD021 |
| 6 | `refund` is rewritten to `return Ok` | "the compensation writes nothing to `ledger`" | PLAN063 |
| 7 | `debit` gains `getattr(hooks, name)(...)`, which can spawn a process | undecided use: Error; and `debit`'s `atomic` verdict falls from proven to undecided, so evidence is owed | CAP008, PLAN006 |
| 8 | cite `api/ledger/transfer.py::move_funds` or `tests/conftest.py::make_account` as evidence | not a test | VMOD014 |
| 9 | delete `idempotent` from `sends_payout`, or `compensate` from `debits` | the retry repeats a non-idempotent step; the `rejected` path leaves the debit standing | PLAN016, PLAN060 |
| 10 | move the payout call inside `move_funds`'s transaction and keep `atomic` | "a net write inside the transaction: not atomic" | PLAN063 |
| 11 | set `timeout=30` in `send` | "timeout 30 s exceeds `within 5 s`" | PLAN063 |
| 12 | the "acceptance" test calls the route handler directly | reach level is `system`, not `acceptance` | VMOD021 |

Every property of section 1, every clause kind used in 7.1 and every rule of section 6 appears at least once in 7.1-7.4, and every finding names a rule of section 6 or of evidence-strength 7.

## 8. What this builds on, and what it collides with

Open tickets are named by handle and title as listed in the ledger; their bodies were not read.

| Planned item | Relation | Note |
|---|---|---|
| vmodel-v2 items 2, 3 (`status --vmodel`, `planned` markers: built in `vmodel_status.rs`, MDL035) | reuse | obligations and levels are reported there; no new verb |
| vmodel-v2 items 5, 10, 12, 15 (`frob:verifies`, doc tables, decision clauses, scaffolding) | reuse | `for=` takes the four property names; tables and scaffolding emit `artifact`/`decision` |
| vmodel-v2 items 4, 6, 8, 9, 14 (`exercises`, Adv/Warn severities, `vmodel-baseline.toml`, `waive`, VMOD019, a recorded-result file) | superseded | runner functions, Error-only gates, `frob-baseline.toml` as an adoption aid, `accept`, frob evidence events (PM051) |
| ~TZ11GQA "PLAN050..PLAN058 verification and evidence rules" | conflicts | PLAN050 and PLAN051 are removed; re-scope the ticket to PLAN056-PLAN058 before work starts |
| ~KW1JD5F "PLAN-EVIDENCE-REACH" and ~QM53HZE "scenario evidence must reach the entry waypoint" | superseded | they are the `system` row of the reach table; build once, in evidence-strength slice 6 |
| ~YWBF32Y "cap an entity at bound when its evidence carries TESTQ001" | reuse | it is "the item asserts"; fold into evidence-strength slice 3 |
| ~7HABQ01 "PLAN030..PLAN034 waypoint chain rules", ~61JNY0Y, ~8QFFM4A (per-waypoint ErrorFacts) | reuse | one call-walk query serves waypoint hops and evidence reach; ErrorFacts feed outcome-map obligations |
| ~VG1H2B6 "noflow only evaluates declared flows"; ~NXBH4DH "frob:tests binding visible to CLAIM003" | reuse | the automatic `static` item of a `noflow` claim; the restated SYS010/CLAIM003 |
| ~XRZXC2Z, ~FJDDGRC, ~BFYVT02, ~JMWJ651 (deciding `bound` claims) | reuse | step `within` is an implicit `bound latency` claim; PLAN062 uses their path sums |
| ~870VBCF (SYSDESIGN301 timeouts), ~8D47X8P (SYSDESIGN410) and ~ZYFWQ88 (SYSDESIGN303) on idempotency, ~V9E6M2A (STORE303) and ~BZ8MG5A (STORE104) on atomic writes | overlaps | each re-detects a fact this page computes; they should read the timeout extraction, the `idempotent` verdict and the `atomic` verdict |
| ~DV558BD "capability kinds per store client library", ~AZ2MT42 "engine vocabulary", epic ~3VM7F8C (STORE) | **prerequisite, shared** | slice 0 must be one table for STORE rules and for this page, not two |
| ~C707FRF "Playwright test collector" | prerequisite | acceptance items in TypeScript need it |
| ~84P9467 "subject constructed in the test file" | reuse | the detection behind `double-undeclared` |
| ~4SWQQ64 (dynamic `exec` only a non-gating note), ~752DJ33 (Go literal arguments unresolved) | fixed by / blocks | CAP008 makes the first an Error; the second must be fixed first or Go repositories fail closed wholesale |
| capabilities.md 4.4 and 13: planned "CAP006 unresolved use, Warn" and the `unresolved-arg` ratchet | superseded | shipped CAP006 is another rule; CAP008, Error by default |
| D158 (a budget is a `bound` claim, not a keyword) | reconciled | `within` on a step is sugar for that claim, not a second mechanism |

## 9. Slices, in order against those plans

| # | Slice | Needs | Acceptance |
|---|---|---|---|
| 0 | Read/write atoms and the store vocabulary (section 2), shared with the STORE epic | ~DV558BD, ~AZ2MT42 agreed as one table | a Django, an SQLAlchemy, a Redis and a Kafka fixture yield `store.read`/`store.write` with `op`; a transaction scope is recognised |
| 1 | CAP008, unknown fails closed | ~752DJ33 fixed first | cheat 7; a covering open grant passes; an `accept` without a `reason=` code parks nothing (EXC016); one without a live approval is CAP005 |
| 2 | `idempotent` three verdicts and the strengthened evidence shape | slice 0; evidence-strength slices 1-3 | 7.2 rows for `reads_statement`, `sends_payout`, `moves_funds`; cheats 2, 3, 4 |
| 3 | `atomic`: grammar, PLAN060, code check, evidence shape | slice 0, 2 | cheats 5, 9, 10; `move_funds` proven |
| 4 | `compensate`: grammar, PLAN061, PLAN063 no-op, evidence shape | slice 3 | cheat 6; the `withdraw` scenario passes PLAN060 |
| 5 | `within`: grammar, PLAN062, timeout extraction, the implicit `bound` claim | the `bound` tickets; ~870VBCF | cheat 11; undecided config timeout owes evidence |
| 6 | The `acceptance` reach level | evidence-strength slice 6; ~C707FRF | cheat 12; a timer scenario's entry test counts for both |

evidence-strength slices 1-4 come first (they make evidence mean something); slice 0 here can run in parallel with them. The bank model of 7.1, with its tests as empty fixtures of the right shape, is the corpus case for every slice.

## 10. Open decisions for the user

> Answered in CP 13: decision 1 (`atomic` and `compensate` are critical exactly when a critical scenario needs them, CP 9) and decision 3 (the overrun variant is `timeout`, derived, CP 8.5). Decision 2 was answered by the owner on 2026-12-15: store doubles are admitted through conformance, as a `double` model item and not as config (see "Decisions recorded 2026-12-15" at the top).

1. **Should `atomic` and `compensate` be derived critical** when the step is on a retried or restarted path? Today only `idempotent` on a repeated write is.
2. **Store doubles.** Refusing every test-defined store double for the four properties is strict; projects without a fast real store will feel it. Alternative: allow doubles that are declared one by one, each an explicit, reviewed entry. (Decided: a declared `double` item with conformance evidence; the config list first proposed here is dropped.)
3. **`within` needs a `timeout` variant** (PLAN062). Or allow a step to state another variant as its overrun outcome?
4. **CAP008 order of work.** It is an Error for every atom on day one; ~752DJ33 (Go literal arguments) and other known unresolved-by-defect cases must be fixed first or those repositories fail wholesale. Fix first (recommended) or ship CAP008 off and turn it on per language.
5. **Four reach levels** (`acceptance` above `system`), merged for `timer` and `device` actors. Confirm.

## 11. Open questions, recorded by the coordinator (fail-closed defaults picked)

The owner delegated these to the coordinator; where this page was silent the fail-closed choice stands until the owner says otherwise.

1. **Step fact order and repeats.** `idempotent` and `atomic` may be written in either order and repeated; fmt prints `idempotent atomic`, once each. (Built: the `atomic` step fact parses and formats; no rule reads it yet, so PLAN060 and the `for atomic` clause are still planned.)
2. **`atomic` on a step with no impl.** Fail closed: it owes nothing until an impl exists, and the impl then owes the evidence of 3.2 (undecided, PLAN006).
3. **`for atomic`, `for compensate`, `for within` on `verified_by`.** Only `for idempotent` parses today; the other three stay a parse error until their slice, never silently ignored.
4. **A `compensate` target in another system or a failing `S`.** Refused by PLAN061 (same system, `{ ok }`); a compensation that can fail is not accepted as an undo.
5. **`within` unit.** Any `quantity` of time; a non-time quantity is refused.
6. **Unknown store op** (not in the closed list of section 2) is `undecided`, never "keyed".
