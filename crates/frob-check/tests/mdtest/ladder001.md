<!-- mdtest: rule=LADDER001 -->
# LADDER001 adoption-regressed

A repository that declares `[adoption] level` states that every predicate of
that level holds. The block is built as a repository (see `corpus.rs`).

## A declared level whose CI step is gone fires

```text expect=fire
=== frob.toml
[adoption]
level = 1
=== .github/workflows/ci.yml
name: ci
on: push
jobs:
  test:
    runs-on: ubuntu-latest
    steps:
      - run: cargo test
```

## A declared level lowered against the base ref fires

```text expect=fire
=== frob.toml
[adoption]
level = 1
=== .github/workflows/ci.yml
name: ci
on: push
jobs:
  test:
    runs-on: ubuntu-latest
    steps:
      - run: frob check
=== git
=== frob.toml
[adoption]
level = 0
```

## A declared level that still holds is clean

```text expect=clean
=== frob.toml
[adoption]
level = 1
=== .github/workflows/ci.yml
name: ci
on: push
jobs:
  test:
    runs-on: ubuntu-latest
    steps:
      - run: frob check
```

## A repository that declares no level is never judged

```text expect=clean
=== frob.toml
[check]
base = "main"
=== .github/workflows/ci.yml
name: ci
on: push
jobs:
  test:
    runs-on: ubuntu-latest
    steps:
      - run: cargo test
```

## Level 2 without a tickets branch fires

```text expect=fire
=== frob.toml
[adoption]
level = 2
=== .github/workflows/ci.yml
name: ci
on: push
jobs:
  test:
    runs-on: ubuntu-latest
    steps:
      - run: frob check
=== git land the work (ticket 01MA567V9PQ0KZY3ARC2VS2NWF)
```

## Level 2 with a tickets branch but no landed ticket fires

```text expect=fire
=== frob.toml
[adoption]
level = 2
=== .github/workflows/ci.yml
name: ci
on: push
jobs:
  test:
    runs-on: ubuntu-latest
    steps:
      - run: frob check
=== git plain commit
=== branch frob-tickets
```

## Level 2 with the tickets branch and a landed ticket is clean

```text expect=clean
=== frob.toml
[adoption]
level = 2
=== .github/workflows/ci.yml
name: ci
on: push
jobs:
  test:
    runs-on: ubuntu-latest
    steps:
      - run: frob check
=== git land the work (ticket 01MA567V9PQ0KZY3ARC2VS2NWF)
=== branch frob-tickets
```

## Level 3 without a model fires

```text expect=fire
=== frob.toml
[adoption]
level = 3
=== .github/workflows/ci.yml
name: ci
on: push
jobs:
  test:
    runs-on: ubuntu-latest
    steps:
      - run: frob check
=== git land the work (ticket 01MA567V9PQ0KZY3ARC2VS2NWF)
=== branch frob-tickets
```

## Level 3 with a model that owns every file and a clean grimble check is clean

```text expect=clean file=design/model.grmb
grimble = "2";
module m;
node a : trusted { owns "**"; clearance Internal; }
=== frob.toml
[adoption]
level = 3
=== .github/dependabot.yml
version: 2
updates:
  - package-ecosystem: github-actions
    directory: /
    schedule:
      interval: weekly
=== .github/workflows/ci.yml
name: ci
on: push
permissions:
  contents: read
concurrency:
  group: ci
  cancel-in-progress: true
jobs:
  test:
    runs-on: ubuntu-latest
    timeout-minutes: 30
    steps:
      - run: frob check
=== git land the work (ticket 01MA567V9PQ0KZY3ARC2VS2NWF)
=== branch frob-tickets
```

## Level 3 with a model that leaves a file unowned fires

```text expect=fire file=design/model.grmb
grimble = "2";
module m;
node a : trusted { owns "design/**"; clearance Internal; }
=== frob.toml
[adoption]
level = 3
=== .github/workflows/ci.yml
name: ci
on: push
jobs:
  test:
    runs-on: ubuntu-latest
    steps:
      - run: frob check
=== git land the work (ticket 01MA567V9PQ0KZY3ARC2VS2NWF)
=== branch frob-tickets
```

## Level 4 with a model, a doc binding and no standing proof finding is clean

```text expect=clean file=design/model.grmb
grimble = "2";
module m;
node a : trusted { owns "**"; clearance Internal; }
=== frob.toml
[adoption]
level = 4
=== src/lib.rs
// frob:doc docs/guide.md#greeting
pub fn greet() {}
=== docs/guide.md
# Guide

## Greeting

Greets a person by name.
=== .github/dependabot.yml
version: 2
updates:
  - package-ecosystem: github-actions
    directory: /
    schedule:
      interval: weekly
=== .github/workflows/ci.yml
name: ci
on: push
permissions:
  contents: read
concurrency:
  group: ci
  cancel-in-progress: true
jobs:
  test:
    runs-on: ubuntu-latest
    timeout-minutes: 30
    steps:
      - run: frob check
=== git land the work (ticket 01MA567V9PQ0KZY3ARC2VS2NWF)
=== branch frob-tickets
```

## Level 4 without any doc binding fires

```text expect=fire file=design/model.grmb
grimble = "2";
module m;
node a : trusted { owns "**"; clearance Internal; }
=== frob.toml
[adoption]
level = 4
=== src/lib.rs
pub fn greet() {}
=== .github/dependabot.yml
version: 2
updates:
  - package-ecosystem: github-actions
    directory: /
    schedule:
      interval: weekly
=== .github/workflows/ci.yml
name: ci
on: push
permissions:
  contents: read
concurrency:
  group: ci
  cancel-in-progress: true
jobs:
  test:
    runs-on: ubuntu-latest
    timeout-minutes: 30
    steps:
      - run: frob check
=== git land the work (ticket 01MA567V9PQ0KZY3ARC2VS2NWF)
=== branch frob-tickets
```

## Level 4 with a dangling doc binding fires

```text expect=fire file=design/model.grmb
grimble = "2";
module m;
node a : trusted { owns "**"; clearance Internal; }
=== frob.toml
[adoption]
level = 4
=== src/lib.rs
// frob:doc docs/guide.md#greting
pub fn greet() {}
=== docs/guide.md
# Guide

## Greeting

Greets a person by name.
=== .github/dependabot.yml
version: 2
updates:
  - package-ecosystem: github-actions
    directory: /
    schedule:
      interval: weekly
=== .github/workflows/ci.yml
name: ci
on: push
permissions:
  contents: read
concurrency:
  group: ci
  cancel-in-progress: true
jobs:
  test:
    runs-on: ubuntu-latest
    timeout-minutes: 30
    steps:
      - run: frob check
=== git land the work (ticket 01MA567V9PQ0KZY3ARC2VS2NWF)
=== branch frob-tickets
```

## Level 5 is not evaluated and fires

```text expect=fire
=== frob.toml
[adoption]
level = 5
=== .github/workflows/ci.yml
name: ci
on: push
jobs:
  test:
    runs-on: ubuntu-latest
    steps:
      - run: frob check
=== git land the work (ticket 01MA567V9PQ0KZY3ARC2VS2NWF)
=== branch frob-tickets
```
