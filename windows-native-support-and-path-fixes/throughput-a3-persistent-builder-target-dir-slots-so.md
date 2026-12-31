+++
id = "01MA6VJJBAC2PSPPKKQAERHPJW"
title = "Throughput a3: persistent builder target-dir slots so builders reuse artifacts instead of compiling from scratch"
type = "task"
category = "done"
outcome = "done"
priority = "medium"
points = 3
parent = "01MA66NZCT8VCCSF32VA6JDXAX"
reporter = "lognd"
created = "2026-12-19T09:54:19Z"
updated = "2026-12-31T21:44:39Z"

[[acceptance]]
text = "Builders get a fixed pool of persistent CARGO_TARGET_DIR slots; a second builder run on the same slot reuses artifacts (no full recompile), with cleanup of stale slots"
bound = true
+++
