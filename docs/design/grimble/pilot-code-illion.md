# Pilot: code-illion, a practice-programming service that never runs a submission on its servers

> **Status:** draft | **Owner:** grimble | **Decisions:** none; a design pilot, section 8 lists what it asks for | **Audience:** contributor, language designer | **Implementation:** planned

One purpose: test the expressivity of the grimble that [LANGUAGE.md](LANGUAGE.md) defines by designing one real product with it, and use the places where the language runs out as the motivation for its next tickets. The product is hypothetical ("code-illion"); nothing here is built, and nothing here changes another page. The language facts are cited from LANGUAGE.md, [boundaries.md](boundaries.md) (BD), [distributed-stacks.md](distributed-stacks.md) (DS), [concurrency.md](concurrency.md) (CC), [evidence-strength.md](evidence-strength.md) (ES), [evidence-foundations.md](evidence-foundations.md) (EF), [independent-approval.md](independent-approval.md) (IA) and [reserved-words.md](reserved-words.md). The real syntax is taken from the existing model `design/model.grmb`.

**Honesty marks in the model of section 2.** Every line is one of: plain (adopted: parsed today), `SPEC` (specified by a draft page, not built; the page is named) or `PROPOSED` (written in no page; this pilot invents it so that the gap is visible). Nothing is `PROPOSED` silently. The grader contract in section 2.4 is a claim the model states and the checker tests; nothing is built or measured.

## 0. The product and the three hard constraints

People practise programming for fun (boot.dev-like): a catalogue of problems at many difficulty levels, a submission box, instant feedback, streaks, a leaderboard. The owner's constraints:

| # | Constraint | Consequence for the design |
|---|---|---|
| H1 | avoid the cost of sandboxing | no containers, VMs, seccomp or gVisor per submission; no per-run isolation fleet |
| H2 | statically analyse | the server's only operation on a submission is to read it as text and a tree |
| H3 | never run anything dangerous on our servers | "never executes submitted code" must be a **checked property of the model**, not a promise in a README |

H1 and H3 together mean a submission is **data** on our servers, always. The rest of the page follows from asking what can be learned about a program that is only ever data (section 3), and what the learner's own machine can do for the cases where more is wanted (levels 5 and 6).

The one-line design: **the server decides only what a pure function over text and a tree can decide; everything that needs real execution happens in the learner's browser and is unranked.**

## 1. What the architecture is

```
browser (foreign) --submit--> api --enqueue--> submission_queue --> grader(N workers) --> verdict_store
   |                           |                                       |  reads: problem_hidden
   |                           +-- reads: problem_public, score_store  |  (pure: text in, verdict out)
   +-- practice_runner (WASM/Pyodide, on the learner's machine, never reaches ranked data)
verdict_store --> verdict_events --> leaderboard --> score_store     auth --> user_store (Pii)
```

Two stores for problem content are deliberate: `problem_public` (statement, starter code, **visible** tests; label `Public`) may reach the browser; `problem_hidden` (hidden tests, reference solutions, wrong-solution corpus; label `Internal`) never may. The label lattice then prevents the leak of hidden tests to a client (FLOW001) without a word of prose (BD, LANGUAGE 6).

## 2. The model

### 2.1 Nodes, flows and labels

```grimble
grimble = "2";
module code_illion;

pack dist { ref "grimble/dist-effects"; version "0.1.0"; }              // SPEC: DS 3.4, the offers/needs vocabulary

/// The learner's browser: code we ship runs here, on their machine, and nothing it says is believed.
node browser : foreign {
  kind external;
  clearance Public;                       // hidden tests (Internal) may never rest here
}

/// The static site and the practice runner we ship to the browser (Pyodide or a WASM interpreter).
node web : trusted {
  kind gateway;
  clearance Public;
  owns "web/**";
  may eval because="the practice runner executes the learner's own code in the learner's own browser (section 3.5)";
  // The runner is shipped code, the node is `trusted`, but its execution happens in a `foreign` node:
  // the model has no way to say "this owned code runs over there" (gap G9).
}

node api : trusted {
  kind component;
  clearance Pii;
  owns "api/**";
  forbid eval;                            // SPEC: `forbid` is in CAP 2 and LANGUAGE 3.3, not in keywords.rs
  forbid process.spawn;
  surface "api/routes.py::*";
}

node auth : trusted {
  kind component;
  clearance Secret;                       // holds password hashes and signing keys
  owns "auth/**";
  may secret because="signing key read at start-up";
}

node submission_queue : trusted {
  kind queue;
  clearance Internal;
  config "infra/queue.tf";                // SPEC: DS 3.1 `config`
  offers delivery = at_least_once;        // SPEC: DS 3.1
  offers ordering = per_key;              // SPEC: key is the user id for streak events, the submission hash for grading
}

/// The grader. It reads text and a tree and returns a verdict. It owns the three ways to be wrong
/// (the parser, the pattern checks, the fuel interpreter) and has no way to touch the machine it runs on.
node grader : trusted {
  kind component;
  clearance Internal;
  owns "grader/**";
  owns "crates/ilang/**";                 // our restricted language and its interpreter (section 3.3)
  forbid process.spawn;                   // SPEC
  forbid eval;                            // SPEC
  forbid net;                             // SPEC
  forbid thread;                          // SPEC; no `thread` detector rows exist today (CC 5.1), so this line decides nothing yet (G1)
  forbid fs.write;
  forbid ffi except via "grader/src/parse.rs::bounded_parse";   // SPEC: `except via`: tree-sitter is a C parser behind one wrapper
  forbid unsafe;
  forbid reflect;
  forbid deserialize except via "grader/src/envelope.rs::decode";   // SPEC: the queue envelope only, never the submission
  may fs.read("problems/**") because="problem versions are content-addressed files baked into the worker image";
  may clock(kind="monotonic") at "grader/src/parse.rs::bounded_parse"
    because="a wall budget for the C parser; a budget hit is an infrastructure fault that is retried, never a verdict";   // PROPOSED: slot value `monotonic` is a guess at the pack
  may store.read(problem_hidden) at "grader/src/problems.rs::load";               // SPEC: SP `store.read`
  may store.read(submission_queue, op="consume") at "grader/src/worker.rs::run";    // SPEC: DS 3.4 `op="consume"`
  may store.write(verdict_store, op="insert") at "grader/src/worker.rs::record";    // PROPOSED: `op="insert"` is the put-if-absent spelling
  shared problem_cache = "grader/src/cache.rs::PROBLEMS" : immutable;            // SPEC: CC 3.1; a version is a content hash, never edited
}

node verdict_store : trusted {
  kind store;
  clearance Internal;
  config "infra/verdicts.tf";
  offers versioning = row;                // SPEC: CC 3.1 store discipline
  offers isolation = read_committed;      // SPEC
}

node verdict_events : trusted { kind queue; clearance Internal; offers delivery = at_least_once; offers ordering = per_key; }

node problem_public : trusted { kind store; clearance Public;   config "infra/problems_public.tf"; }
node problem_hidden : trusted { kind store; clearance Internal; config "infra/problems_hidden.tf"; }

node leaderboard : trusted {
  kind component;
  clearance Internal;
  owns "leaderboard/**";
  may store.write(score_store, op="incr") at "leaderboard/src/count.rs::add_solve";     // SPEC; `incr` is proven by shape (CC 4.1)
}

node score_store : trusted { kind store; clearance Internal; offers isolation = serializable; offers versioning = row; offers instances = 1; }
node user_store  : trusted { kind store; clearance Pii; }

flow f_submit : browser -> api {
  label Internal;                         // the learner's source text is not secret; it is hostile
  rate 50 req/s;                          // FLOW003: a foreign flow needs a rate
  size 64 KiB;
  contract submission_envelope;
  consumer "api/routes.py::post_submission";
}
flow f_progress  : browser -> api          { label Internal; rate 200 req/s; size 4 KiB; contract practice_progress; consumer "api/routes.py::post_progress"; }
flow f_statement : problem_public -> web   { label Public; age 1 h; }
flow f_enqueue   : api -> submission_queue { label Internal; producer "api/queue.py::enqueue"; }
flow f_dequeue   : submission_queue -> grader { label Internal; consumer "grader/src/worker.rs::run"; }
flow f_hidden    : problem_hidden -> grader { label Internal; consumer "grader/src/problems.rs::load"; }
flow f_verdict   : grader -> verdict_store  { label Internal; producer "grader/src/worker.rs::record"; contract verdict_row; }
flow f_emit      : verdict_store -> verdict_events { label Internal; }
flow f_score     : verdict_events -> leaderboard   { label Internal; consumer "leaderboard/src/count.rs::on_verdict"; }
flow f_board     : score_store -> api       { label Internal; age 30 s; }      // staleness the product accepts
flow f_poll      : verdict_store -> api     { label Internal; }
flow f_login     : api -> auth              { label Secret; }
flow f_users     : auth -> user_store       { label Pii; }

contract submission_envelope { shape "api/schema.py::Submission"; versioning(scheme=integer, current="1", compat=backward); }
contract practice_progress   { shape "api/schema.py::Progress";   versioning(scheme=integer, current="1", compat=backward); }
contract verdict_row         { shape "grader/src/verdict.rs::Verdict"; versioning(scheme=integer, current="1", compat=backward); }
```

