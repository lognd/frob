+++
id = "01M8MRHCHWA5AYS2FV1SNPHJNN"
title = "crunk spec validator accepts hostile screen and state ids"
type = "bug"
category = "done"
outcome = "done"
priority = "medium"
points = 2
reporter = "lognd"
created = "2026-11-29T22:59:13Z"
updated = "2026-11-30T06:35:22Z"
labels = ["no-story"]

[[acceptance]]
text = "Given a screen id containing .. or a slash, when the spec is validated, then it is rejected."
bound = true
+++

Validate ids against [a-z0-9][a-z0-9._-]* with no dotdot. No story: audit-driven bug fix of existing crunk behaviour.
