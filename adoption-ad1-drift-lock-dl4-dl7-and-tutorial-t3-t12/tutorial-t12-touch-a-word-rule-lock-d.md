+++
id = "01MA2PVZP3VY5YXE45S4QGXNXK"
title = "tutorial T12: Touch-a-word rule (lock d)"
type = "task"
category = "todo"
priority = "medium"
points = 3
parent = "01MA2PT7PQM98J6R0K2MVTJABQ"
reporter = "lognd"
created = "2026-12-17T19:15:07Z"
updated = "2026-12-17T19:15:35Z"
idempotency_key = "e0-slice-T12"

[[links]]
kind = "blocked-by"
target = "01MA2PVS45176FH79SPN64H6B6"

[[acceptance]]
text = "Fire and clean fixtures for the rule (mdtest)"
bound = false

[[acceptance]]
text = "A keyword edit without topic edit fires"
bound = false
+++

Slice T12 of docs/design/shared/tutorial.md. Needs: T3 (needs a real `uses:` set); can run in parallel with T5 to T7.

New DOC rule over `uses:`, `frob:doc` anchors on keyword-table entries and command declarations, rule page, fix line, ack path
