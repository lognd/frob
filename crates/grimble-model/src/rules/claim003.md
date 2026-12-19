<!-- mdtest: rule=CLAIM003 -->
# CLAIM003 claim-unresolved

A claim cannot be evaluated on this model, so it has no verdict.

## What it does

A statement-form `assumed` claim with no evidence is Unresolved. A `bound METRIC TARGET <= Q` claim is Unresolved when the target declares no quantity of that metric: a flow with no `attr delay = Q;` (for `latency`; `age`, `rate` and `size` are their own clauses), a scenario with a step on its path that declares no `attr delay`, a `retry` or `handle` on the path (repeats and handler paths are not summed), a metric that does not add along a path, or a target that is neither a flow nor a scenario. The message names the missing declaration and what was declared so far. A `never A flows to B`, `A flows to B` or `never A depends on B` claim is Unresolved when an operand resolves to no node, or when holes may hide a flow.

A `survives` claim is Unresolved (required) when the arms over the variants a crossing can raise differ (`variant-mixed`), when the variant set is not decided (`variant-undecided`: the code facts are bounds or unknown, or an outcome map is only assumed; a Rust waypoint whose function returns `Result<T, E>` with `E` a closed enum has decided facts, any other language or an erased or `#[non_exhaustive]` `E` has none, and an undecided set whose arms all end `end ok` is still Unresolved), when the crossing is only possible, or when the subject resolves to no goal or scenario. The fault edge never survives: no `on_fault` policy action ends `end ok`.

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
