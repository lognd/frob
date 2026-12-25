+++
id = "01M9X0DWNQS7BMW42QX50SDGW9"
title = "grimble: test-level false-accept guards (data flow between ends, mock-below-target, assertion derived from result)"
type = "task"
category = "todo"
priority = "medium"
points = 5
parent = "01MAFWTH0FNE3NX3XFQWAMZ1SC"
reporter = "lognd"
created = "2026-12-15T14:06:45Z"
updated = "2026-12-25T01:39:05Z"

[[acceptance]]
text = "The Python snippet of D33 is a fixture for the first, the hold of D38 for the second. (The lockout case PRGDJ7B H3-1 belongs to N42: its counter was raised by other routes, so this rule alone would miss it)"
bound = false

[[acceptance]]
text = "Rows that a test inserts directly stay allowed and are printed as `seed: inserted`"
bound = false
+++

See docs/design/grimble/step-properties.md (when committed).
