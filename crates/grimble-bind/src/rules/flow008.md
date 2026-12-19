<!-- mdtest: rule=FLOW008 -->
# FLOW008 flow-slack

A flow names more of its object than the code touches.

## What it does

Fires once per operand of a flow's `only` clause that no Must crossing edge from `A` to `B` targets, and prints the tight form. A node's own `surface` is exempt: an offered API nobody uses yet is legal. Unresolved when an edge of `A` cannot be placed and could be the use.

Reason `outage`: an entry of a `GOAL survives all but UNIT, ...;` claim that no scenario of the goal needs is a stale entry, and fires with the entry named; it is Unresolved when a possible edge could need the unit.

Reason `ships`: a `ships with` pair that no declared flow joins fires, because there is no wire for the word to remove; it is Unresolved when a flow joins the pair but is not decided wire (the object owns code), never slack.

Also fires for a count budget above what is measured: `bound units_used F <= N;` (distinct units of the object the flow's crossing targets), `bound fan_out NODE <= N;`, `bound fan_in NODE <= N;`, `bound writers NODE <= N;` (flows whose subject moves data to the node). The finding prints the tight form. A budget over the measure is the same slack as an unused `only` operand: it lets the next edit grow unreviewed. A measure above the bound is CLAIM001; an edge that cannot be placed leaves the budget CLAIM003, never slack.

## Why it matters

`only` may not be narrower than the code (SYS014), and it may not be wider either: slack lets the next edit touch a unit no one reviewed.

## Remedy

Delete the unused operand, or lower the bound to the printed tight form.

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

### Fires case 3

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
flow f : a calls b {
  only "b/api.py::*";
  sends Public;
  returns Public;
}
claim k {
  bound units_used f <= 3;
}
```

### Clean case 4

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
flow f : a calls b {
  only "b/api.py::*";
  sends Public;
  returns Public;
}
claim k {
  bound units_used f <= 1;
}
```
