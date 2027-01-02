<!-- mdtest: rule=UNIT014 -->
# UNIT014 unit-interval-half-open

A half-open range is written on a quantity.

## What it does

`LO..HI` excludes `HI`, which needs the value just below `HI`. Only an `int` has one, so on a quantity the range is refused and the message gives the closed form `LO..=HI`. The one-sided forms `LO..` and `..=HI` are fine.

## Why it matters

Between `499ms` and `500ms` lie infinitely many quantities, so "less than 500ms" has no largest member to write. A closed range says exactly which values are allowed.

## Remedy

Write `..=` (`0ms..=500ms`), or use an int when the values are whole.

## Examples

### Fires case 1

```grmb expect=fire file=design/model.grmb
grimble = "2";
module m;
declare attr delay2: [s] in 0ms..500ms;
```

### Clean case 2

```grmb expect=clean file=design/model.grmb
grimble = "2";
module m;
declare attr delay2: [s] in 0ms..=500ms;
declare attr layer: int in 0..8;
```
