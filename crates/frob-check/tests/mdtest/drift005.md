<!-- mdtest: rule=DRIFT005 -->
# DRIFT005 missing link row

A tutorial topic with no `frob.lock` row fires once.

## A topic without a row fires

```text expect=fire
=== docs/tutorial/MANIFEST.toml
set = "x"
=== docs/tutorial/frob/first.md
# First

hello
```

## Without a manifest nothing is pinned

```text expect=clean
=== docs/tutorial/frob/first.md
# First

hello
```
