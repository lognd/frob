+++
id = "01M3AXSD8MNYVG0SPHPBAJ16FR"
title = "SYSDESIGN drain-longer-than-grace (was SYSDESIGN104)"
type = "task"
category = "todo"
priority = "low"
points = 2
parent = "01M3AXSD8RPMPFSYCWPM0XQY5G"
reporter = "agent"
created = "2026-09-25T00:00:00Z"
updated = "2026-12-25T14:45:09Z"
aliases = ["T-6420"]
labels = ["v1-cluster:B1", "area:grimble", "triage:accepted", "milestone:0.538.0", "no-story"]
scope = ["src/frob/sysdesign/_lb.py", "tests/fixtures/sysdesign/sysdesign104/**"]

[[links]]
kind = "blocked-by"
target = "01M3AXSD7TTVWH9XEP3NH163QX"

[[links]]
kind = "blocked-by"
target = "01M3AXSD8HXYDTWRT25J4YX5HQ"

[[acceptance]]
text = "Its fire and clean examples pass"
bound = false
+++

GRL rule in the shipped `sysdesign` pack over `Key`s: the grace period is shorter than the load balancer's drain time, set or default.

Why this text is new: Deployment files are compared by GRL pack rules. Decided in D57, D51, D28 (docs/design/shared/open-points-2026-12/03-language.md#d57, #d51; docs/design/grimble/review-2026-12/01-decisions.md#d28). The old text stands in the history of this ticket.
