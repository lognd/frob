+++
id = "01M3AXSD9D6VGS7NS3X1R5MECT"
title = "Pack: autoscaled Deployment that cannot scale"
type = "task"
category = "todo"
priority = "low"
points = 2
parent = "01M3AXSD8AD5W7ECRJX8VGNKVM"
reporter = "agent"
created = "2026-09-25T00:00:00Z"
updated = "2026-12-25T14:41:54Z"
aliases = ["T-6445"]
labels = ["v1-cluster:B1", "area:grimble", "triage:accepted", "milestone:0.538.0", "no-story"]
scope = ["src/frob/sysdesign/_horizontal.py", "tests/fixtures/sysdesign/sysdesign403/**"]

[[links]]
kind = "blocked-by"
target = "01M3AXSD7TTVWH9XEP3NH163QX"

[[acceptance]]
text = "Fires on minReplicas 1, silent on 2"
bound = false
+++

Over `Key`s: HPA with minReplicas 1, or replicas 1 where the files ask for more. No model condition.

Why this text is new: The model has no `capacity replicas`; the rule can only read files. Decided in D28,D47 (docs/design/grimble/review-2026-12/01-decisions.md#d28, #d47). The old text stands in the history of this ticket.
