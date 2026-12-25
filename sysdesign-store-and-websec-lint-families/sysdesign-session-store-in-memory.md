+++
id = "01M3AXSDAP90JYC2SP1ZZZPVWP"
title = "SYSDESIGN session-store-in-memory"
type = "task"
category = "todo"
priority = "low"
points = 2
parent = "01M3AXSD8AD5W7ECRJX8VGNKVM"
reporter = "agent"
created = "2026-09-25T00:00:00Z"
updated = "2026-12-25T14:48:50Z"
aliases = ["T-6486"]
labels = ["v1-cluster:B1", "area:grimble", "triage:accepted", "milestone:0.538.0", "no-story"]
scope = ["src/frob/sysdesign/_horizontal.py", "tests/fixtures/sysdesign/sysdesign402/**"]

[[acceptance]]
text = "Fire and clean examples pass"
bound = false
+++

A rule in the shipped sysdesign pack: framework session settings pick memory or files. There is no 'production deployment target' in the model. A guess from names is a hint.

Why this text is new: D28: no deployment item. D51: no invented number. D54: a pack cannot report a guess. Decided in D51, D28, D52, D54 (docs/design/shared/open-points-2026-12/03-language.md#d51, #d52, #d54; docs/design/grimble/review-2026-12/01-decisions.md#d28). The old text stands in the history of this ticket.
