+++
id = "01MB9EGDJXPY5WDX75EJ1QPVQP"
title = "HIST004 arch-bug-hotspot (bug-fix density), off by default"
type = "task"
category = "todo"
priority = "medium"
points = 3
reporter = "lognd"
created = "2027-01-01T20:19:23Z"
updated = "2027-01-02T03:29:47Z"
idempotency_key = "plan-T10"
labels = ["no-story", "standalone"]

[[links]]
kind = "blocked-by"
target = "01MB9EG6RZ4EX5PJ9XGXQ99DKM"

[[acceptance]]
text = "Given this repository with default settings, when checked, then HIST004 is silent."
bound = false

[[acceptance]]
text = "Given a fixture whose fix density is far above the median and the rule enabled, when checked, then it fires."
bound = false
+++

Relative measure, advisory, off by default (fix density median is 0.38 here).

## Start here

Read [docs/design/shared/smell-litmus-research.md](docs/design/shared/smell-litmus-research.md) section 3.4 and plan row T10. Follow its file list and acceptance; this ticket is one row of that plan.

Depends on: T1 (01MB9EG6RZ4EX5PJ9XGXQ99DKM).


Standalone: planned by smell-litmus-research.md
