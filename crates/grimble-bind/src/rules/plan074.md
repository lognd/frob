<!-- mdtest: rule=PLAN074 -->
# PLAN074 plan-channel-outside

An impl realization kind is outside the channels of the actor that owns its step.

## What it does

Fires once per impl of a step owned by an actor that writes `channel KIND, ...;` when one of the impl's realization kinds (`handler`, `ui`, `cli`, `api`, `isr`, `driver`, ...) is not in that list (language-v3-exploration.md 4, V3-C01). An actor with no `channel` clause is judged by PLAN007 against the class-to-channels table (`crates/grimble-model/data/channels.toml`); a `channel` clause replaces that row for the actor, so PLAN007 does not also fire for it.

## Why it matters

The clause says how the actor reaches the system. An impl realized through another kind is a path the actor cannot take, so the step is not reachable the way the model says.

## Remedy

Realize the step through one of the actor's channels, or add the kind to the actor's `channel` clause.

## Examples

### Fires case 1

```grmb expect=fire file=design/m.grmb
grimble = "2";
module m;

system s {
  actor u : human { channel cli; }
  step u.go;
  impl u.go {
    api "app.py::run";
  }
}
```

### Clean case 2

```grmb expect=clean file=design/m.grmb
grimble = "2";
module m;

system s {
  actor u : human { channel cli, api; }
  step u.go;
  impl u.go {
    api "app.py::run";
  }
}
```
