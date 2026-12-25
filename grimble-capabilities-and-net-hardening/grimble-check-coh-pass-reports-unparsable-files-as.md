+++
id = "01M7EXW4Z73XY5VWK7F2Y6QSSP"
title = "grimble-check: an unparsable file is one Unresolved, not silently dropped by COH"
type = "task"
category = "todo"
priority = "medium"
points = 2
parent = "01MA2PTDJ3SZXGSGV2DD5XG0P9"
reporter = "lognd"
created = "2026-11-15T06:21:21Z"
updated = "2026-12-25T14:41:08Z"
labels = ["no-story"]

[[acceptance]]
text = "A syntactically broken source file yields Unresolved for each COH rule"
bound = false
+++

Audit: ~/projects/frob-audit-grimble-crunk.md M7. coh_pass.rs:125-139,401-433 silently drops unparsable files. Remedy: return failures and emit one Unresolved per failed file per COH rule.
