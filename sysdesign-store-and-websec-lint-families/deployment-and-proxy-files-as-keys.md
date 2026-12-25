+++
id = "01M3AXSD8TNZP3PQVKB7EKCR7M"
title = "Deployment and proxy files as Keys"
type = "task"
category = "todo"
priority = "low"
parent = "01M3AXSDACKS00T3E853M1J0DR"
reporter = "agent"
created = "2026-09-25T00:00:00Z"
updated = "2026-12-25T14:44:14Z"
aliases = ["T-6426"]
labels = ["v1-cluster:B1", "area:grimble", "triage:accepted", "milestone:0.538.0"]

[[acceptance]]
text = "A pack rule reads one key from each supported file kind"
bound = false
+++

YAML files are `Key`s already; Terraform, proxy and mesh files get readers that yield `Key`s.

Why this text is new: Deployment files are read as `Key`s and compared by packs; no ConfigDoc contract or per-surface Python parsers. Decided in D52,D28 (docs/design/shared/open-points-2026-12/03-language.md#d52; docs/design/grimble/review-2026-12/01-decisions.md#d28). The old text stands in the history of this ticket.
