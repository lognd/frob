<!-- mdtest: rule=UNIT007 -->
# UNIT007 unit-metric-unregistered

A `bound` names a metric that has no registered dimension.

## What it does

Every `bound METRIC TARGET <= Q;` takes its expected dimension from a `[[metric]]` row in the unit table (`data/units.toml`): `age`, `latency`, `size`, `rate`, and the dimensionless counts `fan_out`, `fan_in`, `writers`, `units_used`. A metric with no row has no dimension to check the limit against, so it is reported here and the claim stays unresolved.

## Why it matters

A misspelled metric would otherwise be an unchecked claim that looks like a real bound. Naming the registered metrics catches the typo; a metric a pack really needs is added as a data row, not a Rust change.

## Remedy

Write one of the registered metrics the message lists, or add a `[[metric]]` row (`name`, `dim`, optional `accepts`) in a pack unit fragment.

## Examples

### Fires case 1

```grmb expect=fire file=design/model.grmb
grimble = "2";
module m;
node a : trusted {
}
flow f : a writes a {
  sends Public;
}
claim k {
  bound jitter f <= 5 ms;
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
}
claim k {
  bound latency f <= 5 ms;
}
```
