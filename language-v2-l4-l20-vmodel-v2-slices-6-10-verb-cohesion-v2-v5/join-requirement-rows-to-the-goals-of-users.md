+++
id = "01MAN77380MTGH2H1MR5ECTCH9"
title = "Join requirement rows to the goals of users"
type = "task"
category = "todo"
priority = "medium"
points = 5
parent = "01MA2PT6WWD7NS2KGW2ARP70E1"
reporter = "lognd"
created = "2026-12-24T23:47:08Z"
updated = "2026-12-24T23:47:53Z"
idempotency_key = "review-2026-12-N18"
labels = ["no-story"]
scope = ["crates/grimble-model/**", "crates/grimble-bind/**", "design/**", "docs/design/grimble/**"]

[[links]]
kind = "blocks"
target = "01M96BGW2BG0YA7XXF26YW8PKD"

[[links]]
kind = "blocks"
target = "01MAN77AK3YWHZGSHKXQAB910Z"

[[acceptance]]
text = "`satisfies need_trust, developer.format_model;` parses, and `explain developer.format_model` lists the row with its evidence"
bound = false

[[acceptance]]
text = "A unit test counts for the row and does not count for the goal"
bound = false

[[acceptance]]
text = "Each of the 15 requirement rows either names a goal or a need; r_det_1 names both"
bound = false

[[acceptance]]
text = "VMOD001 and VMOD002 know the new edges: a requirement is also met by a claim, an invariant or evidence of its own, and a design row that serves a goal is justified"
bound = false

[[acceptance]]
text = "A design row that points straight at a need is VMOD008; the 28 rows that point at a requirement stay clean"
bound = false
+++

`artifact ... satisfies GOAL` is designed (vmodel-v2.md:47) and unused. A row may point to the level above or to a goal. For what counts as a test of a row, evidence-strength.md:45 holds; delete the second definition at reach-rules.md:33. Decision text with a snippet: docs/design/grimble/review-2026-12/01-decisions.md (D10). No story: a slice of the language design.
