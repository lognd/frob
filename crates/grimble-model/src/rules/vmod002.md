<!-- mdtest: rule=VMOD002 -->
# VMOD002 unjustified-design

A design artifact satisfies no requirement.

## What it does

Fires when an `artifact` at the `system_spec`, `system_design` or `component_design` level declares no `satisfies` link that resolves to an artifact. The finding names the design.

## Why it matters

A design with no requirement above it has no stated reason to exist; it grows scope the customer never asked for and nothing can show it is needed.

## Remedy

Declare `satisfies <requirement>;` on the design, or remove the design.

## Examples

### Fires case 1

```grmb expect=fire file=design/model.grmb
grimble = "2";
module m;
artifact des_a : system_design {
}
```

### Clean case 2

```grmb expect=clean file=design/model.grmb
grimble = "2";
module m;
artifact req_a : requirements {
}
artifact des_a : system_design {
  satisfies req_a;
}
```
