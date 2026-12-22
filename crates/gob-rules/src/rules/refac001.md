<!-- mdtest: rule=REFAC001 -->
# REFAC001 hand-made-move

A file or directory was moved by hand while a pin still names its old path.

## What it does

Finds paths that disappeared and reappeared elsewhere with the same or nearly the same content, using git's rename detection against the `[check] base` ref plus untracked files, and fires when a `frob.lock` row, a doc target or a directive target still names the old path. A move that carried its pins (made with `frob refactor move`) leaves nothing behind and is silent.

## Why it matters

A hand-made move strands every pin on the old path: acks stop applying, doc bindings dangle and tests lose their target. `frob refactor move` makes the same move and rekeys the pins in one reviewed step, so the digests and approvals survive.

## Remedy

Move the path back to FROM (`git mv TO FROM`), run the command the finding prints, `frob refactor move FROM TO`, read the plan, then repeat it with `--apply`. When the content also changed, put the old content back first: the pins can only be carried over a pure move. A symbol renamed in place is `frob refactor rename SYMREF NEW`.

## Examples

### A file moved by hand with a pin on it fires

```text expect=fire
=== src/old.rs
// frob:doc docs/guide.md#greeting
pub fn greet(name: &str) -> String {
    format!("hello {name}")
}
=== docs/guide.md
# Guide

## Greeting

Greets a person by name.
=== git
=== ack src/old.rs::greet
=== mv src/old.rs src/new.rs
```

### A file left where it was is clean

```text expect=clean
=== src/old.rs
// frob:doc docs/guide.md#greeting
pub fn greet(name: &str) -> String {
    format!("hello {name}")
}
=== docs/guide.md
# Guide

## Greeting

Greets a person by name.
=== git
=== ack src/old.rs::greet
```
