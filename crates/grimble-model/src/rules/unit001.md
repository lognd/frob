<!-- mdtest: rule=UNIT001 -->
# UNIT001 unit-unknown

A unit that is not in the closed unit table.

## What it does

A quantity whose unit is not in the closed table (a symbol, an SI or binary prefix of one, or `a/b` of two of them). The message names the three nearest known symbols.

## Why it matters

`30 parsec` or `5 mins` is not a quantity the checker can compare; a misspelled unit would otherwise pass as an opaque word.

## Remedy

Write one of the nearest symbols the message lists, for example `5 min` for `5 mins`.

## Examples

### Fires case 1

```grmb expect=fire file=design/model.grmb
grimble = "2";
module m;
node a : trusted {
  attr t1 = 30 parsec;
}
```

### Clean case 2

```grmb expect=clean file=design/model.grmb
grimble = "2";
module m;
node a : trusted {
  attr t1 = 30 s;
}
```
