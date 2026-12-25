+++
id = "01MANDDAJBYC60WAX45H0EFM0A"
title = "A step with two places owes its evidence at both"
type = "task"
category = "todo"
priority = "medium"
points = 3
parent = "01MAFWTH0FNE3NX3XFQWAMZ1SC"
reporter = "lognd"
created = "2026-12-25T01:35:24Z"
updated = "2026-12-25T14:46:17Z"
idempotency_key = "review-2026-12-N35"
labels = ["no-story"]
scope = ["crates/grimble-model/**", "crates/grimble-bind/**", "docs/design/grimble/**"]

[[links]]
kind = "blocked-by"
target = "01MAN76TSE447GV9K2G3DA91F7"

[[acceptance]]
text = "A list parses after `handler`, `api`, `cli`, `ui`, `topic` and `job`"
bound = false

[[acceptance]]
text = "An outcome without a test that reaches the second place is PLAN006 and names that place; one test that runs both counts for both"
bound = false

[[acceptance]]
text = "`explain STEP` prints a table: outcomes down, places across"
bound = false
+++

`handler "wasm/noise.rs::fill", "web/noise.ts::fill";` is one step in two versions. Outcomes, promises and reach hold for each place. Decision text with a snippet: docs/design/grimble/review-2026-12/01-decisions.md (D35). No story: a slice of the language design.

Why this text is new: Criterion 3 names `explain step`. Page 08 and F21 (~FC7Y93F) have one `explain` that takes a word, rule, place or node, with no sub-words, so `explain step` would explain the word "step". Decided in docs/design/shared/open-points-2026-12/05-tickets.md. The old text stands in the history of this ticket.
