<!-- mdtest: rule=DECL017 -->
# DECL017 optional-unguarded

A `where` reads an optional or top-level key with no `has` guard.

## What it does

A `where` condition that reads `attr K of V` must know that every node `V` can be has `K`. The bound interface guarantees it when it declares `K` as a required member. Otherwise the read needs a guard: `has attr K of V and ...`. A guard holds through `and`, through the right side of `or` after its false side, and is flipped by `not`.

## Why it matters

A read of a key a node lacks is undecided for that node, and an undecided member is never dropped. Asking for the guard makes the intent explicit: nodes without the key are excluded on purpose.

## Remedy

Guard the read: `where has attr layer of A and attr layer of A < 3`, or make the member required in the interface.

## Examples

### Fires case 1

```grmb expect=fire file=design/model.grmb
grimble = "2";
module m;
interface crate_node {
  optional attr layer: int;
}
node a : trusted {
  clearance Secret;
  implements crate_node;
  attr layer = 1;
}
node b : trusted {
  clearance Secret;
  implements crate_node;
  attr layer = 2;
}
claim fence {
  never A: crate_node depends on B: crate_node where attr layer of A < 3;
}
```

### Clean case 2

```grmb expect=clean file=design/model.grmb
grimble = "2";
module m;
interface crate_node {
  optional attr layer: int;
}
node a : trusted {
  clearance Secret;
  implements crate_node;
  attr layer = 1;
}
node b : trusted {
  clearance Secret;
  implements crate_node;
  attr layer = 2;
}
claim fence {
  never A: crate_node depends on B: crate_node where has attr layer of A and attr layer of A < 3;
}
```
