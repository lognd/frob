+++
id = "01MB9EGBFNV1XZ0Q7XTK1ZDPP5"
title = "Run the co-change experiment on lithos and record HIST001-HIST003 predictions against section 4"
type = "task"
category = "todo"
priority = "medium"
points = 3
reporter = "lognd"
created = "2027-01-01T20:19:21Z"
updated = "2027-01-02T03:29:47Z"
idempotency_key = "plan-T7"
labels = ["no-story", "standalone"]

[[links]]
kind = "blocked-by"
target = "01MB9EG6RZ4EX5PJ9XGXQ99DKM"

[[acceptance]]
text = "Given a read-only lithos clone, when the experiment runs, then a short results note records the HIST001, HIST002 and HIST003 outcomes and compares them with the section 4 predictions."
bound = false
+++

Clone lithos read-only, map units through its owns globs, run the section 5 experiment (the script is described in section 5; it is not in the repository, so rewrite it or use the T1 substrate).

## Start here

Read [docs/design/shared/smell-litmus-research.md](docs/design/shared/smell-litmus-research.md) section 4 and plan row T7. Follow its file list and acceptance; this ticket is one row of that plan.

Depends on: T1 (01MB9EG6RZ4EX5PJ9XGXQ99DKM).


Standalone: planned by smell-litmus-research.md
