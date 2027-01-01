<!-- mdtest: rule=DRIFT009 -->
# DRIFT009 row-without-file

A `frob.lock` row is bound to a document file that no longer exists.

## What it does

Fires once per `frob.lock` row whose key names a markdown file (a tutorial topic `docs/tutorial/<product>/<id>.md`, or a section of a doc) when that file is no longer in the working tree. It is an error, like DRIFT002, the rule for a `frob:doc` directive whose target is gone. A file whose existence cannot be read is reported as `unresolved`, never passed. A row whose file exists is never judged here (DRIFT001 judges whether it drifted). When `docs/MOVED.toml` records where the file went, the message says so; a rename does not clear the row, because the row still describes the old place.

## Why it matters

A row for a deleted page keeps claiming that someone read that page. It clutters `frob stale`, and a later file at the same path would inherit an approval it never earned.

## Remedy

Restore the file, or delete the row: remove its `[[symbol]]` table from `frob.lock`. If the page moved, ack the new path with `frob ack NEW_PATH --reason "..."` and delete the old row.

## Examples

### A row whose file is gone fires

```text expect=fire
=== frob.lock
version = 2
digest_scheme = 2

[[symbol]]
identity = "docs/tutorial/frob/gone.md"
symref = "docs/tutorial/frob/gone.md"
sig = "a"
body = "b"
doc = "c"
attr = "d"
contract = "e"
acked_by = "me"
acked_at = "2026-12-18T00:00:00Z"
reason = "read it"
```

### A row whose file exists is clean

```text expect=clean
=== docs/tutorial/frob/first.md
# First

hello
=== frob.lock
version = 2
digest_scheme = 2

[[symbol]]
identity = "docs/tutorial/frob/first.md"
symref = "docs/tutorial/frob/first.md"
sig = "a"
body = "b"
doc = "c"
attr = "d"
contract = "e"
acked_by = "me"
acked_at = "2026-12-18T00:00:00Z"
reason = "read it"
```
