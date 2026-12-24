<!-- mdtest: rule=FLOW019 -->
# FLOW019 grant-off-flow

A grant whose slot names a declared node is written on the node instead of the flow.

## What it does

Fires once per node-level `may` (not from a policy, not from a flow) whose `program`, `host` or `table` slot is exactly the name of a declared node (its full path, its last segment, or the `key "..."` clause written on it). A wildcard slot (`"*"` or a glob) that could name a declared node is Unresolved, never an error that no node is named.

## Why it matters

A permission whose object is another declared node is a dependency. Written on the node it hides the dependency from the flow graph and from approval.

## Remedy

Declare the flow `flow NAME : A reads|writes|calls B { may ATOM(...); }` and move the grant under it.

## Examples

### Fires case 1

```grmb expect=fire file=design/m.grmb
grimble = "2";
module m;
node a : trusted { kind component; owns "a/**"; may process.spawn(program="b"); }
node b : trusted { kind component; owns "b/**"; surface "b/api.py::*"; }
node d : trusted { owns "design/**"; }

```

### Clean case 2

```grmb expect=clean file=design/m.grmb
grimble = "2";
module m;
node a : trusted { kind component; owns "a/**"; may process.spawn(program="git"); }
node b : trusted { kind component; owns "b/**"; surface "b/api.py::*"; }
node d : trusted { owns "design/**"; }

```

### Fires case 3

```grmb expect=fire file=design/m.grmb
grimble = "2";
module m;
node a : trusted { kind component; owns "a/**"; may process.spawn(program="b-bin"); }
node b : trusted { kind component; owns "b/**"; key "b-bin"; surface "b/api.py::*"; }
node d : trusted { owns "design/**"; }

```

### Clean case 4

```grmb expect=clean file=design/m.grmb
grimble = "2";
module m;
node a : trusted { kind component; owns "a/**"; may process.spawn(program="b-bin"); }
node b : trusted { kind component; owns "b/**"; key "other"; surface "b/api.py::*"; }
node d : trusted { owns "design/**"; }

```
