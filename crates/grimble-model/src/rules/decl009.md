<!-- mdtest: rule=DECL009 -->
# DECL009 bound-unsatisfied

An argument does not meet its parameter's declared type, interface or `key<T>` bound.

## What it does

Each argument is checked against the declared parameter: a value against its type, a node against its interface, and a `key<T>` against the attrs declared with type T. The error is reported at the call against the signature and never shows a frame from the body.

## Why it matters

A wrong argument reported inside the body would show a reader someone else's code; the signature is the contract.

## Remedy

Pass an argument of the declared kind, such as an attr of the right type.

## Examples

### Fires case 1

```grmb expect=fire file=design/model.grmb
grimble = "2";
module m;
interface crate_node {
  attr crate: str;
  attr layer: int in 0..=8;
}
fn below(a: crate_node, b: crate_node, k: key<int>) -> bool = attr k of a < attr k of b;
claim c { never A: crate_node depends on B: crate_node where below(A, B, crate); }
```

### Clean case 2

```grmb expect=clean file=design/model.grmb
grimble = "2";
module m;
interface crate_node {
  attr crate: str;
  attr layer: int in 0..=8;
}
fn below(a: crate_node, b: crate_node, k: key<int>) -> bool = attr k of a < attr k of b;
claim c { never A: crate_node depends on B: crate_node where below(A, B, layer); }
```
