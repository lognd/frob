+++
id = "01MAG7T0X4K11BB4N1R8NENMBB"
title = "Add the advisory networked T5 tier"
type = "task"
category = "todo"
priority = "medium"
points = 5
parent = "01MAG7PT6HR1KSFBDX9PP5A0CS"
reporter = "lognd"
created = "2026-12-23T01:21:16Z"
updated = "2026-12-23T01:21:16Z"

[[acceptance]]
text = "Given --net, when T5 runs, then results are advisory only and cached with retrieved/expires; DEP002 snapshot and freshness are included."
bound = false
+++

M5. Depends on W39, W4. See docs/design/crunk/research/synthesis.md sections 4 and 6; section 6 wins where it disagrees with a catalogue row.
