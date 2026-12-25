+++
id = "01M3AXSD7Z6JYK2B697WP90GAR"
title = "Hint: request data kept on local disk or in process"
type = "task"
category = "todo"
priority = "low"
points = 2
parent = "01M3AXSD8AD5W7ECRJX8VGNKVM"
reporter = "agent"
created = "2026-09-25T00:00:00Z"
updated = "2026-12-25T14:48:17Z"
aliases = ["T-6399"]
labels = ["v1-cluster:B1", "area:grimble", "triage:accepted", "milestone:0.538.0", "no-story"]
scope = ["src/frob/sysdesign/_horizontal.py (new)", "tests/fixtures/sysdesign/sysdesign401/**"]

[[acceptance]]
text = "Fires on a session file write, stops no run"
bound = false
+++

Pack `hint`: a write keyed by session or user id to local files or a module cache.

Why this text is new: A statelessness smell is a guess; in-process shared state is GUAR007. Decided in D28,D39,D54 (docs/design/grimble/review-2026-12/01-decisions.md#d28, #d39; docs/design/shared/open-points-2026-12/03-language.md#d54). The old text stands in the history of this ticket.
