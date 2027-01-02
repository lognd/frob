<!-- mdtest: rule=DECL008 -->
# DECL008 not-hermetic

A word would read the clock, files, the network, the environment or randomness.

## What it does

The words `today`, `now`, `env`, `read`, `file`, `random`, `http` and `fetch` are refused when called. A model must give the same result on every machine and every day, so its results can be cached; there is no builtin that reads anything else.

## Why it matters

If a model could read the world, the same model would decide differently tomorrow, and no result could be cached or reviewed.

## Remedy

Delete the rule, or write the value into the model. For a date, write it in the model as `until=DATE` on an `accept`.

## Examples

### Fires case 1

```grmb expect=fire file=design/model.grmb
grimble = "2";
module m;
interface crate_node {
  attr crate: str;
  attr layer: int in 0..=8;
}
claim c { never A: crate_node depends on B: crate_node where today() < attr layer of A; }
```

### Clean case 2

```grmb expect=clean file=design/model.grmb
grimble = "2";
module m;
interface crate_node {
  attr crate: str;
  attr layer: int in 0..=8;
}
claim c { never A: crate_node depends on B: crate_node where attr layer of A < attr layer of B; }
```
