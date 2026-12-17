<!-- mdtest: rule=FLOW006 -->
# FLOW006 flow-unearned

A flow between two nodes that own code, with no import or call edge to carry.

## What it does

Fires once per flow `A calls|reads|writes B` when both nodes own code and the crossing is empty: no Must import or call edge runs from a unit owned at Must by `A` to a unit owned at Must by `B`. The ends of a flow are derived from the code it crosses, so a flow nothing needs is a statement the code does not bear out. Unresolved, required at every trust level, when an edge or a file of `A` could be the crossing: a May edge, a gap, an end owned only at May, or a file in a language the symbol index does not read. A flow whose object owns no code (a `kind external` node, a managed store) or is a `kind test` node is not judged.

## Why it matters

A flow kept "in case" silences SYS013 for code that does not exist, and every check that reads the declared graph (a cycle, a path, a cut) then reads a dependency the code does not have.

## Remedy

Remove the flow, or write the code that needs it.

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
flow f : a writes b {
  sends Public;
}
```

### Clean case 2

```grmb expect=clean file=design/m.grmb config="web"
grimble = "2";
module m;

node ui : trusted {
  kind component;
  owns "src/ui/**";
}
node api : trusted {
  kind component;
  owns "src/api/**";
}
node d : trusted {
  owns "design/**";
}
flow uses : ui writes api {
  sends Public;
}
```
