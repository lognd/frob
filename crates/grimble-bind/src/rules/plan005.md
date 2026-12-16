<!-- mdtest: rule=PLAN005 -->
# PLAN005 plan-unverified

A goal leaf, scenario, impl or page has no own evidence.

## What it does

Fires per goal leaf, scenario, impl or page with no resolving `verified_by` of its own (or only `planned` clauses). Unresolved when only a May selector could supply it.

## Why it matters

Planned work with no evidence of its own is unverified, however well the parts around it are tested.

## Remedy

Add a `verified_by` clause that resolves to a test.

## Examples

### Fires case 1

```grmb expect=fire file=design/m.grmb
grimble = "2";
module m;

system s { title "S"; }
actor customer : human;
goal customer { attr dimension = action; buy; }
step customer.lands;
scenario sc realizes customer.buy { customer.lands -> end ok; }
impl customer.lands for sc { handler = "src/lib.rs::run"; }
```

### Clean case 2

```grmb expect=clean file=design/m.grmb
grimble = "2";
module m;

system s { title "S"; }
actor customer : human;
goal customer { attr dimension = action; buy { verified_by "tests/t.rs::it_works"; } }
step customer.lands;
scenario sc realizes customer.buy { customer.lands -> end ok; verified_by "tests/t.rs::it_works"; }
impl customer.lands for sc { handler = "src/lib.rs::run"; verified_by "tests/t.rs::it_works"; }
```

### Fires case 3

A boundary with no `verified_by` has no evidence the enforcer refuses what its sentence says.

```grmb expect=fire file=design/model.grmb
grimble = "2";
module m;

node a : foreign {
  clearance Public;
}
node b : trusted {
  clearance Public;
}
flow f : a -> b {
  label Public;
  rate 1 req/s;
}
/// only signed-in users reach the ledger
boundary b1 endorse f : foreign -> trusted;
```

### Clean case 4

```grmb expect=clean file=design/model.grmb
grimble = "2";
module m;

node a : foreign {
  clearance Public;
}
node b : trusted {
  clearance Public;
}
flow f : a -> b {
  label Public;
  rate 1 req/s;
}
/// only signed-in users reach the ledger
boundary b1 endorse f : foreign -> trusted {
  verified_by "tests/t.rs::it_works";
}
```
