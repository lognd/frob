+++
id = "01M9NB9TJ86KE3AZVPPVGWCB0T"
title = "grimble Python: eval and exec of a literal string are silently allowed (no code.eval use, no Unresolved)"
type = "bug"
category = "todo"
priority = "medium"
points = 3
parent = "01MA2PTDJ3SZXGSGV2DD5XG0P9"
reporter = "lognd"
created = "2026-12-12T14:42:50Z"
updated = "2026-12-23T06:57:54Z"
persona = "a repo owner relying on grimble to deny undeclared effects"
capability = "grimble reports code.eval for eval and exec in Python"
outcome_text = "eval or exec with a literal argument is still a code.eval use, because the literal can hold any effect"

[[acceptance]]
text = "Given a Python function calling exec with a string literal When grimble check runs with no grants Then CAP001 code.eval is reported (or Unresolved) for that call"
bound = false
+++

Repro: def a(): exec("import os; os.system('ls')") and def b(): eval("1+1"). grimble why py/m.py:56 says allowed and check has no CAP001; eval(src) with a variable is reported Unresolved, so the literal case is the silent one. Source: docs/audits/grimble-redteam-2026-12d.md
