+++
id = "01M7EXR3KBM1TYHCD45A3PQ5F4"
title = "Hint: files with more than 1,000 lines of code (LARGE002)"
type = "task"
category = "todo"
priority = "medium"
points = 2
parent = "01MAGAR7A1NF1GRHTX78MNW08H"
reporter = "lognd"
created = "2026-11-15T06:19:08Z"
updated = "2026-12-25T14:44:51Z"
labels = ["no-story"]

[[acceptance]]
text = "Counted are lines that hold code, outside of tests and generated files, in every language that LARGE001 reads"
bound = false

[[acceptance]]
text = "The hint prints how often the file changed in 30 days"
bound = false

[[acceptance]]
text = "`quiet_below` works"
bound = false
+++

An agent gets about 25,000 tokens in one read, and from about 1,500 lines on it sees only a part. See the small point.

Why this text is new: Small point 15 of page 03. Decided in FL22 (docs/design/shared/open-points-2026-12/04-frob.md#fl22). The old text stands in the history of this ticket.
