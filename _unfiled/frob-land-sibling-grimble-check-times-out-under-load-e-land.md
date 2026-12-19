+++
id = "01MA4SS8BBT2ZRPPB94RQ8ZQV6"
title = "frob land: sibling grimble check times out under load (E-LAND-BASE-SIBLING); scale or retry once with longer bound, and let --override-base-ci cover it"
type = "task"
category = "done"
outcome = "done"
priority = "medium"
points = 5
reporter = "lognd"
created = "2026-12-18T14:44:33Z"
updated = "2026-12-19T01:43:04Z"
labels = ["standalone"]

[[acceptance]]
text = "A land whose sibling grimble check takes 129-175 s is not refused for exceeding sibling_timeout_secs: either the timeout is overridable per land (flag/env), a timed-out sibling is retried once with a longer bound, or the override covers E-LAND-BASE-SIBLING; covered by a test"
bound = true
+++

Standalone: lithos friction digest 2026-12-18; blocked 3+ lands
