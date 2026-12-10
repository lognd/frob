+++
id = "01M9BTVC8W2DCPP6CZTE6175HD"
title = "frob init does not see an existing CI config or monorepo layout and prints a raw WARN for a missing git email"
type = "story"
category = "done"
outcome = "done"
priority = "medium"
points = 3
reporter = "lognd"
created = "2026-12-08T22:02:10Z"
updated = "2026-12-10T15:46:09Z"
persona = "a user running frob init in an existing repo"
capability = "init detects my existing CI config and monorepo layout"
outcome_text = "I do not reconcile its scaffold by hand"

[[acceptance]]
text = "Given a repo with an existing CI config or workspace members, when I run frob init, then it reports them and neither overwrites nor duplicates them"
bound = true

[[acceptance]]
text = "Given a repository with CI and a workspace layout, when frob init runs, then it detects the existing CI and monorepo members and reports a missing git email plainly"
bound = true
+++
