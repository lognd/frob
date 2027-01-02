+++
id = "01MBB3Q0MAEM6EM9QT4MXDN8DA"
title = "De-duplicate the generated rule-stub impls with a repo_noop! macro"
type = "chore"
category = "todo"
priority = "medium"
points = 3
reporter = "lognd"
created = "2027-01-02T11:49:13Z"
updated = "2027-01-02T11:49:13Z"
labels = ["standalone"]

[[acceptance]]
text = "Given the shipped dup_min_tokens, when the dup work-budget test runs, then the cost is under the 800M ceiling"
bound = false
+++

Standalone: Keep the DUP001 work budget honest by removing duplicated rule-stub source instead of raising the ceiling
