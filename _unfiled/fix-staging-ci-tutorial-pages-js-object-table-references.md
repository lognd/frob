+++
id = "01MBAAPF0YXKNCRW656SQ0TN34"
title = "Fix staging CI: tutorial pages, JS object-table references, COH001/COH003 units"
type = "task"
category = "todo"
priority = "medium"
points = 3
reporter = "lognd"
created = "2027-01-02T04:32:01Z"
updated = "2027-01-02T04:32:01Z"
labels = ["standalone"]

[[acceptance]]
text = "Given the tutorial pages board/cheat/claim/config/evidence/land/refactor/work, when frob-cli tutorial test runs, then TUT060 passes after the pages were read against --help"
bound = false

[[acceptance]]
text = "Given a JS module whose private functions are referenced only as object-literal values, when DEAD001 runs, then they are not reported dead"
bound = false

[[acceptance]]
text = "Given the flagged units, when COH001 and COH003 run, then each unit does one job at one level"
bound = false
+++

Standalone: CI staging run 53243730202 failures: tutorial defs drift, DEAD001 on table-referenced fns, COH001/COH003
