+++
id = "01MAN6PBDADACMCYJ6979RCDVV"
title = "Tickets that landed before: the first complete full run closes them, one list the rest"
type = "task"
category = "todo"
priority = "medium"
points = 3
reporter = "lognd"
created = "2026-12-24T23:38:00Z"
updated = "2026-12-25T14:48:55Z"
labels = ["standalone"]

[[links]]
kind = "blocked-by"
target = "01MAPTA22WXCVVB10TWETW1G9M"

[[acceptance]]
text = "After the first complete full run the list holds only tickets without a test that shows them"
bound = false

[[acceptance]]
text = "A listed reviewer has read it and checked 20 of it, drawn by lot, against the code, with at most one wrong"
bound = false

[[acceptance]]
text = 'Each closed one says "closed on its landing, never measured (clean-up)", and the quality view counts these apart'
bound = false

[[acceptance]]
text = "What was reverted or is mostly gone from the code stays open"
bound = false

[[acceptance]]
text = "The command `ticket backfill` is gone"
bound = false
+++

`ticket backfill` cannot close them, because its record never is a measurement. With F39 (~ETW1G9M) the same door serves all: of the 446, 47 need only the landing and 187 are shown by the tests they brought. About 212 are left (193 whose sentence needs a reader, 19 without a test). This ticket carries their list. See FL29.

Why this text is new: FL29. Decided in FL15, FL28 (docs/design/shared/open-points-2026-12/04-frob.md#fl15, #fl28). Takes away: `frob ticket backfill`. The old text stands in the history of this ticket.