### 2.2 The untrusted-code flow as a boundary chain

`f_submit` goes from a `foreign` node to a `trusted` one, so BD 2 row 3 asks for a chain of `endorse` boundaries from `foreign` to `trusted`, each with an enforcer and a negative test. Two steps, because authenticating a person and bounding a payload are different checks (BD 5 S2).

```grimble
/// only a signed-in learner reaches the submission route
boundary b_session endorse f_submit : foreign -> authenticated {
  verified_by "api/tests/test_session.py::test_forged_token_refused";
  verified_by "api/tests/test_session_prop.py::test_any_tampered_token_refused";
}

/// a submission is accepted only as bounded, valid UTF-8 text of a supported language; it stays data and is never interpreted by the API
boundary b_envelope endorse f_submit : authenticated -> trusted {
  verified_by "api/tests/test_envelope.py::test_oversize_refused";
  verified_by "api/tests/test_envelope.py::test_unknown_language_refused";
  verified_by "api/tests/test_envelope_prop.py::test_arbitrary_bytes_never_reach_the_queue_unvalidated";
}

/// a hidden test or reference solution never leaves the hidden store towards a node a learner can read
// (not a boundary: this is the absence of one, and it is a claim)
claim hidden_never_reaches_browser { noflow problem_hidden -> browser; }

/// the browser's own verdicts never count towards a ranked score: only the grader writes verdicts
claim ranked_only_from_grader { noflow browser -> score_store; }       // ADOPTED form, see G8 for what it cannot see
```

What the boundary rules (BD 3 to 7) give for free: a second route that accepts a submission without the envelope check is FLOW004 `port-bypassed` or `port-unmodelled` (S5), a queue consumer that rebuilds a submission from the message with `model_validate_json` outside `b_envelope`'s enforcer is `token-forged` (S15), and the enforcer owes **two kinds** of evidence of which one is negative (BD 6.1 `enforced`, ES 5), so "an oversize body is refused" has to be an actual test.

**What the boundary cannot say, and the pilot has to say anyway.** `endorse ... -> trusted` is a *trust-level* change; here it means "well formed and bounded", not "safe to run". The lattice has one axis (BD 1, LANGUAGE 1) and a submission is never safe to run at any level. The model's honest statement is the sentence on `b_envelope` plus the `never` claims of 2.4; a dedicated "inert data" label would be the right word (gap G2).

### 2.3 Capability: the grader is the node that never executes

```grimble
/// The grader executes no submitted code: it has no way to spawn, evaluate, reach the network, start threads or write to disk.
claim grader_never_spawns   { never grader uses process.spawn; }
claim grader_never_evals    { never grader uses eval; }
claim grader_never_networks { never grader uses net; }
claim grader_never_threads  { never grader uses thread; }       // vacuous until `thread` rows exist (CC 5.1): see G1
claim grader_never_reflects { never grader uses reflect; }
claim grader_never_ffi_outside_parser { never grader uses ffi; }  // `except via` is on the `forbid`; the claim form has none today
claim api_never_runs_code   { never api uses eval; }

/// The grader is a function: no clock, no randomness, no environment.
claim grader_has_no_clock { never grader uses clock; }          // fails today: the parse budget uses a monotonic clock (section 4.4 turns that into a rule)
claim grader_has_no_rng   { never grader uses rng; }
claim grader_has_no_env   { never grader uses env.read; }
```

`never N uses A` (CLAIM004) and `forbid` (CAP 8) are the two spellings of one statement at two scopes: `forbid` removes authority from the node's own code and overrides any `may`; `claim never` proves it **transitively** over the call graph. "We never execute submitted code" is therefore the conjunction of the claims above, each one decided by the checker on every run.

**Unknown fails closed, and that is the whole design.** The checker's verdict on a call it cannot resolve is not "fine" but a finding (LANGUAGE 7 "unknown fails closed", CAP 4.4, SP's CAP008): `getattr(mod, name)()` in a grader written in Python, a trait object whose implementers it cannot enumerate, a `libloading::Library::get`, a `std::process::Command` reached through a function pointer, `serde` dynamic deserialization into a `Box<dyn Trait>` are each an `unbounded-effect` use (formerly `unknown-callee`) or a `reflect`/`ffi` atom, and each is a finding that gates. The practical shape: the grader is written in a language and style (Rust, no `dyn`, no `unsafe`, no plugin loading) where the analysis can *decide*, and the cost of any dynamism is an `accept` with a `reason=` code, an owner, an expiry and an independent approval (IA 4). A model that was clean only because the analysis gave up would be the failure mode H3 forbids; fail-closed is what makes the property worth stating.

