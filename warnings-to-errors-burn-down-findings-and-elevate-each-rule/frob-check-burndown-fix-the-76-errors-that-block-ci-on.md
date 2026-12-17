+++
id = "01MA2TQ46M03BZSRYP9HGEKVVD"
title = "frob check burndown: fix the 76 errors that block CI on experimental (run 50139030371)"
type = "chore"
category = "todo"
priority = "medium"
points = 3
parent = "01MA2PT63YTMYQ0PRD3KZ089FY"
reporter = "lognd"
created = "2026-12-17T20:22:22Z"
updated = "2026-12-17T21:53:51Z"

[[acceptance]]
text = "REF001, TEST001, COV001, FMT001, PATH001, PATH002, ERR002, COH001, COH002, DUP002 findings of the run are fixed in code, not accepted or baselined"
bound = false

[[acceptance]]
text = "DRIFT001 and EXC005 items are re-read against their docs and re-attested through ack only"
bound = false
+++

Burn-down of the errors listed in the CI log of run 50139030371; the remaining unresolved findings are not part of it.
