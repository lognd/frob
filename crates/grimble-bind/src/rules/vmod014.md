<!-- mdtest: rule=VMOD014 -->
# VMOD014 evidence-not-evidence

A `verified_by` clause cites a unit that is not a test, so it is not evidence.

## What it does

Fires once per `verified_by` clause of a planning entity (goal leaf, scenario, impl or page), a `verified_by` inside the `on_fault` body of a system or scenario, or a boundary whose selector resolves, surely, only to units that are not test units. A test unit is a function the universal model marks as a test (a Rust `#[test]`, a Python `test_` function or `unittest` method, a Go `Test` function, a TypeScript runner test), or a test file cited whole. A handler, a helper under `tests/` and any other production unit are not tests. A path to a case directory whose `expect.toml` is not `status = "stub"` stays valid until runners exist. The clause does not count, so the entity keeps its PLAN005 finding too. A May or hidden match that could be a test leaves the clause undecided and fires nothing.

## Why it matters

Citing the code under test, or a helper next to it, as its own proof makes an entity look covered when nothing exercises it.

## Remedy

Cite the test that exercises the entity: `verified_by "tests/t.rs::it_works";`.

## Examples

### Fires case 1

```grmb expect=fire file=design/m.grmb
grimble = "2";
module m;

system s { title "S"; }
actor customer : human;
goal customer { attr dimension = action; buy; }
step customer.lands;
scenario sc satisfies customer.buy { customer.lands -> end ok; verified_by "src/lib.rs::run"; }
```

### Clean case 2

```grmb expect=clean file=design/m.grmb
grimble = "2";
module m;

system s { title "S"; }
actor customer : human;
goal customer { attr dimension = action; buy; }
step customer.lands;
scenario sc satisfies customer.buy { customer.lands -> end ok; verified_by "tests/t.rs::it_works"; }
```
