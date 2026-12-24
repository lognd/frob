+++
id = "01MAK6SHMT6S7PN2GRRZ5VEY6C"
title = "Warnings burn-down: resolve 56 COV001 ambiguous-reach findings (refactor_* cluster first)"
type = "task"
category = "todo"
priority = "medium"
points = 5
reporter = "lognd"
created = "2026-12-24T05:01:16Z"
updated = "2026-12-24T05:01:16Z"
labels = ["standalone"]

[[acceptance]]
text = "frob check reports zero COV001 findings on dev-next"
bound = false
+++

frob check COV001 (unresolved, 56 on a local run, dev-next 0810f46): public items reached only through ambiguous (May) calls, so no test reach can be proven. Fix by adding direct tests or tightening call resolution. Files (count): crates/frob/src/refactor_rekey.rs 8; refactor_carry.rs 5; refactor_pins.rs 4; refactor_text.rs 3; refactor_stage.rs 1; refactor_cochange.rs 1; doctor_sorries.rs 1; ticket/doctor_gate.rs 2; crates/gob-check/src/adoption_state.rs 4; crates/grimble-bind/src/vmodel_status.rs 3, model.rs 2, grant_ack.rs 1, evidence.rs 1; crates/grimble-model/src/plan.rs 2; crates/grimble-check/src/lib.rs 2; crates/gob-dev/src/vocab.rs 2; crates/grimble/src/vocab_page.rs 1; crates/frob-ack/src/stale.rs 1, tier.rs 1; crates/frob-check/src/adoption.rs 1; crates/frob-present/src/presenter.rs 1; crates/gob-symbols/src/test_scope/mod.rs 1; gob-rules/src/refactor.rs 1; gob-plan plan/ir.rs 1, check/cost/mod.rs 1; gob-lock/src/review.rs 1; gob-ir eval/ctx.rs 1; gob-exec runner.rs 1; gob-cli walk.rs 1. Largest cluster: frob refactor_* modules (22).

Standalone: warnings burn-down: COV001 breakdown too large to finish alongside the cheap rule families
