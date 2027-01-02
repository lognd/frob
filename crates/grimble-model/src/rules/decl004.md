<!-- mdtest: rule=DECL004 -->
# DECL004 attr-constraint

An attr value has the right type but breaks the constraint of its declaration.

## What it does

A value of the declared type must also satisfy the constraint written after the type: a range (`int in 0..=8`, `int in 1..`, `int in ..=100`, `int in 0..8`, `number in 0.0..=1.0`, `[ms] in 0ms..=500ms`) or a set of strings (`"dev" | "prod"`). `..=` includes the upper end; `..` excludes it and is for int only.

## Why it matters

A range or a set records what the author knows cannot be otherwise. A value outside it is a mistake in the value or in the range, and saying which is the author's call.

## Remedy

Use a value the constraint allows, or widen the constraint at its declaration.

## Examples

### Fires case 1

```grmb expect=fire file=design/model.grmb
grimble = "2";
module m;
declare attr layer: int in 0..=8;
node a : trusted {
  attr layer = 9;
}
```

### Fires case 2

```grmb expect=fire file=design/model.grmb
grimble = "2";
module m;
declare attr env: "dev" | "prod";
node a : trusted {
  attr env = "test";
}
```

### Clean case 3

```grmb expect=clean file=design/model.grmb
grimble = "2";
module m;
declare attr layer: int in 0..=8;
node a : trusted {
  attr layer = 8;
}
```
