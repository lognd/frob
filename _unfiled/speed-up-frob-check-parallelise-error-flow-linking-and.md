+++
id = "01MAHQJ0F6036KBJGMN4XKPXZ1"
title = "Speed up frob check: parallelise error-flow linking and PROC002 scan"
type = "task"
category = "todo"
priority = "medium"
points = 3
reporter = "lognd"
created = "2026-12-23T15:15:46Z"
updated = "2026-12-25T14:42:36Z"
labels = ["standalone"]

[[acceptance]]
text = "error-flow and PROC002 run in parallel with findings identical to the sequential result"
bound = false

[[acceptance]]
text = "The tests of a file are found once per file, not once per function: `is_c_test_fn` no longer reads the whole C or C++ file again for each function (COV001, counting unit cases, choosing tests)"
bound = false
+++

Standalone: CI frob check step takes about 29 minutes; cheap local speed-ups
