<!-- mdtest: rule=FLOW021 -->
# FLOW021 flow-seam-drift

A flow whose crossing units changed their signatures since the flow was acked.

## What it does

Reads each `[[seam_pin]]` that `grimble ack flow/NAME` recorded in `grimble.lock`. The pin lists every unit the flow's ends cross, with a digest of its public signature (parameter types, return type, return shape and whether it is `async`; Rust, Python, TypeScript and TSX). The finding fires when a pinned unit now has a different digest, when the crossing now calls a unit the pin does not list, or when a pinned unit is no longer crossed or no longer exists. A flow with no pin is not read: acking it is the opt-in. A pin whose flow is gone from the model, or no longer has two distinct ends, is reported as orphaned; acking the flow by name, or `grimble ack --all`, drops it. A flow needs two distinct ends to be pinned. A signature that names a type that cannot be read is a required Unresolved (`type-unresolved`), and a crossing unit in a language other than Rust, Python or TypeScript is a required Unresolved (`fidelity`), never clean. The digest covers the type names in the signature and whether the unit is async (a unit turning async or sync is drift), not the bodies of those types.

## Why it matters

Both ends of a flow were agreed against the signatures they saw. When a signature moves under the pin, the other end is working from a stale agreement and nobody said so.

## Remedy

Read the changed unit, make sure the consuming end still fits it, then run `grimble ack flow/NAME --reason "..."` to record the new signatures, or `grimble ack --all --reason "..."` to re-pin every recorded seam at once (it never creates a new pin). See `grimble explain FLOW021`.

## Examples

### Fires case 1

```grmb expect=fire file=design/m.grmb
grimble = "2";
module m;
node a : trusted { kind component; owns "a/**"; }
node b : trusted { kind component; owns "b/**"; }
node d : trusted { owns "design/**"; }
flow f : a calls b { sends Public; }
```

```python file=a/run.py
from b.svc import put


def run():
    return put(1)
```

```python file=b/svc.py
def put(x: int) -> int:
    return x
```

```toml file=grimble.lock
version = 2
digest_scheme = 2

[[seam_pin]]
flow = "flow/f"

[[seam_pin.unit]]
unit = "b/svc.py::put"
digest = "stale"
```

### Clean case 2

```grmb expect=clean file=design/m.grmb
grimble = "2";
module m;
node a : trusted { kind component; owns "a/**"; }
node b : trusted { kind component; owns "b/**"; }
node d : trusted { owns "design/**"; }
flow f : a calls b { sends Public; }
```

```python file=a/run.py
from b.svc import put


def run():
    return put(1)
```

```python file=b/svc.py
def put(x: int) -> int:
    return x
```
