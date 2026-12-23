<!-- mdtest: rule=DRIFT007 -->
# DRIFT007 ticket-not-open

A lock row rests on a ticket that is missing from the ledger or closed.

## What it does

Judges every `frob.lock` row that records a ticket (`frob ack ... --ticket ID`) against the ticket ledger. A recorded value that is not a ticket id fires. A ticket the ledger does not hold fires. A ticket that is closed fires when the row's class is configured at tier `review` or above, because an approval at that tier answers open work; at tier `self` or `none` a closed ticket is history and passes. When the ledger branch or the ticket's events cannot be read the standing is unknown and the finding is reported as `unresolved`, never passed. A row that records no ticket is not judged.

## Why it matters

A ticket on a row says what the approval was for. If the ticket never existed, or the work it named is finished and the row was not renewed, the approval no longer answers anything a reader can follow.

## Remedy

Name the ticket the change answers and re-ack: `frob ack KEY --ticket ID --reason "..."` (with `--review` at tier `review` or above). Look the id up with `frob ticket list`.

## Examples

### A row naming something that is not a ticket id fires

```text expect=fire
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
ticket = "not-a-ticket"
```

### A row whose ledger cannot be read is unresolved

```text expect=unresolved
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
ticket = "01MA2Z3E50NFKXH6Y9Q6P66K5V"
```

### A row with no ticket is not judged

```text expect=clean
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
