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

```grmb expect=fire file=design/m.grmb config="seamab"
grimble = "2";
module m;
node b : trusted { kind component; owns "b/**"; surface "b/api.py::*"; offers net.listen via "b/inner.py::helper"; }
node d : trusted { owns "design/**"; }

```

### Clean case 2

```grmb expect=clean file=design/m.grmb config="seamab"
grimble = "2";
module m;
node b : trusted { kind component; owns "b/**"; surface "b/api.py::*"; offers net.listen via "b/api.py::route"; }
node d : trusted { owns "design/**"; }

```
