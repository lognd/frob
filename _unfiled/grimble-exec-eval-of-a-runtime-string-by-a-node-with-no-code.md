+++
id = "01M9NEGB64YHGWSKTJW0MZHXPZ"
title = "grimble: exec/eval of a runtime string by a node with no code.eval grant passes the gate"
type = "bug"
category = "todo"
priority = "medium"
points = 3
parent = "01MA2PTDJ3SZXGSGV2DD5XG0P9"
reporter = "lognd"
created = "2026-12-12T15:38:50Z"
updated = "2026-12-23T07:13:07Z"
persona = "a security reviewer"
capability = "have dynamic code execution fail the gate unless granted"
outcome_text = "exec(sys.stdin.read()) is not clean"

[[acceptance]]
text = "Given a node with no grants owning code that runs exec(sys.stdin.read()), When grimble check runs, Then the gate exits 1 (code.eval is an error or a required unresolved)"
bound = false
+++
