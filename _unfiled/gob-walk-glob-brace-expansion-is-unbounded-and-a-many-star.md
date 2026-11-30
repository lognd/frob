+++
id = "01M8MRTECG4TP0400D35KKSXX1"
title = "gob-walk: glob brace expansion is unbounded and a many-star segment backtracks exponentially"
type = "bug"
category = "done"
outcome = "done"
priority = "high"
points = 3
reporter = "lognd"
created = "2026-11-29T23:04:10Z"
updated = "2026-11-30T09:57:10Z"
labels = ["no-story"]

[[acceptance]]
text = "Given a glob expanding to more than 256 patterns, when parsed, then GlobError; given many stars against a long near-miss, when matched, then it returns at once."
bound = true
+++

A glob like {a,b}{a,b}... expands to 2^n patterns and *a*a*a*b is exponential. No story: grimble re-audit finding fix.
