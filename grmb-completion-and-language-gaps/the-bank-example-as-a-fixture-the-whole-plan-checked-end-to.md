+++
id = "01MAN77AK3YWHZGSHKXQAB910Z"
title = "The bank example as a fixture: the whole plan checked end to end"
type = "task"
category = "todo"
priority = "medium"
points = 5
parent = "01MAFWTH0FNE3NX3XFQWAMZ1SC"
reporter = "lognd"
created = "2026-12-24T23:47:16Z"
updated = "2026-12-25T14:47:17Z"
idempotency_key = "review-2026-12-N29"
labels = ["no-story"]
scope = ["crates/grimble-check/**", "crates/grimble-model/**"]

[[acceptance]]
text = "The example and its .grl file are rewritten in the forms of D49 to D62 (`catalog 1` at the head of the rule file, a row or an answer for each package it uses) and give no finding except the owed test that stands in it"
bound = false

[[acceptance]]
text = "For each row of the table in 05-cohesion.md section 2 that names a rule, a test makes that one change and gets that rule. If the change rightly breaks something else as well, the test names the second finding too"
bound = false

[[acceptance]]
text = "The example on the generated one-page sheet (R13) is by now the one in 06-cheat-sheet.md, and it parses too"
bound = false

[[acceptance]]
text = "`fmt` leaves both files as they are"
bound = false
+++

04-worked-example.grmb uses almost every decision at once. Put it into the repository with the small project it talks about: a few stub files, and `lib/money.grl`, whose two lines stand as a comment in the .grl file. The grants and versions that its header says it leaves out have to be added. It is the acceptance test of this plan: the example is clean, and each way of breaking it that 05-cohesion.md section 2 lists gives the finding named there. Start it early and let it grow with each wave. Decision text with a snippet: docs/design/grimble/review-2026-12/01-decisions.md (D01, D06, D07, D08, D21, D25, D26, D27, D34, D36, D37, D40). No story: a slice of the language design.

Why this text is new: D49 to D62 changed the forms the example is written in. Decided in D49,D62 (docs/design/shared/open-points-2026-12/03-language.md#d49, #d62). The old text stands in the history of this ticket.
