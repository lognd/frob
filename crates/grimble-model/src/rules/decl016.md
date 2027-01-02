<!-- mdtest: rule=DECL016 -->
# DECL016 interface-super-unlisted

A node implements an interface but does not list its super.

## What it does

When a node says `implements I;` and I extends J, directly or through others, the node has to say `implements J;` too. The error names the super that is missing.

## Why it matters

Every interface a node implements is written on the node, so a search for `implements J` finds all of them.

## Remedy

Add `implements J;` to the node.

## Examples

### Fires case 1

```grmb expect=fire file=design/model.grmb
grimble = "2";
module m;
interface j {
  attr a: int;
}
interface i : j {
  attr b: int;
}
node n : trusted {
  clearance Secret;
  implements i;
  attr a = 1;
  attr b = 2;
}
```

### Clean case 2

```grmb expect=clean file=design/model.grmb
grimble = "2";
module m;
interface j {
  attr a: int;
}
interface i : j {
  attr b: int;
}
node n : trusted {
  clearance Secret;
  implements i;
  implements j;
  attr a = 1;
  attr b = 2;
}
```
