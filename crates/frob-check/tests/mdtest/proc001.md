<!-- mdtest: rule=PROC001 -->
# PROC001 process spawn outside the spawner crates

Only crates listed in `[check] process_spawners` may use a spawning API. With the key absent the rule still runs (empty allow-list); `process_spawners = []` turns it off.

## A spawn in an unlisted crate fires

```text expect=fire
=== frob.toml
[check]
process_spawners = ["gob-exec"]
=== crates/other/src/lib.rs
//! Other.
use std::process::Command;
```

## An exit code in an unlisted crate is clean

```text expect=clean
=== frob.toml
[check]
process_spawners = ["gob-exec"]
=== crates/other/src/lib.rs
//! Other.
use std::process::ExitCode;
```

## An absent list fires by default

```text expect=fire
=== crates/other/src/lib.rs
//! Other.
use std::process::Command;
```

## An empty list turns the rule off

```text expect=clean
=== frob.toml
[check]
process_spawners = []
=== crates/other/src/lib.rs
//! Other.
use std::process::Command;
```
