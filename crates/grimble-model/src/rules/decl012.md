<!-- mdtest: rule=DECL012 -->
# DECL012 name-shadows

A fn parameter or quantifier variable has the same name as a node.

## What it does

A parameter, or the variable of a `some` or `no`, named like a node makes `attr KEY of NAME` ambiguous between the variable and the node. The error gives the signature, or the quantifier, with a fresh name.

## Why it matters

A reader and the checker could disagree about which one a name means.

## Remedy

Rename the parameter or the variable.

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

### Fires case 2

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
fail "too high" when some io: crate_node where attr layer of io > 3;
```

### Clean case 3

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
