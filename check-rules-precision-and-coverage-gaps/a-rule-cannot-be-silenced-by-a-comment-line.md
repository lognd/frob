+++
id = "01MAPT9P1WJH4XHTYT219AG1K6"
title = "A rule cannot be silenced by a comment line"
type = "task"
category = "todo"
priority = "medium"
points = 2
parent = "01MAGAR7A1NF1GRHTX78MNW08H"
reporter = "lognd"
created = "2026-12-25T14:39:51Z"
updated = "2026-12-25T14:39:51Z"
idempotency_key = "open-2026-12-F34"
labels = ["no-story", "design:open-points-2026-12"]
scope = ["crates/gob-plan/**", "crates/grimble-lints/**", "crates/gob-rules/**"]

[[links]]
kind = "blocked-by"
target = "01MAPT9A1WG87WRRS3AWD6A4FA"

[[acceptance]]
text = "The second run is part of `rule test` and of the tests of shipped rules"
bound = false

[[acceptance]]
text = "Blank lines, comments and docstrings do not count for LARGE001, in all languages it reads"
bound = false

[[acceptance]]
text = "A comment that is itself the subject of a rule is left out of the second run by the rule's own `where`, and the page says how"
bound = false
+++

Every example is run once more with comment lines put in between; the result must be the same. LARGE001 counts lines that hold code.

Rules: LARGE001.

Decided in FL14 to FL28, small point 5 (docs/design/shared/open-points-2026-12/04-frob.md#fl14 to #fl28, small point 5). Order and neighbours: docs/design/shared/open-points-2026-12/05-tickets.md, key F34.

no-story: the story behind it is the decision page; this ticket builds one part of it.
