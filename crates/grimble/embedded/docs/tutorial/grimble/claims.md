---
id: claims
title: Claim what must never happen
status: built
next: usecases | Say why, as goals
defs: dc381e44e3360fc1
---

A claim states a promise about the flows and the check decides it: `never A depends on B`, `A depends on B only via C`, `A flows to B`, and the budget `bound fan_out` (also fan_in, writers and units_used). Here the flow cut skips the gateway, so three claims fail, one cannot be measured, and one budget is above what is measured. The claims r and a hold and print nothing:

```grmb expect=fire rule=CLAIM001
grimble = "2";
module model;
node api : trusted {
  clearance Public; owns "**";
  may fs.read because="notes";
}
node gw : trusted { clearance Public; kind external; }
node db : trusted { clearance Public; kind external; }
flow in : api calls gw { sends Public; returns Public; }
flow out : gw writes db { sends Public; }
flow cut : api writes db { sends Public; }
claim r { api flows to db; }
claim a { never db depends on api; }
claim b { api depends on db only via gw; }
claim c { bound fan_out api <= 1; }
claim d { bound writers db <= 1; }
claim e { bound fan_out out <= 1; }
claim g { bound units_used in <= 2; }
```

```text
design/model.grmb:14:11: error CLAIM001 `api depends on db only via gw` is refuted by the declared flow path cut, which passes no mediator
design/model.grmb:15:17: error CLAIM001 `fan_out api` is 2 (db, gw), over the bound 1: raising the bound is a model edit under review
design/model.grmb:16:17: error CLAIM001 `writers db` is 2 (api, gw), over the bound 1: raising the bound is a model edit under review
design/model.grmb:17:17: unresolved CLAIM003 `bound fan_out out`: `fan_out` counts on a node, and `out` is not one, so nothing is measured
design/model.grmb:18:1: error FLOW008 `units_used in` is 0 but the bound is 2: the budget is slack; tight form: bound units_used in <= 0;
```

CLAIM001 is a promise the flows refute. CLAIM003 is a claim the model cannot decide (out is a flow, not a node). FLOW008 is a budget above the measure, so a count never drifts up unreviewed. Run `grimble explain CLAIM001 --text` for the rule page. Unknown fails closed: an unmeasured claim is never a pass. A `never` or `only via` claim that holds with every edge of the nodes it reads placed (premise E1) is proven and owes no evidence; `grimble explain flow NAME` shows a flow's crossing, which allowed operands are unused, its approval and the claims that read it.
