# Concurrency: overlap is the default, and the words that remove it are checked

> **Status:** draft | **Owner:** grimble | **Decisions:** see "Decisions recorded 2026-12-15" below | **Audience:** contributor | **Implementation:** planned

One purpose: say how a `.grmb` model and the code facts behind it catch concurrency bugs (threads, async, tasks, redelivery) in Rust, Python, TypeScript/JS, C#, Java and Go, which of them can be decided statically, which need evidence, and which are out of reach. It builds on [step-properties.md](step-properties.md) (SP: `idempotent`, `atomic`, `compensate`, `within`, three verdicts, the `store.read`/`store.write` atoms), [evidence-foundations.md](evidence-foundations.md) (EF: defeaters, `judge(Facts)`, `sorry`/`assumed`/`accept`), [links.md](links.md) (LK: one hop table, ports, sync and async mechanisms), [capabilities.md](capabilities.md) (CAP: atoms, slots, the extraction ladder, `forbid`), [distributed-stacks.md](distributed-stacks.md) (DS: `dimension`/`offers`/`needs`, GUAR001-004) and [reach-rules.md](reach-rules.md) (RR). A proposal; it changes no other page. Examples extend the bank of SP 7. Ids were checked against the code and the docs: `PLAN066`-`PLAN068` and the family `RACE` are unused (`PLAN064` and `PLAN065` are claimed by [code-proofs.md](code-proofs.md), CP, whose proof certificate section 5.3 reuses); `CONC001` is taken (frob-check's bucket for external linter findings, section 9).

> **Overridden in part by CP, by owner decision.** Where the two differ, CP holds: "proven by shape" and "proven by guard" are "evidence required" until CP's certificate slices land (CP 6); PLAN065 is named `plan-keyword-unneeded` and CP also claims PLAN069 and PLAN070 (CP 8.4); the `conflict` variant of PLAN067 (a) is derived, as `timeout` and `duplicate` are (CP 8.5); a `shared` item is not critical by being reached from a critical owner (section 6 below; CP 9.2); the word verdicts for `shared`, `exclusive` and `via` are in CP 12.

## Decisions recorded 2026-12-15

The seven open decisions of section 12, decided by the coordinator under the owner's delegation ("take a look and go ahead"). Each is the option the page recommended, so the body stands as written.

| # | Decision | Answer |
|---|---|---|
| 1 | The word for the step fact | **A**: reuse `exclusive` |
| 2 | `shared` as a node clause | **Yes** |
| 3 | No `reentrant` | **Yes**: an overlapping repeat needs `idempotent` and `exclusive` (PLAN068) |
| 4 | No `cancellable` | **Yes**: cancellation is a fault at a suspension point (4.3) |
| 5 | Parallel steps | **A**: fork/join is deferred; a spawn or join over units bound to two steps is Unresolved `parallel-steps` and fails closed |
| 6 | Default overlap for every system step | **Yes**, with a baseline (`frob-baseline.toml`) for adoption |
| 7 | Race detectors | **A**: a run condition on the frob event, not an evidence kind |

## 1. Verdict in one page

A concurrency bug is one fact: **two activities overlap on one piece of state, and the result depends on the interleaving**. So the design needs three things and no more: what the state is, what may overlap, and what discipline makes the overlap harmless.

1. **Overlap is the default and is never written.** Every system step may run at the same time as every other system step and as a second execution of itself. There is no `concurrent` marker, as Rust has no `shared` marker: the hazard is the default and the words remove it. This is the fail-closed reading of "unknown".
2. **Two words carry teeth.** `shared` (new, a node clause) names in-process mutable state and its access discipline. `exclusive` (an existing planning word, in a new position: a step fact) says the step's read-to-write span is one critical section. Without `shared`, contended state is rejected; without `exclusive`, a read-then-write step is rejected. With them the code must prove the discipline or evidence is owed, and the requirement travels to callers (section 3.4).
3. **Everything else is existing machinery**: store disciplines are DS dimensions (`isolation`, `versioning`, `instances`: pack rows), task spawning and bounds are slots of the CAP `thread` atom judged by `may`/`forbid`, queue hops are LK links, cancellation is a fault at a suspension point judged by SP's `atomic`, and overlapping duplicates are `idempotent` plus `exclusive`. `reentrant`, `cancellable` and scenario fork/join are considered and rejected or deferred (3.5).
4. **A static proof here is only as good as its premises**, so every *proven* verdict carries a premises certificate (5.3); one Unresolved premise voids it and the obligation falls back to evidence or `sorry`.

**Count.** +1 clause (`shared`), +1 step fact (`exclusive`, no new token), +1 `for` target, 0 items, 0 claim forms. 3 PLAN rules, 8 RACE rules, 4 widened rules.

## 2. Taxonomy: what can be caught, and how

Tractability: **S** decided statically from facts of section 5 with nothing written; **S+** decided once the state or span is declared (`shared`, `exclusive`, an `offers`); **E** evidence only (class C); **O** out of reach, stated in section 10. Frequency is a judgement, anchored on the published bug studies (Lu et al. 2008 for threaded programs: atomicity and order violations are the large majority of non-deadlock bugs; later studies of Node.js and of cloud systems find the same two shapes across `await` and across messages), not a measurement of this repository. Rows are ordered by frequency, then by tractability.

