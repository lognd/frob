+++
id = "01MA66P7P10ZVZVHKD7TTT7E5Z"
title = "`frob land --train` lands through GitHub: batch branch, quick checks, fast-forward"
type = "task"
category = "todo"
priority = "medium"
points = 5
parent = "01MAGAR1Q8HHMK4RHBMC5F8954"
reporter = "lognd"
created = "2026-12-19T03:49:19Z"
updated = "2026-12-25T02:39:57Z"
labels = ["standalone"]

[[links]]
kind = "blocked-by"
target = "01MANH35Q8T3JRXR62RM3C4TJB"

[[acceptance]]
text = "Given four green tries, when `frob land --train` runs, then it builds one batch branch, starts the quick checks, waits, and moves `dev-next` to exactly the checked commit"
bound = false

[[acceptance]]
text = "Given an error in a file that one ticket changed, when the batch is red, then that ticket goes back and the rest starts again without a question"
bound = false

[[acceptance]]
text = "Given somebody else landed meanwhile, when the push is refused, then the batch is built again on the new tip"
bound = false

[[acceptance]]
text = "Nothing is compiled on the PC"
bound = false
+++

Standalone: throughput plan docs/design/shared/throughput.md c4
