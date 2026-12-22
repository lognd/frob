<!-- mdtest: rule=VMOD021 -->
# VMOD021 insufficient-evidence

A critical obligation is met by counting evidence of one kind only; it needs two distinct kinds.

## What it does

An obligation is normal (one kind of counting evidence) or critical (two distinct kinds among `test`, `property`, `static` and `differential`; the kind is detected from the cited unit, never written). VMOD021 fires once per critical obligation whose counting items, all of one kind, already meet it: more tests of one kind never add strength. An obligation with no counting item is PLAN005 or PLAN006 and never also VMOD021. The message lists every cited item with its kind, and why an item does not count.

An owner is critical when it writes `critical;` (a goal variant, scenario, impl or page; an artifact, claim, flow or contract), or inherits it. A goal under an actor owes nothing itself and passes `critical` to the owners directly under it: the goals that refine it and the scenarios that realize it. Any other owner passes it only to owners of its own reach level: a goal to the goals nested under it, a scenario to its arms, an impl to its waypoints' outcome-map entries. It never descends to every impl. Two kinds of owner are derived critical with nothing written: every `boundary`, and the `idempotent` obligation of an impl whose step a `retry` repeats (an arm `retry`, a handle-arm `retry` or an `on_fault retry`; a `restart` makes `idempotent` required but not critical) and whose reach may change state (a `store.write`, `fs.write`, `net.connect`, `process.spawn` or `db` write use, or a call on the way that does not resolve: undecided writes fail closed). A repeated read stays normal.

A cited test whose counting verdict is undecided, or a May match, could fill the missing slot, so the finding is Unresolved, never a pass. The baseline never mutes VMOD021: a baseline is an adoption aid, not a waiver. The one exit is an `accept VMOD021` with an owner and an expiry.

Reason `no-outage-case` (Error): a `double` that stands for a flow cites no `verified_by ... for outage` case, while an item on it is cited for an outage variant. The item is a waypoint's `verified_by SEL for STEP.VARIANT` where `VARIANT` is a target of that waypoint's outcome map (`=>`); it runs on the double when a test the clause cites reaches, over resolved Must calls, a unit the double's `unit` selectors cover. The link is explicit: nothing is read from file proximity, and a test whose reach is open (an unresolved or May call on the way) or that reaches no unit of the double gives no finding. The remedy is a `verified_by SEL for outage` in the double that makes the fake fail the way the real far end does.

Not yet read: `critical;` written on an artifact, claim, flow or contract (their evidence obligations are not built in the check), and the automatic `static` items of claims (a `never A flows to B` claim's item is built in `grimble-bind` but no obligation reads it yet; a `never` claim has none).

## Why it matters

What matters most should not rest on one kind of proof: a second, different kind catches what the first one's assertion misses.

## Remedy

Add counting evidence of a second kind at the owner's level, for example a property test that feeds a generated value to the unit: `verified_by "tests/test_p.py::test_prop";`.

## Examples

### Fires case 1

```grmb expect=fire file=design/m.grmb
grimble = "2";
module m;

system s { title "S"; }
actor customer : human;
goal customer { attr dimension = action; buy; }
step customer.lands;
scenario sc satisfies customer.buy { customer.lands -> end ok; verified_by "tests/t.rs::it_works"; }
impl customer.lands for sc { ui "src/lib.rs::run"; critical; verified_by "tests/t.rs::it_works"; }
```

### Clean case 2

```grmb expect=clean file=design/m.grmb config="prop"
grimble = "2";
module m;

system s { title "S"; }
actor customer : human;
goal customer { attr dimension = action; buy; }
step customer.lands;
scenario sc satisfies customer.buy { customer.lands -> end ok; verified_by "tests/t.rs::it_works"; }
impl customer.lands for sc {
  ui "src/lib.rs::run";
  critical;
  verified_by "tests/t.rs::it_works";
  verified_by "tests/test_p.py::test_prop";
}
```

### Fires case 3

A scenario that satisfies a goal marked `critical;` inherits it.

```grmb expect=fire file=design/m.grmb
grimble = "2";
module m;

system s { title "S"; }
actor customer : human;
goal customer { attr dimension = action; buy { critical; } }
step customer.lands;
scenario sc satisfies customer.buy { customer.lands -> end ok; verified_by "tests/t.rs::it_works"; }
impl customer.lands for sc { ui "src/lib.rs::run"; verified_by "tests/t.rs::it_works"; }
```
