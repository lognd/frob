+++
id = "01M6KNPVMX5N5V7PG5T8QFFM4A"
title = "grimble check: build ErrorFacts per step so PLAN041 fires on real repos"
type = "task"
category = "todo"
priority = "medium"
points = 5
parent = "01MAFWTH0FNE3NX3XFQWAMZ1SC"
reporter = "lognd"
created = "2026-11-04T16:19:09Z"
updated = "2026-12-25T14:44:31Z"
idempotency_key = "followup-k6gamtk-facts"
labels = ["no-story"]
scope = ["crates/grimble-bind/src", "crates/gob-symbols/src"]

[[acceptance]]
text = "A repo with an unmapped failure reports PLAN041"
bound = false
+++

bind() derives the facts for each step's code place.

Why this text is new: The outcome map moves from chain waypoints into the step body. Decided in D34, D45 (docs/design/grimble/review-2026-12/01-decisions.md#d34, #d45). The old text stands in the history of this ticket.
