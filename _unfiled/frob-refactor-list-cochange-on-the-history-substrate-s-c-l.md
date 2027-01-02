+++
id = "01MB9EG8DJT4VRX4Z956AYST3B"
title = "frob refactor list --cochange on the history substrate: s, c, L, ripple column, --window all"
type = "task"
category = "todo"
priority = "medium"
points = 3
reporter = "lognd"
created = "2027-01-01T20:19:17Z"
updated = "2027-01-02T03:29:47Z"
idempotency_key = "plan-T2"
labels = ["no-story", "standalone"]

[[links]]
kind = "blocked-by"
target = "01MB9EG6RZ4EX5PJ9XGXQ99DKM"

[[acceptance]]
text = "Given this repository, when `frob refactor list --cochange` runs with the new defaults, then it lists the 45 pairs of section 5.8 instead of the 142 of section 5.5."
bound = false

[[acceptance]]
text = "Given a pair connected only by a transitive path, when listed, then the ripple column marks it."
bound = false

[[acceptance]]
text = "Given `--window all`, when run, then the whole history is used."
bound = false
+++

Switch R7 to the substrate defaults and HIST001's measures; keep --threshold as the confidence floor.

## Start here

Read [docs/design/shared/smell-litmus-research.md](docs/design/shared/smell-litmus-research.md) section 3.9 and plan row T2. Follow its file list and acceptance; this ticket is one row of that plan.

Depends on: T1 (01MB9EG6RZ4EX5PJ9XGXQ99DKM).


Standalone: planned by smell-litmus-research.md
