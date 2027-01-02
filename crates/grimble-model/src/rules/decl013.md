<!-- mdtest: rule=DECL013 -->
# DECL013 interface-key-outside

An item sets an interface key but does not implement the interface.

## What it does

A key declared in an interface may be set only by a node that implements that interface (or one that implements an interface extending it). Any other node, flow or plan item that sets it is an error.

## Why it matters

An item outside the interface that carries its key would silently fall outside every claim over the interface.

## Remedy

Add `implements I;` and the rest of the members, or delete the attr.

## Examples

### Fires case 1

```grmb expect=fire file=design/model.grmb
grimble = "2";
module m;
interface crate_node {
  attr layer: int;
}
node n : trusted {
  clearance Secret;
  attr layer = 0;
}
```

### Clean case 2

```grmb expect=clean file=design/model.grmb
grimble = "2";
module m;
interface crate_node {
  attr layer: int;
}
node n : trusted {
  clearance Secret;
  implements crate_node;
  attr layer = 0;
}
```
