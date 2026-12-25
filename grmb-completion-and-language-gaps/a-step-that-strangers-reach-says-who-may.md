+++
id = "01MANDDQ9JMSTWPRMWZV3JTXJE"
title = "A step that strangers reach says who may"
type = "task"
category = "todo"
priority = "medium"
points = 3
parent = "01MAFWTH0FNE3NX3XFQWAMZ1SC"
reporter = "lognd"
created = "2026-12-25T01:35:37Z"
updated = "2026-12-25T14:48:00Z"
idempotency_key = "review-2026-12-N43"
labels = ["no-story"]
scope = ["crates/grimble-bind/**", "docs/design/grimble/**"]

[[links]]
kind = "blocked-by"
target = "01MA2YT4F28SV3BR6Z3224BNT8"

[[links]]
kind = "blocked-by"
target = "01MAN77139HQS2ZQQYQYE7EAYX"

[[acceptance]]
text = "`only`, or `exempt WHO005 on STEP owner= because=` for what is public on purpose"
bound = false

[[acceptance]]
text = "Not asked in `blocks` scenarios, nor after a timer"
bound = false

[[acceptance]]
text = "A list of all public steps is one command: `grimble exceptions list` shows the lines `exempt WHO005` with step, owner and reason"
bound = false

[[acceptance]]
text = "Each new rule has its page, one fixture that fires and one that stays silent, and a message that says what to write"
bound = false
+++

WHO005: the first of our steps after a person, a device or another system, on a node that takes flows from a less trusted one, changes something or returns `Pii`, and names nobody. WHO004 asks first where the request carries the key of somebody's thing. Decision text with a snippet: docs/design/grimble/review-2026-12/01-decisions.md (D40, D08). No story: a slice of the language design.

Why this text is new: The list of public steps is a list of exceptions. Decided in FL22 (docs/design/shared/open-points-2026-12/04-frob.md#fl22). The old text stands in the history of this ticket.
