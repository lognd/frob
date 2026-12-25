+++
id = "01M3AXSDBDC6VCB5P8WXYTGV57"
title = "SYSDESIGN k8s-container-without-requests"
type = "task"
category = "todo"
priority = "low"
points = 2
parent = "01M3AXSD8AD5W7ECRJX8VGNKVM"
reporter = "agent"
created = "2026-09-25T00:00:00Z"
updated = "2026-12-25T14:48:32Z"
aliases = ["T-6509"]
labels = ["v1-cluster:B1", "area:grimble", "triage:accepted", "milestone:0.538.0", "no-story"]
scope = ["src/frob/sysdesign/_horizontal.py", "tests/fixtures/sysdesign/sysdesign407/**"]

[[links]]
kind = "blocked-by"
target = "01M3AXSD7TTVWH9XEP3NH163QX"

[[acceptance]]
text = "Fire, clean and cannot-tell examples pass"
bound = false
+++

A rule in the shipped sysdesign pack over the Keys of deployment YAML: a container without resources.requests. The number is taken when the file is written (was SYSDESIGN408).

Why this text is new: D51: tickets name family and slug. D28/D57: packs compare deployment files. Python paths are obsolete. Decided in D51, D28, D53, D57 (docs/design/shared/open-points-2026-12/03-language.md#d51, #d53, #d57; docs/design/grimble/review-2026-12/01-decisions.md#d28). The old text stands in the history of this ticket.
