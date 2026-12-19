<!-- mdtest: rule=FLOW014 -->
# FLOW014 flow-wire-uncontracted

A direction of a wire flow has no versioned contract, or a persisted one is forward-only.

## What it does

Fires once per `sends` or `returns` direction of a flow whose object is a `store`, `queue`, `cache` or `external` node (a wire flow: the far end can be absent, older, newer or someone else's). The reason is `no-contract` (the direction names no `contract`), `no-compat` (its contract has no `versioning` or says `compat=none`), or `persisted-needs-backward` (the object is a `store`, `queue` or `cache` and the contract is `compat=forward` only). A non-persisted wire flow between two nodes that `ships with` each other is exempt; a persisted flow never is. A flow between two nodes that own code is not judged: that half of the wire fact is not read, so it is never a finding and never a pass.

## Why it matters

Two ends deployed apart will meet in versions nobody tested together. The contract and its compatibility promise are what make that survivable. What is written to persisted storage outlives every deploy, so a new reader must read old data.

## Remedy

Write `sends LABEL contract NAME;` and declare `contract NAME { shape "..."; versioning(scheme=semver, current="1.0.0", compat=backward); }`. For a persisted object use `compat=backward` or `compat=full`.

## Examples

### Fires case 1

```text expect=fire file=design/model.grmb
grimble = "2";
module m;
node a : trusted { kind component; owns "a/**"; }
node db : trusted { kind store; }
node d : trusted { owns "design/**"; }
flow f : a writes db { sends Row; }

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
node db : trusted { kind store; }
node d : trusted { owns "design/**"; }
flow f : a writes db { sends Row contract c; }
contract c { shape "a/lib.rs::Row"; versioning(scheme=semver, current="1.0.0", compat=forward); }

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
node db : trusted { kind store; }
node d : trusted { owns "design/**"; }
flow f : a writes db { sends Row contract c; }
contract c { shape "a/lib.rs::Row"; versioning(scheme=semver, current="1.0.0", compat=backward); }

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
