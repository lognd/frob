+++
id = "01M9NKGM24BKDQC9CJDVG1H2B6"
title = "grimble: `never A depends on B` also sees imports that no flow declares"
type = "task"
category = "todo"
priority = "medium"
points = 5
parent = "01MA2PTDJ3SZXGSGV2DD5XG0P9"
reporter = "lognd"
created = "2026-12-12T17:06:22Z"
updated = "2026-12-25T14:48:05Z"
persona = "the grimble model author"
capability = "declare a layering claim that the code is checked against"
outcome_text = "an undeclared import in a forbidden direction no longer passes"

[[acceptance]]
text = "An import in the forbidden direction that no flow declares is reported"
bound = false

[[acceptance]]
text = "Allowed directions report nothing"
bound = false
+++

The layering sentence is `never A depends on B`. It is judged on the code's imports, not only on declared flows.

Why this text is new: D05 gives the sentence; D43: `never` means everything that runs. Decided in D05, D15, D43 (docs/design/grimble/review-2026-12/01-decisions.md#d05, #d15, #d43). The old text stands in the history of this ticket.
