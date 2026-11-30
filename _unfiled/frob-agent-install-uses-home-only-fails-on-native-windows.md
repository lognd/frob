+++
id = "01M8M95EEP6NP60935DQ0Z4T07"
title = "frob agent install uses HOME only; fails on native Windows; writes real home by default"
type = "bug"
category = "done"
outcome = "done"
priority = "medium"
points = 3
reporter = "lognd"
created = "2026-11-29T18:30:34Z"
updated = "2026-11-30T06:16:48Z"
labels = ["no-story"]

[[acceptance]]
text = "Given a native Windows environment with no HOME when frob agent install runs then it finds USERPROFILE, warns which directory it wrote, and a non-object settings file is a typed error"
bound = true
+++

crates/frob/src/agent/claude.rs:28 codex.rs:20, frob-tests run.rs:682, frob-evidence provider.rs:2306. (no parent story: found by the 2026-11 release audit; see audit reports.)
