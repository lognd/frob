<!-- mdtest: rule=FLOW013 -->
# FLOW013 flow-rest-unanswered

A label rests at a node with no answer for how it leaves.

## What it does

A label rests at a node when a flow direction carrying it ends there and the node keeps: its kind is `store`, `queue`, `cache` or `external`. A `sends` direction ends at the object of the flow, a `returns` direction at its subject. A `declassify` boundary on the flow that names the label lowers it, so the node leaves the closure. `Pii` is always owed an erasure; any other label is owed once a scenario writes `erases LABEL everywhere within Q;`.

The reason is `no-erasure` (`Pii` rests somewhere and no scenario erases it: one finding per model, so deleting the `erases` clause is never an escape), `no-delete` (a scenario erases the label and a node it rests in has no answer) or `external-unacknowledged` (the same, for a node of `kind external`). A flow that carries an owed label to an end that resolves to no node is a required Unresolved.

No answer can be read yet. The erased answer needs delete uses in effect summaries (slice L16), `expires` needs `offers retention` and its config rows, and `held` needs the rule form of `exempt`, so every resting node is unanswered today and the exit is an approved `accept FLOW013`. The reasons `backup-outlives`, `queue-replays` and `unmodelled-sink` are not built.

## Why it matters

Data that is copied into a search index, a queue or a vendor outlives the request that wrote it. An agent that adds the copy has also added an erasure obligation, and the finding lands on that change, not at the audit.

## Remedy

Run `grimble explain rest LABEL` to see each resting node and the flow that brought the label there. Write `erases Pii everywhere within 30 d;` on the scenario that closes an account, or stop the label with `boundary b declassify FLOW : Pii -> Public;` on the flow that should not carry it.

## Examples

### Fires case 1

```text expect=fire file=design/model.grmb
grimble = "2";
module m;
node a : trusted { kind component; owns "a/**"; }
node db : trusted { kind store; clearance Pii; }
node d : trusted { owns "design/**"; }
flow f : a writes db { sends Pii; }

=== a/__init__.py
=== a/api.py
def route():
    return 1
=== a/inner.py
def helper():
    return 1
=== b/__init__.py
=== b/api.py
def route():
    return 1
```

### Fires case 2

```text expect=fire file=design/model.grmb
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

=== a/__init__.py
=== a/api.py
def route():
    return 1
=== a/inner.py
def helper():
    return 1
=== b/__init__.py
=== b/api.py
def route():
    return 1
```

### Clean case 3

```text expect=clean file=design/model.grmb
grimble = "2";
module m;
node a : trusted { kind component; owns "a/**"; }
node db : trusted { kind store; clearance Pii; }
node d : trusted { owns "design/**"; }
flow f : a writes db { sends Pii; }
boundary b declassify f : Pii -> Public;

=== a/__init__.py
=== a/api.py
def route():
    return 1
=== a/inner.py
def helper():
    return 1
=== b/__init__.py
=== b/api.py
def route():
    return 1
```