| # | Bug | Freq | Tract | Caught by | What stays undecided or out |
|---|---|---|---|---|---|
| 1 | Check-then-act / TOCTOU on a store or field (double spend, duplicate signup) | very high | S+ | PLAN066; `exclusive` refuted (PLAN063) | a span that crosses an unresolved callee |
| 2 | Lost update: read-modify-write of a row or field | very high | S+ | PLAN066, PLAN063, PLAN067 | ORM writes whose column set is not extracted |
| 3 | Double processing under at-least-once delivery, hedges, double submit | very high | S+ / E | PLAN068 (model), then `idempotent` and `exclusive` verdicts | the dedupe race itself when the code check is undecided: E |
| 4 | Fire-and-forget: a dropped future or detached task that does real work | high | S | RACE006 | a handle stored in a container nobody drains |
| 5 | Unawaited coroutine / floating promise | high | S | RACE006 | a callee whose async-ness is unknown (library, untyped JS) |
| 6 | Blocking call in async context; event-loop starvation by I/O | high | S | RACE004 | CPU-bound starvation (no atom marks it): O |
| 7 | Lock held across `await` or across a remote call | high | S | RACE003 | a guard the adapter cannot scope (manual `acquire`/`release` on separate paths) |
| 8 | Missing timeout or cancellation propagation | high | S | SP `within` (timeouts), RACE007 (context, token, signal) | a deadline carried in a struct field |
| 9 | Async cancellation leaving partial state | high | S+ | `atomic` refuted or undecided with suspension points (4.3) | cancel-safety of a single library future (`select!` on a partial read): O |
| 10 | Unbounded task, thread, queue or retry growth | medium | S | RACE008 | a bound that is a runtime value: Unresolved |
| 11 | Shared mutable globals and singletons | medium | S+ | RACE001, RACE002 | state reached through reflection or FFI: premise Q2 |
| 12 | Data race on shared mutable state (fields, captured variables) | medium (low in Rust: the compiler decides it) | S+ | RACE001, RACE002 | aliasing beyond one resolved symbol: undecided, never a pass |
| 13 | Non-thread-safe type crossing threads (the `Send`/`Sync` analog) | medium | S | RACE001 reason `unsafe-type` | a type with no row in the pack table: undecided |
| 14 | Distributed lost update (no optimistic lock or version) | medium | S+ | PLAN063 `write-not-conditional`, GUAR002 slot `version` | whether the engine honours the condition under partition: O |
| 15 | Deadlock by lock order | medium | S (static lock classes) / E | RACE005 | two locks of one class chosen at run time (`lock[a]`, `lock[b]`): undecided; database deadlocks: O |
| 16 | Ordering assumptions (message order, "A finished before B") | medium | S+ / E | DS `needs ordering` (GUAR001/002); LK `asserts-before-hop` | in-process order between two tasks: E |
| 17 | Atomics misuse | low | S (compound use) / O | RACE002 reason `atomics-compound` (load then store) | memory orderings, ABA, lock-free algorithm correctness: O |

The split is the plan: rows 4-8 and 10 need **no model word** and ship first; rows 1-3, 9, 11-14 need the two words; rows 15-17 are partial by nature.

## 3. Model vocabulary

### 3.1 Grammar

```
step_fact  = "idempotent" | "atomic" | "exclusive" ;                  (* SP's production, one alternative added *)
node_cl    = ... | "shared" name "=" selector ":" discipline ( ";" | "{" { verified_by } "}" ) ;
discipline = ident [ "(" selector ")" ] ;                             (* a pack row, never a keyword *)
obligation = ... | "exclusive" ;                                      (* the `for` target of verified_by *)
```

Disciplines are pack rows in the table that holds callee rows, so a new runtime costs rows, not grammar:

