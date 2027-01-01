<!-- mdtest: rule=VMOD026 -->
# VMOD026 runner-declaration-refused

A `[[evidence.runner]]` table in `grimble.toml` is malformed or refused, so no case counts as evidence.

## What it does

A conformance runner is declared as a `[[evidence.runner]]` table with a `cases` glob and a `unit`, and optionally an `oracle` together with `compares`. When `grimble.toml` cannot be read, a table lacks a non-empty string `cases` or `unit`, holds a key other than `cases`, `unit`, `oracle`, `compares`, names only one of `oracle` and `compares`, or has a `cases` glob that does not compile, the whole declaration is refused. A refused declaration fails closed: declared runners select nothing, so no `expect.toml` case counts as evidence until the table is fixed. VMOD026 reports the refusal once, at `grimble.toml`, with the reason.

## Why it matters

Without the finding the only sign of a refused table is a log line, and every case quietly stops counting.

## Remedy

Edit the `[[evidence.runner]]` table in `grimble.toml`: give each table a non-empty string `cases` (a valid glob of `expect.toml` paths) and `unit` (`path::fn`), give `oracle` and `compares` together or neither, and remove other keys.

## Examples

### Fires case 1

```grmb expect=fire file=design/m.grmb
grimble = "2";
module m;
node a : trusted { kind component; owns "a/**"; }
node d : trusted { owns "design/**"; }
```

```toml file=grimble.toml
[[evidence.runner]]
cases = "conformance/**/expect.toml"
```

### Clean case 2

```grmb expect=clean file=design/m.grmb
grimble = "2";
module m;
node a : trusted { kind component; owns "a/**"; }
node d : trusted { owns "design/**"; }
```

```toml file=grimble.toml
[[evidence.runner]]
cases = "conformance/**/expect.toml"
unit = "tests/conf.rs::run"
```
