<!-- mdtest: rule=UNIT010 -->
# UNIT010 unit-conversion-missing

A quantity whose dimension differs from the declared one only in count bases.

## What it does

A quantity given where a declared type `[req/s]` is required, whose own dimension differs only in a count base such as `msg`, `evt` or `op` (`200[msg/s]`). The count bases are the base rows marked `count = true` in the unit table. Any other difference, such as a size where a duration is required, stays UNIT002.

## Why it matters

A request and a message are different things, and grimble never assumes one request is one message. No factor between them is declared, so the value cannot be compared or converted, and a guess would make a claim look proven when it is not.

## Remedy

Write the value in the declared unit, or move it to a flow whose rate is in its own unit. The message names a flow of the model with the same dimension when there is one.

## Examples

### Fires case 1

```grmb expect=fire file=design/model.grmb
grimble = "2";
module m;
declare attr load: [req/s];
node a : trusted {
  attr load = 200[msg/s];
}
```

### Clean case 2

```grmb expect=clean file=design/model.grmb
grimble = "2";
module m;
declare attr load: [req/s];
node a : trusted {
  attr load = 200[req/s];
}
```
