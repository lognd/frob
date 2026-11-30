+++
id = "01M8MR4W4BW7TE02BMRZQV2KKE"
title = "check: setup and requires steps run PR-chosen programs under an unchanged trusted stage in --trust-from mode"
type = "bug"
category = "done"
outcome = "done"
priority = "high"
points = 5
reporter = "lognd"
created = "2026-11-29T22:52:23Z"
updated = "2026-11-30T09:52:36Z"
labels = ["no-story"]

[[acceptance]]
text = "Given a trusted stage unchanged at the base and a new setup line in the work tree, when check runs with --trust-from, then the setup step is untrusted and does not run."
bound = true
+++

gob-check prereq.rs/tools.rs vet setup via the work-tree [check] table, so a PR adds setup=[...] and the stage struct is unchanged, hence trusted. Fold setup/requires into the compared base-ref struct or vet each step against the base. No story: security hardening found by the 2026-11 re-audit.
