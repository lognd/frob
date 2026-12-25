+++
id = "01M3AXSD94B2W42XZXAAKFGNHT"
title = "SYSDESIGN upstream-without-health-check (was SYSDESIGN103)"
type = "task"
category = "todo"
priority = "low"
points = 2
parent = "01M3AXSD8RPMPFSYCWPM0XQY5G"
reporter = "agent"
created = "2026-09-25T00:00:00Z"
updated = "2026-12-25T14:44:59Z"
aliases = ["T-6436"]
labels = ["v1-cluster:B1", "area:grimble", "triage:accepted", "milestone:0.538.0", "no-story"]
scope = ["src/frob/sysdesign/_lb.py (new)", "tests/fixtures/sysdesign/sysdesign103/**"]

[[links]]
kind = "blocked-by"
target = "01M3AXSDB73R2KVGH468Z79R41"

[[acceptance]]
text = "Its fire and clean examples pass"
bound = false
+++

GRL rule in the shipped `sysdesign` pack over `Key`s of proxy and load-balancer files: a cluster with neither health check nor outlier detection.

Why this text is new: Python module, ids and pages are gone; a GRL pack rule over config keys. Decided in D57, D51, D52 (docs/design/shared/open-points-2026-12/03-language.md#d57, #d51, #d52). The old text stands in the history of this ticket.
