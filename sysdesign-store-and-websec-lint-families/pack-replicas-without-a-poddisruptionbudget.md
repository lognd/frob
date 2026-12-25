+++
id = "01M3AXSDAT3VXZC4R6BRJG2NEW"
title = "Pack: replicas without a PodDisruptionBudget"
type = "task"
category = "todo"
priority = "low"
points = 2
parent = "01M3AXSD8AD5W7ECRJX8VGNKVM"
reporter = "agent"
created = "2026-09-25T00:00:00Z"
updated = "2026-12-25T14:47:30Z"
aliases = ["T-6490"]
labels = ["v1-cluster:B1", "area:grimble", "triage:accepted", "milestone:0.538.0", "no-story"]
scope = ["src/frob/sysdesign/_horizontal.py", "tests/fixtures/sysdesign/sysdesign404/**"]

[[links]]
kind = "blocked-by"
target = "01M3AXSD7TTVWH9XEP3NH163QX"

[[acceptance]]
text = "Fires on the unmatched Deployment, silent with a PDB"
bound = false
+++

GRL rule over manifest `Key`s: replicas >= 2 and no matching PDB.

Why this text is new: A file-only comparison is a pack rule over Keys. Decided in D28,D52 (docs/design/grimble/review-2026-12/01-decisions.md#d28; docs/design/shared/open-points-2026-12/03-language.md#d52). The old text stands in the history of this ticket.
