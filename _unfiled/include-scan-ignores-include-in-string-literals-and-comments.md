+++
id = "01MA4QRA6W5B12BZAB36DQX337"
title = "include scan ignores include! in string literals and comments"
type = "task"
category = "done"
outcome = "done"
priority = "medium"
points = 3
reporter = "lognd"
created = "2026-12-18T14:09:05Z"
updated = "2026-12-19T00:56:49Z"
labels = ["standalone"]

[[acceptance]]
text = "rust_opens_include reads the AST; include! in literals/comments does not open a crate; real calls still do"
bound = true
+++

Standalone: CAP review: gob-dev falsely open
