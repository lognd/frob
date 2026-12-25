+++
id = "01M6PAP4T6PCDKK0BKMDWSEJYE"
title = "One row per permission in the word list, whatever finds it"
type = "task"
category = "todo"
priority = "low"
points = 1
parent = "01MAGAR8JEG92DY51CMKSAEPVH"
reporter = "lognd"
created = "2026-11-05T17:04:15Z"
updated = "2026-12-25T14:45:41Z"
labels = ["no-story"]
scope = ["crates/gob-packs/src/tier1/mod.rs"]

[[acceptance]]
text = "The word list has one row per permission, and `explain net.connect` prints it with the packs that find it"
bound = false
+++

The row of a permission is one, however many calls count as it. The calls stand in the rows of the packs. See small point 8 of page 03.

Why this text is new: D58: levels are gone, so one row per permission. Decided in docs/design/shared/open-points-2026-12/05-tickets.md. The old text stands in the history of this ticket.
