<!-- mdtest: rule=FLOW012 -->
# FLOW012 flow-critical-unclaimed

A goal marked `critical;` has no `survives all but` claim.

## What it does

Fires once per goal marked `critical;` that no claim `GOAL survives all but UNIT, ...;` names as its subject, and once more when it names it twice. The finding prints the fix line with the list this analysis computes: the units some scenario of the goal does not survive the outage of (a crossing a step makes into the unit with a failing arm, a crossing no step path reaches that runs at start, the node of the first step's actor, and each unit a needed unit calls synchronously). The fix is never applied for you: a list is a claim about what the goal may lose, and a person reads it.

## Why it matters

A critical goal that does not say what it survives is silent about the failures that matter most. The `all but` form lists what may be lost, so a unit added to the path later is refused until someone writes it down; the positive form `GOAL survives UNIT;` cannot do that.

## Remedy

Write the claim the finding prints, inside a `claim` block, then read the list: every unit in it is a unit the goal does not survive. Later, adding a unit to the list, dropping one from a plain `survives` list or deleting the claim weakens it and needs a live `flow` review approval (`grimble approve flows`); until then the base claim stands and its message says so. Adding a claim or taking a unit off the `all but` list needs none.

## Examples

### Fires case 1

```grmb expect=fire file=design/m.grmb
grimble = "2";
module m;

system s { title "S"; }
actor customer : human { node web; }
goal customer { attr dimension = action; buy { critical; } }
step customer.lands;
scenario sc satisfies customer.buy { customer.lands -> end ok; }
impl customer.lands for sc { handler "web/run.py::run"; }
node web : trusted { kind service; owns "web/**"; }
node d : trusted { owns "design/**"; }
```

### Clean case 2

```grmb expect=clean file=design/m.grmb
grimble = "2";
module m;

system s { title "S"; }
actor customer : human { node web; }
goal customer { attr dimension = action; buy { critical; } }
step customer.lands;
scenario sc satisfies customer.buy { customer.lands -> end ok; }
impl customer.lands for sc { handler "web/run.py::run"; }
node web : trusted { kind service; owns "web/**"; }
node d : trusted { owns "design/**"; }
claim k { customer.buy survives all but web; }
```
