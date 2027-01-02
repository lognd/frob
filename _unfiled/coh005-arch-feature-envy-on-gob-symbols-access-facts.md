+++
id = "01MB9EGCWG5BJZZ8EYPWNPR9BV"
title = "COH005 arch-feature-envy on gob-symbols access facts"
type = "task"
category = "todo"
priority = "medium"
points = 3
reporter = "lognd"
created = "2027-01-01T20:19:22Z"
updated = "2027-01-02T03:32:22Z"
idempotency_key = "plan-T8"
labels = ["no-story", "standalone"]

[[acceptance]]
text = "Given 50 sampled findings on this repository, when judged by a reviewer agent, then the precision is recorded and the rule ships only if it meets the threshold in section 3.7."
bound = false

[[acceptance]]
text = "Given a fixture method that uses another type's fields more than its own, when checked, then COH005 fires."
bound = false
+++

First check that gob-symbols field-access facts exist; if not, file the missing extraction as a blocker before starting.

## Start here

Read [docs/design/shared/smell-litmus-research.md](docs/design/shared/smell-litmus-research.md) section 3.7 and plan row T8. Follow its file list and acceptance; this ticket is one row of that plan.


Standalone: planned by smell-litmus-research.md
