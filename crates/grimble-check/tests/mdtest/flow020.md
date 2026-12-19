<!-- mdtest: rule=FLOW020 -->
# FLOW020 offer-outside-surface

An `offers ... via` provider lies outside the node's own `surface`.

## What it does

Fires once per `offers ATOM via U` on a node with a `surface` when a unit `U` selects is not covered by that surface. A provider selector that is a pattern and may reach outside is Unresolved. A node with no `surface` is FLOW009's concern, not this rule's.

## Why it matters

A provider outside the declared seam is a way in that the surface does not list.

## Remedy

Move the provider inside the `surface`, or widen the `surface` (a reviewed change).

## Examples

### Fires case 1

```text expect=fire file=design/model.grmb
grimble = "2";
module m;
node a : trusted { kind component; owns "a/**"; surface "a/api.py::*"; offers net.listen via "a/inner.py::helper"; }
node d : trusted { owns "design/**"; }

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
node a : trusted { kind component; owns "a/**"; surface "a/api.py::*"; offers net.listen via "a/api.py::route"; }
node d : trusted { owns "design/**"; }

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
