<!-- mdtest: rule=FLOW007 -->
# FLOW007 flow-dependency-cycle

The declared dependency graph has a cycle.

## What it does

Fires once per strongly connected component of the declared flows. A flow's subject depends on its object, whatever the verb, so `a => b` and `b => a` together are a cycle. The finding names the cycle and its cheapest cut: the owner pair with the fewest crossing edges, its flows and the sites of those edges; ties are broken by name, so the choice does not depend on the order the edges were found in. Data cycles stay legal (`calls` carries data both ways by itself). It reads declared flows only, so it is never Unresolved.

## Why it matters

Components that depend on each other cannot be built, tested, replaced or reasoned about one at a time, and every claim that walks the graph holds only on a graph without cycles.

## Remedy

Remove the cheapest cut named in the finding, or move the code that closes the cycle into a node both sides may depend on.

## Examples

### Fires case 1

```grmb expect=fire file=design/m.grmb
grimble = "2";
module m;

node a : trusted {
  owns "a/**";
}
node b : trusted {
  owns "b/**";
}
node d : trusted {
  owns "design/**";
}
flow f_ab : a writes b {
  sends Public;
}
flow f_ba : b writes a {
  sends Public;
}
```

### Clean case 2

```grmb expect=clean file=design/m.grmb
grimble = "2";
module m;

node a : trusted {
  owns "a/**";
}
node b : trusted {
  owns "b/**";
}
node d : trusted {
  owns "design/**";
}
flow f_ab : a writes b {
  sends Public;
}
flow f_a_d : a writes d {
  sends Public;
}
```
