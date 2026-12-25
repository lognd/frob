+++
id = "01MAN773XX6ZXKM3DGJYT6XYAK"
title = 'GRL: shared definitions with `use "lib.grl"`'
type = "task"
category = "todo"
priority = "medium"
points = 5
parent = "01MAFWTG0Z0TQGK3SN8VW9HXGT"
reporter = "lognd"
created = "2026-12-24T23:47:09Z"
updated = "2026-12-25T14:48:41Z"
idempotency_key = "review-2026-12-N19"
labels = ["no-story"]
scope = ["crates/gob-plan/**", "crates/gob-pattern/**", "crates/gob-product/**", "packs/**", "docs/design/shared/**"]

[[links]]
kind = "blocks"
target = "01MAN77AK3YWHZGSHKXQAB910Z"

[[acceptance]]
text = "`frob explain RULE` prints the rule with every library definition filled in"
bound = false

[[acceptance]]
text = "A circle of files or of definitions is GRL009 and prints the circle"
bound = false

[[acceptance]]
text = "Editing a library counts as editing every rule that uses it (N20): the approval names them all"
bound = false

[[acceptance]]
text = "A rule with a snippet needs one example in which every `$hole` is filled"
bound = false
+++

Rules repeat their helpers. A library holds `let` definitions and tables, never rules. `use "x.grl"` starts at the folder of the file, `use "/lib/x.grl"` at the root of the pack or the repository; a pack cannot use files of another pack. A `let` may not call itself. One way to write a code pattern: ``matches rust`...` ``; `is SNIPPET` and `matches "..."` go. Decision text with a snippet: docs/design/grimble/review-2026-12/01-decisions.md (D15). No story: a slice of the language design.

Why this text is new: The form of libraries is fixed. Decided in D49 (docs/design/shared/open-points-2026-12/03-language.md#d49). The old text stands in the history of this ticket.
