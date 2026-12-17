<!-- mdtest: rule=FLOW006 -->
# FLOW006 flow-end-path

## A producer path that matches no file fires

```text expect=fire file=design/model.grmb
grimble = "2";
module m;
node a : trusted { owns "a/**"; }
node b : trusted { owns "b/**"; }
node d : trusted { owns "design/**"; }
flow gone : a -> b {
  producer "a/missing.rs";
  consumer "b/lib.rs::recv";
}
=== a/lib.rs
pub fn send() {}
=== b/lib.rs
pub fn recv() {}
```

## A consumer owned by the source node fires

```text expect=fire file=design/model.grmb
grimble = "2";
module m;
node a : trusted { owns "a/**"; }
node b : trusted { owns "b/**"; }
node d : trusted { owns "design/**"; }
flow crossed : a -> b {
  producer "a/lib.rs::send";
  consumer "a/lib.rs::send";
}
=== a/lib.rs
pub fn send() {}
=== b/lib.rs
pub fn recv() {}
```

## A glob that matches owned files is clean

```text expect=clean file=design/model.grmb
grimble = "2";
module m;
node a : trusted { owns "a/**"; }
node b : trusted { owns "b/**"; }
node d : trusted { owns "design/**"; }
flow ok : a -> b {
  producer "a/**";
  consumer "b/lib.rs::recv";
}
=== a/lib.rs
pub fn send() {}
=== b/lib.rs
pub fn recv() {}
```
