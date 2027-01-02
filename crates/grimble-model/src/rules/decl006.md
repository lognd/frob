<!-- mdtest: rule=DECL006 -->
# DECL006 expr-type

A `where` condition whose types do not fit.

## What it does

A `where` condition is an expression. It must be a bool as a whole, `and`, `or` and `not` join bools, `<` and `<=` order int, number and quantity terms only, and `=`, `!=` and `in` compare terms of one type. The error names the term, its type, and the fix.

## Why it matters

A condition of the wrong type has no truth value, so the claim would silently include or drop every pair. The check runs at load time, before any member is lowered, so a wrong condition never produces a wrong verdict.

## Remedy

Compare the value: `where attr layer of A < 3`. To order something that has no order, use `=` or `!=`, or compare a number.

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
  never A: crate_node depends on B: crate_node where attr layer of A;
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
  never A: crate_node depends on B: crate_node where attr layer of A < 3;
}
```
