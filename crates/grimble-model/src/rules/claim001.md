<!-- mdtest: rule=CLAIM001 -->
# CLAIM001 claim-refuted

A claim's proposition is refuted by the declared flows, with the witness path.

## What it does

A `never A flows to B` claim is refuted when the data moved by the declared flows reaches B from A; the finding names the flow path. An `A flows to B` claim is refuted when no declared flow path moves data from A to B. A `bound latency TARGET <= Q` claim is refuted when the quantities declared with `attr delay = Q;` on a flow, or summed along the worst path of a scenario's steps, are above `Q` (compared exactly in base units; a declared lower bound over `Q` is refuted even when other steps declare nothing). A `never A depends on B` claim is refuted when the declared flows make A depend on B (a flow's subject depends on its object).

## Why it matters

A claim that is never evaluated passes silently; a refuted claim is the model contradicting its own assertion.

## Remedy

Remove the flow named in the witness, drop the claim, or fix the claim's operands.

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
  never a flows to b;
}
```

### Fires case 2

```grmb expect=fire file=design/model.grmb
grimble = "2";
module m;
node a : trusted {
}
node b : trusted {
}
claim c {
  a flows to b;
}
```

### Fires case 3

```grmb expect=fire file=design/model.grmb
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
  bound latency f <= 1 s;
}
```

### Clean case 4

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
  a flows to b;
}
```

### Clean case 5

```grmb expect=clean file=design/model.grmb
grimble = "2";
module m;
node a : trusted {
}
node b : trusted {
}
claim c {
  never a flows to b;
}
```
