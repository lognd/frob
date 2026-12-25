+++
id = "01M3AXSD889Q3GK8SG3XHWWXMS"
title = "Pack: no SIGTERM handler or preStop behind a load balancer"
type = "task"
category = "todo"
priority = "low"
points = 2
parent = "01M3AXSD8AD5W7ECRJX8VGNKVM"
reporter = "agent"
created = "2026-09-25T00:00:00Z"
updated = "2026-12-25T14:48:24Z"
aliases = ["T-6408"]
labels = ["v1-cluster:B1", "area:grimble", "triage:accepted", "milestone:0.538.0", "no-story"]
scope = ["src/frob/sysdesign/_horizontal.py", "tests/fixtures/sysdesign/sysdesign407/**"]

[[links]]
kind = "blocked-by"
target = "01M3AXSD7TTVWH9XEP3NH163QX"

[[acceptance]]
text = "Fires with neither, silent with either"
bound = false
+++

Compare the manifest `Key`s (Service, preStop) with the code's signal handling; no `drain` condition.

Why this text is new: `drain` was dropped from the model; GUAR006 covers only the stop time. Decided in D28,D25,D52 (docs/design/grimble/review-2026-12/01-decisions.md#d28, #d25; docs/design/shared/open-points-2026-12/03-language.md#d52). The old text stands in the history of this ticket.
