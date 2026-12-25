+++
id = "01MANM53A10ZE8PW71DFZAY2B0"
title = "Ask for a second look at a page only when the design of its item changed"
type = "task"
category = "todo"
priority = "medium"
points = 3
parent = "01M4H0WWHV461NXWVCCNKAH3YP"
reporter = "lognd"
created = "2026-12-25T03:33:14Z"
updated = "2026-12-25T14:46:01Z"
idempotency_key = "pages-2026-12-PN17"
labels = ["no-story"]
scope = ["crates/frob-ack/**", "crates/gob-lock/**", "crates/frob-check/**", "docs/design/shared/drift-lock-v2.md"]

[[links]]
kind = "blocked-by"
target = "01MA2Z3E50NFKXH6Y9Q6P66K5V"

[[links]]
kind = "blocked-by"
target = "01MANM52NXE6A4PHTDN9GDNX2C"

[[acceptance]]
text = 'Given a ticket that changes `current="1.0.0"` on `contract sibling_document` and leaves the section alone, then DRIFT001 names the item, the section and what changed'
bound = false

[[acceptance]]
text = "Given the section was edited in the same ticket, then nothing is asked and nothing is written"
bound = false

[[acceptance]]
text = "Given only `accept`, `may`, `verified_by`, `monitored_by`, `evidence N kinds`, `sorry`, comments or the order changed, then nothing is asked"
bound = false

[[acceptance]]
text = "Given only the page changed, then nothing is asked"
bound = false

[[acceptance]]
text = """`frob ack SECTION --reason "..."` is one's own look and writes one line in `frob.acks`"""
bound = false

[[acceptance]]
text = "Run over the 1,370 commits from 10 to 24 December 2026, it asks 30 to 50 times"
bound = false
+++

One more kind of link in docs/design/shared/drift-lock-v2.md 3: from a model item to a section. Decision text with a snippet: docs/design/shared/pages-2026-12/README.md (PG5).

Plan: docs/design/shared/pages-2026-12/README.md, key PN17. The file tickets.json beside it names the ticket behind each key.
No story: upkeep of this repository's own pages and checks.

Why this text is new: FL21: nothing is stored, the check compares with the base. Decided in FL21 (docs/design/shared/open-points-2026-12/04-frob.md#fl21). The old text stands in the history of this ticket.
