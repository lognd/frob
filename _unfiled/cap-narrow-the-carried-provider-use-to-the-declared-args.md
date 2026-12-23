+++
id = "01M67CF0NHQQ0BEYH1ZC4K8FA6"
title = "CAP: narrow the carried provider use to the declared args"
type = "task"
category = "todo"
priority = "medium"
points = 2
parent = "01MA2PTDJ3SZXGSGV2DD5XG0P9"
reporter = "lognd"
created = "2026-10-30T21:46:42Z"
updated = "2026-12-23T07:56:53Z"
scope = ["crates/grimble-bind/src/caps.rs,crates/grimble-model/src/**,docs/design/grimble-capabilities-v3.md"]

[[acceptance]]
text = 'A provides fs.write("data/**") use carried to callers is narrowed to the declared args in a bind test'
bound = false
+++

Follow-up from 01M666NX8TN1R3X13Q4S9CTJ1V (provides C via S boundary).
