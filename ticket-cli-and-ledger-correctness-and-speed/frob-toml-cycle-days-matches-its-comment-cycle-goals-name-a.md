+++
id = "01M7EXQZGM18986N7B4K0Q15HB"
title = "frob.toml: the cycle_days comment matches the value"
type = "task"
category = "todo"
priority = "medium"
points = 1
parent = "01MAGAR2V3A5G3QWXKEM4AGEYB"
reporter = "lognd"
created = "2026-11-15T06:19:04Z"
updated = "2026-12-25T14:41:08Z"
labels = ["no-story"]

[[acceptance]]
text = "Comment and value agree"
bound = false
+++

Source: frob-audit-meta.md L3. Evidence: frob.toml:178 cycle_days = 2 vs comment. Remedy: fix the comment or value and require a criterion in cycle goals. Files: frob.toml.
