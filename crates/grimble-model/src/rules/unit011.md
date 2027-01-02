<!-- mdtest: rule=UNIT011 -->
# UNIT011 unit-kind-mismatch

A quantity whose unit has another kind than the declared one.

## What it does

A quantity of the declared dimension whose unit is of another kind than the kind written in the declared type: `5s` is a duration, so it does not fit `[s]<instant>`. A unit with no kind fits any kind of its dimension.

## Why it matters

A kind keeps quantities of one dimension apart: a duration is an amount and an instant is a position. Grimble never converts between kinds, so the mismatch is refused rather than guessed.

## Remedy

Declare the kind the value has (`[s]<duration>`), or write a quantity whose unit is of the declared kind.

## Examples

### Fires case 1

```grmb expect=fire file=design/model.grmb
grimble = "2";
module m;
declare attr stamp: [s]<instant>;
node a : trusted {
  attr stamp = 5s;
}
```

### Clean case 2

```grmb expect=clean file=design/model.grmb
grimble = "2";
module m;
declare attr stamp: [s]<duration>;
node a : trusted {
  attr stamp = 5s;
}
```
