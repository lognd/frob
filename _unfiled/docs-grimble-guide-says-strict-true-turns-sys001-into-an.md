+++
id = "01M9NGW53SRMXMAPRBJW3A8EBX"
title = "docs: grimble guide says strict = true turns SYS001 into an error; reference says strict is a deprecated no-op"
type = "bug"
category = "todo"
priority = "medium"
points = 1
parent = "01MAFWTH0FNE3NX3XFQWAMZ1SC"
reporter = "lognd"
created = "2026-12-12T16:20:14Z"
updated = "2026-12-23T08:08:18Z"
+++

docs/guides/grimble.md line 187 says strict = true turns SYS001 and SYS005 into errors. Reproduced: with no strict, a stray.rs file raises SYS001 as an error already. docs/reference/config/frob.md line 244 says [grimble] strict is a deprecated no-op (every grimble rule is an Error). The two docs contradict.
