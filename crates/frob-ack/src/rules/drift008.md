<!-- mdtest: rule=DRIFT008 -->
# DRIFT008 age-past-ladder

A stale lock row is older than its class allows.

## What it does

Reads the age ladder of a class that `frob.toml` configures under `[drift.<class>]` (`warn_after`, `error_after`) and judges every stale row of that class by it: a row DRIFT001 reports (a bound symbol or a tutorial topic that changed since its ack). The age is now minus the row's `acked_at`. A row past `error_after` is an error; one past only `warn_after` is reported as `unresolved` (the rule system has no warning level); a class whose `severity` is `warn` is never above `unresolved`. The ladder is the shorter of the working tree and the base ref (`[check] base`), so a branch cannot lengthen it. It sits beside DRIFT001 and the age handling of DRIFT006, which are unchanged: age only escalates, it never makes a stale row pass, and an ack is the only thing that clears it.

A class with no `[drift.<class>]` table, or one with neither age set, is never judged.

## Why it matters

A page stale for a day and one stale for a quarter print the same message otherwise. The ladder lets a repository tolerate fresh drift and refuse old drift without waiting for anyone to notice.

## Remedy

Read what changed (`frob stale --diff ID`) and re-ack with `frob ack ID --reason "..."` (the message names the exact command). Waiting never clears the finding; loosening the ladder in `[drift.<class>]` needs a reviewed change to the base branch.

## Examples

### A tutorial topic stale past error_after fires

```text expect=fire
=== frob.toml
[drift.tutorial]
tier = "self"
warn_after = "1d"
error_after = "3d"
=== docs/tutorial/MANIFEST.toml
set = "x"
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

### A stale topic younger than warn_after is clean

```text expect=clean
=== frob.toml
[drift.tutorial]
tier = "self"
warn_after = "36500d"
error_after = "73000d"
=== docs/tutorial/MANIFEST.toml
set = "x"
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

### No ladder means no finding

```text expect=clean
=== frob.toml
[drift.tutorial]
tier = "self"
=== docs/tutorial/MANIFEST.toml
set = "x"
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
