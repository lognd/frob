<!-- mdtest: rule=CLAIM003 -->
# CLAIM003 claim-unresolved

A claim cannot be evaluated on this model, so it has no verdict.

## What it does

A statement-form `assumed` claim with no evidence is Unresolved. A `bound METRIC TARGET <= Q` claim is Unresolved because the model declares no measured value to compare with. A `never A flows to B`, `A flows to B` or `never A depends on B` claim is Unresolved when an operand resolves to no node, or when holes may hide a flow.

## Why it matters

An unevaluable claim is never reported as satisfied; the reason says what the model lacks.

## Remedy

Supply the missing evidence, or accept the claim with an `assumed` clause.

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
