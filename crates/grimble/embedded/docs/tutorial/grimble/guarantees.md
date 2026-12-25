---
id: guarantees
title: Give a wire a contract
status: built
next: vmodel | Trace a need down to a design
defs: cecb6f9121b0f225
---

A wire flow is one whose far end can be absent, older or newer than the caller: its object is a store, a queue, a cache or an external node (set by `kind`). Each direction of it names a versioned contract: `sends Internal contract c;`. Without one the check reports FLOW014. The contract is a block beside the flow: a `shape` that names a type (never a function: a shape that names a function is FLOW018), and a versioning line: write `sends Internal contract c;` on the flow, then `contract c { shape "src/lib.rs::Row"; versioning(scheme=semver, current="1.0.0", compat=backward); }` beside it.

What is written to a persisted object outlives every deploy, so its compat must be `compat=backward` or `compat=full`; `compat=forward` alone is FLOW014 again. A contract alone does not make the model clean. FLOW015 compares the live shape of `Row` with a recorded pin, and until you record one it is an Unresolved finding (no-pin) that gates the run. Record the first pin with `grimble ack contract/c --reason "first shape"`. From then on a required member added to the type breaks `compat=backward`, and any shape change without a new version is reported too; a change you mean to make moves the version and is acked again.

Two nodes released together say `ships with`, which exempts a non-persisted flow between them from the contract; a persisted flow never is exempt. The word is not taken on trust. FLOW016 fails a `ships with` unless both nodes' config clauses select the same Dockerfile, or the pair carries an approved `accept FLOW016` with `reason=config-opaque` for a deployment outside the repository. Here no config backs it, so the check fires:

```grmb expect=fire rule=FLOW016
grimble = "2";
module model;
node a : trusted { clearance Internal; kind component; owns "src/**"; ships with b; }
node b : trusted { clearance Internal; kind component; owns "web/**"; }
node d : trusted { clearance Internal; owns "design/**"; owns "grimble.toml"; owns ".gitignore"; }
```

Promises about an outage (`GOAL survives all but UNIT;`) read the same flows, and a stale entry is FLOW008. Run `grimble explain FLOW014 --text` for the rule page. Unknown fails closed: a wire the check cannot read is never a pass.
