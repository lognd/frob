<!-- mdtest: rule=DECL015 -->
# DECL015 variable-unbound

A quantified claim variable is not bound to an interface.

## What it does

A `where` claim ranges over nodes. Each variable is written `A: I`, so it ranges over the nodes that implement `I`; the members of the claim are the ordered pairs of distinct implementers whose values satisfy the comparison. A variable with no interface, or one bound to an interface that does not declare the key the claim reads, is an error. The fix line is the rewritten claim.

## Why it matters

Without an interface, a node with no such attr would silently drop out of the claim. With one, a node that implements the interface but lacks the key is an undecided member, and DECL010 names the claims it blocks.

## Remedy

Bind each variable: `never A: crate_node depends on B: crate_node where attr layer of A <= attr layer of B;`. For every node, write `A: node`, the built-in interface every node implements.

## Examples

### Fires case 1

```grmb expect=fire file=design/model.grmb
grimble = "2";
module m;
interface crate_node {
  attr layer: int;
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
  never A depends on B where attr layer of A <= attr layer of B;
}
```

### Clean case 2

```grmb expect=clean file=design/model.grmb
grimble = "2";
module m;
interface crate_node {
  attr layer: int;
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
  never A: crate_node depends on B: crate_node where attr layer of A <= attr layer of B;
}
```
