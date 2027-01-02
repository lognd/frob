# Reach rules: when a test statically reaches what it is cited for

> **Status:** draft | **Owner:** grimble | **Decisions:** section 8 (answers noted there), from [evidence-foundations.md](evidence-foundations.md) and [links.md](links.md), "Decisions recorded 2026-12-15" | **Audience:** contributor | **Implementation:** slice 6a built (component reach, VMOD018); the rest planned

> **Superseded in part, by owner decision.** Transit never counts (EF decision 1): the sentence in section 2 that let a higher-level test count on a lower owner is removed. `reach explicit` (4.2) is replaced by the `link` model item (links.md). A skipped or `xfail` test, conditional skips included, is a derived sorry bound to that test (EF 7), which replaces row 2 of section 3. An Unresolved item is not parked by a bare `accept` (4.1).

One purpose: fix the exact static rule behind "the test must reach the target" for each level, strict enough that a cited test that does not exercise the target never counts, and light enough that an ordinary pytest, jest or cargo test counts with **nothing written**. It refines [evidence-strength.md](evidence-strength.md) 4.1 (reach and level), 4 items 1-3, and [step-properties.md](step-properties.md) 3.5 and 5; their vocabulary (owner, obligation, item, counts, kind, critical) is used as is. Everything is static; nothing runs.

**Built today** (slices 1-2, `crates/grimble-bind/src`): `evidence::classify` marks the test units of a `verified_by` clause (adapter test marker, `gob_symbols::is_typescript_test_fn`, a test file cited whole) and `ClauseResult::evidence_lo`/`evidence_hi` carry Must and May; `relation::resolve_symref` resolves a symref by exact spelling then unique suffix; `relation::js_title_hit` binds jest/vitest titles; `evidence::Reach::repeats` decides the two-call rule over `SymbolGraph::edges_with_status`, **direct calls in the test body only**, reading call-site text with `sites_of`/`arguments`/`shares_binding`; an unresolved edge is Unknown only when its spelled name equals the target's. Nearby machinery to reuse: the memoized call closure `Walk::closure` and receiver typing `typed_callees` in `caps.rs`, Python module paths in `caps/python_modules.rs`, the three-valued assertion detector in `grimble-lints` `testq/assert.rs` (same-file helpers, `MAX_DEPTH = 8`). Everything else below is **new** and marked so.

**Slice 6a, built** (ticket 01MA229YD4XYRCH68AG3B2K7NV, `crates/grimble-bind/src/evidence/reach.rs`, `plan.rs` `component_obs`): the `component` row of section 2 for an `impl`, behind `[grimble] reach = "off" | "component"` (default `off`; any other spelling reads as `component`). Each test unit a `verified_by` clause of an impl cites (not a clause `for idempotent`) is walked over `Must` symbolic call edges, through test and product code, at most 8 test-code hops and 20,000 edge expansions; it reaches the impl when it calls a bound unit, a member of it, or any unit of a bound file. VMOD018 Error when no path exists and no gap could hide one; Unresolved (reason `unresolved-edge`, one per test) for a Dynamic or LocalValue call, a May or name-only call, an unbound call spelled like a bound unit's last name, an unreadable test, the hop limit or the budget. Defaults taken: acceptance setup calls stay allowed (question 3, nothing built for acceptance yet); `explain reach` is an operand of `explain` (question 5, not built); four reach levels (`component`, `subsystem`, `system`, `acceptance`), `unit` stays a shape requirement (question 6). Where the page was silent the stricter reading is taken: a test that reaches the impl only by a driver call (process, HTTP, command line) is decided no, not exempt, which is why the key defaults to `off` until this repository's models carry component-reaching evidence; a bound file counts any unit of the file; a May call to a bound unit is a gap, never a path.

