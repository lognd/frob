+++
id = "01MA2YTTWXDVJKPHCMCPKR45Q9"
title = "`atomic` and `compensate` owe a test in which something fails"
type = "task"
category = "todo"
priority = "medium"
points = 3
parent = "01MA2YS9EW765XG9NXNDTXZY7J"
reporter = "lognd"
created = "2026-12-17T21:34:18Z"
updated = "2026-12-25T14:47:10Z"

[[acceptance]]
text = "The rule has its page, one fixture that fires and one that stays silent, and an example that walks around the rule still fires"
bound = false

[[acceptance]]
text = "A test that only shows the good way does not count for `atomic`"
bound = false
+++

Source docs/design/grimble/best-practices-survey.md section 6 (ranked top ten gaps); branch design/best-practices-survey.

Why this text is new: "Or the gap is dropped" is no criterion: it is met by doing nothing. Decided in docs/design/shared/open-points-2026-12/05-tickets.md. The old text stands in the history of this ticket.