What it does **not** establish, and the page must say: the interpreter of section 3.3 gives *guest* programs semantics (a guest `open()` or `eval`), and nothing in `never grader uses eval` says the guest language has no such construct. The argument is that the guest language can only cause a host effect through a host atom, every host atom is forbidden to the node, so a guest `open()` can only be implemented as "return an error value". That argument has one more premise (no `unsafe`, so the interpreter cannot step outside its own heap) which is why `forbid unsafe` is on the list, and one it cannot check (that the interpreter does not run out of memory: gap G6).

### 2.4 The queue: at-least-once, idempotent, and a double for tests

`submission_queue` offers `delivery = at_least_once`, so every step that consumes it is **repeated** (PLAN016 widened, DS 3.2) and must be `idempotent`, with evidence (ES 3). Grading is a pure function of its inputs (section 5), so the proof obligation is easy to meet: the verdict write is an insert keyed by the cache key, and a second insert is a no-op.

```grimble
system code_illion {
  on_fault retry max 3 else propagate {
    verified_by "grader/tests/fault.rs::test_infra_fault_retries_then_propagates";
  }

  actor learner : human;
  actor bus : external { in node submission_queue; }

  goal learner { gets_graded; climbs_board; }

  step learner.submits;
  step system.admits_submission : closed { ok, too_large, unsupported, unauthenticated } idempotent;
  step system.enqueues          : closed { ok, unavailable } idempotent within 200 ms;
  step bus.delivers_submission;
  step system.parses_submission : closed { ok, too_large_to_parse, unparsable, unsupported_construct } idempotent;
  step system.grades            : closed { correct, wrong, inconclusive, out_of_fuel } idempotent;   // 'inconclusive' is Rice's theorem made visible (section 3.6)
  step system.records_verdict   : closed { ok } idempotent exclusive;                              // SPEC: `exclusive` is CC's; the write is insert-if-absent
  step system.counts_solve      : closed { ok, conflict } idempotent exclusive { needs ordering >= per_key; }   // SPEC: DS `needs` in a step body

  scenario submit satisfies learner.gets_graded fails with { too_large, unsupported, unauthenticated } {
    learner.submits -> system.admits_submission => {
      ok => system.enqueues => {
        ok => end ok;
        unavailable => end err(unavailable);
      }
      too_large => end err(too_large);
      unsupported => end err(unsupported);
      unauthenticated => end err(unauthenticated);
    }
    verified_by "api/tests/e2e/test_submit.py::test_unavailable_queue_is_reported" for system.enqueues.unavailable;
  }

  scenario grade satisfies learner.gets_graded {
    bus.delivers_submission -> system.parses_submission => {
      ok => system.grades => {
        correct => system.records_verdict -> end ok;
        wrong => system.records_verdict -> end ok;
        inconclusive => system.records_verdict -> end ok;
        out_of_fuel => system.records_verdict -> end ok;
      }
      too_large_to_parse => system.records_verdict -> end ok;
      unparsable => system.records_verdict -> end ok;
      unsupported_construct => system.records_verdict -> end ok;
    }
  }

  scenario count satisfies learner.climbs_board {
    bus.delivers_submission -> system.counts_solve => { ok => end ok; conflict => end err(conflict); }
  }

  impl system.grades for grade {
    handler "grader/src/worker.rs::grade";
    verified_by "grader/tests/idem.rs::test_same_message_twice_one_verdict" for idempotent;
    verified_by "grader/tests/idem_prop.rs::test_redelivery_prop" for idempotent;
  }
  impl system.counts_solve for count {
    topic verdicts "verdict-events";
    handler "leaderboard/src/count.rs::on_verdict";
    verified_by "leaderboard/tests/race.rs::test_two_solves_same_user_both_counted" for exclusive;   // SPEC
  }
}
```

The five outcomes `correct | wrong | inconclusive | out_of_fuel | (rejected before grading)` are `closed`, so MDL022 forces every arm and PLAN006 owes a test per arm: the product cannot forget the path where analysis was undecided. That is the language's strongest fit to the problem (section 7, "says well").

**Store doubles for tests.** The service's tests should not need a cloud queue or a real database. EF decision 9 makes a double a model item that counts only when its conformance runner holds:

```grimble
double fake_queue {                                                                   // SPEC: EF 6.2
  unit "grader/tests/fakes/queue.rs::FakeQueue";
  stands_for "infra/queue_sqs.rs::SqsQueue";
  verified_by "grader/tests/contract/queue.rs::contract";                              // the same cases against the fake and the real queue
  verified_by "grader/tests/contract/queue.rs::redelivers_unacked" for idempotent;      // the fault case that admits it for `idempotent`
}
double fake_verdict_store {
  unit "grader/tests/fakes/verdicts.rs::FakeVerdicts";
  stands_for "infra/verdict_pg.rs::PgVerdicts";
  verified_by "grader/tests/contract/verdicts.rs::contract";
  verified_by "grader/tests/contract/verdicts.rs::second_insert_is_noop" for idempotent;
}
```

The `redelivers_unacked` case is the interesting one: a fake queue that never redelivers would make the `idempotent` evidence vacuous, which is exactly what `double-unverified` catches.

### 2.5 Evidence for the model itself, in one place

Approvals (IA) matter here: `b_envelope` and `b_session` are critical (every boundary is derived critical, ES 5), so a model author cannot approve their own boundary. The `accept`s the grader will need (an `unbounded-effect/unvouched-dependency` in a dependency, section 8 G3) are the vouched-unknown form (`accept RULE reason=CODE`, DF 4.4) and need a second person. For a one-person launch, the single-member override of IA's decisions is the honest bootstrap and is recorded in the open.

## 3. Difficulty levels mapped to a verification technique that runs no submission

Principle: **a level is defined by what the server can decide about it**, and the product is designed around that, not the reverse.

| Level | Learner sees | Technique (T) | Runs the submission? | Server trust? | Ranked board? |
|---|---|---|---|---|---|
| 1 Read | predict output, fill the blank, multiple choice, spot the bug in shown code | **T0** answer comparison against a stored answer | no (nothing submitted but a token) | full | yes |
| 2 Shape | write code that has a given shape: "use a `while` loop", "define `fn area(w, h)`", "no recursion", "uses `map` not a loop" | **T1** tree-sitter structural checks (pattern rules with metavariables) | no: parse and match only | full | yes |
| 3 Types | type-level puzzles: make a type, a signature or a trait bound that satisfies given positive and negative cases | **T2** our own total type-checker over a restricted type language (fuel-limited) | no: a checker over a tree | full | yes |
| 4 Pure | algorithmic problems in a restricted language we define ("ilang", or a Python/JS subset) | **T3** a pure, fuel-limited interpreter we own: safe by construction | **yes, but only by our own interpreter**, which has no effect and a step budget | full | yes |
| 5 Real | the same problems in real Python/JS/TS/Rust/Go with any library | **T4** execution **in the learner's browser** (Pyodide, WASM, a JS worker), tests shipped to the client | never on our servers | none: the client can lie | **no** (unranked, self-reported progress) |
| 6 Systems | files, sockets, concurrency, `subprocess`, real I/O | **T4** against a virtual environment in the browser, plus **T5** static analysis of the submission for feedback | never on our servers | none | no |

