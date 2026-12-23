<!-- mdtest: rule=FLOW013 -->
# FLOW013 flow-rest-unanswered

A label rests at a node with no answer for how it leaves.

## What it does

A label rests at a node when a flow direction carrying it ends there and the node keeps: its kind is `store`, `queue`, `cache` or `external`. A `sends` direction ends at the object of the flow, a `returns` direction at its subject. A `declassify` boundary on the flow that names the label lowers it, so the node leaves the closure. `Pii` is always owed an erasure; any other label is owed once a scenario writes `erases LABEL everywhere within Q;`.

The reason is `no-erasure` (`Pii` rests somewhere and no scenario erases it: one finding per model, so deleting the `erases` clause is never an escape), `no-delete` (a scenario erases the label and a node it rests in has no answer), `external-unacknowledged` (the same, for a node of `kind external`), `backup-outlives` (the node offers `retention(backup)` longer than the erasing window), `queue-replays` (a `queue` node offers a `retention` longer than that window) or `unmodelled-sink` (the label reaches a node that is no `store`, `queue`, `cache` or `external` but holds an `fs.write` or `log` grant, so it keeps somewhere the model does not name). A flow that carries an owed label to an end that resolves to no node is a required Unresolved.

A resting node is answered in one of three ways, and `grimble explain rest LABEL` says which:

- `erased`: a Must `DELETE` or `TRUNCATE` of the table named like the node, in a unit a Must-bound impl of a step the erasing scenario uses reaches over Must calls. The same delete in an unbound unit does not answer, and an open summary (an unresolved or May call on the way, or a May delete) is a required Unresolved. Non-SQL deletes and the `store` slot are not built.
- `held`: an `exempt FLOW013 owner=ID because="..."` written in the node, or `exempt FLOW013 on NODE owner=ID because="..."` at the top level. It is a permanent legal hold and answers every label that rests there. It takes no `until=` and no `ticket=`; an `accept` is not a hold.
- `expires`: the node offers `offers retention = Q;` (and `offers retention(backup) = Q;` when it has backups) no longer than the erasing window. The offer is not yet read against the infrastructure config that enforces it (GUAR003, distributed-stacks D5), so today it is a required Unresolved, not a pass. An offer longer than the window never answers.

An external node has no repository code to read, so its exit is `held` or an approved `accept FLOW013` until a node can carry `assumed`.

## Why it matters

Data that is copied into a search index, a queue or a vendor outlives the request that wrote it. An agent that adds the copy has also added an erasure obligation, and the finding lands on that change, not at the audit.

## Remedy

Run `grimble explain rest LABEL` to see each resting node and the flow that brought the label there. Write `erases Pii everywhere within 30 d;` on the scenario that closes an account, or stop the label with `boundary b declassify FLOW : Pii -> Public;` on the flow that should not carry it.

When the label cannot be deleted, say who holds it and why: `exempt FLOW013 owner=legal because="litigation hold";` in the node. A hold is listed by `grimble explain rest`.

## Examples

### Fires case 1

```grmb expect=fire file=design/m.grmb
grimble = "2";
module m;
node a : trusted { kind component; owns "a/**"; }
node db : trusted { kind store; clearance Pii; }
node d : trusted { owns "design/**"; }
flow f : a writes db { sends Pii; }
```

### Fires case 2

```grmb expect=fire file=design/m.grmb
grimble = "2";
module m;
node a : trusted { kind component; owns "a/**"; }
node db : trusted { kind store; clearance Pii; }
node d : trusted { owns "design/**"; }
flow f : a writes db { sends Pii; }
system s {
  actor u : human;
  goal u { attr dimension = action; close; }
  step u.go;
  scenario sc satisfies u.close {
    erases Pii everywhere within 30 d;
    u.go -> end ok;
  }
}
```

### Clean case 3

```grmb expect=clean file=design/m.grmb
grimble = "2";
module m;
node a : trusted { kind component; owns "a/**"; }
node db : trusted { kind store; clearance Pii; }
node d : trusted { owns "design/**"; }
flow f : a writes db { sends Pii; }
boundary b declassify f : Pii -> Public;
```

### Clean case 4

```grmb expect=clean file=design/m.grmb
grimble = "2";
module m;
node a : trusted { kind component; owns "a/**"; }
node db : trusted {
  kind store;
  clearance Pii;
  exempt FLOW013 owner=legal because="litigation hold 2026-114";
}
node d : trusted { owns "design/**"; }
flow f : a writes db { sends Pii; }
```
