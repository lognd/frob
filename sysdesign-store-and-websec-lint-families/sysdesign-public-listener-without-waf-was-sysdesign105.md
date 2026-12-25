+++
id = "01M3AXSD95SVNKNVZ52YQ3KQSF"
title = "SYSDESIGN public-listener-without-waf (was SYSDESIGN105)"
type = "task"
category = "todo"
priority = "low"
points = 2
parent = "01M3AXSD8RPMPFSYCWPM0XQY5G"
reporter = "agent"
created = "2026-09-25T00:00:00Z"
updated = "2026-12-25T14:48:39Z"
aliases = ["T-6437"]
labels = ["v1-cluster:B1", "area:grimble", "triage:accepted", "milestone:0.538.0", "no-story"]
scope = ["src/frob/sysdesign/_waf.py (new)", "tests/fixtures/sysdesign/sysdesign105/**"]

[[links]]
kind = "blocked-by"
target = "01M3AXSD8HXYDTWRT25J4YX5HQ"

[[acceptance]]
text = "Its fire and clean examples pass"
bound = false
+++

GRL rule in the shipped `sysdesign` pack over `Key`s: an internet-facing load balancer or proxied zone with no managed WAF ruleset bound.

Why this text is new: A GRL pack rule over keys of infrastructure files. Decided in D57, D51, D52 (docs/design/shared/open-points-2026-12/03-language.md#d57, #d51, #d52). The old text stands in the history of this ticket.
