+++
id = "01MB8646MBCDPWE6Y73JDMP9YZ"
title = "Fix COH001/COH002 errors in gc pass run and worktrees remove"
type = "task"
category = "todo"
priority = "medium"
points = 2
reporter = "lognd"
created = "2027-01-01T08:33:39Z"
updated = "2027-01-01T08:38:26Z"
labels = ["standalone", "no-story"]
scope = ["crates/frob-worktree/src/gc/**"]

[[acceptance]]
text = "Given the gc worktrees and pass units, When frob check runs, Then COH001 on remove and COH002 on run are gone"
bound = false
+++

## Start here
crates/frob-worktree/src/gc/pass.rs (run, save_stamp) and crates/frob-worktree/src/gc/worktrees.rs (remove). Split each into single-job units.

Standalone: CI fix for two gc code-shape errors; no parent epic applies
