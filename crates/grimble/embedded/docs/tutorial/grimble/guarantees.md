---
id: guarantees
title: Give a wire a contract
status: built
next: vmodel | Trace a need down to a design
defs: 6e934dfd4385379e
---

A wire flow is one whose far end can be absent, older or newer than the caller: its object is a store, a queue, a cache or an external node (set by `kind`). Each direction of it names a versioned contract, or the check reports FLOW014. A contract is a block beside the flow with a `shape` that names a type (a function is FLOW018) and a versioning line: write `sends Internal contract c;` on the flow, then `contract c { shape "src/lib.rs::Row"; versioning(scheme=semver, current="1.0.0", compat=backward); }` beside it.

What is written to a persisted object outlives every deploy, so its compat must be `compat=backward` or `compat=full`; `compat=forward` alone is FLOW014 again. FLOW015 compares the live shape of `Row` with a recorded pin, and until you record one it is an Unresolved finding (no-pin) that gates the run. Record the first pin with `grimble ack contract/c --reason "first shape"`. Any later shape change without a new version is reported; a change you mean moves the version and is acked again.

Two nodes released together say `ships with`, which exempts a non-persisted flow between them from the contract; a persisted flow never is exempt. The word is not taken on trust. FLOW016 fails a `ships with` unless both nodes' config clauses select the same Dockerfile, or the pair carries an approved `accept FLOW016` with `reason=config-opaque` for a deployment outside the repository. Here no config backs it, so the check fires:

```grmb expect=fire rule=FLOW016
grimble = "2";
module model;
node a : trusted { clearance Internal; kind component; owns "src/**"; ships with b; }
node b : trusted { clearance Internal; kind component; owns "web/**"; }
node d : trusted { clearance Internal; owns "design/**"; owns "grimble.toml"; owns ".gitignore"; }
```

A flow new since the base ref is judged absent until approved (`grimble approve flows`), so commit the model first. A wire flow with no contract then fires:

```grmb expect=fire rule=FLOW014
grimble = "2";
module model;
node a : trusted { clearance Internal; kind component; owns "src/**"; }
node db : trusted { clearance Internal; kind store; }
flow f : a writes db { sends Internal; }
```

Promises about an outage (`GOAL survives all but UNIT;`) read the same flows, and a stale entry is FLOW008. Run `grimble explain FLOW014 --text` for the rule page. Unknown fails closed: a wire the check cannot read is never a pass.
