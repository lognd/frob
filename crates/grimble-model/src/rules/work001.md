<!-- mdtest: rule=WORK001 -->
# WORK001 claimed-built-not-found

A page claims its plan is built and a deliverable is not found.

## What it does

A design page `docs/design/**/X.md` and a plan file `design/plan/X.grmb` of the same name belong together. When the page header says `Implementation: implemented` (or `built`), every `delivers KIND NAME` of the plan must resolve in the code. This rule reports each item that delivers something the probe did not find, and names the item and the deliverable. A probe the product cannot answer (a `frob` verb, an unlinked config table) is not reported, and neither is a page whose header says anything else (`partial`, `planned`, or prose that starts with another word).

## Why it matters

A header written by hand stays true only until someone forgets it. Saying `implemented` about a plan whose rule or keyword does not exist sends the next reader to code that is not there, and hides the open work from `grimble status --view plan`.

## Remedy

Build the deliverable, or change the header to `partial` or `planned`. If the item is wrong, fix its `delivers` clause.

## Examples

### Fires case 1

```grmb expect=fire file=design/plan/p.grmb config="plan-claim=implemented plan-absent=rule:NOSUCH999"
grimble = "2";
module m;
artifact need_p : requirements {
  ref "x.md";
}
artifact req_p : requirement_spec {
  ref "x.md";
  satisfies need_p;
}
artifact slice_a : component_design {
  ref "x.md";
  satisfies req_p;
  delivers rule NOSUCH999;
}
```

### Clean case 2

```grmb expect=clean file=design/plan/p.grmb config="plan-claim=implemented plan-found=rule:FLOW006"
grimble = "2";
module m;
artifact need_p : requirements {
  ref "x.md";
}
artifact req_p : requirement_spec {
  ref "x.md";
  satisfies need_p;
}
artifact slice_a : component_design {
  ref "x.md";
  satisfies req_p;
  delivers rule FLOW006;
}
```
