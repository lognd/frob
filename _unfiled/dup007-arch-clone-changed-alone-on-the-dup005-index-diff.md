+++
id = "01MB9EG9Y85T2W0C58F1GXEHBK"
title = "DUP007 arch-clone-changed-alone on the DUP005 index, diff scope, same-ticket siblings"
type = "task"
category = "todo"
priority = "medium"
points = 3
reporter = "lognd"
created = "2027-01-01T20:19:19Z"
updated = "2027-01-02T03:29:47Z"
idempotency_key = "plan-T5"
labels = ["no-story", "standalone"]

[[acceptance]]
text = "Given the last 500 tickets, when the backtest runs, then it reports the finding count and a sample for the owner to decide required."
bound = false

[[acceptance]]
text = "Given a clone edited in one ticket while its sibling is untouched, when checked on the diff, then DUP007 fires; given both edited in the same ticket, then it does not."
bound = false
+++

Needs the DUP005 index. Gating is the owner's decision after the backtest.

## Start here

Read [docs/design/shared/smell-litmus-research.md](docs/design/shared/smell-litmus-research.md) section 3.5 and plan row T5. Follow its file list and acceptance; this ticket is one row of that plan.


Standalone: planned by smell-litmus-research.md
