+++
id = "01MB9EGEA7RMYP5A0836RJFM02"
title = "J15 briefing line at frob work: co-change partners for the ticket's nodes"
type = "task"
category = "todo"
priority = "medium"
points = 3
reporter = "lognd"
created = "2027-01-01T20:19:23Z"
updated = "2027-01-02T03:29:47Z"
idempotency_key = "plan-T11"
labels = ["no-story", "standalone"]

[[links]]
kind = "blocked-by"
target = "01MB9EG6RZ4EX5PJ9XGXQ99DKM"

[[links]]
kind = "blocked-by"
target = "01MB9EG957TNBAY8D3XHPVQ1VB"

[[acceptance]]
text = "Given a ticket whose scope names a node with partners at c >= 0.5 and s >= 10, when `frob work` runs, then the briefing names those partners."
bound = false
+++

Briefing only (M58), never a gate.

## Start here

Read [docs/design/shared/smell-litmus-research.md](docs/design/shared/smell-litmus-research.md) section 3.9 and plan row T11. Follow its file list and acceptance; this ticket is one row of that plan.

Depends on: T1 (01MB9EG6RZ4EX5PJ9XGXQ99DKM), T3 (01MB9EG957TNBAY8D3XHPVQ1VB).


Standalone: planned by smell-litmus-research.md
