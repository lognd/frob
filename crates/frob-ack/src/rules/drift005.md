<!-- mdtest: rule=DRIFT005 -->
# DRIFT005 missing-link-row

A tutorial topic has no row in `frob.lock`: it was never acked.

## What it does

Fires once per topic file `docs/tutorial/<product>/<id>.md` that has no `frob.lock` row, in a repository that keeps a tutorial manifest (`docs/tutorial/MANIFEST.toml`). A topic is authored prose, so its digest is a lock row that only `frob ack` writes (docs/design/shared/drift-lock-v2.md section 3.2); a topic that changes after its ack fires DRIFT001 instead.

## Why it matters

The tutorial is what agents learn from. A topic nobody acked is a topic nobody read in its current form, and the generator no longer pins it for you.

## Remedy

Read the topic, then run `frob ack docs/tutorial/<product>/<id>.md --reason "..."`. `frob stale` lists every such topic with the exact command.

## Examples

### A topic without a row fires

```text expect=fire
=== docs/tutorial/MANIFEST.toml
set = "x"
=== docs/tutorial/frob/first.md
# First

hello
```

### A repository without a tutorial manifest is clean

```text expect=clean
=== docs/tutorial/frob/first.md
# First

hello
```
