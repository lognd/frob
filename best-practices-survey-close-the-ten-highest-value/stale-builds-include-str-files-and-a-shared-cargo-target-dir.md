+++
id = "01MA329PMQ6DP8ZEZNS47VQGQE"
title = "Stale builds: include_str! files and a shared CARGO_TARGET_DIR across worktrees serve stale binaries (lithos friction)"
type = "task"
category = "todo"
priority = "medium"
points = 2
parent = "01MA2YS9EW765XG9NXNDTXZY7J"
reporter = "lognd"
created = "2026-12-17T22:34:51Z"
updated = "2026-12-17T22:34:51Z"

[[acceptance]]
text = "frob test and land detect or warn when an include_str! target or a target dir shared across worktrees serves a stale binary; the known gap in build-test-ci.md is closed or documented with the remedy"
bound = false
+++
