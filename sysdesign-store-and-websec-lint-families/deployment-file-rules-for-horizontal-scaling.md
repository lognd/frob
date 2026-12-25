+++
id = "01M3AXSD8AD5W7ECRJX8VGNKVM"
title = "Deployment-file rules for horizontal scaling"
type = "task"
category = "todo"
priority = "low"
parent = "01M3AXSDACKS00T3E853M1J0DR"
reporter = "agent"
created = "2026-09-25T00:00:00Z"
updated = "2026-12-25T14:44:33Z"
aliases = ["T-6410"]
labels = ["v1-cluster:B1", "area:grimble", "triage:accepted", "milestone:0.538.0"]

[[acceptance]]
text = "Each rule has a firing and a clean fixture"
bound = false
+++

Pack rules over deployment `Key`s beside GUAR006 to GUAR009; no model words for replicas, zones or drain.

Why this text is new: Replicas, probes and regions stay in deployment files; packs compare them; no grammar leaves block it. Decided in D28,D53 (docs/design/grimble/review-2026-12/01-decisions.md#d28; docs/design/shared/open-points-2026-12/03-language.md#d53). The old text stands in the history of this ticket.
