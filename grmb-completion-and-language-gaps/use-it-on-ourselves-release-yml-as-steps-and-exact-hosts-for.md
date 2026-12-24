+++
id = "01MAN7794HRRF7THWM2FT77QEN"
title = "Use it on ourselves: release.yml as steps, and exact hosts for the workflow grants"
type = "task"
category = "todo"
priority = "medium"
points = 3
parent = "01MAFWTH0FNE3NX3XFQWAMZ1SC"
reporter = "lognd"
created = "2026-12-24T23:47:15Z"
updated = "2026-12-24T23:47:15Z"
idempotency_key = "review-2026-12-N27"
labels = ["no-story"]
scope = ["design/**", ".github/workflows/**"]

[[acceptance]]
text = "`nothing_unchecked_is_published` covers every publishing job"
bound = false

[[acceptance]]
text = 'No workflow row in design/model.grmb says `net.connect("*")`, except where the step reads the host at run time, and then the reason says from where'
bound = false
+++

Model the jobs of .github/workflows/release.yml that check or publish, and the claim its comment makes (`:19-20`). Replace the 88 rows of design/model.grmb that say `net.connect("*")` for workflow files with the hosts they use. Decision text with a snippet: docs/design/grimble/review-2026-12/01-decisions.md (D19, D27). No story: a slice of the language design.
