<!-- mdtest: rule=WORK002 -->
# WORK002 built-still-planned

A page says its plan is planned and every deliverable is found.

## What it does

A design page `docs/design/**/X.md` and a plan file `design/plan/X.grmb` of the same name belong together. When the page header says `Implementation: planned` and the plan has at least one `delivers`, this rule reports the page if every `delivers KIND NAME` of every item resolves in the code. The finding sits on the first item of the plan. A probe the product cannot answer keeps the page quiet, so does any other header.

## Why it matters

The plan is done and the page still says it is not. Readers skip the page or rebuild what exists, and the header keeps a `draft` look no check ever moves.

## Remedy

Change the header to `Implementation: implemented`, or add the deliverable the plan still lacks as a `delivers` clause.

## Examples

### Fires case 1

```grmb expect=fire file=design/plan/p.grmb config="plan-claim=planned plan-found=rule:FLOW006"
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

### Clean case 2

```grmb expect=clean file=design/plan/p.grmb config="plan-claim=planned plan-absent=rule:NOSUCH999"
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
