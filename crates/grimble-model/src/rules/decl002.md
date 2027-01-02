<!-- mdtest: rule=DECL002 -->
# DECL002 attr-undeclared

An attr key is written that no `declare attr` names.

## What it does

Each key an `attr` clause writes must be declared: the std pack declares the keys the checker reads (`delay`, `period`, the metric names, `stateful`, `infer`), and a model declares its own with `declare attr KEY: TYPE;`. The error names the declared key nearest to the one written, when one is within two edits, as a typo is the usual cause.

## Why it matters

A key nobody declared has no type, so a value written for it could mean anything and a typo would silently make a new key. Declaring every key lets a misspelling fail where it is written.

## Remedy

Fix the spelling to the declared key the error names, or declare the key: `declare attr KEY: int;`.

## Examples

### Fires case 1

```grmb expect=fire file=design/model.grmb
grimble = "2";
module m;
node a : trusted {
  attr lyaer = 3;
}
```

### Fires case 2

```grmb expect=fire file=design/model.grmb
grimble = "2";
module m;
declare attr layer: int;
node a : trusted {
  attr lyaer = 3;
}
```

### Clean case 3

```grmb expect=clean file=design/model.grmb
grimble = "2";
module m;
declare attr layer: int;
node a : trusted {
  attr layer = 3;
}
```
