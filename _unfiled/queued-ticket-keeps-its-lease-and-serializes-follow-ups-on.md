+++
id = "01MA65AZBDDTMCXQ5V2QZK7WFD"
title = "Queued ticket keeps its lease and serializes follow-ups on the same files"
type = "task"
category = "todo"
priority = "medium"
points = 3
parent = "01MAGAR1Q8HHMK4RHBMC5F8954"
reporter = "lognd"
created = "2026-12-19T03:25:42Z"
updated = "2026-12-23T03:36:42Z"
labels = ["standalone"]

[[acceptance]]
text = "an enqueued ticket's lease on a path no longer blocks a follow-up ticket's frob work; or the refusal names the queued ticket and the drain command (lithos 2026-12-19: E-LEASE-HELD until train drains)"
bound = false
+++

Standalone: Owner request 2026-12-19: red base CI blocks only main; friction from lithos log
