+++
id = "01M3AXSD7VDBAJ8DNVFEWSM4J3"
title = "Helm values: overlay order for Keys"
type = "task"
category = "todo"
priority = "low"
points = 5
parent = "01M3AXSD8TNZP3PQVKB7EKCR7M"
reporter = "agent"
created = "2026-09-25T00:00:00Z"
updated = "2026-12-25T14:45:47Z"
aliases = ["T-6395"]
labels = ["v1-cluster:B1", "area:grimble", "triage:accepted", "milestone:0.538.0", "no-story"]
scope = ["src/frob/lang/_config_helm.py (new)", "tests/fixtures/sysdesign/config-helm/**"]

[[links]]
kind = "blocked-by"
target = "01M3AXSD7WN9GJ27A1ZEMT1JYG"

[[acceptance]]
text = "An overridden key shows the overlay's value and place"
bound = false
+++

`values.yaml` plus overlays give `Key`s in Helm's merge order.

Why this text is new: Values files are YAML keys; only the overlay merge order is left. Decided in D52 (docs/design/shared/open-points-2026-12/03-language.md#d52). The old text stands in the history of this ticket.
