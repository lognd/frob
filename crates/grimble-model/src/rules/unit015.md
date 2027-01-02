<!-- mdtest: rule=UNIT015 -->
# UNIT015 unit-log-not-built

A log unit (`dB`, `dBm`, ...) is written before log views are built.

## What it does

A quantity written in a log-scale unit (`dB`, `dBm`, `dBW`, `dBV`, `dBu`, `dBi`, `dBc`, `dBFS`, `Np`) is refused by name, whether or not the `std.units.si` pack is loaded. The message gives here, wants, got, fix and see lines.

## Why it matters

A log unit is a view of a linear quantity. Adding two levels, or mixing a level with a plain ratio, needs rules grimble does not have yet, so reading `3dB` as a plain dimensionless number would give a wrong answer with no warning.

## Remedy

Write the linear value the level stands for: a power ratio as a plain number, or a power as a quantity (`1mW` for `0dBm`).

## Examples

### Fires case 1

```grmb expect=fire file=design/model.grmb
grimble = "2";
module m;
node a : trusted {
  attr gain = 3dB;
}
```

### Clean case 2

```grmb expect=clean file=design/model.grmb
grimble = "2";
module m;
node a : trusted {
  attr t1 = 30s;
}
```
