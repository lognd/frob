<!-- mdtest: rule=FLOW011 -->
# FLOW011 flow-data-against-verb

A grant on a flow whose operation class does not fit the flow's verb.

## What it does

Fires once per `reads` or `writes` flow with a `may` under it when the grant contradicts the verb. Reason `op-against-verb`: a `reads` flow with a grant that can change state (`fs.write`, `db.exec`, or a parent atom such as `fs` whose family includes a write), or a `writes` flow whose grants all only read (`fs.read`, `env.read`, `db.query`). A `calls` flow is never checked. A grant whose atom no registry names is Unresolved, never clean. Two reasons read the signatures of the crossing callees (Rust, Python and TypeScript): `returns-data` (a `writes` flow whose callee returns a value other than unit, a boolean or an error-only result) and `contract-wrong-side` (the contract's shape type is only returned by the callees of a `sends`, or only taken by those of a `returns`). A callee whose signature does not resolve is a required Unresolved (`type-unresolved`). Reason `async-returns-nothing` fires on a `reads` flow whose crossing callees are all declared `async` and return nothing (Rust `async fn`, Python `async def`, TypeScript `async`): no data can come back. A callee that is not async, or returns data, clears the flow; one that does not resolve is Unresolved. Link facts (LK 3.1) do not exist yet, so a `calls` flow is never checked for it.

## Why it matters

The verb is what a reader sees first. A `reads` flow that carries a write grant lies about the dependency, and a `writes` flow with only read grants claims a write nothing is allowed to do.

## Remedy

Narrow the grant to an atom of the verb's class, or change the flow's verb to `writes` or `calls`.

Write `writes` or `calls` when the callee only enqueues, or make it return the data.

## Examples

### Fires case 1

```text expect=fire file=design/model.grmb
grimble = "2";
module m;
node a : trusted { kind component; owns "a/**"; }
node b : trusted { kind component; owns "b/**"; surface "b/api.py::*"; }
node d : trusted { owns "design/**"; }
flow f : a reads b { sends Public; may fs.write; }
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

### Clean case 2

```text expect=clean file=design/model.grmb
grimble = "2";
module m;
node a : trusted { kind component; owns "a/**"; }
node b : trusted { kind component; owns "b/**"; surface "b/api.py::*"; }
node d : trusted { owns "design/**"; }
flow f : a reads b { sends Public; may fs.read; }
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

### Fires case 3

```text expect=fire file=design/model.grmb
grimble = "2";
module m;
node a : trusted { kind component; owns "a/**"; }
node b : trusted { kind component; owns "b/**"; surface "b/svc.py::*"; }
node d : trusted { owns "design/**"; }
flow f : a reads b { sends Public; }
=== a/__init__.py
=== a/run.py
from b.svc import put


def run():
    return put(1)
=== b/__init__.py
=== b/svc.py
async def put(x: int) -> None:
    return None
```

### Clean case 4

```text expect=clean file=design/model.grmb
grimble = "2";
module m;
node a : trusted { kind component; owns "a/**"; }
node b : trusted { kind component; owns "b/**"; surface "b/svc.py::*"; }
node d : trusted { owns "design/**"; }
flow f : a reads b { sends Public; }
=== a/__init__.py
=== a/run.py
from b.svc import put


def run():
    return put(1)
=== b/__init__.py
=== b/svc.py
async def put(x: int) -> int:
    return x
```
