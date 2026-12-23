+++
id = "01MAF11PZD3P7Z6PZSGBCRJHT5"
title = "Add C and C++ error and panic facts"
type = "task"
category = "done"
outcome = "fixed"
priority = "medium"
points = 5
parent = "01MAFWTH0FNE3NX3XFQWAMZ1SC"
reporter = "lognd"
created = "2026-12-22T14:03:54Z"
updated = "2026-12-23T04:29:16Z"

[[acceptance]]
text = "error facts for C and C++ (return-code checks, errno, abort, throw/noexcept) are produced by gob-symbols and read by grimble-bind error_facts.rs; fixture asserts a throwing C++ function carries a raise fact"
bound = false
+++