**T5 static analysis** (tree-sitter and the symbol and call-graph facts of [gob-symbols](#6-what-frob-and-gob-give-the-service)) is a *companion*, not a level: it gives levels 5 and 6 advisory feedback ("this loop is quadratic", "this call may block", "you do not close the file") and can *reject* a submission that definitely contains a forbidden construct. It can never *accept* a submission as correct, for the reason of 3.6.

### 3.1 T0: answer comparison

The cheapest level, and the one that makes the game feel fast. The server stores the answer and compares text or normalised text. No code. Cheating is a copy of an answer; ranking is fine because the answer set is large and shuffled per learner.

### 3.2 T1: structural checks (the AST-pattern level)

The submission is parsed with the language's tree-sitter grammar under bounded limits (a byte cap and a parse budget, see 4.4) and judged by pattern rules: a structural pattern with metavariables (`for $V in $ITER: $$$BODY`), a `not` form, and constraints on captured nodes. This is precisely the shape of [gob-pattern](#6-what-frob-and-gob-give-the-service)'s level-1 rules (a pattern parsed with the language's own grammar, `$X` / `$$$ARGS` metavariables, `constraints`). A problem is a small rule set:

```toml
[[check]]  # must define function f with two parameters
pattern = "def f($A, $B): $$$BODY"
[[check]]  # must not use recursion: no call to f inside f
forbid = "def f($$$P): $$$B"   # with a constraint that $$$B contains a call to f
```

Decides: the presence or absence of syntactic features, names, arity, nesting. Cannot decide: anything about what the code does (3.6).

### 3.3 T2 and T3: two owned languages, safe by construction

**T2, type puzzles.** A *type-level problem* is: given a type language, write an expression in it whose evaluation on stated positive cases produces a type assignable to the expected one and on the negative cases is rejected. We **do not run `tsc` or `mypy`**: invoking a real type checker is `process.spawn` (forbidden to the grader), and TypeScript's type system is Turing-complete, so a hostile type can hang it (a denial of service, not an execution, but an unbounded one). So the checker is our own, over a restricted, *total* type language with a fuel counter. For TS-flavoured puzzles the learner writes in a TS-like syntax that our parser accepts; anything outside the allowlisted node kinds is `unsupported_construct`, fail closed. Honest consequence: the learner learns *our* type language, not `tsc`'s corner cases; this is the right trade for practice, the wrong one for "I want to learn TS exactly" (which is level 5 in the browser).

**T3, the pure fuel-limited interpreter.** The core idea of the product. We own a small language and its interpreter:

| Property | How it is made true | Where grimble says it |
|---|---|---|
| no effects | the interpreter calls no host effect atom: it has no `fs`, `net`, `process`, `env`, `clock`, `rng`, `thread` use at all | `forbid` and `never` of 2.3, enforced on every change |
| no memory escape | no `unsafe`, no FFI in the interpreter crate | `forbid unsafe`, `forbid ffi` |
| terminates | every evaluation step consumes one unit of **fuel**; at zero the verdict is `out_of_fuel` (a total, deterministic function) | evidence only: a proof harness and a property test (G6) |
| bounded memory | allocation is counted in "cells"; over the cap is `out_of_fuel` | evidence only: not expressible (G6) |
| deterministic | no clock, no rng, no iteration order from a hash with a random seed | `never grader uses clock, rng`; a `BTreeMap` rule is not expressible (G4) |
| fails closed on the unfamiliar | the front end maps tree-sitter nodes to the interpreter's AST through an **allowlist**; any node kind not in the list is `unsupported_construct` | evidence: a test per node kind; the allowlist is a closed `match` the compiler enforces |

If the guest language is a *subset of Python or JavaScript* (so learners write something that looks like what they know), tree-sitter parses it with the real grammar and the allowlist rejects everything the interpreter does not implement: `import`, `exec`, `__dunder__` access, `open`, comprehensions with side effects, `global`, `class` with metaclass, and so on. The interpreter's behaviour is the specification; where it differs from CPython the **docs say so** and the problem set is written against the interpreter, not against CPython. That is a product decision to take with open eyes: fidelity costs; we buy safety.

What this does and does not remove: it removes the *sandbox* (there is no host to escape to), not the *bugs*. A bug in the interpreter (a stack overflow in a recursive evaluator, an integer overflow in the fuel counter) is a crash of a stateless worker (an infrastructure fault, retried, section 4.4) or a wrong verdict (a correctness bug, caught by section 4's evidence). It is not a remote-code-execution vector in safe Rust.

### 3.4 What the interpreter can decide that static analysis alone cannot

Because the interpreter *runs* the guest on *chosen inputs* under a fuel bound, it decides "does this program return `v` on input `x` within `F` steps" exactly. This is a total, decidable question (that is what fuel is for). It does **not** decide "is the program correct on all inputs": that is Rice's theorem again, and the answer is testing, not proof. For a restricted, *loop-free* or *bounded-loop* guest language, small-scope exhaustive checking (all inputs up to a bound) is a proof for that bound: problems of that shape can be graded as `correct for all inputs in the declared domain`, a stronger verdict than "passed N tests". The verdict type carries which of the two it is (section 4.2).

### 3.5 T4: in-browser execution (levels 5 and 6)

The learner's code runs on the learner's machine: Pyodide for Python, a JS worker for JS/TS, a WASM build of the language for Rust/Go. The server sends the statement, the starter code and the **visible** tests (`Public`) and receives only a *progress record* (`f_progress`: "I passed these tests") that is `foreign`, rate-limited and size-bounded, and **never** flows into the ranked store (`claim ranked_only_from_grader`). Properties:

- cost to us: zero compute; the browser already is a sandbox, and the learner is the only victim of their own infinite loop;
- trust: none. A client can claim anything, so this level is *practice*: progress, streaks and badges **may** use it (the cost of a cheater is that they cheat themselves), ranked boards **may not**;
- the model says it as: a `may eval` on the node that ships the runner (written on `web`, annotated), a `foreign` `browser` node, and `noflow browser -> score_store`;
- the hidden tests cannot be used here (they would ship to the client), so levels 5 and 6 have visible tests only, or the learner's own tests: a weaker but honest learning tool.

An ambitious variant is to **audit** a random sample of level-5 claims on the server by re-running them in T3 when the submission happens to be in the interpreter's subset. It makes cheating unattractive without ranking on trust. It is optional and costs only the (bounded) interpreter.

### 3.6 What static analysis cannot decide (Rice's theorem), and the verdict that says so

Rice's theorem: every non-trivial semantic property of programs (correct output on all inputs, termination, being O(n log n), equivalence to the reference, "never indexes out of range") is undecidable for a Turing-complete language. A static analyser can therefore only be one of: **sound and incomplete** (never claims a property that is false, sometimes says "don't know"), **complete and unsound** (a heuristic: useful feedback, wrong sometimes), or **decidable on a deliberately restricted language**. Concretely for code-illion:

| Question about a submission | Decidable by static analysis on a real language? | What we do |
|---|---|---|
| contains a loop, a call to `f`, an import, a regex literal, a given AST shape | yes (syntactic) | T1, definite pass or fail |
| does **not** call `f` (anywhere, transitively) | only soundly, and only if every callee resolves (CAP 4: unresolved callee is unknown) | `inconclusive` unless resolved, never a pass by default |
| returns the right answer for all inputs | no | T3 tests on a finite set (and exhaustively on a bounded domain where the language allows) |
| terminates / uses at most N steps | no (halting) | T3 fuel; a *measured* budget, not a proof |
| time complexity | no | heuristic hint only (loop-nest depth), labelled as a hint |
| equivalent to the reference solution | no | differential testing on generated inputs (4.3) |
| is not "obviously cheating" (hard-coded answers) | partly | a heuristic: literals matching test outputs flagged for T1 rejection; evaded by a determined user, so ranked levels use hidden, generated inputs |

The grader's verdict type is therefore **four-valued and total**: `correct`, `wrong`, `inconclusive` (the technique could not decide: a construct outside the allowlist, a callee it could not resolve), `out_of_fuel`. `inconclusive` **never** earns credit and **never** counts as wrong either (the learner is told which construct blocked the analysis). It is the product-level twin of grimble's own Unresolved, and the design rule is the same one: *an undecided verdict does not pass by default.*

### 3.7 Which level needs which technique, in one table

| Technique | Levels | Needs a parser | Needs an owned interpreter or checker | Server-ranked |
|---|---|---|---|---|
| T0 answer | 1 | no | no | yes |
| T1 structure | 2, and the shape part of 3 to 6 | tree-sitter | no | yes |
| T2 own type checker | 3 | tree-sitter (our syntax) | the checker | yes |
| T3 own interpreter | 4 | tree-sitter (subset grammar) | the interpreter | yes |
| T4 in browser | 5, 6 | in the browser | in the browser | **no** |
| T5 static feedback | 5, 6 (and 4) | tree-sitter + symbols | no | advisory only |

## 4. Problem content as data, with its own evidence

### 4.1 Layout

```
problems/<slug>/v<N>/
  problem.toml      # statement ref, level, technique (T0..T3|T4), languages, fuel, domain, rank_eligible
  visible/          # Public tests, shipped to the client
  hidden/           # Internal tests (only for ranked levels), never shipped
  reference/        # the reference solution (T3: in ilang; T4: per language)
  reference_b/      # a second, independent reference (different author or algorithm), for differential testing
  wrong/            # wrong solutions: each is an expected failing case
  expect.toml       # per wrong solution: the verdict and the test that must catch it
```

A **problem version is immutable** and addressed by a content digest of this directory. That one decision makes grading a pure function (section 5).

### 4.2 The obligations a problem owes

A problem is a promise ("this task is gradable and fair"). The promises and the evidence that discharges each, using the evidence-strength machinery as written (ES 2 to 5):

| Obligation | Evidence | Kind (ES 4) |
|---|---|---|
| the reference solution is correct on every visible and hidden test | a runner that runs the reference through the **same grader** as a submission and expects `correct` | `test` |
| every wrong solution is rejected (the mutation score is 100% of the *declared* set) | a runner that runs each `wrong/*` through the grader and expects the verdict in `expect.toml` | `test`, **negative** (it must refuse, the same demand BD 6 makes of an enforcer) |
| the reference agrees with an independent second reference on generated inputs | a property runner generating inputs, comparing the two references, with `oracle` and `compares` of ES 4.2 | `differential` (and `property`) |
| the hidden tests cover each branch of the reference | mutation of the reference by the tool: every auto-generated mutant is killed or listed as equivalent with a reason | `property`-like; see gap G7 for the missing kind |
| fuel and domain are declared and the reference finishes within a stated fraction of the fuel | the reference run reports `fuel_used`; the test fails if it exceeds a fraction of `fuel` | `test` |
| the wrong-solution corpus grows from real submissions | an "escape" (a wrong submission that passed) is added to `wrong/` and the hidden set, then the problem version bumps | process, recorded as a `sorry` until done |

Two tiers (ES 5): a problem that is **not rank-eligible** is *normal* (one kind: the reference-passes and wrong-fails runner). A **ranked** problem is *critical*: two kinds, so the reference-passes runner **and** the differential runner. This is the same derivation as BD 6.1, applied to content. The cost is exactly where the risk is.

```toml
# frob.toml (evidence runner declaration, ES 4.2)
[[evidence.runner]]
cases = "problems/**/expect.toml"
unit  = "grader/tests/problems.rs::each_problem"
[[evidence.runner]]
cases    = "problems/**/reference_b/**"
unit     = "grader/tests/differential.rs::two_references_agree"
oracle   = "grader/tests/oracle_b.rs::run_reference_b"
compares = "grader/src/ilang/eval.rs::run"
```

(ES 4.2: a stub case never counts; "the subject must be inside the runner's reach"; the oracle's reach must not overlap `compares`, so reference B must not share the interpreter's code path. In practice the oracle is an independent implementation, e.g. a native Rust function for the problem, which is exactly what a second reference *is*.)

```grimble
artifact problem_catalogue : system_design {                                  // SPEC: ES 3, the word is open
  ref "problems/README.md";
  satisfies hidden_never_reaches_browser;
  verified_by "grader/tests/problems.rs::each_problem";
  verified_by "grader/tests/differential.rs::two_references_agree";           // the second kind: this artifact is critical
  critical;                                                                  // SPEC: ES 5; a ranked board is what makes it critical
}
```

### 4.3 The double item, applied to the content store

The `double` item of EF 6.2 admits a fake that counts only if the same cases run against both. Two uses in this product:

1. the doubles of 2.4 (queue, verdict store), as written;
2. a **fake problem store** (`FakeProblemStore` reading a directory) for the grader's own tests, with `stands_for "grader/src/problems_pg.rs::PgProblems"` and a conformance runner. The grader's unit tests then run on a directory of problems and are fast, and only the conformance cases touch the real store.

The in-browser runner (T4) is also a *second implementation of a verdict*, and for ilang problems the browser's WASM build of the interpreter and the server's native build must agree. That is the same conformance idea (same cases, two implementations) but `double` is specified for **stores** (`stands_for` an owned store unit); the product wants it for "a second build of the same function". Gap G10.

### 4.4 Rules this product wants and the infrastructure fault versus verdict split

A subtle point the model forces out. The parser is a C library with a wall-clock budget (`ParseLimits` in `gob-languages` is `max_bytes` and a wall `timeout`, defaults 2 MiB and 2 s). A wall-clock timeout makes the verdict depend on how busy the machine is: the same submission is `ok` on a quiet worker and `unparsable` on a loaded one, which breaks purity and poisons the cache. The model's fix:

- the *verdict* may depend only on bytes and on counted work (byte cap, a nesting-depth cap, the node-count budget, ilang fuel);
- a wall budget is an **infrastructure fault**: the step does not produce a verdict, the queue redelivers, `on_fault retry max 3 else propagate` applies, and the cache is not written;
- the model states it as the `may clock(kind="monotonic") at "...bounded_parse" because="..."` of 2.1, which makes the exception *one named symbol* and the `grader_has_no_clock` claim a finding the first time anyone uses a clock elsewhere. (As written the claim fails because of that one use; it is stated that way on purpose: the model should show where purity is knowingly broken, then `accept` it with the reason, rather than hide it.)

## 5. If it becomes very popular: the scale story

### 5.1 Grading is a pure function

```
verdict = grade(problem_digest, grader_build_digest, canonical(submission))
key     = H(problem_digest ‖ grader_build_digest ‖ canonical_hash(submission))
```

- `problem_digest`: the content digest of the immutable problem directory (4.1).
- `grader_build_digest`: the digest of the grader binary (a verdict can change when the interpreter changes; a new build is a new namespace, old entries age out).
- `canonical(submission)`: whitespace and comments normalised through the language's tree; two submissions that differ only in formatting share a key. The structural digest machinery of `gob-symbols` (`Digests`: `sig`, `body`, `doc`, `attr`) and the canonical facet stream of `gob-ir` is the starting point; the exact choice (token stream, AST hash, alpha-renaming of locals) is a product decision with a security note: a *coarser* canonical form dedupes more and risks a collision that grades one learner's submission with another's verdict, so it must be sound for the technique (T3: a semantic-preserving normal form only).

Consequences, each of which the model can state or the evidence can check:

| Property | Why it holds | In grimble |
|---|---|---|
| **cache and dedupe** | a verdict is a function of the key, immutable, and safe to share across learners and time; popular problems are dominated by repeated and near-repeated submissions | the cache is a store node; `offers versioning = row`; a cache hit is a read, the write is `op="insert"` (idempotent by shape) |
| **stateless workers, scale out by adding them** | no worker holds state; the only shared mutable thing is an immutable problem cache | `shared problem_cache : immutable` (CC 3.1), `forbid fs.write`, `forbid store.write` except the verdict insert; RACE001 clean means no undeclared mutable state |
| **redelivery and double-grading are harmless** | pure plus insert-if-absent | `idempotent` on `system.grades` with its two evidence items (2.4) |
| **no hot problem** | the key is a hash, so a queue keyed by it spreads load; a popular problem is many different keys | `offers ordering = per_key` keyed by the submission hash |
| **poison submissions do not kill the fleet** | a crash is an infra fault, retried a bounded number of times, then parked as `inconclusive` with a reason | `on_fault retry max 3 else propagate`; the dead-letter is a node and a flow (G12) |
| **infra faults are never cached** | only the four verdict values are written | the `system.records_verdict` outcome set; evidence for it |

### 5.2 The hot spots, and how the RACE rules and distributed-stacks express them

The grader is the easy part. The load that does not shard by pure function is the **per-user and global state**.

| Hot spot | Hazard | Expression today | What stays open |
|---|---|---|---|
| **leaderboard counters** | the lost update of `read, add one, write` under concurrent solves | the write is `op="incr"` on a store that offers `isolation = serializable` or a row `versioning`: "proven by shape" (CC 4.1), an automatic `static` item. Reads go through `f_board` with `age 30 s;` so staleness is a *declared* promise (GUAR001 checks `needs age <= 30 s;` against it) | top-K and rank are not commutative increments; the recomputation job is a separate step with its own `exclusive` and its own staleness |
| **streaks** | check-then-act per user: "did they solve yesterday? then streak+1": PLAN066 `plan-check-then-act` fires on any read-then-write of the streak row | the `system.counts_solve` step is `exclusive`; the store write is conditional on the version (`WHERE version = :v`) and maps zero rows to the `conflict` variant, which PLAN067(a) requires to be declared and MDL022 forces an arm for; a retry arm needs `idempotent` (PLAN016) | a cheaper, truer design is **single writer per user**: route events by `user_id` on a per-key ordered queue (`offers ordering = per_key`, `needs ordering >= per_key`). CC 3.2 narrows a *topic* with one partition and one consumer to serial; it has no narrowing for "per key, one consumer per key" (G5) |
| **auth** | sessions are read-heavy (stateless signed tokens: no shared state); the *refresh-token rotation* is a check-then-act (use once); the *rate limiter* and *lockout counter* are global counters | rotation is an `exclusive` step with a conditional write like a streak; the in-process token bucket is a `shared bucket = ... : lock(G)` item (RACE001, RACE002), which is **per instance**, so it is a stated lie about a global limit unless backed by a store (`offers instances = 1` on the limiter store makes the process-local guard meaningful, PLAN067(b)) | a *distributed* rate limit has no discipline word; it is approximated with a store `incr` and a TTL, and "is the limit enforced within 5%" is not statable |
| **fan-out of verdict events** | at-least-once duplicates credit a solve twice | `idempotent` on `system.counts_solve` with `for idempotent` evidence; the dedupe key is the submission key | the exactly-once *effect* of a *notification* is out of scope (O in CC 2) |
| **password hashing** | argon2 is CPU-bound by design; a login storm is a denial of service | `forbid` nothing: a pure CPU cost has no atom | cost and capacity, below |

### 5.3 What grimble cannot say about capacity now

`utilization` was just deleted as unmeasurable ([reserved-words.md](reserved-words.md) summary table: "a `bound` metric that stays Unresolved by design"), and `growth` and `fanout` with it. What is left is a **declared** `rate` on a flow (FLOW003 demands one on a foreign flow) and an `age`, `size`, `latency` quantity. A `rate 50 req/s` is an assumption the model carries; nothing checks it, and nothing relates it to a number of workers. The following are therefore **unstatable** today, and the page says so rather than pretending:

- "the grader fleet of N workers sustains 2,000 submissions per second";
- "p99 grading latency is under 1 s at 10x load";
- "the cost per 1,000 learners is under X";
- "the leaderboard store survives a hot key".

What would be needed to state a scale claim honestly (each is a missing piece, not a missing word):

1. **A cost per step as a measured fact.** For T3 there is an honest static *upper bound*: `fuel_cap` steps at a measured nanoseconds-per-step gives a worst-case CPU time per submission. The step count is a constant in the problem (static); the per-step cost is a measurement on a named machine class (class C evidence). The claim is `worst_case_cpu(grade) <= fuel_cap * c`, with `c` recorded as an evidence **event** (a benchmark run bound to a commit), not as a literal.
2. **An arrival model as a declared assumption.** `assumed "peak 400 submissions/s" ... owner= until=` (DF 1): an owner-asserted fact with an expiry, because nobody can derive it from code.
3. **A relation, not a number:** Little's law (`workers >= arrival_rate * mean_service_time / target_utilization`) as a `bound` whose inputs are (1) and (2) and whose `target_utilization` is an explicit parameter. The claim is *conditional*: "if the arrival assumption and the benchmark hold, N workers suffice". It would be Unresolved while either input is missing, which is what we want (fail closed).
4. **A recorded load test** as a frob evidence event of kind `run`, tied to the commit (EF decision 6: runs are recorded facts, not CI log scraping), with its parameters (arrival rate, mix, duration) and its result (percentiles).
5. **Configuration facts** that bound the unbounded: a worker count and a per-worker memory limit in committed config (`config` and GUAR003 over the Terraform or manifest), because "a runaway guest cannot take the box" is a limit on the interpreter's heap (`cells`) **and** the container's memory limit, and the second is configuration, not code.

This is not a sandbox: a per-container memory limit is the ordinary resource limit every service has and costs nothing per submission.

## 6. What frob and gob give the service

The service is a Rust (or Rust plus web) product that **consumes** these workspace crates as libraries. Read from the crate sources on `origin/dev-next`; the effect check is a grep, not a proof, and says what to audit.

| Crate | What the service uses it for | Effect surface (grep) | Verdict |
|---|---|---|---|
| `gob-languages` | tree-sitter grammars behind features (Rust, Python, TS/TSX, JS/JSX, Go, Java, C, C++, C#, shell, ...), **bounded parsing** (`ParseLimits { max_bytes, timeout }`), `nesting_depth`, cached queries | no `fs`, no `process`, no net; a thin layer over `tree-sitter 0.27` | the grader's parser; ideal. Needs a **counted** budget (a node or progress budget) in place of the wall `timeout` for determinism (4.4) |
| `gob-pattern` | the declarative pattern-rule engine: grammar-level `pattern` rules with `$X`/`$$$ARGS` metavariables, `follows`/`precedes`/`regex`/`constraints`, a `fix` template | reads rule files; no process | **T1 verbatim**: a problem's structural checks are `gob-pattern` rules. Load rules from the content-addressed problem directory, not from a path the learner influences |
| `gob-ir` | the universal term model U, scope graph, canonical facet stream, a Kleene rule evaluator (three-valued: matches the `inconclusive` verdict) | a `Command`/fs mention (audit before linking) | canonical hash for the cache key; the three-valued evaluator for T1 |
| `gob-symbols` | adapters that fold a file into U, symbol views, call graph, `Digests` (`sig`, `body`, `doc`, `attr`) | `fs`, `Command` and `net` strings exist in the crate; most are slot-extraction tables, not calls | T5 feedback (call graph, "may block"); **keep it out of the grader's dependency closure** or link only its in-memory `parse` and `fold` entry points, and let `never grader uses fs.write` / `process.spawn` prove it (the crate is in the closure the claim walks) |
| `gob-caps` | the language and capability matrix (`Lang`, `Fidelity`, `Capability`) | none | which languages T1 and T5 may offer; one source of truth for "what can we say about Rust vs JS" |
| `gob-frameworks` | framework route discovery | none relevant | only for dogfooding the boundary rules on code-illion's own `api` |
| `gob-exec`, `gob-git`, `gob-serve` | process execution, git, a server | `process.spawn` and net by purpose | **must not** be in the grader's closure: a dependency with the forbidden atom is exactly what `never grader uses process.spawn` is for |

The tree-sitter grammars are C code behind a safe Rust API. A memory-safety bug in a grammar's generated parser, triggered by a hostile file, is the one *native-code-on-untrusted-input* surface left. Mitigations that are not sandboxing: the byte and nesting caps before parsing, fuzzing the grammars, a pinned grammar set reviewed on upgrade, and the worker being a stateless, restartable process whose crash is an infra fault. If that residual is unacceptable the next step up is the WASM build of the same grammars run inside a Wasm runtime, which **is** a sandbox and which the owner may judge out of budget; this page flags the decision and does not take it.

**No local checkout of lograder was found** next to the frob repo (`C:/Users/logan/Projects` contains only `frob`), so the current grading design there was not skimmed and nothing here claims alignment with it.

## 7. Expressivity report

What the current language says well, awkwardly, and cannot say, for this product. "Fit" is against the language as LANGUAGE.md records it, not against a hypothetical v1.

### 7.1 Says well

| Need | Mechanism | Why it fits |
|---|---|---|
| Hidden tests never reach the client | labels and `clearance` on `problem_hidden` and `browser`, FLOW001, `noflow` | the lattice does exactly this; two stores make the split one-line each |
| The untrusted entry point is checked | `boundary ... endorse` chain, `sealed` and `enforced` obligations, negative evidence | BD gives per-port coverage and demands a test that refuses |
| "The grader never runs code" as a checked property | `never N uses A` over the call graph (CLAIM004); unknown fails closed | transitive, and a dynamic dispatch is a finding, not a silent pass |
| Every outcome of grading is handled | `closed` outcome sets, exhaustive arms (MDL022), `fails with`, PLAN006 per arm | `inconclusive` is a first-class outcome, so Rice's theorem is in the type |
| Redelivery safety | `offers delivery = at_least_once` (spec), PLAN016 widened, `idempotent` plus `for idempotent` evidence | one offer produces the obligation on the consumer |
| Tests do not need the cloud | the `double` item with conformance and the fault case | a fake queue that never redelivers is `double-unverified`, not trusted |
| Staleness the product accepts | `age 30 s;` on a flow, `needs age <= ...` (spec) | declared and checked, not a comment |
| A lost update | `exclusive` and PLAN066 to 068 (spec), `op="incr"` proven by shape | the hot-spot rules are the concurrency page's own examples |
| Problem evidence | the runner as the evidence unit, `oracle`/`compares`, two kinds for a critical owner | a ranked board is exactly where "critical" should bite |

### 7.2 Says awkwardly

| Need | The workaround | What it costs |
|---|---|---|
| "this data is hostile and is never executed" | one trust level and a `///` sentence on `b_envelope`; `never` claims for the sinks | trust is one axis: "authenticated and well formed" and "safe to run" are conflated; the sentence carries the meaning |
| "this node is a pure function" | `never grader uses clock, rng, env.read, net, fs.write, ...` one claim per atom | ten claims for one idea; no symbol-level subject (only a node), so the pure `grade` function inside a node that also does I/O cannot be stated |
| "the grader has no authority, with one named exception" | `forbid ATOM except via SEL` | `forbid` is spec-only (not in `keywords.rs`); the `except via` form has no counterpart on `claim never`, so the claim and the forbid disagree about the one parser |
| code that ships from our repo and runs on the user's machine | `may eval` on the `web` node plus a `foreign` `browser` node and `noflow` | no "runs in" relation: the owned runner is `trusted` by ownership, hostile by location |
| the browser may `eval`, and `ceiling foreign { never uses eval; }` would say it must not | omit the ceiling for this atom; or an `accept` with a reason | the ceiling is the right default and the wrong tool for a sandbox the browser provides |
| a ranked and an unranked result on one flow | two flows (`f_submit`, `f_progress`) and a `noflow` to the score store | node-granular, so it works only because the structure was shaped to it; data-granular integrity ("a ranked score derives only from grader verdicts") is not stateable |
| "per-user work is serial" | `needs ordering >= per_key` plus a per-key queue | CC 3.2 narrows a topic with one consumer, not "one consumer per key" (G5) |
| "a second build of the same function agrees with the first" | the `double` item | specified for owned *stores*, not a second implementation (G10) |
| thousands of problems as model entities | a runner over a data glob, one `artifact` for the catalogue | no way to say a *property of every problem* in the model (e.g. "every ranked problem has a reference_b"); the check lives in a test, not the model |
| a dead-letter queue and a poison message | a node, a flow, and an `inconclusive` outcome | works, but "after 3 attempts the message moves here" is prose in `on_fault` |

### 7.3 Cannot say

| Need | Why |
|---|---|
| a throughput, latency percentile, capacity or cost claim | `utilization` is deleted; `bound` metrics are Unresolved; no relation between a `rate`, a service time and a worker count (section 5.3) |
| memory and step bounds of a guest interpreter | no atom for allocation, no `bound steps` over a loop the code owns; only a proof harness cited as evidence |
| a function is deterministic and its result may be cached by a key | no step fact for it; purity is the *absence* of effect atoms, which says nothing about a data-dependent iteration order |
| the *guest* language has no escape | the model sees host atoms only; guest semantics is the interpreter's tests |
| "every problem in the data directory is well formed" | content is data, not model; no `for each` over a glob into entities |
| the ranked policy as a theorem ("a score derives only from a server-side verdict") | no dataflow integrity at datum granularity |

### 7.4 The gaps, with a proposed ticket and a size

Size: **S** a day or two, **M** about a week, **L** several weeks or a design decision first. "Needs" names the page or ticket the gap rests on.

| # | Gap | Proposed ticket title | Size | Needs |
|---|---|---|---|---|
| G1 | `forbid` is specified and unparsed; `thread` has no detector rows, so `forbid thread` and `never ... uses thread` decide nothing | grimble: parse `forbid ATOM [except via SEL] [at SEL]` and add it to the keyword table; give the `thread` atom its first detector rows | M | CAP 8.1; CC 5.1 |
| G2 | no label for "hostile data that is never executed"; trust conflates identity, well-formedness and safety to run | grimble: `taint` with a code sink set (`eval`, `process.spawn`, `import`) so "untrusted text reaches no interpreter" is one statement | L | CAP 9 (`taint`, open) |
| G3 | the dependency closure: a tree-sitter or std dependency that uses `ffi` or `unsafe` is outside the owned set | grimble: a pack row table of vetted external callees ("`tree_sitter::Parser::parse` is pure, bounded, `ffi` by design") so an unknown callee in a dependency is decidable, not an `accept` per call | M | CAP 4, `unbounded-effect/unvouched-dependency` |
| G4 | purity and determinism: ten `never` claims, no symbol subject, no word for "result is a function of its inputs" | grimble: `never` over a selector (a unit), and a step fact `deterministic` with the three verdicts of SP (a `pure` shorthand over the ambient atoms is sugar) | M | SP 3, CP 8 |
| G5 | per-key single-writer is not recognised as serial | concurrency: narrow a keyed consumer ("one consumer per key, `offers ordering = per_key`") to serial for that key in CC 3.2, with the config proof | M | CC 3.2; DS GUAR003 |
| G6 | resource bounds of a guest interpreter: fuel, cells, depth, as checkable facts | capabilities: a `bound` over an owned counter (`fuel`) discharged by a proof harness and a property test, and an allocation atom with a `cells` slot | L | EF decisions 5 and 6 (certificates); ES 4 |
| G7 | mutation adequacy ("every wrong solution fails", "every mutant of the reference is killed") has no evidence kind | evidence: a `mutation` kind with a kill ratio and a declared-equivalent list, counted as a distinct kind for a critical owner | M | ES 4 |
| G8 | data-granular integrity for ranked results ("only server-side verdicts") | flow integrity: a node-level `noflow` works only by structure; add `derives` / `reach only via` claim or an integrity label per flow | L | BD 1; open |
| G9 | code owned by one node that executes in another (a runner shipped to the browser) | grimble: `runs_in NODE` on `owns`, so grants (`may eval`) and ceilings apply to where it runs | M | grmb-entities 4.1 |
| G10 | the `double` item covers stores, not "a second build of the same function" (browser WASM vs native) | evidence-foundations: generalise `double` to `variant` (`unit`, `agrees_with`) with the same conformance rule | S | EF 6.2 |
| G11 | cost, capacity, latency claims with honest conditions | capacity: a `bound workers` claim composed from a measured cost event, an `assumed` arrival rate and a stated target, Unresolved when an input is missing; and `frob evidence` kind `run` with parameters and percentiles | L | EF decision 6; DF 1; the deleted `utilization` |
| G12 | dead-letter and a retry bound are prose | planning: a `park NODE` arm in `on_fault retry max N else park dlq` that names the node and creates the flow check | S | planning-ambient-faults 15.1 |
| G13 | model-over-data: a rule over every problem directory | grimble: a `template` that expands over a data glob into `artifact` rows (one per `problem.toml`), so "every ranked problem has a second reference" is a model rule | L | grmb-grammar-scoping 4.7 (`template`) |
| G14 | verdict cache keying and its soundness (what may share a key) | step-properties: a `cacheable by (A, B)` step fact whose obligation is G4's determinism plus a key-completeness test | M | SP; G4 |

### 7.5 The five that matter most, by how much of the product's promise rests on them

1. **G1: make `forbid` real.** H3 ("never runs anything dangerous") is the product's reason to exist, and today its strongest sentence is spec-only and its `thread` half decides nothing.
2. **G6: resource bounds of an interpreter we own.** T3 is safe by construction only if fuel, memory and depth are enforced; the model can say the effects are absent and cannot say the work is bounded.
3. **G4: determinism and purity as a step fact.** "Grading is a pure function" is the premise of the cache, the dedupe, the scale story and the idempotency proof, and it is currently ten unrelated `never`s and a hope.
4. **G11: an honest capacity claim.** Success is exactly the case where the model is silent, and it is silent on purpose after `utilization` was removed; the replacement has to be built from evidence, not a literal.
5. **G2: hostile data that is never interpreted.** The submission is the one thing everyone in the system must not trust and must not run; the language has a good word for the first and none for the second.

## 8. What this pilot asks for, and does not

- It asks for no new keyword that the existing design pages do not already carry. Everything marked `PROPOSED` is a *slot value* or a *clause position* (`op="insert"`, `clock(kind="monotonic")`), not a word.
- `forbid`, `offers`, `needs`, `shared`, `exclusive`, `double`, `artifact` and `critical` are spec in draft pages; the pilot uses them as written so that the tickets they sit behind (G1, DS D1, CC, EF 6.2) get a concrete consumer.
- It decides nothing: levels, techniques and the tiers of section 3 are the pilot's proposal; the owner's constraint (H1 to H3) is the only given.
- Not done and not claimed: no build, no measurement, no read of any repository other than frob (no lograder), and no check that the model of section 2 parses (this page is not on the `.grmb` path; the CI that parses `design/**` does not read a code fence in a design page).
