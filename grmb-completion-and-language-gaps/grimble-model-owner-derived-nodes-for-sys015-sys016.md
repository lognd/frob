+++
id = "01M6D5C4N3WX19B4C8Y61JNY0Y"
title = "grimble-model: owner-derived nodes for SYS015/SYS016"
type = "task"
category = "todo"
priority = "medium"
points = 3
parent = "01MAFWTH0FNE3NX3XFQWAMZ1SC"
reporter = "lognd"
created = "2026-11-02T03:38:14Z"
updated = "2026-12-25T14:42:48Z"
labels = ["no-story"]
scope = ["crates/grimble-model/src/**"]

[[acceptance]]
text = "An owner-derived step node is judged instead of Unresolved"
bound = false
+++

Take a step's node from bound identities.

Why this text is new: Waypoint chains are cut; only owner-derived nodes remain. Decided in D45 (docs/design/grimble/review-2026-12/01-decisions.md#d45). The old text stands in the history of this ticket.
