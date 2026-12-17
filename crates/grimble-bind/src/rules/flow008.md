<!-- mdtest: rule=FLOW008 -->
# FLOW008 flow-slack

A flow names more of its object than the code touches.

## What it does

Fires once per operand of a flow's `only` clause that no Must crossing edge from `A` to `B` targets, and prints the tight form. A node's own `surface` is exempt: an offered API nobody uses yet is legal. Unresolved when an edge of `A` cannot be placed and could be the use.

## Why it matters

`only` may not be narrower than the code (SYS014), and it may not be wider either: slack lets the next edit touch a unit no one reviewed.

## Remedy

Delete the unused operand.

## Examples

### Fires case 1

```grmb expect=fire file=design/m.grmb config="seamab"
grimble = "2";
module m;

node a : trusted {
  kind component;
  owns "a/**";
}
node b : trusted {
  kind component;
  owns "b/**";
}
node d : trusted {
  owns "design/**";
}
flow f : a writes b {
  only "b/api.py::*", "b/inner.py::*";
  sends Public;
}
```

### Clean case 2

```grmb expect=clean file=design/m.grmb config="seamab"
grimble = "2";
module m;

node a : trusted {
  kind component;
  owns "a/**";
}
node b : trusted {
  kind component;
  owns "b/**";
}
node d : trusted {
  owns "design/**";
}
flow f : a writes b {
  only "b/api.py::*";
  sends Public;
}
```