**Mock guard (cheat 4), partly built** (ticket 01M9X0DQAW4HENKNPCQ3R8B4VP, `evidence/reach.rs` `unmocked`, `assertions.rs` `Body::patches`): under `reach = "component"` a Python test whose decorator or body patches the impl's own bound unit by a string literal (`patch("a.b.f")`, `mocker.patch`, `monkeypatch.setattr`) is a decided VMOD018 miss with reason `mocked` naming the line. Decision taken: a patch anywhere in the unit (decorator or a statement outside a `with`) taints the whole test, the stricter reading, since the walk is per test. Slice 6b (same ticket) reads the rest of the Python forms and the TypeScript and Rust ones: a `with patch(...)` header taints the whole test like a decorator (the walk is per test, so a block cannot be told from the calls outside it); `patch.object(mod, "f")` and `monkeypatch.setattr(mod, "f", ...)` are decided `mocked` when `mod.f` is the bound unit and Unresolved `patch-opaque` when the attribute is named like the unit but `mod` is not resolved; `jest.mock`/`vi.mock` of the bound file (the specifier resolved lexically from the test file, including a file-level mock outside the unit) is `mocked`, a mock that spreads `requireActual`/`importActual`, a computed specifier or an aliased specifier ending in the file's name is `patch-opaque`; `spyOn` counts only when the unit also calls `mockImplementation`/`mockReturnValue`/`mockResolvedValue`/`mockRejectedValue`; a mockall `.expect_NAME(` named like the bound unit is `patch-opaque` (the trait the mock stands for is not read); a computed patch target (`patch(name)`, an f-string, `patch.multiple`) is `patch-opaque`. The new reason code is `patch-opaque` (`Reason::PatchOpaque`). Still not read: `dependency_overrides`, a mock below the target, a file-level Python patch outside the unit, C# mocks.

**Not built** (still planned): fixtures, factories, hooks, page objects and parametrized callees (section 2.1) beyond what the call graph already resolves; driver calls and literal matching (2.2) and the `[evidence] drivers` key; liveness, skip, mock and assertion-derivation cheats (section 3) at reach level (the slice-3 assertion rule still applies separately); the `subsystem`, `system` and `acceptance` levels and VMOD021's level check; waypoint and page owners; `grimble explain reach TEST` (4.3) and the per-reason next-step text of 4.1; the corpus case `reach_bank` and the false-reject budgets of section 7. VMOD018 does not yet change an item's `counts` or the owner's status: it is a finding beside PLAN005.
## 1. The walk

All five rules are stated over one walk (new; evidence-strength slice 6), so a test author learns one thing.

- **Test code** is every unit in a file `gob_symbols::is_test_path` accepts. **Product code** is the rest.
- The walk starts at the cited test unit plus its **setup** (2.1) and follows call edges with `status = Must` and `basis = Symbolic` through test code, at most **8 test-code hops** (the `testq` constant; a fixture or setup hook is one hop).
- A **frontier call** is a live call site (3, cheat 1) in walked test code whose callee is a product unit, or a **driver call** (2.2) carrying a literal that matches a realization. `P(f)` is the product units reached from frontier call `f` over Must edges. Product depth is not limited by rule, only by a work budget (20,000 edge expansions per test; over it is Unresolved `budget`). A literal that matches a realization continues the walk from the unit that realization binds.
- A path counts only when no unit on it is mocked (3, cheat 4) and an assertion is **derived** from its frontier call (3, cheat 5).

## 2. The rule per level

