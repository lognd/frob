---
id: vmodel
title: Trace a need down to a design
status: built
next: loop | Read a finding and fix it
defs: 476bc789d76bc617
---

The V-model joins what is wanted to what is built. A need is an artifact at the requirements level, a design is an artifact at a design level, and `satisfies` joins them: the design satisfies the need. Each artifact carries a `ref` to the document or code it stands for (without one it is MDL014). A need that no design satisfies is a promise with nothing behind it, and the error is VMOD001:

```grmb expect=fire rule=VMOD001
grimble = "2";
module m;
artifact need_a : requirements {
  ref "docs/needs.md#a";
}
```

The other direction is checked too. A design that satisfies no requirement has no stated reason to exist, and the error is VMOD002. Declare `satisfies need_a;` inside a design for the need above and both findings go away, because the link gives the need a design and the design a reason:

```grmb expect=fire rule=VMOD002
grimble = "2";
module m;
artifact des_a : system_design {
  ref "src/lib.rs::run";
}
```

Evidence is checked as well. A `verified_by` clause on a scenario must cite a test, and a clause that cites ordinary code such as `src/lib.rs::run` is not evidence: the error is VMOD014, and the scenario keeps its PLAN005 finding. Cite the test instead, for example `tests/t.rs::it_works`:

```grmb expect=fire rule=VMOD014
grimble = "2";
module m;
system s { }
actor customer : human;
goal customer { attr dimension = action; buy; }
step customer.lands;
scenario sc satisfies customer.buy { customer.lands -> end ok; verified_by "src/lib.rs::run"; }
```

Run `grimble explain VMOD001 --text` for a rule page; VMOD002 and VMOD014 have one too. Richer closure rules, evidence states such as bound, stale and verified, and release scopes are designed and not built yet, so they are not taught here.
