+++
id = "01MBA6Z28ZNPEQR4Y7J1CQQ4JN"
title = "DUP007 backtest harness over this repo's git history, with a measured precision note"
type = "task"
category = "todo"
priority = "medium"
points = 3
reporter = "lognd"
created = "2027-01-02T03:26:48Z"
updated = "2027-01-02T03:26:48Z"
labels = ["standalone"]

[[acceptance]]
text = "Given this repo's git history, when the ignored dup007_backtest test runs on a bounded sample of non-merge commits, then it reports per finding whether DUP007 fired and whether a later commit touched the flagged clone's sibling, and docs/design/shared/dup007-backtest.md records the measured numbers, the method and the threshold recommendation"
bound = false
+++

Standalone: follow-up of the DUP007 ticket 01MB9EG9Y85T2W0C58F1GXEHBK: the backtest the research doc T5 row asks for
