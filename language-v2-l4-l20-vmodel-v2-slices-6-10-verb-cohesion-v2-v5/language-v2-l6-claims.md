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
updated = "2026-12-25T14:46:56Z"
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

`never depends on`, `only via`, `flows to`, `never uses` as a body clause, premise `E1`, the derived-critical rule; `explain flow`, `explain layers`

Why this text is new: The ticket's decision comment (D05, D06, D43) says "`except` in a claim goes: a permission says who may", but the text still lists `except` and X4, the rule about an unused carve-out. Much of the rest is already built (language-v2.md section 11, L6 partial). Decided in docs/design/shared/open-points-2026-12/05-tickets.md. The old text stands in the history of this ticket.
