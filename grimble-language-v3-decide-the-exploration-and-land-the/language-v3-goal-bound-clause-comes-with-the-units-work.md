+++
id = "01MA301K2VX5ZK84SRBEC77FYZ"
title = "language v3: goal bound clause (comes with the units work)"
type = "task"
category = "done"
outcome = "done"
priority = "medium"
parent = "01MA2YRZBT87P5XFCVEWKG0SQ7"
reporter = "lognd"
created = "2026-12-17T21:55:28Z"
updated = "2026-12-18T05:18:44Z"

[[links]]
kind = "relates"
target = "01MA301RE6MYFGGYAH7Q7Z90ZA"

[[acceptance]]
text = "Parser and fmt accept a goal 'bound METRIC TARGET OP Q;' with a typed quantity, round-trip tested"
bound = true

[[acceptance]]
text = "The quantity is checked through the units table (UNIT001-UNIT003 and UNIT007 for an unregistered metric), not MDL009"
bound = true

[[acceptance]]
text = "Fixtures (crates/grimble-model/tests/corpus/plan/goal_bound) cover accept and reject cases; a goal bound is Unresolved (CLAIM003) until evidence exists, like flow bound; it reuses the UNIT001-UNIT004, UNIT007 and CLAIM001/CLAIM003 rules, so no new rule page"
bound = true
+++

Owner decision row 10: goal 'survives' only now; goal 'bound' is SCHEDULED to land with the units work. Depends on the units epic (see 'grimble units from lithos') slices dimension vector, exact rational magnitudes and metric table (UNIT007), and on the language v3 parser slice 01MA2YSN7BRXCCZRNF6W2E3V5N. Goal 'bound METRIC TARGET <= Q;' reuses the flow-level bound semantics.
