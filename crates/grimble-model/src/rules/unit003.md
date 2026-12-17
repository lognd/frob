<!-- mdtest: rule=UNIT003 -->
# UNIT003 unit-bare-number

A bare number where a quantity with a unit is required.

## What it does

A `rate`, `age` or `size` clause, or a `bound` metric, given a number with no unit. The message gives the number with the base unit of the clause.

## Why it matters

A bare number has no dimension, so the checker cannot tell whether it is seconds, bytes or requests.

## Remedy

Write the number with its unit, as the message suggests: `5 s`, `5 B` or `5 req/s`.

## Examples

### Fires case 1

```grmb expect=fire file=design/model.grmb
grimble = "2";
module m;
node a : trusted {
}
flow f : a writes a {
  sends Public;
  age 5;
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
  age 5 s;
}
```
