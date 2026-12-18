<!-- mdtest: rule=UNIT004 -->
# UNIT004 unit-inexact-or-overflow

A quantity that does not fit exact arithmetic.

## What it does

Every quantity is resolved to an exact rational in base units with checked 128-bit arithmetic: `1500 ms` and `2 s` compare exactly, with no floats. A number, or its product with the unit's scale, that does not fit is reported here. The value is then Unknown, never a wrong verdict, and any claim that depends on it stays unresolved.

## Why it matters

A silently wrapped or rounded magnitude could make a bound look met when it is not. Refusing the quantity keeps every comparison exact.

## Remedy

Write a smaller number or a larger unit, as the message suggests: `1 TiB` for `1024 GiB`. Magnitudes up to about 10^38 in base units are exact.

## Examples

### Fires case 1

```grmb expect=fire file=design/model.grmb
grimble = "2";
module m;
node a : trusted {
}
flow f : a writes a {
  sends Public;
  age 100000000000000000000000000000000000000 s;
}
```

### Clean case 2

```grmb expect=clean file=design/model.grmb
grimble = "2";
module m;
node a : trusted {
}
flow f : a writes a {
  sends Public;
  age 100 s;
}
```
