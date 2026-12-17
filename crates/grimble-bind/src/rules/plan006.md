<!-- mdtest: rule=PLAN006 -->
# PLAN006 plan-uncovered-arm

A collected error pair has no covering `verified_by ... for` evidence.

## What it does

Fires once per collected `(step, variant)` pair of a scenario that no resolving `verified_by SEL for STEP.VARIANT` on the scenario itself covers. The arm is the scenario's obligation, owed at system level: a clause on an impl of the step is component evidence of another owner and does not cover it. The detail names the pair and the handle arm that takes it, or says it propagates. Unresolved when only a May selector could supply the evidence. Reported as Error: the rule table lists Advisory, but the severity model has no Advisory. A `verified_by ... for PAIR` that names no outcome of a step its scenario uses, or of its own impl's step, is also reported (kind `unbound_evidence`) because evidence must be bound to the step it exercises.

When an impl of the step writes arm evidence (`verified_by SEL for STEP.VARIANT;`, or the arm-first form `VARIANT verified_by SEL;`), the arm is the impl's obligation instead (kind `uncovered_impl_arm`): the scenario no longer owes it, and one finding on the impl names every outcome of the step that no resolving arm evidence of its impls covers (language-v3-exploration.md 9). Files that write no arm evidence on an impl are unchanged.

Each outcome-map entry of an impl chain waypoint (`SOURCE => VARIANT` in the waypoint body) is the waypoint's obligation (kind `uncovered_map_entry`, anchored on the waypoint): it owes a counting `verified_by SEL for STEP.VARIANT;` in that waypoint's body, where STEP is the impl's step. Evidence on the impl or on the scenario does not cover it. One obligation per distinct variant the waypoint maps to. A `for` in a waypoint body that names no entry of that waypoint, or `for idempotent` there, is `unbound_evidence`; a waypoint clause that cites no test unit is VMOD014.

An impl of a step declared `idempotent` owes `verified_by SEL for idempotent;` (kind `uncovered_fact`). The cited test must call the impl's unit twice with the same unmodified arguments (two call sites on different lines that share an argument no line between them reassigns or mutates, or one site inside a loop with a literal bound of 2 or more whose variable is not an argument), and assert on the second call's result or on a state read made after it: an assertion before the second call, one on the first result only, and a test that asserts nothing do not count. A property test counts only when its strategy is not constant (`just(x)`, `sampled_from` of one element) and a generated value reaches the call. The assertion may sit in a same-file helper the test calls after the second call. The detail says which part is missing: no clause, no test unit, one call, no shared argument, `modified-between-calls`, `no-assertion`, `assertion-before-second-call`, `constant-strategy` or `generated-input-unused`. With two impls of the step each owes its own clause. Unresolved when a call the walk cannot place could be the unit. The reading is syntactic and per language (Python, Rust, TypeScript, C#): an assertion helper out of sight is Unresolved, never a pass. Test-defined store doubles are not yet refused (the store vocabulary is pending). `for idempotent` on anything but an impl of an idempotent step is reported as `unbound_evidence`.

## Why it matters

An error outcome that is handled or propagated but never exercised by a test is an unproven path.

## Remedy

Add `verified_by "path::test" for STEP.VARIANT;` to the scenario that holds the arm, or, for an outcome-map entry, to the body of the waypoint that holds the map.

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
scenario sc satisfies customer.buy fails with { bad } { customer.lands -> system.flaky -!> end ok; }
```

### Clean case 2

```grmb expect=clean file=design/m.grmb
grimble = "2";
module m;

system s { title "S"; }
actor customer : human;
goal customer { attr dimension = action; buy; }
step customer.lands;
scenario sc satisfies customer.buy { customer.lands -> end ok; }
```
