+++
id = "01M8NH60YG93WCY474ZY9QFCGQ"
title = "crunk: linear layout has_children and glob matching"
type = "bug"
category = "done"
outcome = "done"
priority = "medium"
points = 2
reporter = "lognd"
created = "2026-11-30T06:09:56Z"
updated = "2026-11-30T10:15:35Z"
scope = ["crates/crunk*/**"]

[[acceptance]]
text = "A hostile glob pattern matches in linear time"
bound = true

[[acceptance]]
text = "Layout solves are unchanged by the one-pass has_children (corpus baselines match)"
bound = true
+++
