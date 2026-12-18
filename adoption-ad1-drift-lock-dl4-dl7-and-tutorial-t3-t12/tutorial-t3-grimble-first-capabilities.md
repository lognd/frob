+++
id = "01MA2PVS45176FH79SPN64H6B6"
title = "tutorial T3: grimble: `first` + `capabilities`"
type = "task"
category = "done"
outcome = "done"
priority = "medium"
points = 3
parent = "01MA2PT7PQM98J6R0K2MVTJABQ"
reporter = "lognd"
created = "2026-12-17T19:15:01Z"
updated = "2026-12-18T07:12:53Z"
idempotency_key = "e0-slice-T3"

[[acceptance]]
text = "Every fence runs"
bound = true

[[acceptance]]
text = "`first` ends exit 0"
bound = true

[[acceptance]]
text = "Commands, flags and rule ids exist"
bound = true
+++

Slice T3 of docs/design/shared/tutorial.md. Needs: T1, T2.

Menu, `docs/tutorial/grimble/{menu,first,capabilities}.md`, the `grmb` fence runner and existence test in grimble's tests
