<!-- mdtest: rule=FLOW009 -->
# FLOW009 flow-surface-missing

A flow whose object owns code names no surface.

## What it does

Fires once per flow `A calls|reads|writes B` where `B` owns code, the flow has no `only` clause, and `B` has no `surface`. "Everything" is never the default: a flow with no seam would let SYS014 pass every unit of `B`.

## Why it matters

A seam that is not written cannot be checked, and an unchecked seam is an unknown that passes by default.

## Remedy

Write `only SEL, ...;` on the flow, or give the object node one `surface SEL;` that every inbound flow shares.

## Examples

### Fires case 1

```text expect=fire file=design/model.grmb
grimble = "2";
module m;
node a : trusted { kind component; owns "a/**"; }
node b : trusted { kind component; owns "b/**"; }
node d : trusted { owns "design/**"; }
flow f : a writes b { sends Public; }
=== b/__init__.py
=== b/api.py
def route():
    return 1
=== b/inner.py
def helper():
    return 1
=== a/__init__.py
=== a/run.py
from b.api import route


def run():
    return route()

```

### Clean case 2

```text expect=clean file=design/model.grmb
grimble = "2";
module m;
node a : trusted { kind component; owns "a/**"; }
node b : trusted { kind component; owns "b/**"; surface "b/api.py::*"; }
node d : trusted { owns "design/**"; }
flow f : a writes b { sends Public; }
=== b/__init__.py
=== b/api.py
def route():
    return 1
=== b/inner.py
def helper():
    return 1
=== a/__init__.py
=== a/run.py
from b.api import route


def run():
    return route()

```
