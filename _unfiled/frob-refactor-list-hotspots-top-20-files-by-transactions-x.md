+++
id = "01MB9EGC623J4C0Z7DHGMWD1BZ"
title = "frob refactor list --hotspots: top 20 files by transactions x size with a concentration line"
type = "task"
category = "todo"
priority = "medium"
points = 3
reporter = "lognd"
created = "2027-01-01T20:19:21Z"
updated = "2027-01-02T03:29:47Z"
idempotency_key = "plan-T9"
labels = ["no-story", "standalone"]

[[links]]
kind = "blocked-by"
target = "01MB9EG6RZ4EX5PJ9XGXQ99DKM"

[[acceptance]]
text = "Given this repository, when `frob refactor list --hotspots` runs, then it prints the top 20 files and the share of the total held by the top 5 percent."
bound = false
+++

A report, not a rule.

## Start here

Read [docs/design/shared/smell-litmus-research.md](docs/design/shared/smell-litmus-research.md) section 3.8 and plan row T9. Follow its file list and acceptance; this ticket is one row of that plan.

Depends on: T1 (01MB9EG6RZ4EX5PJ9XGXQ99DKM).


Standalone: planned by smell-litmus-research.md
