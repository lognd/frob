<!-- mdtest: rule=DECL001 -->
# DECL001 name-unknown

A call names a fn that is not declared.

## What it does

A call `name(args)` may use only a `fn` declared in the model. There are no builtins, so anything else is an unknown name. The error names the closest declared fn, and when the name is an attr it says to write `attr NAME of VAR`.

## Why it matters

A name that resolves to nothing has no meaning, and guessing one would make the result depend on the reader.

## Remedy

Declare the fn, or write the condition out in full. For an attr, write `attr KEY of VAR`.

## Examples

### Fires case 1

```grmb expect=fire file=design/model.grmb
grimble = "2";
module m;
interface crate_node {
  attr crate: str;
  attr layer: int in 0..=8;
}
fn low(n: crate_node) -> bool = attr layer of n <= 1;
claim c { never A: crate_node depends on B: crate_node where lowe(A); }
```

### Clean case 2

```grmb expect=clean file=design/model.grmb
grimble = "2";
module m;
interface crate_node {
  attr crate: str;
  attr layer: int in 0..=8;
}
fn low(n: crate_node) -> bool = attr layer of n <= 1;
claim c { never A: crate_node depends on B: crate_node where low(A); }
```
