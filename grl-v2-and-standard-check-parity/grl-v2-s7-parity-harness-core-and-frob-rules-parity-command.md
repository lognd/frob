+++
id = "01MADZH1J3NCN4NEJT4YQPMRNQ"
title = "GRL v2 S7: parity harness core and frob rules parity command"
type = "task"
category = "todo"
priority = "medium"
points = 8
parent = "01MAFWTG0Z0TQGK3SN8VW9HXGT"
reporter = "lognd"
created = "2026-12-22T04:18:05Z"
updated = "2026-12-24T23:42:11Z"
labels = ["standalone"]

[[acceptance]]
text = "frob rules parity runs native and GRL forms over the mdtest corpus, normalizes findings to (code,file,span,outcome,subject_count,message_key,fix_present), reports per-rule divergences with exit code; --rule --changed --json flags; runs in under 90 s for changed rules"
bound = false

[[acceptance]]
text = "A new name in the list of old gaps is refused"
bound = false

[[acceptance]]
text = "A rule taken off the list cannot come back"
bound = false
+++

Standalone: GRL v2 design (docs/design/shared/grl-v2, branch design/grl-v2) roadmap slice S7: parity harness core
