+++
id = "01M9BTVC8W2DCPP6CZTE6175HD"
title = "frob init does not see an existing CI config or monorepo layout and prints a raw WARN for a missing git email"
type = "story"
category = "todo"
priority = "medium"
points = 3
reporter = "lognd"
created = "2026-12-08T22:02:10Z"
updated = "2026-12-08T23:22:16Z"
persona = "a user running frob init in an existing repo"
capability = "init detects my existing CI config and monorepo layout"
outcome_text = "I do not reconcile its scaffold by hand"

[[acceptance]]
text = "frob init in a repo with a CI config or workspace members reports them and does not overwrite or duplicate them"
bound = false
+++
