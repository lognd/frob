+++
id = "01MB9BMQGT6TEDTRJCRVA073VG"
title = "DUP005 baseline rows are opaque hashes; add a verb that lists baselined clusters with file and function names"
type = "task"
category = "todo"
priority = "medium"
points = 2
reporter = "lognd"
created = "2027-01-01T19:29:18Z"
updated = "2027-01-01T19:29:18Z"
labels = ["no-story", "standalone"]

[[acceptance]]
text = "Given a frob-baseline.toml with DUP005 rows when the owner runs a baseline listing verb then each row shows the clone cluster's files and functions without emptying the baseline and rerunning a 10-minute scan"
bound = false
+++

Standalone: tooling friction found by DUP005 burn-down
