+++
id = "01MA59CRV9S54ATG0RP6FH3J64"
title = "flows-v2 F4: build the A depends on B only via C claim (CLAIM001/003)"
type = "task"
category = "done"
outcome = "done"
priority = "medium"
points = 3
reporter = "lognd"
created = "2026-12-18T19:17:21Z"
updated = "2026-12-19T00:44:15Z"
labels = ["standalone"]

[[acceptance]]
text = "A depends on B only via C, D is decided on the declared dependency graph: refuted by a path avoiding every mediator or by no path, Unresolved when the model is degraded, satisfied otherwise; fmt round-trips it; corpus fire and clean fixtures"
bound = true
+++

Standalone: flows-v2 slice F4 first part: the dependency claim A depends on B only via C is parsed but refused as not-built
