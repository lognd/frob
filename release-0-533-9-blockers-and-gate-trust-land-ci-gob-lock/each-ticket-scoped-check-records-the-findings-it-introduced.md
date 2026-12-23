+++
id = "01M9NER3P31H14T6V0VXX5CGS3"
title = "Each ticket-scoped check records the findings it introduced and whether the code at a cleared finding changed"
type = "task"
category = "todo"
priority = "medium"
points = 3
parent = "01M9NEN4NMB1D1AH928HNZNW45"
reporter = "lognd"
created = "2026-12-12T15:43:03Z"
updated = "2026-12-23T04:08:56Z"
persona = "the frob coordinator"
capability = "see per ticket how many findings a change introduced, how many check rounds it took and how each finding went away"
outcome_text = "later waves are gated on measured first-pass yield and clearance kinds instead of belief"
idempotency_key = "rules-gate-w1-t8"
labels = ["no-story"]
scope = ["crates/gob-check/src/telemetry.rs", "crates/gob-check/src/ticket_history.rs"]

[[acceptance]]
text = "Given a frob check --ticket run in a leased worktree When it finishes Then one record is appended for the ticket with the tree digest, the time and the fingerprints of the findings that are new against the base"
bound = false

[[acceptance]]
text = "Given a later run in which an earlier fingerprint is absent When the record is written Then the fingerprint is listed as cleared together with whether the body digest of its symbol changed and whether an exception now covers it"
bound = false

[[acceptance]]
text = "Given the check envelope of a ticket-scoped run When data.history is read Then it gives the number of rounds, the findings introduced so far and the cleared count by kind"
bound = false

[[acceptance]]
text = "Given a run with skip_telemetry When it finishes Then no record is written"
bound = false

[[acceptance]]
text = "Given two overlapping runs in one worktree When both append Then no record is lost or torn"
bound = false
+++

Decision doc: docs/audits/rules-gate-decision-2026-12.md (M55; pass 1 I53, the measurement half of I04, pass 3 K15 input). Changes no verdict. It is in wave 1 only because the data cannot be collected afterwards and the exit criteria of waves 2 to 4 read it. Append with the gob-fs atomic or append primitives, not the plain rewrite the precision history uses (rules.md section 6 notes that file loses updates). Keep the record small: fingerprints, not messages.
