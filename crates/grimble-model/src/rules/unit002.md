<!-- mdtest: rule=UNIT002 -->
# UNIT002 unit-dimension-mismatch

A quantity whose dimension is not the one its clause or bound metric requires.

## What it does

A `rate`, `age` or `size` clause, or a `bound` metric, given a quantity of another dimension, such as a duration where a rate is required. The message shows both exponent vectors and a literal rewrite.

## Why it matters

A duration compared with a rate or a size is meaningless; each failure mode has its own id so `accept UNIT002` parks only this one.

## Remedy

Write a quantity of the required dimension, as the message suggests: a duration such as `5 s`, a size such as `5 B`, a rate such as `5 req/s`.

## Examples

### Fires case 1

```grmb expect=fire file=design/model.grmb
grimble = "2";
module m;
node a : trusted {
}
flow f : a writes a {
  sends Public;
  rate 5 s;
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
  rate 5 req/s;
}
```
