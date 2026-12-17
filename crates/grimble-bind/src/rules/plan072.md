<!-- mdtest: rule=PLAN072 -->
# PLAN072 plan-leaf-unverified

A path of a scenario that writes terminal evidence has none of its own where it owes one.

## What it does

Applies only to a scenario that writes `verified_by` on at least one terminal (`end ok verified_by "t";`). Fires per terminal with no resolving evidence of its own when the scenario is `critical` (critical means two kinds of evidence, and composition is one kind), or for every terminal when `[grimble] composition = false`. With composition on (the default) a failing terminal with no evidence is covered by composition: the arms on it owe unit evidence (PLAN006) and the success terminal owes the system test (PLAN005). The first `end ok` terminal is PLAN005's while the scenario has no counting evidence. Evidence on an `end err` terminal never counts as the scenario's own for PLAN005.

## Why it matters

A critical path that no test walks is promised and unproven; composition is an argument, not a proof.

## Remedy

Write `verified_by` on the terminal, or turn composition on and drop `critical`.

## Examples

### Fires case 1

```grmb expect=fire file=design/m.grmb
grimble = "2";
module m;

system s {
  actor customer : human;
  goal customer { attr dimension = action; buy; }
  step customer.lands;
  step system.flaky : { ok, bad };
  scenario sc satisfies customer.buy fails with { bad } {
    critical;
    customer.lands -> system.flaky -!> end ok verified_by "tests/t.py::happy";
    handle { bad -> end err(bad); }
  }
}
```

### Clean case 2

```grmb expect=clean file=design/m.grmb
grimble = "2";
module m;

system s {
  actor customer : human;
  goal customer { attr dimension = action; buy; }
  step customer.lands;
  step system.flaky : { ok, bad };
  scenario sc satisfies customer.buy fails with { bad } {
    customer.lands -> system.flaky -!> end ok verified_by "tests/t.py::happy";
    handle { bad -> end err(bad); }
  }
}
```
