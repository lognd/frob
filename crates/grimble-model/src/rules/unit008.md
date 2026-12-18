<!-- mdtest: rule=UNIT008 -->
# UNIT008 unit-alias-collision

A unit alias collides with a table symbol, is declared twice, or never resolves.

## What it does

A model file may name a unit expression with `unit NAME = EXPR;`. `unit rps = req/s;` makes `5 rps` mean `5 req/s`, and `unit krps = 1000 req/s;` makes `3 krps` mean `3000 req/s`. The right side is an optional exact number (a positive decimal, so `14 d` or `0.5 h`) followed by a unit: a table symbol, a bare compound with one `/`, or the bracket form `[KiB/(req*s)]`. It may name other aliases, in any order. An alias adds no dimension, kind or base unit: it has the dimension of its right side, times an exact rational scale. A pack adds the same kind of row through a unit table fragment, where a duplicate symbol is a build failure.

This rule reports an alias that cannot be added to the table:

- the name is a table symbol, or reads as a prefix and a table symbol (`ms`, `KiB`, `kreq`): an alias never shadows a table unit, because the same text would mean two things;
- the name is declared twice in the model;
- the aliases name each other in a cycle (`unit a = b; unit b = a;`), so none ends in table symbols;
- a scale of zero.

A right side the table cannot read is reported as UNIT001, and a scale too large for exact arithmetic as UNIT004. The rule cannot be waived or turned off: a name with two meanings makes every quantity that uses it unreadable.

## Why it matters

A unit is a type. If `s` could mean seconds in one file and "sprints" in another, a bound that passes in one reading fails in the other with no sign of it. The collision check keeps the closed table closed.

## Remedy

Rename the alias to a name that is not a table symbol (`sprint`, `rps`), keep one declaration, and break a cycle by ending one alias in table symbols.

## Examples

### Fires case 1

```grmb expect=fire file=design/model.grmb
grimble = "2";
module m;
unit s = 14 d;
node a : trusted {
  attr t = 3 s;
}
```

### Fires case 2

```grmb expect=fire file=design/model.grmb
grimble = "2";
module m;
unit a = b;
unit b = a;
node n : trusted {
  attr t = 3 a;
}
```

### Clean case 3

```grmb expect=clean file=design/model.grmb
grimble = "2";
module m;
unit rps = req/s;
unit sprint = 14 d;
node a : trusted {
  attr t = 5 rps;
}
```
