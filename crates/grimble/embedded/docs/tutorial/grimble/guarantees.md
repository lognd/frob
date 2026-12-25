---
id: guarantees
title: Give a wire a contract
status: built
next: vmodel | Trace a need down to a design
defs: 6fd9ae8970682ddc
---

A wire flow is one whose far end can be absent, older or newer than the caller: its object is a store, a queue, a cache or an external node (set by `kind`). Each direction of it names a versioned contract: `sends Row contract c;`. Without one the check reports FLOW014. This model names the contract, so it is clean:

```grmb expect=clean
grimble = "2";
module model;
node a : trusted {
  clearance Internal; kind component; owns "src/**";
  may fs.read because="reads the notes file";
}
node db : trusted { clearance Internal; kind store; }
node d : trusted { clearance Internal; owns "design/**"; owns "grimble.toml"; owns ".gitignore"; }
flow f : a writes db { sends Internal contract c; }
contract c {
  shape "src/lib.rs::run";
  versioning(scheme=semver, current="1.0.0", compat=backward);
}
```

What is written to a persisted object outlives every deploy, so its contract must be `compat=backward` or `compat=full`. Two nodes released together say `ships with`, which exempts a non-persisted flow between them from the contract; a persisted flow never is exempt. Promises about an outage (`GOAL survives all but UNIT;`) read the same flows, and a stale entry is FLOW008. Run `grimble explain FLOW014 --text` for the rule page. Unknown fails closed: a wire the check cannot read is never a pass.
