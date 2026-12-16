+++
id = "01M8MRHDBZ06BKWKTEQ9Q8QW6N"
title = "crunk CRAFT011 flags flex-direction:column and severity disagrees with its docs"
type = "bug"
category = "done"
outcome = "wont-fix"
priority = "medium"
points = 2
reporter = "lognd"
created = "2026-11-29T22:59:14Z"
updated = "2026-12-16T15:06:11Z"
labels = ["no-story"]

[[acceptance]]
text = "Given a column flex container, when CRAFT011 runs, then it is not flagged."
bound = false
+++

CRAFT011 should skip flex-direction:column and use the documented severity. No story: audit-driven bug fix of existing crunk behaviour.
