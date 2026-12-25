+++
id = "01M7EXV8HQ1ENKAD4NP5ZTFEZX"
title = "Coverage ingest: Cobertura XML and JaCoCo XML alongside the existing lcov normaliser"
type = "task"
category = "todo"
priority = "medium"
points = 3
parent = "01MAGAR3ZBT5YTTR9D02X288FF"
reporter = "lognd"
created = "2026-11-15T06:20:52Z"
updated = "2026-12-25T14:48:54Z"
idempotency_key = "static-research-k9"
labels = ["no-story"]

[[links]]
kind = "blocked-by"
target = "01MAPT9VS49FW8N8427AMTS5B7"

[[acceptance]]
text = "A Cobertura XML fixture and a JaCoCo XML fixture normalise to the same model as an equivalent lcov fixture"
bound = false

[[acceptance]]
text = "`frob test run --all --coverage` reads the report that a runner writes in either form, finds the form by itself, and joins it into `.frob/coverage/all.info`"
bound = false

[[acceptance]]
text = "Docs list the supported coverage formats"
bound = false
+++

Source: the notes `frob-research-static-analysis` section 6 item 9, section 3. Rationale: frob has a shared lcov normaliser (frob-evidence crate, coverage module; ticket 9Q1N24Q done), and the thresholds stand in `[[rules.COV004.threshold]]` (F47 (~AMTS5B7)). Report claims Cobertura/JaCoCo ingest is missing: verify first by grepping crates/frob-evidence/src/coverage; a grep for cobertura|jacoco over crates and docs found no hits at HEAD. Remedy: add Cobertura and JaCoCo readers that normalise to the same line/branch model, selected by the shape of the report. Crates/files: crates/frob-evidence/src/coverage/.

Why this text is new: FL30: the report is always the joined one. Decided in FL30 (docs/design/shared/open-points-2026-12/04-frob.md#fl30). The old text stands in the history of this ticket.
