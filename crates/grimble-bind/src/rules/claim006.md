<!-- mdtest: rule=CLAIM006 -->
# CLAIM006 claim-carve-unused

The `except via` of a `never NODE uses ATOM` claim that no use needs.

## What it does

Fires per `claim` written `never NODE uses ATOM except via SEL;` when no use of the atom by the node is written inside the symbols `SEL` selects. A use carried across a call counts where the code that does the effect sits. Unresolved, never a pass, when a May use or an argument that does not fold sits inside the carve-out, or the node owns a file no adapter reads.

## Why it matters

A carve-out nothing uses is a hole in the claim that nothing justifies, and it silently allows the next use written there.

## Remedy

Drop `except via`, so the claim says what it means, or point it at the symbols that do the work.

## Examples

### Fires case 1

```grmb expect=fire file=design/m.grmb config="py"
grimble = "2";
module m;

node a : trusted {
  owns "src/x.py";
  may fs.read;
}
node d : trusted {
  owns "design/**";
}
claim a_reads_only_in_store {
  never a uses fs.write except via "src/x.py::store";
}
```

### Clean case 2

```grmb expect=clean file=design/m.grmb config="py"
grimble = "2";
module m;

node a : trusted {
  owns "src/x.py";
  may fs.read;
}
node d : trusted {
  owns "design/**";
}
claim a_writes_nothing {
  never a uses fs.write;
}
```
