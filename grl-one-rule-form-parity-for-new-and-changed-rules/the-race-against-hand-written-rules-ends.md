+++
id = "01MAPT941NRY4YXD9CGZ2Y4DFP"
title = "The race against hand-written rules ends"
type = "task"
category = "todo"
priority = "high"
points = 2
parent = "01MAFWTG0Z0TQGK3SN8VW9HXGT"
reporter = "lognd"
created = "2026-12-25T14:39:32Z"
updated = "2026-12-25T14:39:32Z"
idempotency_key = "open-2026-12-F32"
labels = ["no-story", "design:open-points-2026-12"]
scope = ["crates/gob-dev/**", ".github/workflows/**", "docs/design/shared/**", "crates/gob-plan/benches/**", "crates/frob-check/benches/**"]

[[links]]
kind = "blocked-by"
target = "01MAPT8PBAGJBZ1NB17R2Z5V4R"

[[acceptance]]
text = "`bench.yml`, `crates/gob-plan/benches/b1_plan_vs_handwritten.rs`, `b1/hand.rs`, `b1_equality.rs` and `crates/frob-check/benches/grl_vs_native.rs` are gone; `bench-pr.yml`, the `ic_*` benches with what they share and B2 stay"
bound = false

[[acceptance]]
text = "That both ways find the same is held by ordinary tests"
bound = false

[[acceptance]]
text = "build-test-ci.md, packs-and-plugins.md 6.6, rules.md and the pages of grl-v2 no longer name the goal"
bound = false
+++

The goal "at most 1.5 times slower than hand-written code" goes with both races and their workflows. What guards speed is the time budget of the commands (FL13). 4E3SVYY, RR0WAK8 and NGWJJ4E close with it.

Decided in FL14 to FL28, small point 4 (docs/design/shared/open-points-2026-12/04-frob.md#fl14 to #fl28, small point 4). Order and neighbours: docs/design/shared/open-points-2026-12/05-tickets.md, key F32.

no-story: the story behind it is the decision page; this ticket builds one part of it.
