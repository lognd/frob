<!-- mdtest: rule=PLAN071 -->
# PLAN071 plan-never-uses-violated

A scenario an actor triggers contains a step the actor `never uses`.

## What it does

Fires once per scenario whose first step is owned by the actor and whose paths (through includes) contain a step named in a `never uses STEP, ...;` clause of that actor (language-v3-exploration.md 4). The clause may also be written at the top level as `never ACTOR uses STEP, ...;`, which adds its steps to the named actor (an actor that resolves to nothing is MDL006, a step that resolves to nothing is PLAN073). Unresolved when the scenario does not contain the step but a chain of it ends in `sorry`, or includes a scenario that resolves to nothing, so its paths are not all known. A forbidden step that no scenario uses is not reported: the vacuous form needs a Warn, which the severity model no longer has.

## Why it matters

A person who never plays the pipeline's step is a promise about the system; a scenario that has them play it breaks the promise the model made.

## Remedy

Remove the step from the scenario, give it to an actor that may play it, or drop the `never uses` entry.

## Examples

### Fires case 1

```grmb expect=fire file=design/m.grmb
grimble = "2";
module m;

system s {
  actor customer : human { never uses system.pay; }
  goal customer { attr dimension = action; buy; }
  step customer.lands;
  step system.pay;
  scenario sc satisfies customer.buy { customer.lands -> system.pay -> end ok; }
}
```

### Clean case 2

```grmb expect=clean file=design/m.grmb
grimble = "2";
module m;

system s {
  actor customer : human { never uses system.pay; }
  goal customer { attr dimension = action; buy; }
  step customer.lands;
  step system.pay;
  scenario sc satisfies customer.buy { customer.lands -> end ok; }
}
```

### Fires case 3

```grmb expect=fire file=design/m.grmb
grimble = "2";
module m;

system s {
  actor customer : human;
  never customer uses system.pay;
  goal customer { attr dimension = action; buy; }
  step customer.lands;
  step system.pay;
  scenario sc satisfies customer.buy { customer.lands -> system.pay -> end ok; }
}
```

### Clean case 4

```grmb expect=clean file=design/m.grmb
grimble = "2";
module m;

system s {
  actor customer : human;
  never customer uses system.pay;
  goal customer { attr dimension = action; buy; }
  step customer.lands;
  step system.pay;
  scenario sc satisfies customer.buy { customer.lands -> end ok; }
}
```
