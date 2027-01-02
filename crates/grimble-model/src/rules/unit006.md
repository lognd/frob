<!-- mdtest: rule=UNIT006 -->
# UNIT006 unit-absolute-in-delta-position

An absolute value, a date, is written where an amount is expected, or an amount where a date is expected, or a date is added, multiplied or divided.

## What it does

A quantity has a kind as well as a dimension (`data/units.toml`, `[[kind]]`). The time units `ns`, `us`, `ms`, `s`, `min`, `h` and `d` are the kind `duration`: an amount of time. The `YYYY-MM-DD` date literal is the kind `instant`: a point in time. The two never stand in for each other. `attr period = 2026-12-31;` gives a timer period a point in time, and `until=5 d` gives an expiry an amount of time; both are reported here.

The same holds in arithmetic in a `where` condition. `date - date` is a duration and `date + duration` is a date, but `date + date` has no meaning, and `2 * date` or `date / 2` multiplies a point in time; each is reported here with the fix that subtracts the two dates.

Kind arithmetic is a table, not a rule. The rows `[[kind_op]]` say that `instant - instant` is a `duration`, `instant + duration` is an `instant`, and `instant + instant` has no row, so it is refused. A pack adds rows, never rules.

## Why it matters

A date read as a duration (or the reverse) is a wrong value that passes a plain dimension check, as a gauge pressure passes for an absolute one. Naming the position that expects the other kind catches it where it is written.

## Remedy

Write a duration such as `5 s` where a period or age is expected, and a calendar date `YYYY-MM-DD` after `until=`. In arithmetic, subtract two dates to get a duration, and add or subtract a duration to move a date.

## Examples

### Fires case 1

```grmb expect=fire file=design/model.grmb
grimble = "2";
module m;
node a : trusted {
  attr period = 2026-12-31;
}
```

### Fires case 2

```grmb expect=fire file=design/model.grmb
grimble = "2";
module m;
node a : trusted {
}
claim c {
  assumed "the input is vetted" because="inputs come from argv only" until=30d owner=logan;
}
```

### Fires case 3

```grmb expect=fire file=design/model.grmb
grimble = "2";
module m;
declare attr began: date;
declare attr ended: date;
interface spanned {
  attr began: date;
  attr ended: date;
}
claim review {
  never A: spanned depends on B: spanned where attr ended of A + attr began of A < 30d;
}
```

### Clean case 4

```grmb expect=clean file=design/model.grmb
grimble = "2";
module m;
declare attr began: date;
declare attr ended: date;
interface spanned {
  attr began: date;
  attr ended: date;
}
claim review {
  never A: spanned depends on B: spanned where 30d < attr ended of A - attr began of A;
}
```

### Clean case 5

```grmb expect=clean file=design/model.grmb
grimble = "2";
module m;
node a : trusted {
  attr period = 5s;
}
claim c {
  assumed "the input is vetted" because="inputs come from argv only" until=2999-01-01 owner=logan;
}
```
