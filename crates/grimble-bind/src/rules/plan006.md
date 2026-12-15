<!-- mdtest: rule=PLAN006 -->
# PLAN006 plan-uncovered-arm

A collected error pair has no covering `verified_by ... for` evidence.

## What it does

Fires once per collected `(step, variant)` pair of a scenario that no resolving `verified_by SEL for STEP.VARIANT` covers, whether the clause is written on the scenario or on an impl of that step. The detail names the pair and the handle arm that takes it, or says it propagates. Unresolved when only a May selector could supply the evidence. Reported as Error: the rule table lists Advisory, but the severity model has no Advisory. Waypoints are unmodeled, so only scenario and impl clauses cover a pair. A `verified_by ... for PAIR` that names no outcome of a step its scenario uses, or of its own impl's step, is also reported (kind `unbound_evidence`) because evidence must be bound to the step it exercises.

An impl of a step declared `idempotent` owes `verified_by SEL for idempotent;` (kind `uncovered_fact`). The cited test must call the impl's unit twice with the same unmodified arguments (two call sites on different lines that share an argument no line between them reassigns or mutates, or one site inside a loop with a literal bound of 2 or more whose variable is not an argument), and assert on the second call's result or on a state read made after it: an assertion before the second call, one on the first result only, and a test that asserts nothing do not count. A property test counts only when its strategy is not constant (`just(x)`, `sampled_from` of one element) and a generated value reaches the call. The assertion may sit in a same-file helper the test calls after the second call. The detail says which part is missing: no clause, no test unit, one call, no shared argument, `modified-between-calls`, `no-assertion`, `assertion-before-second-call`, `constant-strategy` or `generated-input-unused`. With two impls of the step each owes its own clause. Unresolved when a call the walk cannot place could be the unit. The reading is syntactic and per language (Python, Rust, TypeScript, C#): an assertion helper out of sight is Unresolved, never a pass. Test-defined store doubles are not yet refused (the store vocabulary is pending). `for idempotent` on anything but an impl of an idempotent step is reported as `unbound_evidence`.

## Why it matters

An error outcome that is handled or propagated but never exercised by a test is an unproven path.

## Remedy

Add `verified_by "path::test" for STEP.VARIANT;` to the scenario or to an impl of the step.

## Examples

### Fires case 1

```grmb expect=fire file=design/m.grmb
grimble = "2";
module m;

system s { title "S"; }
actor customer : human;
goal customer { attr dimension = action; buy; }
step customer.lands;
step system.flaky : { ok, bad };
scenario sc realizes customer.buy fails with { bad } { customer.lands -> system.flaky -!> end ok; }
```

### Clean case 2

```grmb expect=clean file=design/m.grmb
grimble = "2";
module m;

system s { title "S"; }
actor customer : human;
goal customer { attr dimension = action; buy; }
step customer.lands;
scenario sc realizes customer.buy { customer.lands -> end ok; }
```
