<!-- mdtest: rule=DECL012 -->
# DECL012 name-shadows

A fn parameter has the same name as a node.

## What it does

A parameter named like a node makes `attr KEY of NAME` ambiguous between the parameter and the node. The error gives the signature with a fresh parameter name.

## Why it matters

A reader and the checker could disagree about which one a name means.

## Remedy

Rename the parameter.

## Examples

### Fires case 1

```grmb expect=fire file=design/model.grmb
grimble = "2";
module m;
interface crate_node {
  attr crate: str;
  attr layer: int in 0..=8;
}
node io : trusted {
  clearance Secret;
  implements crate_node;
  attr crate = "x";
  attr layer = 1;
}
fn low(io: crate_node) -> bool = attr layer of io <= 1;
```

### Clean case 2

```grmb expect=clean file=design/model.grmb
grimble = "2";
module m;
interface crate_node {
  attr crate: str;
  attr layer: int in 0..=8;
}
node io : trusted {
  clearance Secret;
  implements crate_node;
  attr crate = "x";
  attr layer = 1;
}
fn low(n: crate_node) -> bool = attr layer of n <= 1;
```
