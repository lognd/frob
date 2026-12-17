<!-- mdtest: rule=FLOW007 -->
# FLOW007 flow-shape-type

## A shape naming a type its file lacks fires

```text expect=fire file=design/model.grmb
grimble = "2";
module m;
node a : trusted { owns "a/**"; }
node b : trusted { owns "b/**"; }
node d : trusted { owns "design/**"; }
flow f : a -> b {
  producer "a/lib.rs::send";
  consumer "b/lib.rs::recv";
  contract doc;
}
contract doc { shape "a/types.rs::Ghost"; }
=== a/lib.rs
pub fn send() {}
=== a/types.rs
pub struct Doc {}
=== b/lib.rs
pub fn recv() {}
```

## A shape naming a missing file fires

```text expect=fire file=design/model.grmb
grimble = "2";
module m;
node a : trusted { owns "a/**"; }
node b : trusted { owns "b/**"; }
node d : trusted { owns "design/**"; }
flow f : a -> b {
  producer "a/lib.rs::send";
  consumer "b/lib.rs::recv";
  contract doc;
}
contract doc { shape "a/gone.rs::Doc"; }
=== a/lib.rs
pub fn send() {}
=== b/lib.rs
pub fn recv() {}
```

## A shape naming a function is not a type

```text expect=fire file=design/model.grmb
grimble = "2";
module m;
node a : trusted { owns "a/**"; }
node b : trusted { owns "b/**"; }
node d : trusted { owns "design/**"; }
flow f : a -> b {
  producer "a/lib.rs::send";
  consumer "b/lib.rs::recv";
  contract doc;
}
contract doc { shape "a/lib.rs::send"; }
=== a/lib.rs
pub fn send() {}
=== b/lib.rs
pub fn recv() {}
```

## A shape naming an existing struct is clean

```text expect=clean file=design/model.grmb
grimble = "2";
module m;
node a : trusted { owns "a/**"; }
node b : trusted { owns "b/**"; }
node d : trusted { owns "design/**"; }
flow f : a -> b {
  producer "a/lib.rs::send";
  consumer "b/lib.rs::recv";
  contract doc;
}
contract doc { shape "a/types.rs::Doc"; }
=== a/lib.rs
pub fn send() {}
=== a/types.rs
pub struct Doc {}
=== b/lib.rs
pub fn recv() {}
```
