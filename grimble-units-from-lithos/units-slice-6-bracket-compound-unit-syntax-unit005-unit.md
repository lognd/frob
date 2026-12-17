+++
id = "01MA302JQ19H270KM894ZBTHW0"
title = "units slice 6: bracket compound unit syntax, UNIT005 unit-compound-bare"
type = "task"
category = "todo"
priority = "medium"
parent = "01MA301RE6MYFGGYAH7Q7Z90ZA"
reporter = "lognd"
created = "2026-12-17T21:56:01Z"
updated = "2026-12-17T21:56:01Z"

[[links]]
kind = "blocked-by"
target = "01MA302DSKXRE1B3664Y611T7C"

[[acceptance]]
text = "Lexer and parser accept the bracket form; fmt prints it canonically and idempotently"
bound = false

[[acceptance]]
text = "UNIT005 fires on 3 KiB/req/s bare; the bracket spelling passes"
bound = false

[[acceptance]]
text = "All spellings valid today still parse and mean the same"
bound = false
+++

Source: docs/design/grimble/units-from-lithos.md (branch design/units-from-lithos, commit 029efcd44c). Rank 6, staging step 6. Blocked-by slice 1 (01MA302DSKXRE1B3664Y611T7C). Keep bare single-/ compounds (5 req/s). Add bracket form 5 [req/s]; require it for any expression with * ^ or more than one /, e.g. 3 [KiB/(req*s)]. UNIT005 for a bare compound beyond one /. grimble fmt canonical: one space before the unit, % attached, brackets with no inner spaces. Update grmb-lexical.md.
