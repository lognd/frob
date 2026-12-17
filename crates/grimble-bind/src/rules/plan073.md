<!-- mdtest: rule=PLAN073 -->
# PLAN073 plan-unresolved-ref

A `never uses` or `survives` reference names nothing.

## What it does

Fires per reference of an actor's `never uses` that names no step, and per reference of a goal's `survives` that names no actor or node. A misspelled name would otherwise make the clause silently vacuous.

## Why it matters

A prohibition or a survival claim that points at nothing proves nothing and cannot be told from a correct one.

## Remedy

Fix the spelling, or declare the step, actor or node.

## Examples

### Fires case 1

```grmb expect=fire file=design/m.grmb
grimble = "2";
module m;

system s {
  actor customer : human { never uses system.nothing; }
  goal customer { attr dimension = action; buy; }
  step customer.lands;
  scenario sc satisfies customer.buy { customer.lands -> end ok; }
}
```

### Clean case 2

```grmb expect=clean file=design/m.grmb
grimble = "2";
module m;

system s {
  actor customer : human { never uses system.pay; }
  goal customer { attr dimension = action; buy; }
  step customer.lands;
  step system.pay;
  scenario sc satisfies customer.buy { customer.lands -> end ok; }
}
```
