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
