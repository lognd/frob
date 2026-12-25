+++
id = "01M625YHC6B6GPQ8573B7EJ1YK"
title = "org R6: retired.rs records ids that are gone"
type = "task"
category = "todo"
priority = "medium"
points = 5
parent = "01M61MHM8ER57BA9VVKXDTE2G7"
reporter = "lognd"
created = "2026-10-28T21:16:38Z"
updated = "2026-12-25T14:45:06Z"
idempotency_key = "org-R6"
labels = ["no-story"]
scope = ["crates/frob-check/**"]

[[acceptance]]
text = "A retired id cannot be reused"
bound = false

[[acceptance]]
text = "Docs regenerate clean"
bound = false
+++

Record CAP003, v1 FMT001/002 and the GRL codes D49 removes; GRL codes keep the form GRLnnn.

Why this text is new: D49, D51 and D56 name GRL0NN and GRL1NN codes; no E-GRL rename. Decided in D49, D51, D56 (docs/design/shared/open-points-2026-12/03-language.md#d49, #d51, #d56). The old text stands in the history of this ticket.
