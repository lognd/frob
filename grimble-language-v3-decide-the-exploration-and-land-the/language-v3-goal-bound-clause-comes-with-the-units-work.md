+++
id = "01MA301K2VX5ZK84SRBEC77FYZ"
title = "language v3: goal bound clause (comes with the units work)"
type = "task"
category = "todo"
priority = "medium"
parent = "01MA2YRZBT87P5XFCVEWKG0SQ7"
reporter = "lognd"
created = "2026-12-17T21:55:28Z"
updated = "2026-12-17T21:56:03Z"

[[links]]
kind = "blocked-by"
target = "01MA302FRPP5933YJJK8P6DJ1F"

[[links]]
kind = "relates"
target = "01MA301RE6MYFGGYAH7Q7Z90ZA"

[[acceptance]]
text = "Parser and fmt accept a goal 'bound METRIC TARGET OP Q;' with a typed quantity, round-trip tested"
bound = false

[[acceptance]]
text = "The quantity is checked through the units table (UNIT001-UNIT003 and UNIT007 for an unregistered metric), not MDL009"
bound = false

[[acceptance]]
text = "A rule page and fixtures cover accept and reject cases; a goal bound is Unresolved until evidence exists, like flow bound"
bound = false
+++

Owner decision row 10: goal 'survives' only now; goal 'bound' is SCHEDULED to land with the units work. Depends on the units epic (see 'grimble units from lithos') slices dimension vector, exact rational magnitudes and metric table (UNIT007), and on the language v3 parser slice 01MA2YSN7BRXCCZRNF6W2E3V5N. Goal 'bound METRIC TARGET <= Q;' reuses the flow-level bound semantics.
