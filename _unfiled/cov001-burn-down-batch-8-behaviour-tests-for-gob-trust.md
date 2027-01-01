+++
id = "01MB8CHCV1F1KKWAR8G93VK3KC"
title = "COV001 burn-down batch 8: behaviour tests for gob-trust public fns"
type = "task"
category = "done"
outcome = "done"
priority = "medium"
points = 3
reporter = "lognd"
created = "2027-01-01T10:25:43Z"
updated = "2027-01-01T13:27:14Z"
labels = ["no-story", "standalone"]
scope = ["crates/gob-trust/src/**", "crates/gob-trust/tests/**"]

[[acceptance]]
text = "Given public fns in gob-trust without a reaching test, When the batch lands, Then each has a behavioural test carrying a frob:tests marker"
bound = true
+++

## Start here

See crates/gob-trust/src/effects/mod.rs, prompt.rs and store/entry.rs; add tests only.

Standalone: test-coverage burn-down for public fns, no owning story

Standalone: standalone test-coverage burn-down, no owning story
