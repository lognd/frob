+++
id = "01MAE9CRW6KEKGQ8QHZKWPMZQ6"
title = "Fix CI failures: GRL v2 diagnostic ids listed, rule explain remedy, refactor_move read_dir confinement"
type = "task"
category = "done"
outcome = "fixed"
priority = "medium"
points = 2
parent = "01MAFWTG0Z0TQGK3SN8VW9HXGT"
reporter = "lognd"
created = "2026-12-22T07:10:30Z"
updated = "2026-12-23T04:29:18Z"
labels = ["standalone"]

[[acceptance]]
text = "docs_rule_ids, remedies and gob-path confinement tests pass without baselining"
bound = false
+++

Standalone: experimental CI run 50987278734 failed three sibling/confinement tests after the grl-v2 and refactor-move slices
