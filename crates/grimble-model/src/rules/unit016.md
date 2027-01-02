<!-- mdtest: rule=UNIT016 -->
# UNIT016 unit-representation

A quantity type takes no representation.

## What it does

`[s]<u32>` writes a machine representation after the unit. A quantity type is the unit alone (`[s]`), or the unit and one kind word (`[s]<duration>`). The representation is refused, and the message gives the unit alone as the fix.

## Why it matters

Every quantity in grimble is an exact value that is loaded and never stored, so a width or a rounding has nothing to mean. `[s]` and `[ms]` are the same type: the unit fixes the dimension, never the scale.

## Remedy

Delete the representation: write `[s]`.

## Examples

### Fires case 1

```grmb expect=fire file=design/model.grmb
grimble = "2";
module m;
declare attr delay2: [s]<u32>;
```

### Clean case 2

```grmb expect=clean file=design/model.grmb
grimble = "2";
module m;
declare attr delay2: [s];
declare attr span2: [ms]<duration>;
```
