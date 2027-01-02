<!-- mdtest: rule=DECL005 -->
# DECL005 fn-arity

A call gives a fn a different number of arguments than its signature declares.

## What it does

A call is checked against the signature only. When the count differs, the error shows the signature, names each missing parameter with an example argument, and gives the completed call.

## Why it matters

A call with the wrong count cannot bind its parameters, and guessing which one was meant would hide a mistake.

## Remedy

Write the missing arguments, or remove the extra one.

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
claim c { never A: crate_node depends on B: crate_node where below(A, B); }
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
