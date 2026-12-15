+++
id = "01M9NNFE9K43CG4Z0897X3NJY1"
title = "ticket close on a never-leased ticket: remedy chain (--outcome done, then frob test --base) cannot succeed"
type = "bug"
category = "done"
outcome = "fixed"
priority = "medium"
points = 2
reporter = "lognd"
created = "2026-12-12T17:40:40Z"
updated = "2026-12-15T15:37:43Z"
labels = ["no-criteria"]

[[acceptance]]
text = "Given a todo ticket that was never leased, when ticket close fails, then the first error says to run frob work first and names the fixed outcome for the ticket type"
bound = false
+++

frob ticket close ~ID on a todo bug fails E-CLOSE-OUTCOME with remedy '--outcome done' (the listed outcome for a bug is fixed). Retrying fails E-EVIDENCE-MISSING with remedy 'frob test --base <ref>' which records evidence on the lease holder, and a todo ticket has no lease; the working path is frob work first. State that in the first error. Pilot 2026-12g finding 14.
