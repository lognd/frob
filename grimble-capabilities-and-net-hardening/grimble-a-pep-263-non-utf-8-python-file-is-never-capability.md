+++
id = "01M9NEG30HC7SY0ZM1P3WZFXM4"
title = "grimble: a PEP 263 non-UTF-8 Python file is never capability-checked and the gate passes"
type = "bug"
category = "todo"
priority = "medium"
points = 3
parent = "01MA2PTDJ3SZXGSGV2DD5XG0P9"
reporter = "lognd"
created = "2026-12-12T15:38:39Z"
updated = "2026-12-23T07:10:58Z"
persona = "a maintainer gating a Python repo with grimble"
capability = "see CAP001 for code in any encoding Python accepts"
outcome_text = "a latin-1 source file cannot spawn processes unnoticed"

[[acceptance]]
text = "Given a node with no grants owning src/l1.py declared coding latin-1 that calls os.system, When grimble check runs, Then CAP001 is an error or a required unresolved and the exit code is 1"
bound = false
+++
