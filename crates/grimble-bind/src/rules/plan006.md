<!-- mdtest: rule=PLAN006 -->
# PLAN006 plan-uncovered-arm

A collected error pair has no covering `verified_by ... for` evidence.

## What it does

Fires once per collected `(step, variant)` pair of a scenario that no resolving `verified_by SEL for STEP.VARIANT` covers, whether the clause is written on the scenario or on an impl of that step. The detail names the pair and the handle arm that takes it, or says it propagates. Unresolved when only a May selector could supply the evidence. Reported as Error: the rule table lists Advisory, but the severity model has no Advisory. Waypoints are unmodeled, so only scenario and impl clauses cover a pair. A `verified_by ... for PAIR` that names no outcome of a step its scenario uses, or of its own impl's step, is also reported (kind `unbound_evidence`) because evidence must be bound to the step it exercises.

An impl of a step declared `idempotent` owes `verified_by SEL for idempotent;` (kind `uncovered_fact`). The cited test must call the impl's unit at two or more call sites on different lines that share an argument, so the second call repeats the first with the same input. The detail says which part is missing: no clause, no test unit, one call, or no shared argument. With two impls of the step each owes its own clause. Unresolved when a call the walk cannot place could be the unit. Only the repeated call is checked: the assertions are not read yet, so a test that repeats the call and asserts nothing still passes. `for idempotent` on anything but an impl of an idempotent step is reported as `unbound_evidence`.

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
