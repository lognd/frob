<!-- mdtest: rule=DECL019 -->
# DECL019 implements-foreign

A pack file says that a node implements an interface.

## What it does

Only the model that owns a node may say `implements I;` for it, in the node or in an `extend node`. The same line in a file a pack supplies (`packs/ID/...`) is an error.

## Why it matters

A pack that made nodes implement interfaces could move them into or out of any claim over the interface.

## Remedy

Write `implements I;` in the node, or an `extend node`, of the model that owns it.

## Examples

### Fires case 1

```grmb expect=fire file=packs/p/model.grmb
grimble = "2";
module m;
interface i {
  attr a: int;
}
node n : trusted {
  clearance Secret;
  implements i;
  attr a = 1;
}
```

### Clean case 2

```grmb expect=clean file=design/model.grmb
grimble = "2";
module m;
interface i {
  attr a: int;
}
node n : trusted {
  clearance Secret;
  implements i;
  attr a = 1;
}
```
