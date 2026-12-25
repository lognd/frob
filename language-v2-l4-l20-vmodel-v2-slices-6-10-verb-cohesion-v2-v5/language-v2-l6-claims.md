+++
id = "01MA2PV3SK8MQZ4YKG9N9YHNBZ"
title = "language-v2 L6: Claims"
type = "task"
category = "todo"
priority = "medium"
points = 3
parent = "01MA2PT6WWD7NS2KGW2ARP70E1"
reporter = "lognd"
created = "2026-12-17T19:14:39Z"
updated = "2026-12-25T01:27:59Z"
idempotency_key = "e0-slice-L6"

[[links]]
kind = "blocks"
target = "01MA5Q7EBJYZKEX23T5HQDM8HT"

[[links]]
kind = "blocks"
target = "01MA7BBWXF7HVW4TFX2KZ92V9R"

[[acceptance]]
text = "FV bank rows 4 and 6"
bound = false

[[acceptance]]
text = "CO 8 rows 2, 3, 10"
bound = false

[[acceptance]]
text = "A grant contradicting a `never` does not load"
bound = false
+++

Slice L6 of docs/design/grimble/language-v2.md (section 10 slice table). Needs: L3, L4.

`never depends on`, `only via`, `flows to`, `never uses` as a body clause, `except`, X4, premise `E1`, the derived-critical rule; `explain flow`, `explain layers`
