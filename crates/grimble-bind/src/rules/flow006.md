<!-- mdtest: rule=FLOW006 -->
# FLOW006 flow-end-path

A flow's producer or consumer path matches no file, or is not owned by the flow's end node.

## What it does

Fires when a `producer` or `consumer` clause of a flow selects no file of the repository (a glob that matches nothing included), selects a symbol its file does not declare, or selects units that a node other than the flow's source (producer) or destination (consumer) owns, or that no node owns. The finding names the flow, the clause and the path. An end node declared `kind external` owns no code and is skipped. Unresolved when the repository file set is empty or unreadable, when the selected units are owned only at May, or when the matched files are of a language the symbol index reads no unit from.

## Why it matters

A flow end that points at nothing, or at code another node owns, makes every check that reads the flow (drift, undeclared flows, evidence) judge the wrong code.

## Remedy

Correct the path so it names code the flow's end node owns, or fix the node's `owns` so it covers that code.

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
  owns "src/**";
  owns "tests/**";
  owns "docs/**";
  owns "design/**";
}
flow gone : a -> b {
  producer "a/missing.rs";
  consumer "b/lib.rs::recv";
}
```

### Fires case 2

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
  owns "src/**";
  owns "tests/**";
  owns "docs/**";
  owns "design/**";
}
flow crossed : a -> b {
  producer "b/lib.rs::recv";
  consumer "b/lib.rs::recv";
}
```

### Clean case 3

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
  owns "src/**";
  owns "tests/**";
  owns "docs/**";
  owns "design/**";
}
flow whole : a -> b {
  producer "a/**";
  consumer "b/lib.rs::recv";
}
```
