+++
id = "01M9NBARFKRK46H9M554DMMCB5"
title = "grimble Python: a lambda named open assigned locally makes open() a spurious fs.read"
type = "bug"
category = "todo"
priority = "medium"
points = 2
parent = "01MA2PTDJ3SZXGSGV2DD5XG0P9"
reporter = "lognd"
created = "2026-12-12T14:43:21Z"
updated = "2026-12-23T06:57:31Z"
persona = "a developer writing clean code"
capability = "grimble does not flag a local shadow of a builtin"
outcome_text = "open = lambda p: p; open('a') raises no CAP001"

[[acceptance]]
text = "Given a function that binds open to a local lambda and calls it When grimble check runs with no grants Then no CAP001 is reported for that call"
bound = false
+++

Repro: def a(): open = lambda p: p; open('a') is reported as fs.read at that line, while a local def named local_open and a local class named os2 are correctly not reported. False positive. Source: docs/audits/grimble-redteam-2026-12d.md
