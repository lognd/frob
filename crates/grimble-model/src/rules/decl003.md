<!-- mdtest: rule=DECL003 -->
# DECL003 attr-type

An attr value is not of the type its key was declared with.

## What it does

The value of `attr KEY = VALUE;` must be of the type in `declare attr KEY: TYPE;`. The types are `bool`, `int`, `number`, `str`, `date`, `flag`, a quantity `[unit]`, `list<T>`, the references `node`, `contract`, `flow` and `claim`, and a set of strings. A `flag` is written with no value; every other type needs one. A string is quoted: a bare word is not a string.

## Why it matters

A number quoted as a string, or a marker where a number is needed, is read as something other than what was meant. Checking the type where the value is written stops it from being read as 0, "" or skipped.

## Remedy

Write a value of the declared type. The error shows the statement that fits, for example `attr layer = 3;` for `attr layer = "3";`.

## Examples

### Fires case 1

```grmb expect=fire file=design/model.grmb
grimble = "2";
module m;
declare attr layer: int;
node a : trusted {
  attr layer = "3";
}
```

### Fires case 2

```grmb expect=fire file=design/model.grmb
grimble = "2";
module m;
declare attr layer: int;
node a : trusted {
  attr layer = 3.5;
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
