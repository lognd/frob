<!-- mdtest: rule=FLOW017 -->
# FLOW017 flow-double-drift

A double whose unit drifted from the real callee it stands in for.

## What it does

Reads each `double` that `stands_for` a flow. Reason `signature`: a public unit selected by the double's `unit` has the same name as a crossing callee of the flow but different parameter or return types (Rust, Python, TypeScript and TSX). A double whose `unit` selects no readable file, or a signature that names a type that cannot be read, is a required Unresolved (`type-unresolved`), never clean. A double that stands for a unit instead of a flow is not read. Reason `shape`: the double's unit takes (`sends`) or returns (`returns`) a type that the double's own file declares under the flow contract's shape name, and its members differ from the contract's (a member the contract lacks, or a required member missing); members that cannot be read are a required Unresolved. Reason `error-invented` (Python, TypeScript and Rust; Rust reads `Err(Kind)`, `Err(E::Kind(..))` and `Err(E { .. })` by the last path segment, and a `?`, a macro or any call but a constructor opens the set): the fake raises a named error that the real callee never raises, read only when the real body is closed (no `try`, no bare or computed `raise`, no call except a raised constructor), otherwise silent. Reason `error-missing` (Python, TypeScript and Rust): the fake raises at least one error, its body is closed, and the real callee directly raises an error the fake does not. Built-in exceptions (`ValueError`, `KeyError`) are ignored on both sides, a fake that raises nothing is a happy-path fake and is not read, and an unknown error set gives no finding. Reason `no-counterpart` (a required Unresolved, never clean): the double's units are readable but none has the name of a crossing callee of the flow (a `MagicMock` factory, a renamed method, a flow with no resolved crossing), so nothing was compared.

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
