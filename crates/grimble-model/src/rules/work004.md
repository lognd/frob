<!-- mdtest: rule=WORK004 -->
# WORK004 two-claims

Two plan items claim the same deliverable.

## What it does

A deliverable of a plan file under `design/plan/` is an `artifact` with `delivers KIND NAME` clauses (`delivers rule FLOW006;`, `delivers keyword surface;`). The delivered name is what "built" means for the item: the work registry looks for it in the code. This rule reports a `delivers KIND NAME` that an earlier item of the plan files already holds. The finding sits on the later item and names both. One item repeating its own clause is not reported here.

## Why it matters

A built fact needs one owner. If two items claim `rule FLOW006`, both flip to built when the rule lands, the slice that was meant to build it cannot be told from the one that only mentions it, and a later change of order or a closed ticket points at the wrong item.

## Remedy

Keep `delivers KIND NAME` on the one item that builds it. When a second item needs the same thing, name it in prose or make it `after` the first item.

## Examples

### Fires case 1

```grmb expect=fire file=design/plan/p.grmb
grimble = "2";
module m;
artifact slice_a : component_design {
  delivers rule FLOW006;
}
artifact slice_b : component_design {
  delivers rule FLOW006;
}
```

### Clean case 2

```grmb expect=clean file=design/plan/p.grmb
grimble = "2";
module m;
artifact slice_a : component_design {
  delivers rule FLOW006;
}
artifact slice_b : component_design {
  after slice_a;
  delivers rule FLOW007;
}
```
