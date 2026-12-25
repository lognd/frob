+++
id = "01M3AXSDA1Q0TWAH25E9FRPGDP"
title = "SYSDESIGN tls-key-in-ingress (was SYSDESIGN102)"
type = "task"
category = "todo"
priority = "low"
points = 2
parent = "01M3AXSD8RPMPFSYCWPM0XQY5G"
reporter = "agent"
created = "2026-09-25T00:00:00Z"
updated = "2026-12-25T14:44:45Z"
aliases = ["T-6465"]
labels = ["v1-cluster:B1", "area:grimble", "triage:accepted", "milestone:0.538.0", "no-story"]
scope = ["src/frob/sysdesign/_edge.py", "tests/fixtures/sysdesign/sysdesign102/**"]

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

GRL rule in the shipped `sysdesign` pack over `Key`s of ingress and load-balancer files: inline certificate or key without cert-manager or ACM reference.

Why this text is new: A rule is named by family and slug, lives in the shipped sysdesign pack and reads keys of config files. Decided in D57, D51, D52 (docs/design/shared/open-points-2026-12/03-language.md#d57, #d51, #d52). The old text stands in the history of this ticket.
