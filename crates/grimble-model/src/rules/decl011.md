<!-- mdtest: rule=DECL011 -->
# DECL011 name-ambiguous

A short name resolves to two or more nodes.

## What it does

A name written alone, such as `io`, is looked up as written. When it names nothing, but the last segment of two or more nodes is that name, grimble does not guess: it lists the nodes and stops.

## Why it matters

A guess would make a rule mean one thing today and another when a node is added elsewhere.

## Remedy

Write the full name of the node you mean, as the error lists it.

## Examples

### Fires case 1

```grmb expect=fire file=design/model.grmb
grimble = "2";
module m;
interface crate_node {
  attr crate: str;
  attr layer: int in 0..=8;
}
system lithos {
  node io : trusted {
    clearance Secret;
    implements crate_node;
    attr crate = "lithos";
    attr layer = 1;
  }
}
system toolchain {
  node io : trusted {
    clearance Secret;
    implements crate_node;
    attr crate = "toolchain";
    attr layer = 1;
  }
}
fail "io is too high" when not attr layer of io <= 2;
```

### Clean case 2

```grmb expect=clean file=design/model.grmb
grimble = "2";
module m;
interface crate_node {
  attr crate: str;
  attr layer: int in 0..=8;
}
system lithos {
  node io : trusted {
    clearance Secret;
    implements crate_node;
    attr crate = "lithos";
    attr layer = 1;
  }
}
fail "io is too high" when not attr layer of lithos.io <= 2;
```
