+++
id = "01MA45A8MS3CMK5RSMFZ087QGP"
title = "grimble CAP001 opaque-value: decide a private function's parameter calls from its callers' arguments (option B)"
type = "task"
category = "done"
outcome = "done"
priority = "medium"
points = 5
reporter = "lognd"
created = "2026-12-18T08:46:50Z"
updated = "2026-12-19T00:55:20Z"
labels = ["standalone"]

[[acceptance]]
text = "grimble check --only CAP decides a call through a parameter of a private Rust function when every caller passes a closure literal or fn item path; negative tests pin that a forwarded parameter, a pub function and a function used as a value stay Unresolved"
bound = true
+++

Standalone: follow-up to the opaque-value required finding review (required-findings-review.md section 1d)
