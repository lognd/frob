+++
id = "01M8NH60YG93WCY474ZY9QFCGQ"
title = "crunk: linear layout has_children and glob matching"
type = "bug"
category = "todo"
priority = "medium"
points = 2
reporter = "lognd"
created = "2026-11-30T06:09:56Z"
updated = "2026-11-30T10:09:12Z"
scope = ["crates/crunk*/**"]

[[acceptance]]
text = "A hostile glob pattern matches in linear time"
bound = false

[[acceptance]]
text = "Layout solves are unchanged by the one-pass has_children (corpus baselines match)"
bound = false
+++
