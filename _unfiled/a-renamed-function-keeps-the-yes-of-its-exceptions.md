+++
id = "01MAKA8YF4ZV0PB5DGKTT49G9Z"
title = "A renamed function keeps the yes of its exceptions"
type = "task"
category = "todo"
priority = "medium"
points = 2
reporter = "lognd"
created = "2026-12-24T06:02:06Z"
updated = "2026-12-25T14:47:56Z"
labels = ["standalone"]

[[acceptance]]
text = "After `refactor rename` of a function with an approved `accept` the check asks for no yes"
bound = false

[[acceptance]]
text = "When the body changes in the same commit it asks once"
bound = false

[[acceptance]]
text = "The old place is not reported as gone"
bound = false
+++

A place whose function is word for word the old one except for its name counts as the old place (FL21). `refactor rename` writes nothing into approvals.

Why this text is new: FL21: nothing is stored that could be rewritten. Decided in FL21 (docs/design/shared/open-points-2026-12/04-frob.md#fl21). The old text stands in the history of this ticket.
