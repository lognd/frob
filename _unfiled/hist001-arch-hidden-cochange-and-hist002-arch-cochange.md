+++
id = "01MB9EG957TNBAY8D3XHPVQ1VB"
title = "HIST001 arch-hidden-cochange and HIST002 arch-cochange-against-claim in grimble, node mapping through owns, containment exclusion"
type = "task"
category = "todo"
priority = "medium"
points = 3
reporter = "lognd"
created = "2027-01-01T20:19:18Z"
updated = "2027-01-02T03:29:47Z"
idempotency_key = "plan-T3"
labels = ["no-story", "standalone"]

[[links]]
kind = "blocked-by"
target = "01MB9EG6RZ4EX5PJ9XGXQ99DKM"

[[acceptance]]
text = "Given a fixture model with a hidden co-change pair, a claim pair and a test-node pair, when checked, then HIST001 fires on the hidden pair, HIST002 on the claim pair and neither on the co-located test node."
bound = false

[[acceptance]]
text = "Given an agent told to adopt frob, when it runs `frob explain HIST001`, then the rule page renders with a tutorial breadcrumb."
bound = false

[[acceptance]]
text = "Given a shallow clone, when the rules run, then they report a non-required Unresolved naming the fetch-depth remedy."
bound = false
+++

Two advisory rules, never required (dispute D5). Include rule pages with mdtest fixtures and tutorial/explain breadcrumbs.

## Start here

Read [docs/design/shared/smell-litmus-research.md](docs/design/shared/smell-litmus-research.md) sections 3.1, 3.2 and plan row T3. Follow its file list and acceptance; this ticket is one row of that plan.

Depends on: T1 (01MB9EG6RZ4EX5PJ9XGXQ99DKM).


Standalone: planned by smell-litmus-research.md
