+++
id = "01MBAETKDWTS7BKPQ4X3AAY43S"
title = "Measure the seam (crossing table, SYS014, FLOW008, FLOW009) bind-time cost against the 5% bound of language-v2 L5"
type = "task"
category = "todo"
priority = "medium"
points = 2
parent = "01MAFYZ3KAME3G2CMPTG2PQ9Z4"
reporter = "lognd"
created = "2027-01-02T05:44:11Z"
updated = "2027-01-02T05:44:11Z"

[[acceptance]]
text = "Given this repository bound with flows and seams on and then with seam evaluation off, when the bind wall time is measured over at least 5 runs each, then the median difference is recorded in docs/design/grimble/language-v2.md L5 row and is at most 5%, or a follow-up names the slow stage"
bound = false

[[acceptance]]
text = "Given the measurement is a test or a documented command, when it is run by a reviewer, then it reproduces the recorded figure"
bound = false
+++

Split from 01MA2PV2Y2V9H62AHATBXQZN6Z (language-v2 L5): the only unmeasured performance criterion; language-v2.md L5 and L20 rows say the 5% bind-time budget is not measured. The crossing table is built once per bind (Cx::crossing_table).
