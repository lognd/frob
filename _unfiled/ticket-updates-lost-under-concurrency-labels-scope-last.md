+++
id = "01M8M95BQYQ4BRCEBY9BMTYJ7P"
title = "Ticket updates lost under concurrency: labels/scope last-writer-wins"
type = "bug"
category = "done"
outcome = "done"
priority = "high"
points = 5
reporter = "lognd"
created = "2026-11-29T18:30:31Z"
updated = "2026-11-30T06:14:15Z"
labels = ["no-story"]

[[acceptance]]
text = "Given concurrent ticket updates when they land then every edit survives instead of last-writer-wins, and doctor reports duplicate ids and unreadable files"
bound = true
+++

10 parallel ticket update --add-label kept 2 labels. Make edits deltas or CAS-retry. Shipped ledger has 7 E-DOCTOR-CONFLICT and 48 POINTS-ROLLUP. (no parent story: found by the 2026-11 release audit; see audit reports.)