| Discipline | Promise | Decided by |
|---|---|---|
| `lock(G)` | every access happens while guard `G` is held | lockset at each access site contains `G` (5.2) |
| `atomics` | the item is an atomic type and every access is one atomic operation | type row, operation row; a load followed by a dependent store is `atomics-compound` (named `atomics` because `atomic` is SP's step fact) |
| `immutable` | no write after initialisation | every write site is in the item's initialiser or reached only from module or constructor init |
| `confined(U)` | only unit `U` and its callees touch it; others send it messages (actor, owner task, UI thread) | every access site is reached only from `U`'s context; a second context is refuted |
| store disciplines | `offers isolation = serializable;`, `offers versioning = row;`, `offers instances = 1;` on the node (DS dimensions, pack `dist-effects`) | GUAR001-003 as DS; no `shared` clause for a store: the store node already names the state |

### 3.2 What may overlap (derived, never written)

- A **context root** is a unit bound by a realization of kind `api`, `handler`, `topic`, `isr`, `driver`, or a `timer` actor's handler (each is **many**: it overlaps itself), or the target unit of a spawn site (5.1). A unit's contexts are the roots that reach it over Must or May edges, links included (overlap is a negative consumer in LK's sense: an extra edge only loses a proof).
- A state item is **contended** when a unit that writes it has a `many` root or two roots, or a second unit in another context reads or writes it.
- Two steps **conflict** on a state item when both reach an access to it and at least one writes. A step conflicts with itself when its entry root is `many`.
- **Narrowing is by proof, not by word.** A node that carries `forbid thread;` on a cooperative runtime (JS, Python asyncio) overlaps only at suspension points, so a span with no suspension point inside it is serial there (premise Q5). A store offering `instances = 1` bound by `config` (GUAR003) makes a process-local guard meaningful for a store (Q6). A queue consumer with one partition and `concurrency: 1` in committed config is serial for that topic.

### 3.3 Teeth

| Word | Rejected without it | Enables | Checked once written |
|---|---|---|---|
| `shared NAME = SEL : D;` on a node | **RACE001**: a non-local mutable item that is contended and undeclared. Not owed, with nothing written: an item whose writes are all init-time (derived `immutable`), an item used from one context, any item on a serial node per 3.2, safe Rust without interior statics (the compiler is the proof, Q7) | mutation of state reachable from several contexts; a `static` item per access-proven item | **RACE002**: an access outside the discipline. Undecided discipline: evidence owed on the clause's body (PLAN006) |
| `exclusive` on a step | **PLAN066**: the step reads a state item and writes it (or a later step in an arm of its outcome writes it) while a conflicting writer exists | the read-then-write shape; one `static` item when proven | code verdict of 4.1; **PLAN063** when refuted; **PLAN067** for its shape; `for exclusive` evidence when undecided |
| deleting either word | the rule on the left fires again | - | as SP 3.5: deletion is never an escape |

`exclusive` reuses the word of `one_of exclusive` with the same sense (no two at once, MDL034), so the lexer gains nothing (decision 1).

**PLAN067 `plan-exclusive-shape`.** (a) An `exclusive` step whose discipline is optimistic (a version or condition on the write, a serializable transaction that may abort) has no `conflict` variant: the loser would be silent, as `within` without `timeout` is in PLAN062. (b) An `exclusive` step proven only by a process-local guard writes a store with no `instances = 1` offer. (c) A `shared` item with `lock(G)` where `G` is itself not a resolved guard.

### 3.4 Propagation: how the requirement travels to callers

This is the `mut` and `Send` part: declaring changes what callers must do.

| Contagion | Rule | Stops at |
|---|---|---|
| **guard requirement** (like `&mut`) | a unit that touches a `lock(G)` item without acquiring `G` is not an error: it gains the derived effect `needs-guard(G)`, moved to each call site (the `deferred` verdict of CAP 4.4) | a caller that holds `G` around the call; reaching a context root without it is RACE002, with the path |
| **context** (like `Send`) | a value passed to or captured by a spawn site crosses a context: its type must have a thread-safe row, or be moved (no later use in the spawner), or be a declared `shared` item | RACE001 `unsafe-type` or `captured` at the spawn site |
| **conflict variant** | an optimistic `exclusive` step must declare `conflict` (PLAN067), so every scenario that uses it needs an arm for it (MDL022), and an arm that retries needs the step `idempotent` (PLAN016) | the scenario's `handle` or `fails with` |
| **suspension** | a unit that may suspend (it is async, or reaches a blocking atom) makes every caller a suspending unit | a spawn or offload boundary (`spawn_blocking`, `to_thread`, an executor) |
| **cancellation** | a unit with a cancellation parameter obliges its callees: each callee that accepts one must be passed it (RACE007) | a unit that reaches no `net`, `store` or `process.spawn` atom |
| **serial proof** | `forbid thread;` on a node makes any `thread(op="spawn")` use in its owned set CAP001, so the narrowing of 3.2 cannot rot silently | - |

### 3.5 Considered and not added

| Word | Why not |
|---|---|
| `reentrant` | it is the conjunction `idempotent exclusive`: `idempotent` covers a sequential repeat, `exclusive` covers the overlap of the dedupe check with its insert. A third word would have no rule of its own (PLAN068 already demands the pair) |
| `cancellable` | cancellation is a failure injected at a suspension point; `atomic` already promises all-or-nothing on failure. A marker would say "may be cancelled" and reject nothing: every async step may be |
| `concurrent { a; b }` / fork-join in a chain (open question 13) | a real gap (4.4), but it needs arms and error sets for two branches; deferred, and it fails closed meanwhile (decision 5) |
| `serial`, `threadsafe`, `guarded_by` as keywords | the first is derived (3.2); the second is the absence of RACE findings; the third is the `lock(G)` row |
| `async` on a step | a code fact (5.1); a model that restated it would drift |
| `detached` | a slot: `may thread(op="spawn", join="detached") at "..." because="..."` (5.1). Deny by default already gives it teeth |

## 4. Rules

### 4.1 `exclusive`: three verdicts (SP's rule: undecided fails closed)

The **span** is, per state item, from the first read whose value reaches the write (def-use; a condition guarding the write counts) to that write.

| Verdict | Condition | Result |
|---|---|---|
| proven by shape | the span is one store operation: `UPDATE ... SET c = c - :x WHERE ... AND c >= :x`, `INSERT ... ON CONFLICT`, `op` in `incr`, `upsert`; a compare-and-set; `fetch_add`. Or the write is conditional on what was read (`WHERE version = :v`, `ConditionExpression`, `If-Match`, `WATCH`/`MULTI`) and the unit maps "zero rows" to the `conflict` variant | automatic `static` item |
| proven by guard | the whole span lies inside one guard region of the item's discipline: a `lock(G)` region with no suspension point (RACE003), a transaction with `SELECT ... FOR UPDATE` on the read, or a transaction on a store that offers `isolation >= serializable` (GUAR001) | automatic `static` item, with a certificate (5.3) |
| refuted, PLAN063 | reason `span-unguarded` (a transaction below `repeatable_read` with no lock clause and an unconditional write); `write-not-conditional` (the written value derives from a read made in an earlier transaction, request or step); `suspension-in-span` on a cooperative node with no guard; `guard-process-local` (PLAN067 b) | Error, whatever evidence exists |
| undecided | an unresolved callee in the span, an ORM flush whose statements are not extracted, an unknown isolation level, a language with no guard facts | `for exclusive` evidence (section 6) or `verified_by sorry for exclusive ...` |

### 4.2 Rule table

| Rule | Class | Fires when | Unknown |
|---|---|---|---|
| PLAN066 `plan-check-then-act` | A, with B for reads and writes | 3.3; also when the read and the dependent write sit in two steps of one chain: an `exclusive` writer does not cover a read it did not make, so merge the steps or let the writer re-check (it then owns the refusal variant) | an impl with an unresolved callee has an unknown read set: Unresolved, required |
| PLAN067 `plan-exclusive-shape` | A | 3.3 (a)-(c) | - |
| PLAN068 `plan-overlapping-repeat` | A | a step that can be repeated **while the first execution still runs** lacks `idempotent` or `exclusive`: its source offers `delivery = at_least_once` with more than one consumer instance or a redelivery timeout; a `retry ... within T` or hedge shorter than the step's `within`; a `human` actor's submit step. PLAN016 keeps the sequential half | a source with no `delivery` offer is DS GUAR001 Unresolved |
| PLAN060, PLAN063 (SP, widened) | A / B | 4.3 | - |
| RACE001 `shared-undeclared` | B | 3.3; reasons `global`, `field`, `captured`, `unsafe-type` | context roots incomplete (Q3) or an access through `reflect`/`ffi`/`unsafe`: Unresolved, required |
| RACE002 `discipline-violated` | B | an access to a `shared` item outside its discipline at a context root; `atomics-compound`; a write after init to `immutable`; a second context on `confined` | a guard expression that does not resolve to one symbol: Unresolved |
| RACE003 `guard-across-suspension` | B | a guard region contains a suspension point and either the guard is a blocking (thread) lock or the suspended callee reaches `net.connect`, `process.spawn` or `clock(kind="sleep")`. An async lock held across a local await is what such a lock is for and is not reported | a guard released on a path the adapter cannot scope |
| RACE004 `blocking-in-async` | B | an async unit reaches, with no offload boundary between, a blocking row: a sync `net`, `fs`, `store` or `process.spawn` callee, `clock(kind="sleep")` in its blocking form, a sync-over-async wait (`.Result`, `.Wait()`, `block_on`, `run_until_complete`) | a callee with no vocabulary row is not blocking (stated limit, section 10) |
| RACE005 `lock-order` | B | a cycle in the acquire-while-holding graph over resolved guards | two guards of one class taken in one span (`locks[a]`, `locks[b]`): Unresolved unless the keys are ordered by a comparison the fold can see |
| RACE006 `task-dropped` | B | a call of a Must-resolved async unit, or a spawn site, whose handle is neither awaited, joined, returned, passed on nor stored in a joined or supervised set; and a `join="detached"` spawn whose target reaches a state-changing atom without a grant | callee async-ness unknown: Unresolved only when the result is discarded as a bare expression statement |
| RACE007 `cancel-not-propagated` | B | a unit with a cancellation parameter (`context.Context`, `CancellationToken`, `AbortSignal`) calls a callee that accepts one and passes a fresh root (`context.Background()`, `CancellationToken.None`) or nothing. For SP `within`: the timeout **abandons** instead of cancelling (`Promise.race`, `Task.WhenAny`, `select` on a timer) and the abandoned unit reaches a state-changing atom: PLAN063 `abandoned-on-timeout` | - |
| RACE008 `unbounded-growth` | B | a spawn site inside a loop or under a `many` root with no bound that folds (pool size, semaphore, `thread(count:)`); a queue or channel constructed with no capacity; a unit that publishes to a key it consumes (a requeue cycle in the hop table) with no attempt bound, or with a bound above the model's `retry max` | a bound from config is May; from the environment Unresolved (CAP008 shape) |

Decided findings take `accept RULE at=... owner=ID until=DATE because="..."`; Unresolved ones do not take a bare `accept` (EXC016, EF decision 10). The first exits are declarations that decide the finding: a grant with the slot left open, or a `shared` declaration. Otherwise the one wording of EF applies: an undecided verdict never passes by default; it is discharged by an ordinary direct counting test, by a written `verified_by sorry`, or by an `accept` that carries a `reason=` code and a live independent approval at its class's tier ([independent-approval.md](independent-approval.md) 4).

### 4.3 Cancellation and timeouts are faults at suspension points

A step is **cancellable in fact** when it or a step that calls it has `within`, when its entry's framework row cancels on disconnect (ASGI, tonic, ASP.NET `RequestAborted`), or under the ambient classes `interrupted` and `killed`. For such a step SP's `atomic` check gains one clause: **a suspension point between two write uses that are not inside one transaction scope refutes `atomic`** (PLAN063 `suspension-between-writes`); and PLAN060 treats the `timeout` arm as a failure path on which the step's own earlier write stands. Nothing new is written: the bug was always a missing `atomic` or `compensate`.

### 4.4 Parallel work inside an impl

A join of two tasks (`gather`, `Promise.all`, `join!`, `errgroup`) is ordinary code and needs nothing when both targets are unbound units. When a spawn or join site reaches units bound to **two different steps**, the model has no way to say they run together, and a sequential chain misses the case "B's write stands when A fails": the verdict is Unresolved `parallel-steps`, required (decision 5).

## 5. Code facts

### 5.1 What exists, and what each adapter must add

Checked against `crates/gob-symbols/src`. **Exists**: `CallSite` (caller, callee, receiver, line, text), the call graph with Must/May, `EdgeBasis` and `GapReason` (`Unbound`, `Dynamic`, `LocalValue`), the fold, `def_use.rs` block structure per language, `AttributeFact` (C#), `stdtypes.rs` (knows Rust `Mutex`/`RwLock`/`RefCell` as cells), `field_writes.rs` (C# only, lexical and name-based). **Does not exist**: any async fact (`python.rs`: "`async def` is a function like any other"; `MethodSig` has receiver kind, arity and return type only); the `thread` atom (specified in CAP 3.5, but `capvocab.rs` has rows for ten kinds and none is `thread`); `store.*` (SP slice 0); guard regions; non-local reads.

| Fact | Content | Reuses |
|---|---|---|
| `async` flag, `Suspend` sites | per unit: declared async; per site: an await, a yield to the scheduler, a blocking-row call | new on `SymbolRecord`/`CallSite` |
| `Spawn` sites | `thread` atom rows with slots `op` (`spawn`, `join`), `count`, and new `join` (`joined`, `supervised`, `detached`: from how def-use sees the handle used), `target` (the unit run) | CAP atom, grants, `forbid`; the target edge is an LK control-class derived link, so capabilities and taint follow it |
| `Guard` regions | acquisition site, guard identity (a resolved symbol, a class of symbols, or unknown), lexical extent, kind (blocking, async, transaction, store lock clause) | SP's transaction scopes are one kind |
| `StateAccess` | non-local read or write site and the symbol it touches; `store.read`/`store.write` uses with their order and the def-use tie between a read and a write | SP's "non-local write" fact plus the read side |
| channel and queue sites | constructor with `capacity` slot; send and receive as LK ports (mechanism `chan`, in-process, async) | LK 3.1 |
| type rows | `{ type, safety }` with safety one of `safe`, `unsafe`, `atomics`, and operation rows (`load`, `store`, `cas`, `fetch_add`) | pack data |
| cancellation parameters | a parameter whose type has a cancel row; whether each call passes it | `MethodSig` needs parameter type names |

| Language | Overlap model | Already decided by the toolchain | Main sites to extract | First rules that pay |
|---|---|---|---|---|
| Rust | parallel; async cooperative per task | data races in safe code (`Send`/`Sync`): RACE001/002 are proven under Q7 | `tokio::spawn`, `thread::spawn`, guard bindings and their scope, `.await`, `select!`, `unbounded_channel`, `static`/`OnceLock`/atomics | RACE003, RACE006, RACE008, `atomic` with suspension |
| Go | parallel, preemptive; no async colour (every call may suspend) | nothing | `go` statements, `mu.Lock()` with `defer mu.Unlock()`, `make(chan T, n)`, `sync.WaitGroup`, `errgroup`, `context.Context` first parameter, package-level `var`, closures over loop and outer variables | RACE007, RACE001, RACE008 |
| Java | parallel | nothing; `@GuardedBy` and `@ThreadSafe` are read as code facts that must agree with the model | `synchronized`, `Lock.lock()` in `try`/`finally`, executors (`newCachedThreadPool` is unbounded), `CompletableFuture`, `volatile`, static fields | RACE001/002, RACE005, RACE008 |
| C# | parallel plus async | `lock` across `await` (CS1996), unawaited call in async method (CS4014, a warning) | `lock`, `SemaphoreSlim`, `await`, `Task.Run`, `async void`, `.Result`/`.Wait()`, `CancellationToken`, `Interlocked`, static fields (the field-write graph exists) | RACE004, RACE006, RACE007 |
| Python | asyncio cooperative; threads parallel for I/O and, on free-threaded builds, for everything | nothing | `async def`, `await`, `create_task` (the reference must be kept), `threading.Lock`/`asyncio.Lock` in `with`, `run_in_executor`, `to_thread`, module globals, `Queue()` | RACE006, RACE004, PLAN066 |
| TypeScript/JS | cooperative per isolate; `worker_threads` are separate contexts | nothing (floating promises need a typed lint) | `async`, `await`, discarded promise expressions, `Promise.all` over an unbounded array, module-level `let` and `this` state written after an `await`, sync `fs`/`execSync` in handlers | RACE006, PLAN066 `suspension-in-span`, RACE004 |

### 5.2 The lockset walk

One pass, in the CAP walk's style: per unit, the set of guards held at each access site (lexical regions, plus the `needs-guard` effect deferred to callers, 3.4), intersected over the Must and May paths from each context root. Polarity follows LK 2: **a proof** (no race, span guarded, order acyclic) is a negative consumer, so May edges and every gap count against it; **a refutation** (PLAN063, RACE002 with a path) is a positive consumer and needs Must facts end to end. Everything between is undecided, and undecided never passes.

### 5.3 The premises certificate

The certificate is the object of [code-proofs.md](code-proofs.md) 3 (CP): `proven` exists only with a certificate whose premises all hold, printed by `grimble explain proof`. CP's P1-P10 apply unchanged, with scope `U` = the span's call closure (for `exclusive`) or every unit that reaches an access site (for a `shared` item); P3 and P4 (call-closed), P6 (not dynamic), P7 (detector-complete, here: the `thread` rows and the fact kinds of 5.1) and P9 (state-closed) do most of the work. Concurrency proofs add eight premises, each needed only by the proofs named in the last column:

| # | Premise | Holds when | If Unresolved, void is |
|---|---|---|---|
| Q1 | guard identity | the guard expression resolves to one symbol (or one declared class) | `lock(G)` proofs, RACE005 "acyclic" |
| Q2 | access sites are complete | no `reflect`, `ffi`, `unsafe` or `eval` use in the owning node that can reach the item; the item is not returned or stored as a mutable reference that escapes | every `shared` proof for the item; RACE001 "not contended" |
| Q3 | context roots are complete | a `thread` detector and entry rows exist for the language and framework (`no-detector` otherwise) | "one context", `confined`, derived `immutable` |
| Q4 | suspension points are complete | the adapter emits await sites; the blocking vocabulary is at the pinned pack version | "no suspension in span", RACE003/RACE004 clean, `atomic` under cancellation |
| Q5 | the runtime is cooperative and single-threaded | `forbid thread;` on the node and no `thread` use decided or undecided in its owned set | every "serial between awaits" narrowing |
| Q6 | one process | `offers instances = 1` with `config` agreeing (GUAR003) | a process-local guard over a store |
| Q7 | the compiler's proof stands (Rust) | no `unsafe` use in reach of the item, no `unsafe impl Send`/`Sync`, no `static mut` | RACE001/002 proven by the compiler |
| Q8 | the store offers the isolation the proof used | GUAR001-003 hold for the `isolation` or `versioning` offer | proven-by-guard through a transaction |

A voided proof is not a finding by itself: the verdict becomes undecided, the obligation stands, and the message names the premise and its first breaking site. A certificate is never something an author writes, and never something an `accept` restores.

## 6. Evidence

Kinds stay as they are; nothing is added to EF's set.

| Technique | Kind | Honestly shows | Does not show |
|---|---|---|---|
| overlap test: N executions of the bound unit started together (threads, `gather`, goroutines, `Promise.all`), joined, then a state read asserted (sum conserved, one row) | `test` | this invariant held on the schedules that happened | any schedule that did not happen; a pass is weak, a failure is real |
| schedule exploration: loom, shuttle, Coyote, jcstress, `fc.scheduler`, a deterministic simulation runtime | `property` (it quantifies over schedules as a property test does over inputs) | the invariant on every explored schedule up to the harness bound | schedules beyond the bound; code the harness does not instrument |
| stateful property test with parallel commands and a linearizability or model check | `property` | histories generated are explainable by a serial model | the same limits |
| partition and fault harness against a real cluster (Jepsen style) | `test`, with anchors at both ends (the client unit and the store literal) | the client's use of the engine under those faults | the engine in general; DS 5 item 3 stands |
| race detector (`go test -race`, TSan, Miri) | **not a kind: a run condition**. The frob event carries `detector=race` | no race was observed on executed paths | unexecuted paths; logical races (rows 1-3) |
| the code verdicts of section 4 | `static`, with a certificate | the shape or guard, under CP P1-P10 and Q1-Q8 | - |

**Which obligations.** `for exclusive` on an impl when the code verdict is undecided; a `shared` clause's body when its discipline is undecided; nothing for a proven verdict. **Derived critical**: an `exclusive` step that writes a store and is in PLAN068's repeated set, and any `shared` item reached from a `critical;` owner. Critical needs two kinds as everywhere, so a stress test alone never suffices: pair it with `static` or with schedule exploration, and (decision 7) its passing run event must carry `detector=race` where the language has one.

> See CP 9: criticality follows need, not reach. A `shared` item is critical when written so, or when the span of a critical `exclusive` step accesses it; "reached from a `critical;` owner" above no longer applies.

**Defeaters added to D** (EF 8.1), each three-valued, applying only to items cited `for exclusive` or on a `shared` clause:

| Defeater | Decided when |
|---|---|
| `not-overlapped` | the test's calls of the bound unit are sequential: no two are started through a spawn-vocabulary site or an exploration harness before the first is joined. A sequential test of an overlap claim is vacuous by construction |
| `sleep-synchronized` | the order between the overlapped calls, or between them and the assertion, is set by a `clock(kind="sleep")` use in test code instead of a join, barrier, latch, event or the harness. A sleep proves nothing on a loaded machine and hides the race on a fast one; the exit is to join |
| `asserts-before-join` | the assertion does not follow the join of every overlapped call (LK's `asserts-before-hop`, generalised) |
| `single-key` | every overlapped call uses a different key for the contended item (two transfers on disjoint accounts): nothing contends |

The provenance rules of EF 6 apply unchanged: an in-memory double of the store defeats an overlap item unless a `double` object covers it, and a critical obligation needs one item with no double.

## 7. Relationship to the existing properties and to delivery

| Existing | Relationship |
|---|---|
| `idempotent` | sequential repeat. Overlapping repeat is `idempotent` **and** `exclusive` (PLAN068). SP's "proven by shape" rows (keyed overwrite, `ON CONFLICT`) are also `exclusive` proven by shape; "idempotency key checked, then insert" is idempotent sequentially and a check-then-act under overlap: exactly the DS 5 item 7 limit, now a finding |
| `atomic` | all-or-nothing on failure (the A); `exclusive` is isolation (the I). They are independent: one transaction at `read_committed` is `atomic` and not `exclusive`. `atomic` gains suspension points (4.3) |
| `compensate` | a compensation overlaps the original's late completion when the original was abandoned on timeout: RACE007/PLAN063 `abandoned-on-timeout` is what makes `debit` then `refund` sound |
| `within` | bounds waiting, including waiting for a guard; a step that is `exclusive` by a blocking guard and has no `within` cannot bound its callers (PLAN062 reads it as an unbounded step on the path) |
| `on_fault retry` (state kept) | a repeat that may overlap the faulted execution's survivors: its steps enter PLAN068. `restart` (state lost) clears in-process `shared` items but not stores: EF gap 4 is decided the same way for both |
| DS `delivery = at_least_once` | consumer must be `idempotent` (PLAN016) and, with redelivery during processing, `exclusive` (PLAN068) |
| DS `ordering` | `needs ordering >= per_key` plus the `key` slot (GUAR002). A consumer that assumes order without the `needs` is invisible: stated limit |
| DS `consistency`, new `isolation`, `versioning` | the store side of every discipline. `exclusive` proven through a store is only as strong as the offer (Q8); an `exclusive` step over a store offering eventual consistency with no `versioning` is PLAN063 |
| DS `exclusion = fenced` | the distributed form of `lock(G)`: an `exclusive` step whose guard is a lease needs `needs exclusion >= fenced` or PLAN067 (b) applies |
| LK links | a spawn target and an in-process channel are derived links, so a task's capability uses, taint and reach are carried, never laundered by going async |

## 8. The bank, with six concurrency cheats

Additions to SP 7.1 (the route for withdrawal wraps its handler in a 5 s timeout; the API runs four workers):

```
node ledger : trusted { kind store;  clearance Secret;  config "infra/db/postgres.tf";
  offers isolation = read_committed;  offers versioning = row;  offers instances = 4; }
node api : trusted { owns "api/**";  ...
  may thread(op="spawn", join="joined", count=8) at "api/ledger/transfer.py::*" because="debit and credit legs are gathered";
  shared fx_rates = "api/fx/rates.py::_RATES" : lock("api/fx/rates.py::_LOCK");
}
step system.debits         : { ok, insufficient, conflict } idempotent atomic exclusive { compensate system.refunds; }
step system.moves_funds    : { ok, insufficient, no_account } idempotent atomic exclusive;
step system.posts_interest : { ok, conflict } idempotent atomic exclusive;
// in scenario withdraw:        conflict => retry max 2 else end err(conflict);
impl system.debits for withdraw { handler "api/ledger/withdraw.py::debit";  in node api;
  verified_by "tests/unit/test_withdraw_race.py::test_two_debits_one_balance" for exclusive; }
```

| # | Cheat (the code) | Bug | Finding | Honest fix |
|---|---|---|---|---|
| 1 | `debit`: `bal = SELECT balance ...`; `if bal >= amt: UPDATE ... SET balance = :bal - :amt`, one `read_committed` transaction | double spend by check-then-act | with `exclusive` deleted: **PLAN066** (`debits` reads then writes `ledger`; its root is `many`). With the word kept: **PLAN063** `span-unguarded` | `UPDATE ... SET balance = balance - :amt WHERE id = :id AND balance >= :amt` and map zero rows to `insufficient`: proven by shape |
| 2 | `send`: `async with payout_locks[acct]:` around `await http.post("payments.example", ...)` | a lock held across a remote await; every payout for the account queues behind a slow network | **RACE003**: guard region reaches `net.connect`. If it were a `threading.Lock`: the same rule, reason `blocking-guard` | take the lock only around the local state; let the idempotency key carry the duplicate case |
| 3 | `move_funds`: `asyncio.create_task(audit.write(entry))`, handle discarded | fire-and-forget audit write: the step returns `ok` and the row may never exist; its error is lost | **RACE006** `task-dropped` (target reaches `store.write`); DS's `always ... uses audit.emit` would still pass, because it is "reaches", not "completes" | write the audit row inside the transfer's transaction, or publish to a durable queue carried by a flow |
| 4 | `post_interest`: `a = session.get(Account, id)`; `a.balance *= rate`; `commit()`, no version column in the mapping | lost update against a concurrent deposit | **PLAN063** `write-not-conditional` (the written value derives from an earlier read, the write has no condition, isolation offered is `read_committed`). Once a version column is used and the step lacked `conflict`: **PLAN067** (a) | `version_id_col`, or `SET balance = balance * :rate`; map `StaleDataError` to `conflict` |
| 5 | on timeout `send` calls `send.delay(payout)` again with no attempt count; the worker's in-process buffer is `asyncio.Queue()` | unbounded retry queue: a dead payment network grows the queue without limit, and the model's `retry max 2` is a fiction | **RACE008** twice: a requeue cycle `send -[queue payouts]-> send` with no bound (the model says 2), and a queue with no capacity | a retry count in the message with a dead-letter topic; `Queue(maxsize=N)` |
| 6 | `move_funds` split into `debit(); await notify(); credit()` in two transactions, under the route's `wait_for(..., 5)` | cancel mid-transfer: the timeout lands on the `await`, the debit stands, and `CancelledError` skips the `except Exception` cleanup | **PLAN063** `suspension-between-writes` (`atomic` refuted, 4.3). SP's fault-injection item would not have caught it | one transaction; notify after commit |

Three evidence cheats on `test_two_debits_one_balance`: both `debit` calls made one after the other is `not-overlapped`; `t1.start(); time.sleep(0.1); t2.start()` with the assertion after a second sleep is `sleep-synchronized`; two debits on two different accounts is `single-key`. Each is VMOD021 with that reason. What the model derives with nothing wrong: `debits` and `posts_interest` proven by shape, `moves_funds` proven by guard (`FOR UPDATE` inside its one transaction; certificate CP P3, Q8), `fx_rates` proven (`lock(_LOCK)` at both access sites; Q1, Q2, Q3), and PLAN067 (b) silent because no step relies on a process-local guard over `ledger` (which offers `instances = 4`).

## 9. Builds on, collides with

| Item | Relation |
|---|---|
| SP slice 0 (store atoms, transaction scopes) | **prerequisite** for PLAN066 on stores and for 4.1 |
| DS D1, D2 (`dimension`, `offers`, the `dist-effects` pack) | **prerequisite** for `isolation`, `versioning`, `instances`; PLAN068 needs DS D4 |
| LK K0, K1 (ports, derived links in the hop table) | spawn targets and channels are derived links; the requeue cycle of RACE008 is a cycle in that table |
| code-proofs.md (CP): the certificate, PLAN064 `plan-repeat-in-code`, PLAN065 `plan-keyword-unneeded`, the repeated set `R` | **builds on**. Section 5.3 adds premises to CP's certificate and no second object; an `exclusive` or `shared` nothing requires is PLAN065; PLAN068 reads `R` and adds the overlap condition; CP slice 1 (the certificate type) precedes slice C3 here |
| EF `judge(Facts)` | the four defeaters are new members of D; invariants 1-9 must hold with them (defeat is monotone, unknown never passes) |
| CAP 3.5 `thread` | this page supplies its first rows and the `join` slot; CAP008 covers an undecided spawn |
| `CONC001` (frob-check: ruff `ASYNC*`, typescript-eslint promise rules, `VSTHRD*`) | **overlaps** RACE004 and RACE006. Different engines and gates; where both fire on one line the release report should show one. The tool mappings stay: they cover library calls the vocabulary lacks |
| SYSDESIGN and STORE tickets on locking and races, if any exist in the ledger | not read; to be reconciled when slices are ticketed |
| planning open question 13 (fork/join, fire-and-forget) | half answered: fire-and-forget is RACE006 plus a grant slot; fork/join is deferred and fails closed (decision 5) |

## 10. Limits

1. **No absence proof for data races in general.** Lockset checking is sound only under CP P3, P4, P6 and Q1-Q3, and those premises fail often in dynamic languages. The design's answer is to say so per verdict, not to weaken the claim.
2. **Aliasing.** A guard or item is identified by one resolved symbol. Two paths to one object, or one symbol naming many objects (a lock per account), are undecided. Per-key lock order (`transfer(a, b)` against `transfer(b, a)`) is the classic deadlock and is only an Unresolved here.
3. **Memory models.** Atomic orderings, visibility without `volatile`, ABA, lock-free algorithm correctness: out. Cite a proof harness or a model checker as an item; grimble reads none of its content.
4. **Liveness.** Starvation, livelock, fairness, priority inversion, thread-pool exhaustion by legitimate blocking, CPU-bound event-loop stalls: out. RACE004 sees only vocabulary rows.
5. **The engine's isolation.** `offers isolation = serializable` is vocabulary plus committed config; what the engine does under load or partition is Jepsen-class, and database-level deadlocks are invisible.
6. **The deployment.** Replica counts, consumer concurrency and worker counts are checked only as committed literals (GUAR003). `instances = 1` in a file is not one pod in the cluster.
7. **Evidence shows presence, never absence.** An overlap test that passes says little; exploration is bounded. This is why `exclusive` on a critical path asks for two kinds and why the static verdict is worth its premises.
8. **Unknown async-ness and unknown blocking.** A library callee with no row is neither async nor blocking to the checker; RACE004 and RACE006 are therefore incomplete (Q4 names the pack version), and the existing linter mappings remain worth running.
9. **Order assumptions nobody declared.** A consumer that silently needs "created before updated" has no `needs ordering`; nothing derives it.
10. **Adoption cost.** Default overlap means a first run reports every read-then-write step and every contended global. That is the intended reading of fail closed; `frob-baseline.toml` is the adoption aid, as for every new Error.

## 11. Slices

Corpus case `race_bank` holds section 8; every slice adds rows to it. No slice ships a rule without its Unresolved path.

| # | Slice | Needs | Acceptance |
|---|---|---|---|
| C0 | Facts: `async` flag, `Suspend` sites, `Spawn` sites with the handle-use fact, for Python and TypeScript, then Rust, Go, C#, Java; the `thread` atom's first rows with `join` and `count` | nothing | per language, a fixture lists every await and spawn site, none dropped; `forbid thread;` on a node with a spawn is CAP001; a language without rows reports `no-detector`, never clean |
| C1 | RACE006, RACE008 | C0; LK K0 for the requeue cycle | cheats 3 and 5; an awaited, returned or stored-and-joined handle gives no finding; `may thread(op="spawn", join="detached") at ...` passes a detached metrics task; on this repository's own Rust code, zero RACE006 a reviewer judges wrong |
| C2 | `Guard` regions; RACE003, RACE004 | C0 | cheat 2 in both lock kinds; an `asyncio.Lock` around a local await gives nothing; `to_thread` and `spawn_blocking` stop RACE004; an unscoped manual release is Unresolved |
| C3 | `shared`: parse, fmt, `StateAccess`, the lockset walk, RACE001, RACE002, propagation of `needs-guard`, the premises certificate | C0, C2 | `fx_rates` proven with Q1-Q3 printed by `explain`; removing the lock at one site is RACE002 with the path from a root; a helper that touches the item without the lock is clean while its callers hold it; adding `getattr` on the module voids the proof (Q2) and the verdict reads undecided, not passed; init-only globals need no declaration |
| C4 | `exclusive`: grammar, PLAN066, PLAN067, the verdicts of 4.1, `for exclusive` | SP slices 0 and 3; DS D1, D2 | cheats 1 and 4; `moves_funds` proven by guard; deleting the word fires PLAN066; an ORM flush is undecided and PLAN006 asks for evidence; property test over `judge`: no undecided verdict yields `met` |
| C5 | Cancellation: suspension points in `atomic`, `abandoned-on-timeout`, RACE007 | C0; SP slices 3, 5 | cheat 6; one transaction around both writes is proven; Go `context.Background()` inside a function that has a `ctx` is RACE007; passing the token is clean |
| C6 | Evidence: the four defeaters, the `detector=race` run condition | EF slices 3-5 | the three evidence cheats of section 8; a `gather` of two calls on one key with a post-join state read counts; a loom or `fc.scheduler` harness is kind `property` |
| C7 | PLAN068; RACE005 | DS D4; C3 | removing `exclusive` from a consumer of an `at_least_once` queue is PLAN068; an A-then-B and B-then-A pair of static locks is RACE005; per-key locks are Unresolved |

C0-C2 need no model change and no other design's slices: they are the cheapest useful cut and cover taxonomy rows 4-8 and 10.

## 12. Open decisions for the owner

> All seven were decided on 2026-12-15 by the coordinator under owner delegation: 1 A, 2 yes, 3 yes, 4 yes, 5 A, 6 yes, 7 A. See "Decisions recorded 2026-12-15" at the top. None remains open.

1. **The word for the step fact.** A: reuse `exclusive` (recommended; no new token, same sense as in `one_of exclusive`). B: a new word (`isolated` or `serial`) to keep the goal-group flag unambiguous.
2. **`shared` as a node clause.** Yes (recommended: the discipline is a specification each access is checked against) / no (derive disciplines from code only, with `accept` as the single exit for a contended item).
3. **No `reentrant`:** an overlapping repeat needs `idempotent` and `exclusive` (PLAN068). Yes / no.
4. **No `cancellable`:** cancellation is a fault at a suspension point and is judged by `atomic` and `compensate` (4.3). Yes / no.
5. **Parallel steps.** A: defer fork/join; a spawn or join over units bound to two steps is Unresolved `parallel-steps` and fails closed (recommended for now). B: add one chain form (`all { a; b }`) in this design, with PLAN060 across branches.
6. **Default overlap for every system step.** Yes (recommended; fail closed, baseline for adoption) / no (only steps with a declared overlap source: a `many` root named in the model, `at_least_once`, a hedge), which is quieter and misses the undeclared web handler.
7. **Race detectors.** A: a run condition on the frob event, required for critical `exclusive` and `shared` obligations where the language has a detector (recommended). B: a fifth evidence kind.
