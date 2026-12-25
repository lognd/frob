+++
id = "01M9NENH2AD4QA0X3P0FEY9VDS"
title = "frob land runs the affected tests on the merged tree and refuses when one fails"
type = "task"
category = "done"
outcome = "wont-fix"
priority = "high"
points = 8
parent = "01M9NEN4NMB1D1AH928HNZNW45"
reporter = "lognd"
created = "2026-12-12T15:41:39Z"
updated = "2026-12-25T02:36:56Z"
persona = "coordinator landing agent tickets"
capability = "land only a change whose affected tests pass on the merged tree"
outcome_text = "no ticket lands with a failing test and a semantic merge break stops before the push"
idempotency_key = "rules-gate-w1-t1"
labels = ["no-story"]
scope = ["crates/frob-land/**", "frob.toml"]

[[acceptance]]
text = "Given a ticket whose merged tree makes a reach-selected test fail When frob land runs Then it refuses with E-LAND-TESTS-RED naming the failing tests and advances nothing"
bound = false

[[acceptance]]
text = "Given a ticket whose selected tests pass When frob land runs Then the land proceeds and the tests stage appears in the land stage timings"
bound = false

[[acceptance]]
text = "Given a selection the reach analysis reports as incomplete When frob land runs Then the stage widens to the touched crates or reports a required Unresolved and never passes silently"
bound = false

[[acceptance]]
text = "Given a [land] tests value changed on the ticket branch When frob land runs Then the value committed at the base decides whether the stage runs"
bound = false

[[acceptance]]
text = "Given frob.toml When the tour gates are read Then no line says frob check runs tests"
bound = false
+++

Decision doc: docs/audits/rules-gate-decision-2026-12.md (M01; pass 1 C1 and I10). Today verify_check in crates/frob-land/src/land.rs runs the scoped check, the unscoped head check and the base ratchet; no stage runs a test and frob.toml has no test stage. Add a stage after the base merge, in a new module (tests_stage.rs), that calls frob_tests build_repo_graph, touched_set, select_tests and run against the base ref. Add tests = affected or off to LandConfig in base_ci.rs (default affected); it is read from the base blob like the rest of [land]. No bypass flag. A fail then pass on one rerun is the existing flaky refusal. Honour FROB_LAND_OFFLOAD for the cargo run. Do not edit verb.rs (the bypass ticket owns it). Fix the [tour] gates text in frob.toml.
