+++
id = "01MB858CX7HRQ3750SQ4W0JQPF"
title = "CI: cargo fmt drift and typos false positive on tutorial defs digest"
type = "chore"
category = "todo"
priority = "medium"
points = 1
reporter = "lognd"
created = "2027-01-01T08:18:28Z"
updated = "2027-01-01T12:12:26Z"
labels = ["standalone"]
scope = ["typos.toml", "crates/**/*.rs"]

[[acceptance]]
text = "Given the staging CI docs spelling and fmt steps, when a tutorial defs digest spells a word or a builder skips fmt, then CI stays green"
bound = false
+++

Standalone: CI hygiene fix found in staging run 53109834493
