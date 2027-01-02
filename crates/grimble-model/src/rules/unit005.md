<!-- mdtest: rule=UNIT005 -->
# UNIT005 unit-compound-bare

A compound unit is written without brackets.

## What it does

A single unit is glued to its number: `5s`, `4KiB`, `15%`. A compound unit, one with a `/`, a `*`, a `^` or a parenthesised group, is written in brackets right after its number: `5[req/s]`, `15[%/d]`, `3[KiB/(req*s)]`, `2[s^2]`. A bare `5req/s` or `3KiB/req/s` is reported here, because the text has precedence surprises (does `KiB/req/s` mean per request, then per second, or per the product?). The brackets say the whole text is one unit, and the parentheses inside them say how it groups.

Inside brackets `*` and `/` read left to right, `^` takes an integer power and binds tighter, and parentheses group. `[KiB/req/s]` is `((KiB/req)/s)`; write `[KiB/(req*s)]` for per request-second. `grimble fmt` prints a single unit glued with no brackets (`30[s]` becomes `30s`) and a compound in brackets with no inner spaces, and it rewrites a bare compound to the bracket form. A space between the number and the unit is UNIT013.

## Why it matters

A silent precedence guess changes the dimension, and a wrong dimension passes a plain check when it happens to match. Requiring the bracket form makes the grouping something the writer chose.

## Remedy

Wrap the unit in brackets right after the number and group the denominator: `3[KiB/(req*s)]`.

## Examples

### Fires case 1

```grmb expect=fire file=design/model.grmb
grimble = "2";
module m;
node a : trusted {
  attr t = 3KiB/req/s;
}
```

### Fires case 2

```grmb expect=fire file=design/model.grmb
grimble = "2";
module m;
node a : trusted {
  attr t = 3req*s;
}
```

### Fires case 3

```grmb expect=fire file=design/model.grmb
grimble = "2";
module m;
node a : trusted {
  attr t = 5req/s;
}
```

### Clean case 4

```grmb expect=clean file=design/model.grmb
grimble = "2";
module m;
node a : trusted {
  attr t = 3[KiB/(req*s)];
  attr u = 5[req/s];
  attr v = 30s;
}
```
