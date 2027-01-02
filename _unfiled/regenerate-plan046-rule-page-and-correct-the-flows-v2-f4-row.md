+++
id = "01MBAHE7B224ZFYBS7QFRF6RAP"
title = "Regenerate PLAN046 rule page and correct the flows-v2 F4 row"
type = "chore"
category = "todo"
priority = "medium"
points = 1
reporter = "lognd"
created = "2027-01-02T06:29:51Z"
updated = "2027-01-02T06:30:00Z"
labels = ["no-story", "standalone"]

[[acceptance]]
text = "Given the tree at this commit, when cargo dev gen all --check runs, then every generated file is up to date"
bound = false

[[acceptance]]
text = "Given the flows-v2 F4 row, when read beside grimble-bind dep_claims.rs and rules/flow010.rs, then E1 and the FLOW010 leg are described as built"
bound = false
+++

Standalone: docs regeneration owed after PLAN046 and the flows-v2 F4 row
