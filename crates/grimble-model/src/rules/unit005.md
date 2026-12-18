<!-- mdtest: rule=UNIT005 -->
# UNIT005 unit-compound-bare

A compound unit is written bare where it needs the bracket form.

## What it does

A unit may be written bare with one `/` of two table symbols: `5 req/s`, `15 %/d`. A compound with a `*`, a `^`, a parenthesised group or a second `/` is written in brackets: `5 [req/s]`, `3 [KiB/(req*s)]`, `2 [s^2]`. A bare `3 KiB/req/s` is reported here, because `5 kg*m/s^2` style text has precedence surprises (does `KiB/req/s` mean per request, then per second, or per the product?). The brackets say the whole text is one unit, and the parentheses inside them say how it groups.

Inside brackets `*` and `/` read left to right, `^` takes an integer power and binds tighter, and parentheses group. `[KiB/req/s]` is `((KiB/req)/s)`; write `[KiB/(req*s)]` for per request-second. `grimble fmt` prints one space before the unit, `%` attached, and the brackets with no inner spaces.

## Why it matters

A silent precedence guess changes the dimension, and a wrong dimension passes a plain check when it happens to match. Requiring the bracket form makes the grouping something the writer chose.

## Remedy

Wrap the unit in brackets and group the denominator: `3 [KiB/(req*s)]`.

## Examples

### Fires case 1

```grmb expect=fire file=design/model.grmb
grimble = "2";
module m;
node a : trusted {
  attr t = 3 KiB/req/s;
}
```

### Fires case 2

```grmb expect=fire file=design/model.grmb
grimble = "2";
module m;
node a : trusted {
  attr t = 3 req*s;
}
```

### Clean case 3

```grmb expect=clean file=design/model.grmb
grimble = "2";
module m;
node a : trusted {
  attr t = 3 [KiB/(req*s)];
  attr u = 5 req/s;
}
```
