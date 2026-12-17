+++
id = "01MA302KSVSXQW35E2VKP4QY4Q"
title = "units slice 7: unit aliases as model-file items with a collision rule, UNIT008"
type = "task"
category = "todo"
priority = "medium"
parent = "01MA301RE6MYFGGYAH7Q7Z90ZA"
reporter = "lognd"
created = "2026-12-17T21:56:02Z"
updated = "2026-12-17T21:56:02Z"

[[links]]
kind = "blocked-by"
target = "01MA302JQ19H270KM894ZBTHW0"

[[acceptance]]
text = "unit NAME = EXPR; parses, formats, and resolves through the table; uses in a quantity position check like the expansion"
bound = false

[[acceptance]]
text = "UNIT008 with rule page and fixture; waiving it is refused"
bound = false

[[acceptance]]
text = "Pack-added aliases come through the same table fragments as slice 1"
bound = false
+++

Source: docs/design/grimble/units-from-lithos.md (branch design/units-from-lithos, commit 029efcd44c). Rank 7. Blocked-by slice 6 (01MA302JQ19H270KM894ZBTHW0). 'unit rps = req/s;' adds an alias of a product/quotient of table symbols; adds no dimension. UNIT008 unit-alias-collision (alias collides with a table symbol), not waivable. Scaled aliases such as 'unit sprint = 14 d;' are an open question (section 6 q7): default is NOT in v1 (no scale factor), confirm with owner before building.
