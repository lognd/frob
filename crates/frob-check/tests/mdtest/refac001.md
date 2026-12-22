<!-- mdtest: rule=REFAC001 -->
# REFAC001 hand-made-move fixtures

Repository fixtures: `=== git` commits, `=== mv` and `=== rm` change the tree by hand afterwards.

## Cases

### A whole directory moved by hand fires once for the directory

```text expect=fire
=== src/old/lib.rs
// frob:doc docs/guide.md#greeting
pub fn greet(name: &str) -> String {
    format!("hello {name}")
}
=== src/old/util.rs
pub fn twice(n: u32) -> u32 {
    n * 2
}
=== docs/guide.md
# Guide

## Greeting

Greets a person by name.
=== git
=== ack src/old/lib.rs::greet
=== mv src/old/lib.rs src/new/lib.rs
=== mv src/old/util.rs src/new/util.rs
```

### A move that also edited the file fires and says it is not a pure carry

```text expect=fire
=== src/old.rs
// frob:doc docs/guide.md#greeting
pub fn greet(name: &str) -> String {
    let greeting = "hello";
    let punctuation = "!";
    format!("{greeting} {name}{punctuation}")
}
=== docs/guide.md
# Guide

## Greeting

Greets a person by name.
=== git
=== ack src/old.rs::greet
=== rm src/old.rs
=== src/new.rs
// frob:doc docs/guide.md#greeting
pub fn greet(name: &str) -> String {
    let greeting = "hello";
    let punctuation = "!";
    format!("{greeting}, {name}{punctuation}")
}
```

### A moved file that nothing pins is clean

```text expect=clean
=== src/plain.rs
pub fn twice(n: u32) -> u32 {
    n * 2
}
=== git
=== mv src/plain.rs src/moved.rs
```