| Reach level | Owed by | A test is at this level for target T iff |
|---|---|---|
| `unit` | step properties (`for idempotent`, `atomic`, `compensate`, `within`) and outcome-map entries, on an impl or waypoint | T **is the callee** of a frontier call (product depth 0), (the bespoke shape rule of step-properties 3 is dropped, evidence-foundations.md decision 7; the keywords get teeth through enforced arms and code shapes, code-proofs.md 8 and 11) |
| `component` | "it works" of an impl, waypoint, `component_design` artifact, one-node claim | T is in `P(f)` for some frontier call `f` |
| `subsystem` | flow, contract, page, boundary, `system_design` artifact, two-node claim | a producer-bound unit and a consumer-bound unit are each reached by a counting path; at most one end by literal; the two ends are different units |
| `system` | scenario, its arms, fault policy, `system_spec` artifact | one frontier call `f` **enters at the entry realization** (its callee is the entry unit, or its literal is the entry's route) and the step's impl unit is in `P(f)`, or the same test body also makes a driver call with that step's route; the assertion derives from `f` |
| `acceptance` | goal under a goal, `requirement_spec` artifact | a driver call carries the **affordance literal** (page route, public route, CLI command) of the first step of a realizing scenario; the assertion derives from that driver call; and the test body and the helpers it calls make **no** frontier call to a unit an `impl` or waypoint binds. For `timer` and `device` actors: equal to `system` |

`unit` is not a fifth owner level: it is the depth-0 form of `component`, already what `Reach::repeats` implements. A level is not a ladder: a test counts for an owner only when it is **direct** for it, that is, every bound unit on its counting path belongs to that owner or lies between the obligation's anchors (EF 5). A system test cited on an impl it enters through another owner's unit is transit: it is listed as `supporting (transit via UNIT)` and does not count, for any tier; a unit the model binds as its own impl needs a test that enters at it. A lower-level test never counts for a higher owner either. Level is computed **per cited test unit**: a file cited whole counts when one test unit in it meets every condition by itself.

### 2.1 What the walk follows, with nothing written

| Indirection | Followed how (resolution rule) | Status |
|---|---|---|
| helper in the same file | Must call edge | built in the graph; new in the evidence walk |
| helper imported from test code (`tests/helpers.py`, `tests/common/mod.rs`, a support crate) | Must edge into a test path; counts against the 8 hops | new (`testq` stops here today as Unknown) |
| pytest fixture | a test parameter named `x` resolves like pytest: the `@pytest.fixture` named `x` in the module, then each `conftest.py` from the test's directory up to the root; nearest wins. The parameter then stands for the fixture's `return`/`yield` expression. `autouse` fixtures on that chain are setup. Fixtures requesting fixtures are followed. Built-in fixtures (`tmp_path`, `capsys`, `caplog`, `request`) are inert; `monkeypatch` and `mocker` are inert until used to patch (3) | new |
| factory fixture, factory function | a fixture or helper that returns an inner `def`/closure: a call of the parameter resolves to the inner function | new |
| client wrapper (`TestClient(app)`, `app.test_client()`, `supertest(app)`, DRF `APIClient`) | the value is typed by its constructing call (the `typed_callees` rule); its methods are driver calls (2.2) | new for evidence |
| jest/vitest/mocha hooks | `beforeEach`/`beforeAll` of every enclosing `describe` and of the file are setup; a `let` assigned in a hook is typed by that assignment | new |
| page object | a class in test code; `new LoginPage(page).submit()` resolves by the constructor in the same scope or hook; its methods are walked like helpers | new |
| xUnit setup | `setUp`/`setUpClass`, `@BeforeEach`, a `self.x` assigned there typed by its constructor; test base classes in test code | new |
| Rust | same-file fns, `mod common;`, rstest `#[fixture]` by parameter name; a call inside a std macro is exact (`CallSite::macro_exact`), inside any other macro is May (`in_macro`) | edge facts built; walk new |
| parametrized case | a parameter used as the callee (`parametrize("fn", [a, b])`, `it.each`, rstest `#[case]`, a loop over a literal list of names) reaches every listed name; parametrized data needs nothing | new |

**Honest tests are not Unresolved by default.** The walk is Unresolved only when no counting path exists **and** a gap could hide one: an edge with `GapReason::Dynamic` or `LocalValue`, a `NameOnly` or May edge, or an Unbound edge whose spelled name is the last segment of the target or of a unit that reaches it (the generalization of the `None if e.name == want` arm of `repeats`). Any other unresolved call (a logger, a library, an assertion helper) is ignored. With a counting path, gaps elsewhere do not matter. With no path and no such gap, the verdict is decided: VMOD018 Error.

### 2.2 Driver calls and literals

A literal counts only as (part of) an **argument of a driver call** in walked test code: a call whose callee is in the driver vocabulary (new table beside `capvocab`: `requests`/`httpx`/`fetch`/`axios`/test clients above; Playwright `page.goto`, Cypress `cy.visit`/`cy.request`; `subprocess.run`, `Command::new`, `assert_cmd` `cargo_bin`; queue test publishers). A constant in test code used as that argument is folded one step. An f-string or template matches a route pattern segment by segment (`f"/accounts/{a.id}"` matches `/accounts/{id}`). A literal in a comment, docstring, test title, skip reason or an unused variable is **decided: not a reach**. A matching literal passed to a call outside the vocabulary is Unresolved `literal-in-unknown-call`, fixed once per project by `[evidence] drivers = ["tests/api.py::Api.*"]` (the one new config key). A project wrapper under `tests/` needs no entry: it is walked down to the vocabulary call.

## 3. Strictness: the cheats each rule stops

Each needs new adapter facts on `CallSite` and the symbol record (liveness, skip marker, patch sites); the trade is stated so nobody is surprised.

| # | Cheat | Static detection | Verdict | False accept (stated limit) | False reject (and its exit) |
|---|---|---|---|---|---|
| 1 | the call exists but cannot run: under `if False`/`if 0`/`if TYPE_CHECKING`, after an unconditional `return`/`raise`/`pytest.skip()`/`panic!`/`todo!`, in a loop over an empty literal, in a nested function the body never calls or passes | per-site liveness from the adapter: a condition that folds to false, a terminator earlier in the block, an uninvoked nested def | site is not a frontier call; reason `dead-call` | a non-constant guard that is false in practice (`if os.getenv("NEVER")`) | none known: only constant-false and post-terminator code is dead |
| 2 | the test never runs: `#[ignore]`, `@pytest.mark.skip`, `skipif(True)`, any `xfail`, module `pytestmark = skip`, `it.skip`/`xit`/`describe.skip`/`test.todo`/`.fixme`, `@unittest.skip`, `#[cfg(any())]` | marker on the test unit or an enclosing suite or module | item does not count: it is a **derived sorry bound to the test** (EF 7), with the test's selector (`file::name`) as its site and the marker's reason text as its reason; PLAN015 (Warn; Error at release), named by `explain` and `status --sorry`; it suppresses nothing and is gone, with no model edit, when the marker is removed. A **conditional** skip (`skipif(cond)`, `importorskip`, `#[cfg(target_os = ...)]`) counts only when redeemed by a frob event that lists the test as executed and passed; unredeemed it is the derived sorry `skipped(conditional)`, for every tier | none for a constant marker; a conditional skip that never runs anywhere stays a sorry, which is the truth | a platform `skipif` on a platform CI never runs: redeem it by running it once, or write the debt (`verified_by sorry`) |
| 3 | the call is in a different test of the same file, or in a helper the cited test never calls | the walk starts at the cited unit and its setup only | no path: VMOD018 | none | none: cite the test that makes the call |
| 4 | the target, or a unit on the walked path, is patched: `mock.patch("a.b.f")`, `patch.object(mod, "f")`, `monkeypatch.setattr`, `mocker.patch`, file-level `jest.mock`/`vi.mock` (whole module unless the factory spreads `requireActual`), `spyOn(..).mockImplementation`/`mockReturnValue`, `app.dependency_overrides[f]`, a `MockX` (mockall) passed where the path goes through trait `X` | patch sites collected over the walked scope (decorators, body, used and autouse fixtures, hooks, file level); the patched name is resolved to a unit (`caps/python_modules.rs`, the TS import resolver); a path with a patched unit does not count. A `with patch(...)` block covers only the calls inside it | reason `mocked`, names the patch line | a mock **below** the target is not seen by this row; a test-defined double of an owned store is `double-undeclared` unless it is a declared `double` item whose conformance evidence holds, else `double-unverified` (EF 6.2) | a computed patch target is Unresolved `patch-opaque`; a bare `spyOn` (passes through) is not a mock |
| 5 | the assertion does not come from the target: `assert True`, an assert on an unrelated value, an assert before the call | def-use inside the body holding the frontier call. An assertion is **derived** when it reads: the call's result (through assignment, attribute, index, `await`, destructuring); the call inline; an enclosing `pytest.raises`/`toThrow`/`#[should_panic]`/`unwrap_err`; or a **state read after** the call: a later call that shares an argument or receiver binding with it, is itself a product call, or is a store read. Passing the derived value to an asserting helper or a snapshot macro counts | reason `assertion-not-derived` | a derived but vacuous assertion (`assert r is not None`, `or True`): not checkable, the reason critical needs a second kind | flow through `self.x` or an unresolved helper is Unresolved `assertion-flow-opaque`, never a decided miss |
| 6 | the route appears only in a comment or an unused string | 2.2: literals count only as driver-call arguments | no path: VMOD018 | a driver call whose response is ignored is caught by cheat 5, not here | an unknown driver: `literal-in-unknown-call` and the `drivers` key |
| 7 | an "acceptance" test imports the impl and calls it | a frontier call from the test body or its helpers to a bound unit caps the level at `system`; VMOD021 "no item at acceptance level: enters at UNIT (line N)" | level capped | a bound-unit call hidden in **setup** is allowed (seeding through real handlers is honest); it cannot feed the assertion (cheat 5) | a test that imports a module holding bound units **and** has a `Dynamic` call is Unresolved, not capped |
| 8 | a test-local function shadows the target's name; the "system" test calls the entry and, separately, the later impl | resolution binds the local definition, so no product path; for `system` the impl must be in `P(f)` of the entry call itself | VMOD018; level capped at `component` | none | a real hop the graph cannot see (queue, RPC): the step's literal, or a declared `link` (4.2, links.md) |

## 4. Escape valves

### 4.1 An Unresolved item names its next step

An item that is Unresolved does not count (evidence-strength 4) and is reported once per test as VMOD018 Unresolved with a reason code and **one** concrete step:

| Reason | Message ends with |
|---|---|
| `fixture-not-found` | "no fixture `X` in MODULE or its conftest chain; define it there" |
| `receiver-untyped`, `dynamic-call` | "line N: `obj.NAME(...)` could be the target; construct `obj` in the test or a fixture, or, where the hop is a real invisible edge in product code, declare it: `link NAME : MECH { from ...; to ...; assumed ...; }`" (the tool prints the text, links.md 8.3) |
| `literal-in-unknown-call` | "add the callee to `[evidence] drivers`" |
| `patch-opaque`, `assertion-flow-opaque`, `budget` | "run `grimble explain reach TEST` for the first break" |

If neither restructuring nor a link fits, the exits are the ones every evidence page uses (EF decision 10): an undecided verdict never passes by default; it is discharged by an ordinary direct counting test, by a written `verified_by sorry`, or by an `accept` that carries a `reason=` code and a live independent approval at its class's tier ([independent-approval.md](independent-approval.md) 4): `accept VMOD018 at "TEST" reason=dynamic-call on ENTITY owner=ID until=DATE because="..."`, listed in the release report as every `accept` is. An `accept` with no `reason=` code never parks an Unresolved finding (EXC016), and an accept never makes the item count: the obligation still needs a counting item or a sorry.

### 4.2 `reach explicit`: superseded by the `link` model item

> **Superseded** (EF decision 2, links.md decision 1). An invisible edge is declared once, as a `link` model item bound to code, checked by VMOD023 and approved independently; it is an assumption about the code, not a tail on one `verified_by`. Nothing below is built or planned; the text is kept as the record of what `link` replaced. The three bridge checks survive as link checks (links.md 4.2: one unit at each end, a live gap site at `from`, no existing Must path), and an item that crosses a link is reported `assumed: NAME`, not `reach: explicit`.

```
verified_by = "verified_by" selector [ "for" obligation ] [ "reach" "explicit" selector { "," selector } ] ";" ;
verified_by "tests/e2e/test_withdraw.py::test_payout_sent" reach explicit "api/payout.py::send";
```

Each bridge unit `U` states "the walk continues at `U`". It is checked, not trusted: `U` resolves to exactly one unit (`resolve_symref`); some walked unit holds a call or `References` edge that is not Must-resolved elsewhere and is spelled with `U`'s last name segment (so a bridge cannot invent a call the code does not make; a violation is VMOD018 Error "bridge names a call nothing on the path makes"); the walk then continues from `U` as from a Must edge. Liveness, mock and assertion checks are unchanged. The item is reported with `reach: explicit` in `status --vmodel --json` and in the release report.

### 4.3 `grimble explain reach TEST [--for ENTITY[.OBLIGATION]] [--json]`

A new operand form of the existing `explain` verb (`crates/grimble/src/explain_cmd.rs`, which takes a rule id today); `frob explain reach` forwards. It prints the walked path and stops at the **first break**. With `--for`, the target and required level come from the model; without, it lists every obligation citing the test.

```
tests/e2e/test_transfer.py::test_total_is_conserved   for scenario transfer (needs: system)
  setup   fixture client        tests/e2e/conftest.py:12   yield TestClient(create_app())
  body    L21 post_transfer(client, a, b, 50)   -> tests/e2e/api.py::post_transfer        [test code, hop 1]
          L9  client.post("/transfers", ...)    driver, literal matches entry of scenario transfer
  enter   api/routes.py::post_transfer          [entry realization]
          -> api/ledger/transfer.py::move_funds [impl system.moves_funds]   Must, 1 hop
  mocks   none on path
  assert  L24 assert total(client) == before    state read after L21 (shares `client`)
  level   system        counts: yes       kind: test
```

A break prints the same lines up to it, then `break  L14 svc.charge(o): receiver untyped (dynamic-call)` and the next step of 4.1. JSON carries `path[]`, `frontier[]`, `mocks[]`, `assertion`, `level`, `counts`, `reason`.

### 4.4 Defaults

Zero annotation is needed when the test calls the target through any indirection of 2.1, or drives a route, page or command through a vocabulary driver. No level, kind, reach or "exercises" is ever written. The only things an author may write are a `link` item for an invisible edge (links.md), the `drivers` key (2.2), a `verified_by sorry`, and an `accept` under the rule of 4.1.

## 5. Tuning: one setting, no presets

Three presets (relaxed/default/strict) are **rejected**. (a) `bound` must mean the same in every repository; a preset makes it mean three things, and "relaxed" would be chosen exactly where evidence is weakest. (b) The dial that matters exists already: gate severity per rule (local, ci, release) and `accept` with owner and expiry. (c) Every check above is three-valued; a "relaxed" mode could only turn Unresolved into a pass, which the fail-closed decision forbids, and a "strict" mode could only turn Unresolved into Error, which the release gate already does for what is owed. (d) The two numbers (8 test-code hops, the work budget) are constants like the tiers of evidence-strength 5; raising them never changes a decided verdict, only fewer Unresolved, so they are not strictness. The configurable surface is vocabulary, not strength: `[evidence] drivers`, and the existing `[evidence] shared`.

## 6. Worked example: the bank of step-properties 7

Model as in 7.1. `tests/conftest.py` has `ledger` (a fixture yielding the real ledger on a test database) and `tests/e2e/conftest.py` has `client`.

| # | Test | Cited on | Live, not skipped (1, 2) | Reach (2) | Mock (4) | Assertion (5) | Level | Verdict |
|---|---|---|---|---|---|---|---|---|
| H1 | `test_transfer.py::test_moves`: `t = make_transfer(ledger)`; `move_funds(t)`; `assert ledger.balance(t.src) == 50` | impl `moves_funds` (component) | yes | `move_funds` is a frontier callee, depth 0 | none | state read after, shares `ledger` through `t` | unit | counts |
| H2 | `e2e/test_transfer.py::test_total_is_conserved` (trace in 4.3) | scenario `transfer` (system) | yes | entry by literal through a helper; `move_funds` in `P(f)` | none | state read after, shares `client` | system | counts |
| C1 | `test_same_transfer_id_twice`: both `move_funds(t)` calls sit under `if False:`; `assert True` | impl, `for idempotent` (unit) | `dead-call` twice | no frontier call | - | - | none | VMOD018 Error: every call resolves, none is live in the target |
| C2 | `e2e/test_transfer.py::test_overdraft_is_refused` decorated `@patch("api.ledger.transfer.move_funds")` | arm `moves_funds.insufficient` (system) | yes | path found | `mocked`: the patched unit is the path's end | derived | none | VMOD021 "does not count: mocked at line 30" |
| C3 | `test_withdraw.py::test_debit`: `debit(acct, 10)`; `assert acct_fixture_name == "alice"` | impl `debits` (component) | yes | depth 0 | none | `assertion-not-derived`: no read of the result, no later call sharing `acct` | none | VMOD021 |
| C4 | `acceptance/test_withdraw.py::test_refuses_overdraft`: `# POST /withdrawals`; `from api.ledger.withdraw import debit`; `r = debit(acct, 999)`; `assert r == "insufficient"` | artifact `r_no_overdraft` (acceptance) | yes | literal is a comment: no driver call; frontier call to bound unit `debit` | none | derived | component | VMOD021 "no item at acceptance level: enters at api/ledger/withdraw.py::debit (line 7)" |

Three honest cases that look cumbersome and pass with nothing written, or with one link:

1. **Factory fixture plus parametrize.** `@pytest.mark.parametrize("amount", [1, 50, 99])` over `def test_debit(make_account, amount)`, where `make_account` in `tests/conftest.py` returns an inner `_make`. `acct = make_account(100)` resolves to `_make` (factory rule); `debit(acct, amount)` is a depth-0 frontier call; `assert ledger_of(acct).balance == 100 - amount` is a state read sharing `acct`. Unit level, counts, three cases are one item.
2. **Playwright page object with login in `beforeEach`.** `beforeEach` does `await new LoginPage(page).login(user)`; the test does `const w = new WithdrawPage(page); await w.request(999); await expect(w.error).toHaveText(...)`. `WithdrawPage.request` (test code, hop 1) calls `page.goto("/withdraw")`: a driver call carrying the page route of `customer.requests_withdrawal`. The assertion reads `w`, the receiver of the driver path. No frontier call into `api/`. Acceptance level, counts.
3. **A queue between the entry and the impl.** `test_payout_sent` posts `/withdrawals`; `debit` enqueues `send.delay(payout)` and a worker runs `api/payout.py::send`. No Must edge crosses the queue, the `References` edge to `send` is a gap that could be the target, so the item is Unresolved `dynamic-call` with the link text suggested. `link payout_queue : queue { from "api/ledger/withdraw.py::debit"; to "api/payout.py::send"; key "payouts"; assumed because="..." owner=lognd; }` passes the link checks (one unit at each end; a live gap site in `debit`; no Must path already) and, once independently approved, the item counts at system level, shown as `assumed: payout_queue` (`met on assumptions` when normal; VMOD022 when critical).

## 7. Acceptance criteria for the implementation

Measured with the two existing harnesses in `crates/grimble-bind/tests`: corpus cases (`tests/corpus/NAME/{repo,expect}`, driven by `it/corpus.rs`, whose `expect` lines are `finding RULE SEVERITY[:reason] [~substring]`), and tempdir binds as in `it/plan006_idempotent.rs`.

1. **Cheats.** One corpus case `reach_bank` holding section 6: H1, H2 and the three honest cases give no VMOD018/VMOD021; C1-C4 give exactly the finding and reason shown. One tempdir test per cheat row of section 3 (8 rows), per language where the syntax exists (Python, TypeScript, Rust): the decided verdict, and for each stated false-reject the Unresolved reason, never an Error.
2. **No regression.** `it/plan006_idempotent.rs` passes unchanged: the walk at depth 0 equals `Reach::repeats`.
3. **False-reject budget, model items.** On this repository's own models (228 `verified_by` clauses under `design/` at `origin/dev-next`, counted with `git grep -c verified_by -- design`; 101 of them cite `crates/frob/tests/it`, 40 `crates/grimble/tests/it`), with zero annotations: **0** items decided "does not reach" for a test a reviewer judges honest (each such is a bug or a new fixture); at most **5%** of items Unresolved (11); at most **2%** (4) after declared links, the rest fixed in the walk. Measured by `grimble status --vmodel --json`, counting `counts` and `reason` per item, recorded in the slice's PR.
4. **False-reject budget, census.** Independent of the model: over every test unit of `crates/grimble-bind/tests/it` (490 `#[test]` at `origin/dev-next`, `git grep -cE "^\s*#\[(tokio::)?test" -- crates/grimble-bind/tests/it`), the walk must be **decided** (at least one frontier or driver call found, and assertion derivation decided) for at least **97%**; every undecided test is listed with its reason code, and no reason code may account for more than 1%.
5. **Trace.** `grimble explain reach` output for H2 equals the block in 4.3 (a snapshot test), and for C2 ends at the `mocked` line.
6. **Cost.** With the reach walk on, binding this repository takes at most 10% longer than without it; `evidence::needs_reach` keeps models with no reach-owing clause at zero cost.
7. **One finding.** No test yields both VMOD018 and VMOD021 for one obligation; an Unresolved item is reported once per test, not once per obligation.

## 8. Open questions

> Answered by the owner on 2026-12-15 (EF and links.md, "Decisions recorded"): 1, 2 and 4. Questions 3, 5 and 6 are settled, with reasons, in [config-consolidation.md](../shared/config-consolidation.md) section 7 (e); the owner left them to the coordinator and may overturn them.

1. **`reach explicit`** adds a written reach fact to a design whose levels are otherwise never written. Accept it as a checked bridge (recommended), and may a bridged item count for a **critical** obligation, or only for normal ones? **Answered: replaced by the `link` model item. Under critical, an item crossing a link needs a per-item `accept VMOD022` at the strict tier (interim; links.md decision 5 is still open).**
2. **Component reach is transitive** (T anywhere in `P(f)`), so a broad test is component evidence for everything it reaches; only the assertion rule limits it. Keep, or require the path to stay inside T's owning node? **Answered: reach is transitive, credit is not. Transit never counts (EF 5).**
3. **Acceptance allows bound-unit calls in setup** (seeding through real handlers). Keep, or forbid any direct call into the system for an acceptance item?
4. **Conditional skips count** (`skipif(platform)`), relying on PM051 for critical obligations only. Should a normal obligation also need one passing evidence event when its only item carries a conditional skip? **Answered: yes, for every tier. An unredeemed conditional skip is a derived sorry bound to the test (EF 7).**
5. **`explain reach`** as an operand form of `explain`, or a flag on `status --vmodel` (`--why TEST`)? Either keeps the verb count at zero.
6. **`unit` as a named level.** This page uses it for the depth-0 rule that properties and outcome-map entries need. Name it in `status --vmodel` output (five reach levels), or keep four and call it a shape requirement?

Settled 2026-12-16 ([config-consolidation.md](../shared/config-consolidation.md) section 7 (e)):

- **3: keep.** An acceptance test may call bound units in setup (the fixtures and hooks of 2.1 only). A value such a call returns that reaches the assertion makes the assertion not derived, and `explain reach` prints each such setup call.
- **5: an operand of `explain`.** `grimble explain reach TEST`, forwarded by `frob explain reach`; not a flag on `status --vmodel`.
- **6: four reach levels.** `unit` is the name of the depth-0 shape requirement, not a level. Where an obligation needs it the item reads `component (direct call required)` and a miss has the reason `not-direct`.

### 8.1 Decision 2027-01-02: `on_fault` evidence is not component reach

Ticket 01MB8V2D6C9N7C57Q63Y4NCZZM proposed that VMOD018 also walk the `verified_by` clauses of an `on_fault` body (`n.ambient_clauses`), as it walks an impl's own clauses. The coordinator decided it by hearing the strongest case for each side.

**Options.** (A) Extend the component walk to `on_fault` clauses: the cited test must reach the units of the steps the policy governs. (B) Leave them out of VMOD018; keep only VMOD014 (the citation is a test unit) now, and judge the policy at the `system` level (section 2 already owes "scenario, its arms, fault policy" there) when that level is built.

**Strongest case for A.** A recovery test is the easiest vacuous test: it passes without injecting or reaching anything. OTP teams find in production that the restart intensity (`MaxR` in `MaxT`) was never exercised, because a test that starts the supervisor, or unit-tests the child, never joins the two. Go's `recover` runs only if the deferred function's caller runs and panics; Rust's `Err` arm and `catch_unwind` boundary are separate paths; a `ROLLBACK TO SAVEPOINT` test must run the statements inside the savepoint. Static reach is the necessary condition, it fails closed (a gap is Unresolved), and one keyword then has one meaning. Reach is a floor, as it is for impls.

**Strongest case for B.** The soundness premise of VMOD018 is that a test that really calls a unit has a Must symbolic edge to it. A restart, an unwind and a rollback are not call edges: the supervisor spawns the child, the runtime runs the deferred function, the engine undoes the write. Real fault tests drive the system from outside (`kill -9` then poll `/health`, `exit(Pid, kill)`, a network partition, `os.kill` on a subprocess), and VMOD018 already decides a process-driven or HTTP-driven test as no (Error), so the rule would reject the whole class of correct tests and teach authors to add a stub import to get an edge. The target is also undefined: the node binds no unit, so "the units of governed steps" is all of them (a restart test must import every component) or any one (vacuous). And `plan.rs` `component_obs` returns early when `must_targets` is empty, which is always so for a system or scenario node, so the proposed change would do nothing as written.

**Decision: B.** The false-reject rate and the undefined target decide it; A's strongest point (the vacuous test) is real but is answered by the `system` level, not by a component walk, and a knowingly wrong Error is worse than an honestly unverified item. The unknown-fails-closed rule is kept: the clause still counts only as VMOD014-vetted evidence and the policy is reported as owing system reach; it is not silently treated as reached.

**Consequences.**
- VMOD018 does not read `on_fault` clauses. `component_obs` stays as it is; the ticket 01MB8V2D6C9N7C57Q63Y4NCZZM change is not made.
- The VMOD018 rule page (`crates/grimble-bind/src/rules/vmod018.md`, embedded copy `crates/grimble/embedded/docs/reference/rules/VMOD018.md`) says so in "What it does": a test cited in an `on_fault` body is judged by VMOD014 only, and by the `system` reach rule when it exists.
- A test pins it: an `on_fault` clause citing a test that never reaches any bound unit yields no VMOD018, with and without `reach = "component"`.
- The system-level rule (VMOD021, not built) must define the fault target: the test drives a governed step to a fault (an injector call, a kill, a partition) and observes the policy's action; an injector it cannot read is Unresolved `fault-injection-opaque`, never a pass.

**Implementation ticket sketch.** Task, crates grimble-bind, label no-story: pin the exclusion in `crates/grimble-bind/tests/it/vmod018.rs` and state it on the VMOD018 rule page (regenerate the embedded copy). Given a test cited only in an `on_fault` `verified_by` that never reaches any bound unit, When grimble check runs with reach = component, Then there is no VMOD018 finding and VMOD014 still fires for a non-test citation there.
