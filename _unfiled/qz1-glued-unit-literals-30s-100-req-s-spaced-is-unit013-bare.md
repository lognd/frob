+++
id = "01MBAJ4NDGAH2G26F48E8951J9"
title = "QZ1: glued unit literals (30s, 100[req/s]); spaced is UNIT013, bare compound UNIT005 (types-quartzite Q2)"
type = "task"
category = "todo"
priority = "medium"
points = 5
parent = "01MBAEB9VSEAHMJ90SD19J3AR0"
reporter = "lognd"
created = "2027-01-02T06:42:06Z"
updated = "2027-01-02T06:42:06Z"

[[acceptance]]
text = "Given a quantity literal, when it is spaced (30 s) then UNIT013 fires, when it is a bare compound (100req/s) then UNIT005 fires, when glued or bracketed then it loads, and grimble fmt prints the glued form"
bound = false
+++

Given a grimble model with quantity literals, when the lexer reads a number, then a single unit glued to it (30s) or a bracketed compound right after it (100[req/s]) is the literal form; a spaced unit raises UNIT013 and a bare compound raises UNIT005, each in here/wants/got/fix/see form; grimble fmt prints the glued form; the tracked .grmb corpus uses the new spelling.
