+++
id = "01MA5C1Y5MFENN7SRV9796GTPV"
title = "Land refusals do not wait on an unrelated land's lock"
type = "task"
category = "done"
outcome = "done"
priority = "medium"
points = 3
reporter = "lognd"
created = "2026-12-18T20:03:51Z"
updated = "2026-12-19T00:31:00Z"
labels = ["standalone"]

[[acceptance]]
text = "A land refused for a ticket-local reason returns without waiting on a lock held by an unrelated land"
bound = true

[[acceptance]]
text = "A land whose ticket a racing land may settle still waits on the lock"
bound = true
+++

Standalone: Follow-up to the land lock-wait ticket: a refused land waited on the land lock before reporting
