+++
id = "01M9NER3P31H14T6V0VXX5CGS3"
title = "The uploaded result of a run also holds its findings"
type = "task"
category = "todo"
priority = "medium"
points = 2
parent = "01M9NEN4NMB1D1AH928HNZNW45"
reporter = "lognd"
created = "2026-12-12T15:43:03Z"
updated = "2026-12-25T14:49:09Z"
persona = "the frob coordinator"
capability = "see per ticket how many findings a change introduced, how many check rounds it took and how each finding went away"
outcome_text = "later waves are gated on measured first-pass yield and clearance kinds instead of belief"
idempotency_key = "rules-gate-w1-t8"
labels = ["no-story"]
scope = ["crates/gob-check/src/telemetry.rs", "crates/gob-check/src/ticket_history.rs"]

[[links]]
kind = "blocked-by"
target = "01MAPTA1EYSSZTPB35PJNJ6GVN"

[[acceptance]]
text = "The uploaded result of a run holds each finding with rule, place and whether it is new against the base"
bound = false

[[acceptance]]
text = "`status --view quality` prints them without running a check"
bound = false
+++

New or old against the base, per rule and place (FL28). `status --view quality` reads them. Needs F29 (~JNJ6GVN).

Why this text is new: Decided on 25 December 2026. Decided in FL16, FL2, FL27 (docs/design/shared/open-points-2026-12/04-frob.md#fl16, #fl27; docs/design/shared/throughput-2026-12/01-design.md#fl2). The old text stands in the history of this ticket.
