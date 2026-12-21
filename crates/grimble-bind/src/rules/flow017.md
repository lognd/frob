<!-- mdtest: rule=FLOW017 -->
# FLOW017 flow-double-drift

A double whose unit drifted from the real callee it stands in for.

## What it does

Reads each `double` that `stands_for` a flow. Reason `signature`: a public unit selected by the double's `unit` has the same name as a crossing callee of the flow but different parameter or return types (Rust and Python). A double whose `unit` selects no readable file, or a signature that names a type that cannot be read, is a required Unresolved (`type-unresolved`), never clean. A double that stands for a unit instead of a flow is not read. Reason `shape`: the double's unit takes (`sends`) or returns (`returns`) a type that the double's own file declares under the flow contract's shape name, and its members differ from the contract's (a member the contract lacks, or a required member missing); members that cannot be read are a required Unresolved. The reasons `error-invented` and `error-missing` are not built: signature facts carry no raised errors.

## Why it matters

A test that passes against a fake that no longer matches the real unit proves nothing about the flow.

## Remedy

Change the fake to take and return what the real callee takes and returns, or point `unit` at the fake that does.

## Examples

### Fires case 1

```grmb expect=fire file=design/m.grmb
grimble = "2";
module m;
node a : trusted { kind component; owns "a/**"; }
node b : trusted { kind component; owns "b/**"; }
node d : trusted { owns "design/**"; }
flow f : a calls b { }
double fake_b { unit "t/none.py::fake"; stands_for f; }
```

### Clean case 2

```grmb expect=clean file=design/m.grmb
grimble = "2";
module m;
node a : trusted { kind component; owns "a/**"; }
node b : trusted { kind component; owns "b/**"; }
node d : trusted { owns "design/**"; }
flow f : a calls b { }
```
