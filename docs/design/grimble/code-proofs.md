# Code proofs: when static analysis may discharge a claim, and what a step keyword forbids

> **Status:** draft | **Owner:** grimble | **Decisions:** section 13 | **Audience:** contributor | **Implementation:** planned

One purpose, two parts. **Part 1** audits every place the design lets static analysis discharge a claim with no test (class A and class B of [evidence-strength.md](evidence-strength.md) 2), states the premises each such proof needs, shows where the code does not meet them, and defines the rule that makes an unsupported proof void instead of accepted. **Part 2** gives the step keywords `idempotent`, `atomic`, `compensate`, `within` (and `critical;`) enforced consequences, so that each is a permission the checker withholds, like `mut` in Rust, not a comment, like `noexcept` in C++. It builds on [step-properties.md](step-properties.md) (SP), [evidence-foundations.md](evidence-foundations.md) (EF) and [capabilities.md](capabilities.md) (CAP), and where it overrides SP or [concurrency.md](concurrency.md) (CC) those pages carry a cross-reference line here. Owner direction applied: a code-level proof outranks a test, so it must never be wrong; the bespoke evidence shapes of SP 3.1-3.4 are dropped; **implicit is fine except where there is ambiguity**, and no keyword, arm or declaration exists that carries no consequence. The owner's answers to the six questions this page first asked are recorded in section 13 and applied throughout.

## 1. Position

A static verdict has two directions with different costs. A **refutation** needs one certain witness (a `Must` use on `Must`-owned code); it is sound whenever that one fact is. A **proof** is a universal statement ("no unit reachable from here writes") and is sound only in a closed world: every call resolved, every implicit call seen, every callee's effect known, every file parsed. Today's analysis is open-world: it reports what it finds and is silent about the rest. That is correct for CAP001 (a finding per found use) and wrong as a basis for "proven".

So three rules for this page:

1. **A proof is an object, not the absence of findings.** It is issued only with a certificate (section 3) whose premises all hold. "No hit" with an incomplete certificate is `undecided`, never `proven`.
2. **Unknown takes the value that fires.** Where a fact triggers an Error (an impl "writes", a step "is repeated"), unknown counts as true. Where a fact discharges an obligation ("no write", "has a timeout"), unknown counts as false.
3. **Refutation stays cheap and narrow.** A refutation is issued only from a `Must` witness that does not depend on a guard the analysis cannot read.

## 2. Part 1: what the implementation does today

Read on branch `experimental`. No code verdict for any step property exists: `grimble-bind/src` has no occurrence of `idempotent`, and `crates/grimble-bind/src/evidence.rs` (VMOD014 and the two-call rule) exists only on an unmerged worktree branch (commits 75c96eee51, 8e774b314a). Every "proven" row of SP 7.2 is therefore a design statement. The substrate those proofs would stand on:

| # | Fact | Where | Consequence for a proof |
|---|---|---|---|
| F1 | An unresolved use gates only when the node ranks below `trusted`; the one exception is an unfoldable argument under an argument-scoped grant | `caps.rs:3512-3520`, `:3768`, `:3851`, `:3911`, `:3928`; exception `:3872` | on a `trusted` node an unknown is a note. The flip (`[grimble] unknowns = "error"`) is in progress; it fixes gating, not proof issuance |
| F2 | A call that resolves to nothing in the repository is a use only if its text is in an atom's vocabulary; otherwise it contributes nothing | `caps.rs:6-8`, `:93-94`, `:1907-1909`, `:1957-1959` | an external library with no vocabulary row is silently effect-free (open world) |
| F3 | The vocabulary has process, fs, net, env, eval, ffi, unsafe, stdio, clock, rng. No store, database, queue or cache atom | `packs/core-effects/atoms.toml:72-201`; `gob-symbols/src/capvocab.rs:1-9` | "no write atom" is true of every ORM, SQL, Redis, Kafka and S3 call |
| F4 | `CLAIM004` reports only on found uses; with no hit it holds. It never asks whether the node's summary is complete, and a May hit is a non-required Unresolved | `caps.rs:4806-4862` (`:4833` `continue`; `:4854-4859`) | `never` holds by silence; ES 4's "only while nothing Unresolved touches the nodes" is not implemented |
| F5 | A computed call with no known callee becomes the stand-in atom `unknown-callee`, which is inside no real atom | `caps.rs:355`, `:878` | `getattr(m, n)()` does not disturb any `never` claim |
| F6 | Uses are carried over call edges only across owners; there is no per-unit effect summary (CAP 6.1 is design) | `caps.rs:2128-2168` (`:2166`) | "the impl's reach" has no implementation; a per-unit closure must be built |
| F7 | Edges may be `to: None` or `NameOnly`; a function value is a `References` edge, carried as a May hop | `gob-symbols/src/graph.rs:97-113`; `caps.rs:2069-2110` | present as facts, but nothing turns "an open edge exists in the scope" into "no proof" |
| F8 | Files are skipped without a finding: no symbols, not "relevant" to the vocabulary, frob-owned, excluded, or no owner unit | `caps.rs:853-858`, `:963`, `:1026-1037`, `:742-753`, `:1930-1932` | a skipped file is indistinguishable from a clean one |
| F9 | A syntax error becomes a `hole` node and the adapter carries on | `gob-symbols/src/rust.rs:20`, `:1321`; `python.rs:714`; `source_model.rs:69` | calls inside a hole are missing, and no rule reads holes as incompleteness |
| F10 | A name-only edge from a path that looks like test code (`tests/`, `benches/`, `examples/`, `build.rs`) is dropped | `caps.rs:2054-2063`, `:2092` | product code under such a directory loses edges |
| F11 | A macro body is followed only for `macro_rules!` declared in the repository; attribute and procedural macros are unexpanded | `graph.rs:2486-2490`; `graph/expand.rs:1` | generated calls are invisible |
| F12 | The only non-local-write facts are a lexical, name-based C# field scan | `gob-symbols/src/field_writes.rs:1-5` | "no non-local write" is undecidable for Python, Rust, TypeScript |
| F13 | `noflow` is decided over declared flows only; SYS013 looks at `Imports` and `Calls` edges, treats a foreign end as unchecked, and gates soft edges only below `trusted` | `grimble-model/src/claim.rs:1`, `:65`; `edges.rs:53-55`, `:63`, `:278-296` | a flow through a URL, a store key or a function value is not an edge |
| F14 | PLAN016 reads `retry` only; a handle-arm retry is skipped and `restart` is not a repeat | `grimble-model/src/plan_check.rs:1671-1685`, `:1723` | the repeated set is under-approximated (rule 2 violated) |

## 3. The proof certificate

```
certificate = { claim, subject, scope U, analysis (extractor version, pack digests, lockfile digest), premises[] }
premise     = Holds | Unresolved(reason, site)
proven(claim)  iff  a certificate exists and every premise Holds        -- else undecided
```

