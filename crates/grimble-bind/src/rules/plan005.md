<!-- mdtest: rule=PLAN005 -->
# PLAN005 plan-unverified

A goal leaf, scenario, impl or page has no own evidence.

## What it does

Fires per goal leaf, scenario, impl or page with no resolving `verified_by` of its own (or only `planned` clauses). A goal directly under an actor is a `requirements`-level owner and owes no evidence of its own: its state is that of the scenarios that realize it, so it is silent with no `verified_by`. A `verified_by` written on it is optional extra evidence and is still judged: one that does not count fires. A cited test counts only when it asserts (in its body or a same-file helper) and, for a property test, when a generated value reaches a call; the message names each cited test that does not count and why. Unresolved when only a May selector could supply it, or when a cited test's assertions cannot be read (a helper out of sight).

Evidence written on a scenario terminal counts as the scenario's own only on an `end ok` terminal (or on the scenario itself); evidence only on `end err` terminals does not satisfy this rule, and the finding says so. Per-terminal evidence that a critical scenario or `composition = false` still owes is PLAN072.

## Why it matters

Planned work with no evidence of its own is unverified, however well the parts around it are tested.

## Remedy

Add a `verified_by` clause that resolves to a test that asserts; a property test must feed its generated value to the code under test.

## Examples

### Fires case 1

```grmb expect=fire file=design/m.grmb
grimble = "2";
module m;

system s { title "S"; }
actor customer : human;
goal customer { attr dimension = action; buy; }
step customer.lands;
scenario sc satisfies customer.buy { customer.lands -> end ok; }
impl customer.lands for sc { handler "src/lib.rs::run"; }
```

### Clean case 2

```grmb expect=clean file=design/m.grmb
grimble = "2";
module m;

system s { title "S"; }
actor customer : human;
goal customer { attr dimension = action; buy { verified_by "tests/t.rs::it_works"; } }
step customer.lands;
scenario sc satisfies customer.buy { customer.lands -> end ok; verified_by "tests/t.rs::it_works"; }
impl customer.lands for sc { handler "src/lib.rs::run"; verified_by "tests/t.rs::it_works"; }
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
flow f : a writes b {
  sends Public;
  rate 1[req/s];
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
flow f : a writes b {
  sends Public;
  rate 1[req/s];
}
/// only signed-in users reach the ledger
boundary b1 endorse f : foreign -> trusted {
  verified_by "tests/t.rs::it_works";
}
```

### Fires case 5

A cited test that asserts nothing is a test (no VMOD014) but is not evidence that counts.

```grmb expect=fire file=design/m.grmb
grimble = "2";
module m;

system s { title "S"; }
actor customer : human;
goal customer { attr dimension = action; buy { verified_by "tests/t.rs::it_works"; } }
step customer.lands;
scenario sc satisfies customer.buy { customer.lands -> end ok; verified_by "tests/t.rs::asserts_nothing"; }
impl customer.lands for sc { handler "src/lib.rs::run"; verified_by "tests/t.rs::it_works"; }
```
