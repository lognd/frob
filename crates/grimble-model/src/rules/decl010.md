<!-- mdtest: rule=DECL010 -->
# DECL010 interface-member-missing

A node implements an interface but does not set every member.

## What it does

A node that says `implements I;` has to set every member of I that is not `optional`. The error lists every missing member at once, with its type, and the members the node does set.

## Why it matters

A claim over an interface reads the members of every implementer. A member that is missing would have to be read as some default, so a missing member is an error instead.

## Remedy

Add each listed `attr KEY = VALUE;` to the node, or mark the member `optional` in the interface, or remove `implements`.

## Examples

### Fires case 1

```grmb expect=fire file=design/model.grmb
grimble = "2";
module m;
interface crate_node {
  attr crate: str;
}
node n : trusted {
  clearance Secret;
  implements crate_node;
}
```

### Clean case 2

```grmb expect=clean file=design/model.grmb
grimble = "2";
module m;
interface crate_node {
  attr crate: str;
}
node n : trusted {
  clearance Secret;
  implements crate_node;
  attr crate = "a";
}
```
