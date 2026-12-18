+++
id = "01MA302FRPP5933YJJK8P6DJ1F"
title = "units slice 3: exact rational magnitudes and exact conversion, UNIT004 unit-inexact-or-overflow"
type = "task"
category = "done"
outcome = "done"
priority = "medium"
parent = "01MA301RE6MYFGGYAH7Q7Z90ZA"
reporter = "lognd"
created = "2026-12-17T21:55:58Z"
updated = "2026-12-18T01:52:24Z"

[[links]]
kind = "blocked-by"
target = "01MA302DSKXRE1B3664Y611T7C"

[[acceptance]]
text = "to_base is exact: 1500 ms vs 2 s and 100 req/s * 30 s = 3000 req compare exactly, no floats"
bound = false

[[acceptance]]
text = "Overflow yields Unknown and UNIT004, never a wrong verdict; property tests cover rational round-trip"
bound = false

[[acceptance]]
text = "grimble fmt output is byte-identical on the corpus"
bound = false
+++

Source: docs/design/grimble/units-from-lithos.md (branch design/units-from-lithos, commit 029efcd44c). Rank 2, staging step 3. Blocked-by slice 1 (01MA302DSKXRE1B3664Y611T7C). Resolve every quantity to (i128 rational in base units, dimension vector) with checked arithmetic; on overflow the result is Unknown and the claim stays Unresolved. Quantity::to_base(&UnitTable). 1000 ms <= 1 s becomes decidable. Printer and fmt unchanged (never rewrites 1000 ms to 1 s). Also the foundation for PLAN062 (bound latency vs sum of within steps); wiring PLAN062 is out of scope here unless trivial.
