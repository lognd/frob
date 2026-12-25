+++
id = "01M9X0DP5W0RCTVJ91YFV38CSJ"
title = "`evidence 2 kinds`, derived and written"
type = "task"
category = "todo"
priority = "medium"
points = 5
parent = "01MA2PT6WWD7NS2KGW2ARP70E1"
reporter = "lognd"
created = "2026-12-15T14:06:38Z"
updated = "2026-12-25T01:40:35Z"

[[links]]
kind = "blocks"
target = "01MA2YTTWXDVJKPHCMCPKR45Q9"

[[links]]
kind = "blocks"
target = "01MAN77AK3YWHZGSHKXQAB910Z"

[[acceptance]]
text = "Two example tests do not satisfy it"
bound = false

[[acceptance]]
text = "A surviving mutant in the step's code cancels its example test; a missing or empty mutation report is Unresolved"
bound = false

[[acceptance]]
text = "A benchmark on anything but a `bound` is refused"
bound = false

[[acceptance]]
text = "The word list, the one-page sheet and the formatter know the new words"
bound = false
+++

Slice of the evidence-strength plan: see docs/design/grimble/evidence-strength.md (section 10).
Slices 1-2 are in progress on dev-next as the idempotent closure.
