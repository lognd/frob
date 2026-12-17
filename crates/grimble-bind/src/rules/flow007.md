<!-- mdtest: rule=FLOW007 -->
# FLOW007 flow-shape-type

A flow's contract shape names no file, or no type in it.

## What it does

Fires when the `shape "path::Type"` of a contract that a flow names selects no file of the repository, names no type (no `::Type`), or names a type its file does not declare or a symbol that is not a type (a function, a constant). The finding names the flows that use the contract and the shape. Unresolved when the repository file set is empty or unreadable, when the file's language is not read by the symbol index, or when the file hides units.

## Why it matters

The contract is the agreed shape of what crosses the flow. A shape that names nothing leaves the flow with no contract.

## Remedy

Correct the path or the type name so `shape` names a struct, class, enum, trait, interface or alias that exists.

## Examples

### Fires case 1

```grmb expect=fire file=design/m.grmb config="shape"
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
flow f : a -> b {
  producer "a/lib.rs::send";
  consumer "b/lib.rs::recv";
  contract doc;
}
contract doc {
  shape "a/types.rs::Ghost";
}
```

### Clean case 2

```grmb expect=clean file=design/m.grmb config="shape"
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
flow f : a -> b {
  producer "a/lib.rs::send";
  consumer "b/lib.rs::recv";
  contract doc;
}
contract doc {
  shape "a/types.rs::Doc";
}
```
