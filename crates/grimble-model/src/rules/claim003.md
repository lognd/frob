<!-- mdtest: rule=CLAIM003 -->
# CLAIM003 claim-unresolved

A claim cannot be evaluated on this model, so it has no verdict.

## What it does

A statement-form `assumed` claim with no evidence is Unresolved. A `bound METRIC TARGET <= Q` claim is Unresolved when the target declares no quantity of that metric: a flow with no `attr delay = Q;` (for `latency`; `age`, `rate` and `size` are their own clauses), a scenario with a step on its path that declares no `attr delay`, a `retry` or `handle` on the path (repeats and handler paths are not summed), a metric that does not add along a path, or a target that is neither a flow nor a scenario. The message names the missing declaration and what was declared so far. A `never A flows to B`, `A flows to B` or `never A depends on B` claim is Unresolved when an operand resolves to no node, or when holes may hide a flow.

## Why it matters

An unevaluable claim is never reported as satisfied; the reason says what the model lacks.

## Remedy

Declare the missing quantity (`attr delay = 300 ms;` on the flow or step the message names), supply the missing evidence, or accept the claim with an `assumed` clause.

## Examples

### Fires case 1

```grmb expect=fire file=design/model.grmb
grimble = "2";
module m;
node a : trusted {
}
node b : trusted {
}
flow f : a writes b {
  sends Public;
}
claim c {
  bound latency f <= 5ms; // unresolved: CLAIM003
}
```

### Clean case 2

```grmb expect=clean file=design/model.grmb
grimble = "2";
module m;
node a : trusted {
}
node b : trusted {
}
flow f : a writes b {
  sends Public;
}
claim c {
  never b flows to a;
}
```

### Clean case 3

```grmb expect=clean file=design/model.grmb
grimble = "2";
module m;
node a : trusted {
}
node b : trusted {
}
flow f : a writes b {
  sends Public;
  attr delay = 1500 ms;
}
claim c {
  bound latency f <= 2 s;
}
```
