+++
id = "01M3AXSD84535MN1REYDPXBMZ7"
title = "SYSDESIGN open-ingress-to-store (was SYSDESIGN106)"
type = "task"
category = "todo"
priority = "low"
points = 2
parent = "01M3AXSD8RPMPFSYCWPM0XQY5G"
reporter = "agent"
created = "2026-09-25T00:00:00Z"
updated = "2026-12-25T14:45:37Z"
aliases = ["T-6404"]
labels = ["v1-cluster:B1", "area:grimble", "triage:accepted", "milestone:0.538.0", "no-story"]
scope = ["src/frob/sysdesign/_segmentation.py (new)", "tests/fixtures/sysdesign/sysdesign106/**"]

[[links]]
kind = "blocked-by"
target = "01M3AXSD8HXYDTWRT25J4YX5HQ"

[[links]]
kind = "blocked-by"
target = "01M3AXSDAJ8YB45QEY8G9Z8DWV"

[[acceptance]]
text = "Each has fire and clean examples"
bound = false
+++

GRL rules in the shipped `sysdesign` pack over `Key`s: allow-all security group, broad ingress or public subnet for a store's resource, one rule per check.

Why this text is new: GRL pack rules over keys of Terraform files; the data tier is a store node. Decided in D57, D51, D52 (docs/design/shared/open-points-2026-12/03-language.md#d57, #d51, #d52). The old text stands in the history of this ticket.
