+++
id = "01MANH39V8VT843QNYZ5EVGTB4"
title = "Closing knows which failing test reaches which ticket"
type = "task"
category = "todo"
priority = "medium"
points = 3
parent = "01MAMTB76B4XGMP317ZCTG18WY"
reporter = "lognd"
created = "2026-12-25T02:39:50Z"
updated = "2026-12-25T02:39:50Z"
idempotency_key = "throughput-2026-12-FN16"
labels = ["no-story"]
scope = ["crates/frob-evidence/**", "crates/frob-tests/**"]

[[links]]
kind = "blocked-by"
target = "01MAMTBSRH0XM7FZAM6A9JS95F"

[[acceptance]]
text = "Given a red run and a ticket that no failing test reaches, when the results are fetched, then the ticket closes and the record names the run"
bound = false

[[acceptance]]
text = "Given a link the graph cannot follow, when the ticket would close, then it stays open and says which test and why"
bound = false

[[acceptance]]
text = "Given a run without a complete list of results from both systems, then it closes nothing"
bound = false

[[acceptance]]
text = "Given a revert of a closed ticket, when it lands, then the ticket is open again"
bound = false
+++

Check S4 asks a graph, but every caller passes `NoGraph` (crates/frob-evidence/src/commit/tie.rs), so one failing test holds up every ticket of the run. `frob-tests` has the graph. Decision text with a snippet: docs/design/shared/throughput-2026-12/01-design.md (FL6).

Plan: docs/design/shared/throughput-2026-12/01-design.md (FL6) and 02-tickets.md, key FN16.