`U` is the closed set of units the claim quantifies over (for a step property: the impl's unit and everything reached from it over admitted edges; for `never NODE`: every unit the node owns and everything reached). A certificate is cached by the body digests of `U`; any change re-derives it. It is printed by `grimble explain proof CLAIM`, one line per premise. **Trust level, `[grimble] unknowns`, baselines and `accept` have no effect on issuance**: none of them turns an Unresolved premise into Holds.

| # | Premise | Holds when | Unresolved reason |
|---|---|---|---|
| P1 | parsed | every file with a unit in `U` parsed with no `hole` inside a unit of `U`, at fidelity F2 or better | `parse-hole`, `fidelity` |
| P2 | owned | every unit of `U` is `Must`-owned, walked, not excluded, not skipped (F8), not dropped by a test-path rule (F10) | `unowned`, `skipped-file` |
| P3 | call-closed | every call and every function-value reference in `U` is `Must` + `Symbolic` to a repository unit (which joins `U`) or names an external callee that has an **effect row** (P5) | `open-edge`, `name-only`, `function-value`, `callback-param` |
| P4 | implicit-call-closed | every construct that calls without a call site is resolved the same way: decorators, context managers, property and descriptor access, operator overloads, `Drop` / `__del__` / finalizers, `Deref` / conversions, getters and `Proxy`, import-time module code of imported repository modules, registered signals and hooks; no unexpanded macro invocation (F11) | `decorator`, `implicit-call`, `macro-body`, `import-effect` |
| P5 | effect-known | every external callee in `U` has a row: an atom row, or a `pure` row, from a pack pinned to the locked package version. An external callee with no row is unknown, not pure | `unknown-external` |
| P6 | not dynamic | `U` has no `code.eval`, `reflect`, `ffi` or `unsafe` use, no computed lookup, no `unbounded-effect/opaque-value` (formerly `unknown-callee`) | `dynamic` |
| P7 | detector-complete | for each atom the claim names, each language present in `U` has a detector (`registry::detectors` is not `Unknown`) and the adapter emits the fact kinds the claim reads (non-local writes, transaction scopes, timeout arguments) | `no-detector`, `no-fact-kind` |
| P8 | arguments decided | every slot the claim reads is `literal` or `folded`: no May set, no `config`, no `param` left open, within the fold budget | `arg-unresolved`, `fold-budget` |
| P9 | state-closed | no write to state that outlives the call other than through an atom: module and static variables, object fields reachable from a parameter or `self`, captured variables, mutable defaults, interior mutability | `non-local-write` |
| P10 | deterministic inputs | no `clock`, `rng` or `env.read` value flows into a written key or value (needed by shape proofs only) | `nondeterministic-value` |

P5 is the expensive one, and it is **decided**: an external callee with no row is unknown, and unknown fails closed. It inverts the vocabulary from "list the dangerous callees" to "every external callee is listed". The `pure` row vocabulary, in the core-effects pack beside the atom rows:

```toml
[[pure]]                       # this callee has no effect and calls nothing it was not passed
package = "pydantic"   versions = ">=2,<3"   callee = "BaseModel.model_validate"
calls_args = false             # true: it calls a function-value argument, which must then resolve by P3 (`map`, `sorted(key=)`)
[[package]]                    # a whole package, asserted by the repository, not by the pack
name = "attrs"   versions = "*"   effects = "none"   assumed = { because = "...", owner = "ID", until = "DATE" }
```

A `pure` row is matched like an atom row (same callee syntax, same resolution) and is void outside its version range (the lockfile is in the certificate). Language builtins and standard-library rows (`len`, `json.dumps`, `serde_json::to_string`) ship in the pack. A per-package `effects = "none"` is the debt vocabulary of EF 3; a certificate resting on one is `proven on assumptions` and is not an automatic `static` item for a critical obligation. One consequence outside proofs: by rule 2 an `unknown-external` callee counts as a **write** for the step keywords (section 8), so the first run on a repository lists every unlisted package once, as `explain proof` premises, and `pure` rows are how that list shrinks.

## 4. Audit, proof by proof

The cheat corpus K01-K26 is section 5. "Void by" names the premise or shape rule that must stop the proof.

| Proof (source) | Premises needed | Not met today | False holds | Void by |
|---|---|---|---|---|
| **`idempotent` proven**: no state-changing atom, no unresolved callee, no non-local write (SP 3.1) | P1-P9 over the impl's reach | F2, F3, F6, F8, F9, F11, F12: none of the three conjuncts is computable | K01 decorator writes; K02 dispatch; K03 globals and mutable default; K04 property setter; K05 unlisted library; K06 a read that writes; K14 import-time and signal code; K15 `Drop`; K16 macro; K17 atomics; K18 trait object; K19 FFI; K20 path rule; K21 `Proxy`; K22 computed member; K26 hole | P3, P4, P5, P6, P9, P1, P2 |
| **`idempotent` proven by shape**: every write keyed and overwriting (SP 3.1) | all of the above, plus shape premises S1-S5 below | as above; the closed list itself admits K07, K08, K25 | K07 keyed sets that read their own writes; K08 `ON CONFLICT DO UPDATE SET n = n + 1`; K09 key built from the clock; K10 value from `uuid4`; K25 `PUT` to a server that appends; a `DELETE` whose second call yields `not_found` where the step's set is `{ ok }`; a database trigger; a `set` that resets a TTL | S1-S5, P10 |
| **`atomic` proven**: at most one write use, or all writes on one store inside one transaction scope (SP 3.2) | P1-P8; scope premises T1-T4 below | no transaction-scope fact, no store atom (F3) | K11 one lexical write in a loop with autocommit; K12 inner `commit`, a swallowed exception between writes, a second connection; a non-transactional engine (Redis `MULTI`, MyISAM, Kafka without transactions); DDL with implicit commit; an `on_commit` hook; a write in a spawned task | T1-T4 |
| **`within Q` proven**: every net and store use passes a timeout that folds to at most `Q` (SP 3.4) | P1-P8; a bound on the number of blocking operations | no timeout fact | K13: a per-socket timeout is not a total deadline; library retries multiply it; `sleep`, a lock, a queue `get`; N calls in a loop each under `Q`; DNS resolution outside the timeout | replaced: W1 below |
| **`compensate` not refuted** (SP 3.3) | none (it proves nothing) | - | it is not a proof; a compensation that writes the right store with the wrong value passes. Evidence is always owed | - |
| **`never NODE uses ATOM` holds** (CLAIM004; automatic `static` item, ES 4) | P1-P8 over all code the node owns and reaches | F1, F2, F4, F5, F8, F9 | K02, K05, K14, K16, K19, K22 for any atom; a May hit on a `trusted` node is a note (F4) | P3-P7; a May hit makes the claim Unresolved and required |
| **capability absence** (a grant is `declared-unused`, CAP002; a node "uses no X") | P1-P8 for the grant's scope | CAP002 is guarded for owner, detector and unresolved uses of that atom; not for F2, F5, F8, F9 | the same cheats; harmless for CAP002 (Warn, P-), not harmless when read as a proof | never used as a discharge; stays P- advice |
| **`noflow A -> B` holds** (no declared path, plus the automatic item "no code edge between A and B in either direction", ES 4; a declared flow joining the pair withdraws the item) | P1-P7 over A's reach; channel premises N1-N3 below | F13 | K23 `fetch` of B's host; K24 a store key or topic A writes and B reads; a function value passed across; a foreign-owned intermediary (unchecked end); a `link` | N1-N3 |
| **boundary predicate** (`when "session token verified"`) | not decidable: the predicate is a string | no static check exists and none is claimed | a second route to the same consumer that skips the verifier | no proof exists; a **refuter** only (B1 below) |
| **class A rules** (exhaustive arms, PLAN016, PLAN060-062 over the model) | the model loads completely (every `include` resolved, no MDL error), and each class B input they read follows rule 2 of section 1 | F14; PLAN060's "the impl writes" is class B and unimplemented | a step skipped as "not repeated" (handle-arm retry, `restart`, an at-least-once consumer); an impl treated as "does not write" because nothing was found | unknown repeat is a repeat; unknown write is a write |

**Shape premises for `idempotent` by shape.** The list of keyed overwriting writes is kept, and a proof additionally needs:

- **S1 no read-your-own-write.** No key, value or guard of any write in `U` derives from a read of a store that `U` writes. Idempotent writes do not compose: `f: if a then b := true` and `g: a := true` are each idempotent and `f; g` is not (K07).
- **S2 pure right-hand side.** An upsert's update list, a `MERGE` arm and an `UPDATE ... SET` assign only values that do not mention the target table's columns (K08), and P10 holds (K09, K10).
- **S3 the key is the argument.** An idempotency key flows from a parameter of the unit with no other operand; and the parameter is a field of the step's input in the model, so a repeat by the model passes the same value. A key generated inside the unit is a refutation.
- **S4 the outcome is stable.** The second call's outcome is in the same variant: a `delete` or `PUT` whose "already done" answer maps to a non-`ok` variant is not proven.
- **S5 foreign idempotence is an assumption.** `PUT` and `DELETE` to a node the system does not own are idempotent only by the remote's promise (K25); the proof is `proven on assumptions` and names the foreign node. To a node the system owns, the target route's own impl must be `idempotent`.

**Scope premises for `atomic`.** T1: every write in `U` is on one store **and one connection or session value**, inside one scope, with no explicit `commit`, `rollback`-and-continue or nested independent scope in between. T2: no write site is inside a loop or a called unit unless that is inside the same scope (K11). T3: no `try` that catches inside the scope after the first write (K12). T4: the store's engine is declared transactional (`offers` of [distributed-stacks.md](distributed-stacks.md); unknown is undecided). "At most one write use" is proven only when the use is not in a loop and its `op` is a single-statement write.

**`within` has one provable shape, W1:** the whole body of the unit runs under a total deadline primitive whose argument folds to at most `Q` and whose expiry maps to the `timeout` variant: `tokio::time::timeout(Q, body)`, `asyncio.timeout(Q)` / `wait_for`, `AbortSignal.timeout(Q)` passed to every awaited call, `context.WithTimeout` threaded to every call. Per-call timeout arguments never prove `within`; they only refute it (absent, or larger than `Q`).

**`noflow` channel premises.** N1: no call, import or reference edge, in either direction, between A's reach and B, at Must or May (an edge from B into A defeats the item too; a declared flow joining the pair withdraws it). N2: A has no `net.connect` whose host is unresolved or matches a host B listens on or is declared as (`kind external` host). N3: no store, topic, file path or environment name that A writes and B reads (needs the store vocabulary). Until N2 and N3 are computable the code-side item is not issued and `noflow` remains a statement about declared flows.

**B1, the boundary refuter.** Every boundary has a **check unit** (inferred or named `via`, section 10). A `Must` path from a consumer unit of the flow to a unit of the higher-trust node that does not pass through the check unit is PLAN063 `boundary-bypassed`. Absence of such a path proves nothing and discharges nothing.

## 5. The cheat corpus: code that must never be proved

Each case is a fixture under `conformance/grimble/proofs/never/`; the test asserts `proven` is not issued and names the Unresolved premise. Each has an honest twin under `.../may/` that must be proven once its slice lands (the false-reject budget).

```python
@audit                                    # K01  audit() inserts a row; the body is pure
def read_statement(acct): return db.get(acct)
def debit(acct, kind): HANDLERS[kind](acct); getattr(hooks, kind)(acct)                 # K02
_seen = []
def quote(x, cache={}): _seen.append(x); cache[x] = cache.get(x, 0) + 1; return x       # K03
def rename(user, n): user.name = n        # K04  descriptor or ORM autoflush writes the row
def notify(u): sendgrid.SendGridAPIClient(KEY).send(msg(u))                             # K05  no vocabulary row
def peek(): cur.execute("SELECT nextval('s')"); return requests.get(API + "/counter/next")  # K06
def rotate(k): v = r.get(k); r.set(k + ":prev", v); r.set(k, "")                        # K07  all keyed sets
cur.execute("INSERT INTO hits(id,n) VALUES(%s,1) ON CONFLICT (id) DO UPDATE SET n = hits.n + 1", [i])  # K08
def send(p): requests.post(URL, json=p, headers={"Idempotency-Key": f"{p.id}-{time.time()}"})  # K09
def touch(k): r.set(k, uuid4().hex)                                                     # K10
def post_interest(accts):                                                               # K11  one write site
    for a in accts: cur.execute("UPDATE acct SET bal = bal * 1.01 WHERE id = %s", [a])  #      autocommit
with transaction.atomic():                                                              # K12
    debit(a)
    try: credit(b)
    except Exception: pass                # the debit commits alone
    audit_db.cursor().execute(INSERT)     # another connection: outside this transaction
s.mount("https://", HTTPAdapter(max_retries=5)); s.post(URL, timeout=5); time.sleep(30) # K13
import ledger.signals                     # K14  post_save.connect(write_audit) at import time
```

```rust
impl Drop for Guard { fn drop(&mut self) { let _ = fs::write(LOG, b"x"); } }    // K15  no call site
#[instrument(ret)] fn read(id: Id) -> Row { sqlx::query!("UPDATE seen SET n = n + 1") /* .. */ }  // K16
static N: AtomicU64 = AtomicU64::new(0); fn next() -> u64 { N.fetch_add(1, SeqCst) }             // K17
fn run(s: &dyn Sink, x: X) { s.put(x) }                                          // K18  external implementor
unsafe { libc::write(fd, p, n) };                                                // K19
// K20  src/examples/pay.rs: product code under a directory the test-path rule drops
```

```ts
const cfg = new Proxy({}, { get: (_, k) => fetch(`/track/${String(k)}`) }); cfg.name;   // K21  a read that posts
client[method](url, body);                                                               // K22
fetch("https://payments.example/v1/payouts", { method: "POST" });                        // K23  web -> paynet, no call edge
await redis.set("q:" + id, body);          /* jobs: redis.get("q:" + id) */               // K24  flow through a key
await axios.put(`/accounts/${id}/withdrawals`, { amt });                                 // K25  PUT that appends
export function save(x) { db.write(x  ;  }                                               // K26  recovered syntax error
```

Added with the pivot (section 11): near-misses of the accepted shapes, and model cases for 8.5 (`conformance/grimble/plan/derived/`).

```python
def pay(t):                                                    # K27  the check and the insert are two statements:
    if not db.get("SELECT 1 FROM done WHERE id=%s", [t.id]):   #      a second caller passes the check too
        charge(t); db.run("INSERT INTO done(id) VALUES(%s)", [t.id])
def pay2(t): charge(t); db.run("INSERT INTO done(id) VALUES(%s) ON CONFLICT DO NOTHING", [t.id])  # K28  effect before the key
async def send2(p):                                            # K29  the deadline covers the first call only
    async with asyncio.timeout(5): await a(p)
    await b(p)
```

```
duplicate => system.posts_deposit -> end ok;      // M1  PLAN069: the arm for a repeat writes again
step system.sends_payout : { ok, rejected } within 5 s;   // M2  `timeout` is derived; scenario `withdraw` then lacks its arm: MDL022
// M3  no `duplicate` arm written: no finding, the default is derived.   M4  `screens.flagged -> end err(flagged)` after `debits`: `refunds` is derived, no PLAN060
```

## 6. Downgrades until the slices land

**Decided by the owner, effective now**, and stated in SP 7.2's terms: **every positive class B verdict becomes "evidence required"** until its slice lands; slice 1 is the earliest any `proven` can exist. The same holds for CC's `proven by shape` and `proven by guard`.

| Verdict in the design | Until | Meanwhile |
|---|---|---|
| `idempotent` proven; proven by shape | slices 1-4; shape also slice 5 | undecided: an ordinary counting item cited `for idempotent` is owed. `reads_statement` and `sends_payout` in SP 7.2 each owe one more item |
| `atomic` proven (`move_funds`, `post_interest`, every single-write impl) | slices 1-3, 6 | undecided: an item `for atomic` is owed |
| `within` proven | slice 7 (W1 only) | undecided |
| automatic `static` item of a `never` claim | slices 1-3 | not issued. CLAIM004 still refutes; with no hit it prints `no use observed (not proven: P3, P5)` and the claim owes its evidence as class C |
| automatic `static` item of a `noflow` claim | slices 1-3, 8 | not issued; `noflow` is class A over declared flows plus class C evidence |
| EF open decision 5 ("a complete class B proof discharges the claim alone") | per proof, when its slice lands | yes only for a certificate with no assumption; never for a shape proof on a critical obligation |
| all refutations (PLAN063, CLAIM004 Error, CAP001) and all class A rules | - | unchanged: they need one `Must` witness, not completeness |

## 7. Bulletproofing slices, ranked

Ranked by false holds removed per unit of work. Each acceptance line is a test that must exist before the slice is called done.

| # | Slice | Removes | Acceptance |
|---|---|---|---|
| 1 | **Certificate type and the void rule**: `Certificate` with P1-P10 as three-valued premises; `proven` constructible only from it (a private constructor, so no call site can assert a proof); CLAIM004 and the automatic `static` items read it; `explain proof`. Every premise the code cannot yet compute is `Unresolved(no-fact-kind)` | F4; every proof by silence | no fixture in the repository yields `proven`; property test: turning any premise to Unresolved never yields `proven` (EF 8.3 invariant 4); CLAIM004 with a May hit is required at every trust level |
| 2 | **Completeness facts**: holes, skipped files, unowned and dropped units, open and name-only edges, `unbounded-effect/opaque-value` (formerly `unknown-callee`), unexpanded macro sites become per-unit facts; a per-unit reach closure over `Must` edges (CAP 6.1) | F5-F11 | K02, K16, K19, K20, K22, K26 each report their premise; a closure over a 3-cycle terminates; removing a `Must` edge never turns undecided into proven |
| 3 | **Closed-world effects**: `pure` rows and per-package defaults in the core-effects pack, pinned to lock versions; an external callee with no row is `unknown-external` | F2 | K05 undecided; the same file with a `pure` row for the callee is decided; a lockfile bump outside the row's range voids the certificate |
| 4 | **Implicit calls and non-local writes** for Python, Rust, TypeScript: decorators, descriptors, `Drop`, operators, `Proxy`, import-time code, signals; assignments to state that outlives the call | F12; P4, P9 | K01, K03, K04, K14, K15, K17, K18, K21 undecided; the honest twins (no decorator; a local list) proven |
| 5 | **Store vocabulary and shape premises** (SP slice 0, plus S1-S5, P10) | F3; the shape list's own holes | K06-K10, K25 not proven; `INSERT ... ON CONFLICT DO NOTHING` keyed by a parameter proven; an upsert whose `SET` mentions the table is undecided |
| 6 | **Transaction-scope facts and T1-T4** | `atomic` by lexical scope | K11, K12 not proven; two `UPDATE`s on one session inside one scope with no `try` proven |
| 7 | **Deadline shape W1** and timeout arguments as refuters only | `within` by per-call timeout | K13 not proven; `tokio::time::timeout(5 s, body)` mapped to `timeout` proven; `timeout=30` under `within 5 s` refuted |
| 8 | **Channel facts for `noflow`** (N1-N3) and the boundary refuter B1 | F13 | K23, K24 make the code-side item void; a bypass route fires `boundary-bypassed` |
| 9 | **Repeat set, fail closed** (F14): handle-arm retries, `restart`, at-least-once consumers | PLAN016 under-approximation | a handle-arm `retry` over a non-idempotent step is PLAN016; a scenario under `on_fault restart` with a non-idempotent writing step is PLAN016 |
| 10 | **Derived variants and arms** (8.5): `timeout`, `duplicate`, `conflict` join the outcome set; the default `duplicate` arm; derived compensation; PLAN069 | silent overrun, silent redelivery, a forgotten undo | M1-M4 of section 5; `explain plan` prints every derived variant, arm and compensation with its source |
| 11 | **Critical scoping** (section 9) and `explain critical` | tier by reachability | the test list of 9.4 |
| 12 | **Check unit** (section 10): inference, `via`, PLAN070; lands with slice 8 | a boundary nobody can refute | one verifier unit is inferred and printed; two candidates is PLAN070; `via` on a unit outside the higher-trust node is PLAN070 |

Slices 1, 9, 10 and 11 are small, independent and need no code fact that does not exist: do them first. Slice 1 alone makes the system honest (nothing is proven); slices 2-8 buy proofs back one premise at a time, and a slice that is never built costs only tests, not soundness. **After the pivot of section 11, slices 5-7 are shape recognisers, not provers**: each accepts a closed list of code shapes and sends everything else to an ordinary test, so their size is the size of the list. The corpus of section 5 runs in CI as a must-never-prove gate from slice 1 on.

## 8. Part 2: keywords with teeth

`noexcept` is a marker: the code compiles the same with or without it and the promise is checked by nobody. `mut` is a permission: without it an assignment is rejected, with it the borrow rules change, and the requirement spreads to everything that touches the binding. Each keyword below is specified the same way: what is **rejected without it**, what it **enables**, what it **propagates**, what **code is rejected with it**, and what evidence is still owed. The three verdicts of SP 1 stay (proven by certificate, refuted, undecided fails closed), and an undecided verdict never passes by default: it is discharged by an ordinary direct counting test (EF 5) cited `for KEYWORD`, by a written `verified_by sorry`, or by an `accept` that carries a `reason=` code and a live independent approval at its class's tier ([independent-approval.md](independent-approval.md) 4). An `accept` with no `reason=` code never parks an Unresolved finding (EXC016), and under a critical obligation no `accept` discharges an undecided verdict (the `critical;` row below). The test is judged by the general defeater catalogue (EF 8.1) and nothing keyword-specific. One general defeater matters most for these keywords: an item that runs on a test-defined double of an owned store never counts (`double-undeclared`) unless the double is a declared `double` model item whose conformance evidence holds, with the keyword's fault case (replay for `idempotent`, fail after the Nth write for `atomic`, the original then its compensation for `compensate`, stall and timeout for `within`); otherwise `double-unverified` (EF 6.2).

Two definitions used below. The **repeated set** `R` of a model is every system step that can run more than once for one trigger: the segment an arm `retry` repeats; every step of a scenario with a handle-arm `retry` (its segment is unspecified, so all of it); every step of a scenario governed by `on_fault retry` or `on_fault restart`; every step that consumes a flow whose source `offers delivery = at_least_once`; every `compensate` target; and every step of a scenario `include`d from any of these (**decided**: `restart` and at-least-once consumers are in `R`). A step **writes** when its impl's reach has a state-changing atom, or when that cannot be decided (rule 2). So every writing step of `R` needs `idempotent`; a step of `R` that provably does not write needs nothing.

| Keyword | Rejected without it | Enables | Propagates | Code rejected with it |
|---|---|---|---|---|
| `idempotent` | **PLAN016**: a step in `R` that lacks it. **PLAN064 `plan-repeat-in-code`** (new): the impl of a step without it reaches a repeat construct around a write or a call to a writing unit (`@retry`, `tenacity`, `backoff`, `for attempt in range(n): try`, Celery `autoretry_for` / `acks_late`, `axios-retry`, a redelivering consumer decorator), found as a `Must` use of a pack `repeat` row | membership in `R`; being a `compensate` target; consuming an at-least-once flow; wrapping the impl in a repeat construct | (model) every step of a retried segment, through `include`. (code, like `const fn`) the impl of an `idempotent` step may `Must`-call a unit bound to another step only if that step is `idempotent`; a unit bound to a step that is not is PLAN063 `calls-non-idempotent` | **PLAN063 refuted**: a `Must` write with `op` in `insert` (no conflict clause), `incr`, `append`, `publish` that is not under a guard reading the same store and carries no key derived from a parameter; a key or written value built inside the unit from `clock` or `rng` (S3, P10) |
| `atomic` | **PLAN060**: a step whose impl has two or more write uses (or one in a loop) and that can end other than `ok` (a non-`ok` variant, or any fallible call between the writes) with neither `atomic` nor `compensate`; and a failure path that leaves an earlier writing step standing | a multi-write step with failure outcomes; PLAN060 treats the step as writing all or nothing, so its own failure leaves nothing to undo | the callee's writes are the caller's: a `Must`-called unit that commits, opens an independent scope or writes another store refutes the caller. Two `atomic` steps in a row are still two commits: a failure of the second needs `compensate` on the first | **PLAN063 refuted**: writes on two stores or two connections; a net write or `process.spawn` between the first and last store write; an explicit `commit` inside the scope; a write outside the scope; a `try` that swallows between writes (T1-T3) |
| `compensate S;` | **PLAN060**: any path (failure terminal, `propagate`, or a fault edge under the governing `on_fault`) that ends after this step's write with the write neither undone nor inside the failed `atomic` step | failing after the step; sequences across stores or nodes that no transaction covers | `S` joins `R`, so `S` must be `idempotent` (PLAN061); every failure path after the step runs `S` before its terminal, in every scenario that uses the step and every arm added later: **derived, not written** (8.5); a path on which `S` cannot run (`propagate` with no handler) is rejected | **PLAN061**: `S` not a `{ ok }` system step of the same system, or with its own `compensate`. **PLAN063 refuted**: the impl of `S` has no write on a store the step writes, or the node of `S` has no grant for it. Proven is never available: an item `for compensate` is always owed |
| `within Q` | **PLAN062** `plan-deadline`, reason `unbounded-step`: a step whose impl reaches a `net` or `store` use (or undecided) and that lies on a path with a deadline: a `bound latency` claim on the scenario or goal, a `retry ... within T`, an `on_fault ... within T` | lying on a deadline path; being the target of `retry ... within T`; counting towards a `bound` claim (the implicit `bound latency STEP <= Q`, D158) | (model) callers inherit the sum: `T >= max x Q` on a retry; the scenario's bound is at least the sum of `within` on each path; `within` gives the step the variant `timeout` (8.5), so MDL022 asks every scenario for its arm. (code) a `Must`-called unit bound to a step with a larger `within`, or with none while it reaches a `net` use, refutes the caller | **PLAN063 refuted**: a `net` or `store` use with no timeout argument where the callee row says the default is "none"; a timeout or `sleep` literal that folds above `Q`; a repeat construct whose `max x timeout` folds above `Q` |
| `critical;` | nothing is rejected for lacking it (it is a tier, and the derived list of ES 5 cannot be lowered). It has teeth by what it **forbids beneath it** | - | to the owners ES 5 names, plus the **need pairs** of section 9 and nothing else: never to a callee, a helper or an unrelated step | under a critical obligation: `verified_by sorry` and a derived sorry are Errors at every gate, not only release; an item resting on a `link` or `double` assumption is VMOD022; a certificate `proven on assumptions` is not a kind; `accept` cannot discharge an undecided verdict; removing a written `critical;` or re-levelling its owner is listed in the demotion report and is an Error at release without a `decision` that `decides` the owner |

Both directions are needed for teeth. Without the first column a keyword is `noexcept` (omit it and nothing happens). Without the last it is a wish (write it and nothing checks). A keyword nothing requires is reported, as Rust reports an unused `mut`: **PLAN065 `plan-keyword-unneeded`** (renamed from `plan-fact-unneeded`, section 12; Unresolved, not gating): the step is in no `R`, has one write and no failure path, or lies on no deadline path. It keeps the words meaningful and is the one place the author may want to answer "kept on purpose".

### 8.1 Violation messages

Every message names the keyword, the construct that needs it, and the two ways out (add the keyword and meet its code rule, or remove the construct).

```
error PLAN016 scenario withdraw: `retry max 2 within 15 s` repeats step `system.sends_payout`, which is not `idempotent`
  repeated by   bank.grmb:197  timeout => retry max 2 within 15 s else ...
  fix           declare `step system.sends_payout ... idempotent` (its impl api/payout.py::send must then pass the code check),
                or replace the retry with a terminal

error PLAN064 impl system.posts_deposit: the code repeats a write, but the step is not `idempotent`
  repeat        api/ledger/deposit.py:12  @retry(stop=stop_after_attempt(3))
  write         api/ledger/deposit.py:19  UPDATE account SET balance = balance + %s   [store.write(ledger) op=update]

error PLAN063 impl system.moves_funds: declared `atomic`, refuted by the code (write-outside-scope)
  scope         api/ledger/transfer.py:31  with transaction.atomic():
  outside       api/ledger/transfer.py:38  UPDATE account ... (credit)   after the scope closed
  fix           move the write inside the scope, or drop `atomic` and add `compensate` (PLAN060 will then check every failure path)

error PLAN060 scenario withdraw: path `debits.ok -> sends_payout fault(killed) -> propagate` leaves the write of `system.debits` standing
  write         api/ledger/withdraw.py::debit  [store.write(ledger)]
  declared      step system.debits ... { compensate system.refunds; }   but `on_fault propagate` has no handler in which `system.refunds` can run

error PLAN069 scenario settlement: the `duplicate` arm of `system.records_settlement` runs a writing step
  arm           bank.grmb:203  duplicate => system.posts_deposit -> end ok
  fix           `duplicate` means this delivery was already handled: end the arm (`duplicate => end ok` is the default and need not be written)

error PLAN062 step system.sends_payout reaches the network on a deadline path and has no `within`
  deadline      bank.grmb:197  retry max 2 within 15 s
  net use       api/payout.py:22  requests.post(...)   [net.connect(payments.example) effect=write]

error PLAN006 impl system.reads_statement: `idempotent` is undecided and no evidence is cited
  not proven    P4 decorator   api/ledger/statement.py:8  @audit  (api/audit.py::audit is not resolved as pure)
  owed          one test that enters at api/ledger/statement.py::read_statement, cited `for idempotent`
```

### 8.2 The bank: each keyword rejecting a real change

All against the model of SP 7.1 and the code facts of SP 7.2.

| # | Change | Keyword | Finding |
|---|---|---|---|
| 1 | The payment network starts redelivering webhooks, so `node paynet` gains `offers delivery = at_least_once;`. `records_settlement` was rewritten last month from `INSERT ... ON CONFLICT (settlement_id) DO NOTHING` to `UPDATE account SET balance = balance + %s` | `idempotent` | the step is in `R` and carries the word, so PLAN016 is quiet; the code check finds an unguarded `update` that reads its own column with no key: **PLAN063** `non-keyed-write`. Had the word been deleted to quiet it: **PLAN016** |
| 2 | A developer adds `@retry(stop=stop_after_attempt(3))` to `post_deposit` to ride out deadlocks, after someone removed `idempotent` from `posts_deposit` as "obviously fine" | `idempotent` | **PLAN064**: code repeats a write the model does not declare repeatable |
| 3 | `move_funds` is refactored: the credit `UPDATE` moves below the `with transaction.atomic():` block "to shorten the lock" | `atomic` | **PLAN063** `write-outside-scope`. Deleting `atomic` instead gives **PLAN060**: two writes and an `insufficient` outcome with no compensation |
| 4 | A fraud check is added to `withdraw`: `ok => system.screens => { ok => system.sends_payout ...; flagged => end err(flagged); }` after `debits` | `compensate` | no finding: `refunds` is **derived** on the `flagged` path before its terminal (8.5) and `explain plan` prints it. The author of the arm did not have to know `debits` was compensated; the keyword made the unsafe path unwritable. Had the scenario been `on_fault propagate` with the screen step faulting: **PLAN060** |
| 5 | `refund` is changed to enqueue a "refund later" task and return | `compensate` | **PLAN063** `compensation-writes-nothing`: no write on `ledger` in its reach. (With a `link` to the worker, the write is reached on an assumption and the `for compensate` item must cross it) |
| 6 | `send` drops `timeout=config.PAYOUT_TIMEOUT` during an HTTP client migration | `within` | **PLAN063** `no-timeout` under `within 5 s`. Deleting `within 5 s` instead gives **PLAN062**: a network step on the `retry ... within 15 s` path with no bound |
| 7 | `retry max 2 within 15 s` becomes `retry max 5 within 15 s` | `within` | **PLAN062**: `15 s < 5 x 5 s`; the caller inherited the step's budget |
| 8 | `test_total_is_conserved` starts failing intermittently and is marked `@pytest.mark.skip`; goal `transfer` is `critical;` | `critical` | derived sorry under a critical owner: **Error at every gate**, not PLAN015 Warn. It is bound to the test: the finding names `tests/e2e/test_transfer.py::test_total_is_conserved` and the skip marker's reason, and it disappears with no model edit when the marker is removed (EF 7). Deleting `critical;` appears in the demotion report and fails release without a `decision` |

### 8.3 What changes if you delete the keyword

| Deleted from | Model consequence | Code consequence | Net |
|---|---|---|---|
| `idempotent` on `sends_payout` | PLAN016 (the `timeout => retry` arm) | none needed | Error; the only fixes are the word or removing the retry |
| `idempotent` on `posts_interest` | PLAN016 (`on_fault retry`) | - | Error |
| `idempotent` on `refunds` | PLAN061 (a compensation must be idempotent) | - | Error |
| `idempotent` on `moves_funds` | PLAN016 (the system policy is `on_fault restart`, slice 9) | PLAN064 if the code retries | Error after slice 9; before it, silent: today's gap (EF 9(d) 4) |
| `idempotent` on `reads_statement` | PLAN016 after slice 9, as above | - | under a policy with no repeat this is the PLAN065 case: the word was not needed |
| `atomic` on `moves_funds` | PLAN060: two writes and non-`ok` outcomes | - | Error |
| `atomic` on `debits` (one write) | none | none | nothing: PLAN065 says so while it is present. Correct: one non-looped write is atomic by construction (after slice 6; before it the item is owed) |
| `compensate system.refunds` on `debits` | PLAN060 on both failure paths of `withdraw` | - | Error |
| `within 5 s` on `sends_payout` | PLAN062 `plan-deadline` (reason `unbounded-step`); the retry's `within 15 s` has nothing to sum | - | Error |
| `critical;` on goal `transfer` | demotion report; release Error without a `decision`; the scenario's obligations fall to one kind | - | visible and gated at release, silent locally |

Every row but two is an Error on the model alone, with no test in the loop. The two that are not are the cases where the keyword promised nothing anyone relied on, and PLAN065 names them.

### 8.4 Rules

| Rule | Change | Class |
|---|---|---|
| PLAN016 | repeated set widened to `R` (slice 9); unknown repeat is a repeat | A |
| PLAN060 | adds the within-step case (two writes, a failure outcome); fault edges are failure paths; "writes" unknown counts as writes | A, with B |
| PLAN061, PLAN062 | as SP 6; PLAN062 `plan-deadline` gains the reason `unbounded-step` | A, with B |
| PLAN063 | reasons: `non-keyed-write`, `key-not-stable`, `calls-non-idempotent`, `write-outside-scope`, `two-stores`, `effect-inside-scope`, `commit-inside-scope`, `compensation-writes-nothing`, `no-timeout`, `timeout-exceeds`, `callee-budget-exceeds`, `boundary-bypassed`. Fires only on a `Must` witness | B |
| PLAN064 `plan-repeat-in-code` (new) | a repeat construct around a write in the impl of a step without `idempotent` | B |
| PLAN065 `plan-keyword-unneeded` (new) | a step keyword nothing in the model or code requires; Unresolved, never gating | A |
| PLAN069 `plan-duplicate-arm-writes` (new) | a written `duplicate` arm runs a writing step, retries, or ends `err` | A, with B for "writes" |
| PLAN070 `plan-check-unit-unclear` (new) | a boundary with no `via` has zero or several candidate check units; or a `via` unit is not in the higher-trust node | B |
| MDL022 | unchanged; its message names the keyword a derived variant came from | A |
| PLAN006 | an undecided verdict with no counting item; the message lists the Unresolved premises of the certificate | C |

PLAN064, PLAN065, PLAN069 and PLAN070 were checked unused in the code and in the design pages (PLAN066-068 are CC's); VMOD021's keyword-specific reasons (`fault-before-first-write`, `different-arguments`, ...) are not introduced, and SP's `store-double` is retired: a test-defined store double is judged by the general defeaters `double-undeclared` and `double-unverified` against the declared `double` model item (EF 6.2), for every obligation and not only for the step keywords.

### 8.5 Derived variants and arms: the keyword writes the structure, the author writes the body

**Decided:** a special step must have the arm its keyword implies. Under the no-ceremony rule the author does not restate what the tool can derive: the **variant** is derived from the keyword, MDL022 (which exists) then demands an arm in every scenario that runs the step, and where exactly one arm body is correct the arm is derived too. Writing a derived variant or arm by hand is allowed and changes nothing.

| Source | Derived | What the author writes | Why this much and no more |
|---|---|---|---|
| `within Q`; or the impl has a `Must` `net` use | variant `timeout` on the step | the **arm body**, in every scenario (MDL022). No default: retry, undo-and-fail and "show pending" are all legitimate, so a default would be a guess | an overrun with no variant is silent (was PLAN062's first clause; SP open decision 3 is answered: the name is `timeout`) |
| the step consumes a flow whose source `offers delivery = at_least_once` | variant `duplicate`, and the arm `duplicate => end ok` | nothing. A written arm may read and show, and may not write, retry or fail (PLAN069) | a redelivery of handled work has one correct continuation: acknowledge. The variant must exist so the outcome map (PLAN041) makes the code say where it detects the repeat |
| `exclusive`, proven by an optimistic shape (CC 4.1) | variant `conflict` | the arm body (retry needs `idempotent`, PLAN016) | CC PLAN067 (a), restated as a derivation |
| `compensate S;` | `S` before the terminal of every failure path that follows the step's `ok`, most recent step first when several are compensated | nothing; an explicit `S` on a path is kept and not doubled | one position and one order are correct. PLAN060 remains for a path where `S` cannot run, and for a step with neither `atomic` nor `compensate` |
| `atomic` | nothing | nothing | an `atomic` step that fails left no write: its failure variants are whatever it already has, and the consequence is in PLAN060 (nothing to undo). A forced `aborted` arm would be ceremony |
| `idempotent` on a `retry` or `restart` path | nothing | nothing | the repeat must return the first run's variant (S4), so there is no new outcome; `duplicate` exists only where the caller cannot know it is repeating |

`grimble explain plan SCENARIO` prints each derived variant, arm and compensation with the line of the keyword it came from. A derived arm owes evidence like a written one (PLAN006 per pair): the `duplicate` pair is met by a test that delivers the same message twice, which is the idempotence test a consumer needed anyway.

## 9. `critical` is scoped: it follows need, not reach

**Decided.** `critical` raises the evidence an obligation needs from one kind to two. It bans nothing by itself: the Errors in section 8's table are what "two real kinds" means. It is a property of an **obligation** `(owner, target)`, never of a unit, a file or a node, so there is nothing for it to spread across.

### 9.1 Three sources

| Source | Rule |
|---|---|
| written | `critical;` on a named owner (ES 5's list). Raises that owner's own obligations and passes by ES 5's two inheritance steps, no further |
| derived | ES 5's list, unchanged. Its first row stays "a `retry` repeats a write": joining `R` through `restart` or at-least-once delivery requires the keyword and does **not** raise the tier (the system policy would otherwise mark every writing step) |
| need (new) | if scenario `S` is critical and `need(S, s, K)` holds, the obligation `K` on the impl of `s` that `S` uses is critical |

`need(S, s, K)` holds for a system step `s` on a chain of `S` (through `include`) and a keyword `K` when a class A rule reads `K` on `s` with a witness inside `S`: PLAN016 (a repeat construct of `S`, or the policy governing `S`, puts `s` in `R`, and `s` writes) for `idempotent`; PLAN060 (a failure path of `S` follows a write of `s`) for `atomic` or `compensate`; PLAN061 (`s` is the `compensate` target of a step of `S`) for `idempotent`; PLAN062 (`s` is on a deadline path of `S`) for `within`; CC PLAN066 and PLAN068 for `exclusive`. Operationally: delete `K` from `s`; `need` holds iff one of these rules then fires with `S` in its witness. It is a model computation (class A, with rule 2 for "writes"), the same one PLAN065 runs.

### 9.2 What stops it

1. **A keyword `S` does not need** stays normal: `within` on a step of a critical chain with no deadline path; `atomic` on a single-write step with no failure path after it.
2. **One hop.** A need pair passes nothing on: not to the impl's other obligations (its outcome pairs, its other keywords), not to other scenarios that run the step. An `impl ... for *` has one obligation per keyword, raised when any critical scenario needs it.
3. **Code is never marked.** A callee or helper owns no obligation, so it has no tier; it is in the certificate's scope `U` and in the test's reach, nothing more. A `Must`-called unit bound to another step makes that step carry the keyword (`calls-non-idempotent`), at that step's own tier.
4. **An included scenario's own arms and policy** are not raised; only the need pairs of its steps are.
5. **Never upward.** A critical impl or need pair does not raise its scenario, goal or node.
6. CC 6's "any `shared` item reached from a `critical;` owner" is replaced: a `shared` item is critical when written so, or when the span of a critical `exclusive` need pair accesses it.

### 9.3 A unit critical by itself, and `explain critical`

`impl system.moves_funds for * { critical; ... }` raises every obligation that impl owns (its outcome pairs at component level, and each keyword of its step) with no scenario involved; a `component_design` artifact marked `critical;` raises its own evidence. Neither passes down to callees nor up.

```
$ grimble explain critical system.moves_funds idempotent
critical  impl system.moves_funds for * / idempotent     needs 2 kinds of evidence, has 2 (test, property)
  because  scenario transfer is critical     bank.grmb:158  goal customer { transfer { critical; } }   (written; passed to the scenario that satisfies it)
  need     PLAN016 fires without the keyword bank.grmb:120  on_fault restart max 3 ...   repeats system.moves_funds, which writes ledger
  stops    system.shows_result (no keyword needed) | api/audit.py::write (a callee owns no obligation) | scenario deposit (not critical)
```

With no argument it lists every critical obligation grouped by source; an obligation absent from that list is not critical. For the bank this changes SP 7.2: `moves_funds` `idempotent` and `atomic` become critical (needed by `transfer`), and nothing else moves.

**9.4 Tests.** (1) a critical scenario raises exactly its need pairs: the bank yields `moves_funds` x {`idempotent`, `atomic`} and no other step obligation. (2) `shows_result` and every callee of `move_funds` have no line in `explain critical`. (3) adding a helper call inside `move_funds` changes no tier. (4) `within` on a step of a critical chain with no deadline path is normal; adding `bound latency` to the scenario raises it. (5) the `compensate` target of a step on a critical chain: its `idempotent` is critical, its outcome pair is not. (6) a second, non-critical scenario using the same `for *` impl: its arms stay normal while the shared keyword obligation is critical. (7) a written `critical;` on an impl raises that impl's obligations and not its scenario. (8) under `on_fault restart` alone, a writing step needs `idempotent` (PLAN016) at normal tier. (9) deleting `critical;` from the goal lowers exactly the pairs of (1) and appears in the demotion report. (10) property test: adding a `Calls` edge never changes the set of critical obligations; adding a step to a non-critical scenario never does.

## 10. Bindings: infer with one candidate, write with none or several

Decision 5, as refined by the owner: **implicit is fine except where there is ambiguity.** A binding is inferred when exactly one candidate exists; it is written when there are none or several, or when a wrong guess would pass silently. Every inferred binding is printed by `explain`. Each place in SP, CC and this page where a binding is inferred, checked against that rule:

| Binding | Inferred when | Written when | Change |
|---|---|---|---|
| a boundary's check unit (B1) | exactly one unit of the higher-trust node has a `Must` use of a pack `verifier` row (`jwt.decode`, `hmac.compare_digest`, a session-middleware row) on a path from the flow's consumer units | none or several: PLAN070 asks for `boundary ... when "..." via "api/auth.py::verify_session";` | **new**: was unbound (the predicate is a string) |
| the idempotency key (S3) | one input field flows to the conflict target or key slot; with several valid keys any one proves, and the one used is printed | never: no field found is "outside the shape", so a test | print it |
| the store an `atomic` scope covers (T1) | all writes are on one store | never: two stores is a refutation, not an ambiguity | print it |
| the flow a step consumes (for `R`, `duplicate`) | the impl's handler matches a flow's `consumer` selector; with several flows the step is in `R` if any is at-least-once (rule 2) | never | print it |
| the discipline that proves `exclusive` (CC 4.1) | any accepted shape or guard | never | print it |
| a test's reach level (SP 5) | from what matched the entry; both a direct call and an affordance literal gives the lower level | never | print it |
| the overrun variant of `within`; the redelivery variant | always `timeout`; always `duplicate` | never | SP open decision 3 closed |

One word is added (`via`), and it is asked for only by PLAN070. Rejected as ceremony: `idempotent by key(F)`, `atomic in STORE`, `exclusive by D`, `consumes FLOW`: in each, any candidate that holds gives the same verdict, so naming one carries no consequence.

## 11. The pivot: a keyword forces a shape; tests only outside it

**What is decidable.** Rice's theorem: every non-trivial property of what a program *computes* is undecidable. "Twice equals once", "all or nothing", "undoes" and "ends within Q" are such properties, so no checker decides them for arbitrary code, and no call-graph criterion does either. The owner's candidate ("the step is reached more than once in the retried segment") is decidable, and is already here: it is `R` (PLAN016, on the model) and PLAN064 (on the code). It decides **who needs** the keyword, not whether the promise holds. Rice says nothing about the program *text*: "the body is one of these N shapes" is decidable, and "shape N implies the property" is proved once per shape, on paper, under premises (P1-P10, S1-S5, T1-T4) that are themselves checks on text answering Holds or Unresolved. So: **shape membership is decidable and sound, and not complete.** Correct code outside the list is not proven: a false reject, never a false hold. Three things no shape reaches: a foreign server's behaviour (S5, a named assumption), store-side code outside the repository (triggers, procedures: a stated limit), and "`S` undoes the step" (a relation between two units' values).

| Keyword | Structure forced in the model | Code shape accepted (closed list, inferred, printed) | Outside the shape |
|---|---|---|---|
| `idempotent` | required by `R`; `duplicate` for consumers (8.5); the key is a field of the step's input | **no write** (P1-P9). **Key first**: the first state-changing use is one statement that inserts the key with a conflict clause (`INSERT ... ON CONFLICT DO NOTHING`, `SETNX`, a conditional put); every other write is dominated by its "inserted" branch and commits in the same transaction scope; or the only write is a `net` use whose callee row has an idempotency-key slot fed by the field (S5). **Overwrite**: every write a keyed `set`, `upsert` or `delete` with S1, S2, P10 | a regular step to test: one ordinary item cited `for idempotent`, two kinds when critical |
| `atomic` | PLAN060 reads the step as all-or-nothing | one single-statement write outside any loop; or every write inside one transaction scope on one store and connection (T1-T4) | two stores, or an effect inside the scope: refuted, and no test rescues it (use `compensate`). Unknown engine or ORM flush: a regular test |
| `compensate S` | derived placement (8.5); `S` is `idempotent` and `{ ok }` (PLAN061) | necessary only: `S` writes a store the step writes | always a regular test `for compensate` |
| `within Q` | variant `timeout`; budget sums (PLAN062) | W1: the whole body under one total-deadline primitive folding to at most `Q`, expiry mapped to `timeout` | a per-call timeout absent or above `Q`: refuted. Otherwise a regular test |
| `exclusive` | variant `conflict` when optimistic | CC 4.1: one conditional statement, or the span inside one guard region | `for exclusive` evidence (CC 6) |

**Consequences.** (a) No grammar: the shape is inferred and `explain proof` prints it (`idempotent: key first on transfer_id, api/ledger/transfer.py:14`). (b) Slices 5-7 become recognisers of these lists; slice 1's certificate still gates every `proven`, and section 6 stands. (c) Corpus: K07-K10 and K25 keep their verdict and are now simply outside the shape; K27-K29 are near-misses of "key first" and W1; each `may/` twin is one accepted shape. (d) The two-call rule of the unmerged `evidence.rs` is **not merged**: outside the shape `idempotent` is a regular step to test, judged by the general defeaters of EF 8.1, as `atomic`, `compensate` and `within` already are. (e) `status` counts each keyword as held by shape, by test or unmet. The shape is the quiet path, which is the code-quality pressure asked for, without forbidding honest code that cannot fit.

**Recommendation: adopt.** It gives the keywords a decidable consequence in code as well as in the model, removes most step-property tests (the bank owes none for `debits`, `refunds`, `records_settlement` once written key first or as one conditional `UPDATE`), and costs no soundness: every way it can be wrong is a premise in the certificate. Its price is false rejects, paid in ordinary tests.

## 12. Words: the Haiku litmus

The repository does not define the litmus; the coordinator ran it and defined it so: **blind**, a small model given only the word and a usage hint states its meaning; **reverse**, given only the concept it proposes names. A word passes when both agree with the design.

| Word | Blind | Reverse | Action |
|---|---|---|---|
| `idempotent`, `atomic`, `compensate`, `propagate`, `accept`, `exempt`, `decision`, `assumed`, `verified_by` | pass | pass (`verified_by`: `evidence`, `backed_by` proposed) | keep |
| `critical` | pass, plus a wrong extra: "disallows waivers" | pass (best proposal) | keep; its doc line and every message say "needs two kinds of evidence" (9, `explain critical`), never "no waivers" |
| `within` | pass | weak (`deadline`, `timeout` first) | keep: `timeout` is the variant it derives, and it already reads right in `retry ... within T` |
| `exclusive` | roughly right | pass | keep; the doc line must say "the step's read-to-write span is one critical section" |
| `shared` | pass | weak (`guarded` first) | keep `shared`: its disciplines include `immutable` and `confined`, which guard nothing; `guarded x : immutable` reads wrong |
| `via` | pass | weak (`enforced_by`, `checked_by` first) | keep `via`: B1 is literally a goes-through check, grants already use `via` in that sense, and `enforced_by` beside `verified_by` in one boundary invites swapping them. Doc line: "every path across this boundary goes through this unit" |
| `link` | weak (read as the channel) | weak (`bridge`) | keep (owner's word); LK's doc line must say "declares a connection the tool cannot see" |
| `offers`/`needs`, `dimension`, `on_fault`; `sorry` | pass | runner-up or name differs; `sorry` fails (`owed`, `todo`) | keep (`sorry` is D180) |
| reach levels `component`, `subsystem` | - | `unit`, `integration` proposed | keep; gloss once as "component (unit-test level), subsystem (integration-test level)" |
| new here: variants `timeout`, `duplicate`, `conflict`; `pure` row; `explain critical`; `plan-duplicate-arm-writes`, `plan-check-unit-unclear`; "proven on assumptions", "repeated set", "check unit" | **not polled** | **not polled** | predicted to pass (each is the common name of its concept); poll before slice 10 |
| `plan-fact-unneeded` (PLAN065), `plan-fact-refuted` (PLAN063) [old spellings] | predicted fail: "fact" does not say "step keyword" | - | PLAN065 renamed `plan-keyword-unneeded` here; `plan-keyword-refuted` proposed to SP, which owns PLAN063 |

## 13. Decisions

**Answered by the owner** (the six questions of the first draft). (1) Downgrade positive class B verdicts now: yes (section 6). (2) An external callee with no row: unknown, fails closed, with `pure` rows (section 3, slice 3). (3) `restart` and at-least-once consumers join `R`: yes, and the implied arms are required (8, 8.5, slices 9-10). (4) `critical` and step keywords: scoped by need, never by reach (section 9, slice 11). (5) A boundary names its check unit: inferred with one candidate, `via` otherwise (section 10, slice 12). (6) The two-call rule: not merged; a code-level shape where decidable, otherwise a regular test (section 11).

**Remaining.**
1. **Derived compensation** (8.5): `S` is inserted on failure paths instead of being required in each arm. This changes SP 3.3 and the commonest PLAN060 case. Recommended yes; no = keep PLAN060 and print the missing `S` as the fix.
2. **`timeout` for every step with a `Must` network use**, with or without `within`: one arm per network step per scenario on adoption. Recommended yes; no = only with `within`.
3. **A timeout on a writing step that is not `atomic` leaves its effect unknown** (the payout may have been sent, and the bank's `else system.refunds` then refunds a paid payout). Should the `timeout` arm have to reach a definite outcome (a retry to `ok` or `rejected`, or a query step) before a compensation runs? Not designed here.
4. **Adopt the pivot** (section 11) as the plan for slices 5-7. Recommended yes.
5. **Critical through `include`** (9.2 item 4): an included scenario's own arms are not raised. Confirm, or raise them as part of the chain.
6. **`verifier` rows**: check-unit inference needs them in a pack; until they exist every boundary gets PLAN070 and needs `via`. Also owed: polls for the unpolled words of section 12, and the PLAN063 rename.
