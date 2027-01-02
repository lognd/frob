<!-- mdtest: rule=UNIT013 -->
# UNIT013 unit-detached

A space separates a number from its unit.

## What it does

A quantity is a number with its unit glued to it: `30s`, `5MiB`, `99.9%`. A compound unit is bracketed and also glued to the number: `100[req/s]`. A space between the number and the unit (`30 s`, `100 [req/s]`) is reported here, because with the space `s` would read as a separate name, and in an expression `100 req/s` would read as `100 * req / s`. The quantity still loads, so the rest of the file is checked, and the report gives the glued form.

`grimble fmt` prints every quantity glued, so it rewrites `30 s` to `30s` and `5 req/s` to `5[req/s]`, and changes nothing else.

## Why it matters

One spelling per quantity means a reader, a formatter and a search agree on where a literal starts and ends. The glued form is the one quartzite uses, so a value moves between the two languages unchanged.

## Remedy

Remove the space (`30s`), or run `grimble fmt`.

## Examples

### Fires case 1

```grmb expect=fire file=design/model.grmb
grimble = "2";
module m;
node a : trusted {
  attr t = 30 s;
}
```

### Fires case 2

```grmb expect=fire file=design/model.grmb
grimble = "2";
module m;
node a : trusted {
  attr t = 5 [req/s];
}
```

### Clean case 3

```grmb expect=clean file=design/model.grmb
grimble = "2";
module m;
node a : trusted {
  attr t = 30s;
  attr u = 5[req/s];
}
```
