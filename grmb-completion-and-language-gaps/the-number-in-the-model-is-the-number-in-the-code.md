+++
id = "01MANDDJFPTEWK38F0B665DPKA"
title = "The number in the model is the number in the code"
type = "task"
category = "todo"
priority = "medium"
points = 5
parent = "01MAFWTH0FNE3NX3XFQWAMZ1SC"
reporter = "lognd"
created = "2026-12-25T01:35:32Z"
updated = "2026-12-25T01:35:32Z"
idempotency_key = "review-2026-12-N40"
labels = ["no-story"]
scope = ["crates/grimble-bind/**", "docs/design/grimble/**"]

[[links]]
kind = "blocked-by"
target = "01MA2YT6CJ2CZZBMR5PS33HS5R"

[[acceptance]]
text = '`enforced_by "shop/hold.py::HOLD_FOR"` with `timedelta(minutes=30)` against `after 15 min` is a finding that shows both numbers'
bound = false

[[acceptance]]
text = "Units are converted; a value from the environment uses its default, and without one it is Unresolved"
bound = false

[[acceptance]]
text = "Where the place is a function, the one duration or count it compares with is taken; two of them are Unresolved"
bound = false
+++

Wherever a line has a number and an `enforced_by` place, read the constant, the setting or the default there and compare. `after` and `limit`: equal. `within`, `taken within` and `offers retention <=`: not larger. This is VMOD024 with the reason `other-number`. Decision text with a snippet: docs/design/grimble/review-2026-12/01-decisions.md (D38, D40, D09). No story: a slice of the language design.
