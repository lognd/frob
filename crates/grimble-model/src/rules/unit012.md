<!-- mdtest: rule=UNIT012 -->
# UNIT012 unit-prefix-case-confusable

Two ends of one range name units that differ only in the case of a prefix.

## What it does

Prefixes are case-sensitive: `m` is milli and `M` is mega, so `1ms..=5Ms` runs from one millisecond to five megaseconds (about 58 days). Two units in one range that differ only by that case are almost always a typo, and only the author knows which end was meant, so the range is refused and the message shows each reading.

## Why it matters

A wrong prefix case is off by a factor of a billion and still looks like a valid range. Refusing it costs one edit.

## Remedy

Write both ends in the same unit, or state the intended value in the declared unit.

## Examples

### Fires case 1

```grmb expect=fire file=design/model.grmb
grimble = "2";
module m;
declare attr delay2: [s] in 1ms..=5Ms;
```

### Clean case 2

```grmb expect=clean file=design/model.grmb
grimble = "2";
module m;
declare attr delay2: [s] in 1ms..=5ms;
```
