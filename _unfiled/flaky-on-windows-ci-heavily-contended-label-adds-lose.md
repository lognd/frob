+++
id = "01M9BVXF3H9J3KGKDS56PJZYQD"
title = "Flaky on Windows CI: heavily_contended_label_adds_lose_nothing_on_the_branch_layout fails update under 16 writers"
type = "bug"
category = "done"
outcome = "done"
priority = "medium"
points = 3
reporter = "lognd"
created = "2026-12-08T22:20:47Z"
updated = "2026-12-10T15:50:36Z"

[[acceptance]]
text = "Given sixteen writers adding labels on the branch layout, when they contend, then no label is lost and the write gate and replan window behave"
bound = true
+++
