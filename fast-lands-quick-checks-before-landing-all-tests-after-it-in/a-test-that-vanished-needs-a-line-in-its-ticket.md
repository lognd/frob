+++
id = "01MANH393RN6K5QD4X853BEMST"
title = "A test that vanished needs a line in its ticket"
type = "task"
category = "todo"
priority = "medium"
points = 2
parent = "01M4GRTA9XBJCM2RY98HWZXYC7"
reporter = "lognd"
created = "2026-12-25T02:39:49Z"
updated = "2026-12-25T02:39:49Z"
idempotency_key = "throughput-2026-12-FN11"
labels = ["no-story"]
scope = ["crates/frob-tests/**", "crates/frob-evidence/**"]

[[links]]
kind = "blocked-by"
target = "01MAMTBSRH0XM7FZAM6A9JS95F"

[[acceptance]]
text = "Given a batch that removes or renames a test, when the full run ends, then the missing names are listed with the ticket that changed their file"
bound = false

[[acceptance]]
text = "Given no line about it in that ticket, when the ticket would close, then it stays open and says which test is gone"
bound = false
+++

The list of results of a run is compared with the list of the last tested commit. Decision text with a snippet: docs/design/shared/throughput-2026-12/01-design.md (FL9).

Plan: docs/design/shared/throughput-2026-12/01-design.md (FL9) and 02-tickets.md, key FN11.
