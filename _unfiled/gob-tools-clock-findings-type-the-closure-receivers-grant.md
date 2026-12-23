+++
id = "01MA4J2RV23NTF41SEQB9CG9ZH"
title = "gob_tools clock findings: type the closure receivers, grant generate_pack its parse-timeout clock, drop the stale repo_support grant"
type = "task"
category = "todo"
priority = "medium"
points = 2
parent = "01MA2PTBG4GWBS2AMWM0FKXJZT"
reporter = "lognd"
created = "2026-12-18T12:29:56Z"
updated = "2026-12-23T07:33:22Z"
labels = ["standalone"]

[[acceptance]]
text = "grimble check --only CAP reports no clock finding on node gob_tools and repo_support holds no grant for gob-term caps.rs"
bound = false
+++

Standalone: CAP001 clock findings on gob_tools after the grant narrowing
