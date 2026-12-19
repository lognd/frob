<!-- mdtest: rule=FLOW016 -->
# FLOW016 flow-ships-unbacked

A `ships with` that no config row shows to be one deployable.

## What it does

Fires, always as a required Unresolved, once per `ships with` pair. The word says two nodes are built and released as one, and nothing in the repository's config is read yet to show it, so the claim is never silently trusted. Approving an `accept FLOW016` with `reason=config-opaque` is the exit for a pair whose deployment is outside the repository.

## Why it matters

`ships with` waives the wire contract of a non-persisted flow between its two nodes and merges their outage unit. A false `ships with` removes a guarantee, so it needs evidence rather than assertion.

## Remedy

Show the one deployable in config, or accept the finding with a reviewed reason. Remove the `ships with` if the nodes are in fact deployed apart.

## Examples

### Fires case 1

```grmb expect=fire file=design/m.grmb
grimble = "2";
module m;
node a : trusted { kind component; owns "a/**"; }
node b : trusted { kind component; owns "b/**"; }
node d : trusted { owns "design/**"; }
node c : trusted { kind component; owns "c/**"; ships with b; }
```

### Clean case 2

```grmb expect=clean file=design/m.grmb
grimble = "2";
module m;
node a : trusted { kind component; owns "a/**"; }
node b : trusted { kind component; owns "b/**"; }
node d : trusted { owns "design/**"; }
node c : trusted { kind component; owns "c/**"; }
```
