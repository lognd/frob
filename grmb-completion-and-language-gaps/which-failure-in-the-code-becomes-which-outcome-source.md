+++
id = "01MANDD7Q83FAQQFK7689GM2Q2"
title = "Which failure in the code becomes which outcome: `SOURCE => OUTCOME` in the step"
type = "task"
category = "todo"
priority = "medium"
points = 5
parent = "01MAFWTH0FNE3NX3XFQWAMZ1SC"
reporter = "lognd"
created = "2026-12-25T01:35:21Z"
updated = "2026-12-25T01:35:54Z"
idempotency_key = "review-2026-12-N33"
labels = ["no-story"]
scope = ["crates/grimble-model/**", "crates/grimble-bind/**", "docs/design/grimble/**"]

[[links]]
kind = "blocks"
target = "01MAN77AK3YWHZGSHKXQAB910Z"

[[links]]
kind = "blocked-by"
target = "01MAN76QYX9ZTB80E24TTZWGSZ"

[[acceptance]]
text = "The three forms parse and format, and a list may stand on the left"
bound = false

[[acceptance]]
text = "Who writes a line for an error type or a number writes them all (PLAN041); a `FLOW fails` line may stand alone. A list for the answers of a foreign node without `else` is PLAN044, an error the code cannot raise is PLAN042"
bound = false

[[acceptance]]
text = "The outcome owes the test, the line does not (today PLAN006 asks at the waypoint)"
bound = false

[[acceptance]]
text = "PLAN042 and PLAN044 are Errors like everything the tool has decided"
bound = false

[[acceptance]]
text = "The word list, the one-page sheet and the formatter know the new words"
bound = false
+++

The map exists inside a `chain`. It moves into the body of the step: `"shop/db.py::Busy", 503 => later;`, `f_mail fails => ok because="..." verified_by "...";`, `else => other;`. PLAN041, PLAN042 and PLAN044 read it there. Decision text with a snippet: docs/design/grimble/review-2026-12/01-decisions.md (D34). No story: a slice of the language design.
