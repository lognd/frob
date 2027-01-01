+++
id = "01MB8VE73VJFRH6WVGGMVSF1RF"
title = "Adoption detectors ADOPT002, ADOPT005, ADOPT008 (AD8 remainder)"
type = "task"
category = "todo"
priority = "medium"
points = 3
reporter = "lognd"
created = "2027-01-01T14:46:08Z"
updated = "2027-01-01T14:46:08Z"
labels = ["no-story", "standalone"]
scope = ["crates/gob-check/src/adoption*.rs", "crates/frob-check/src/adoption.rs", "crates/frob/tests/it/adoption_fixtures.rs", "crates/frob/embedded/docs/reference/rules/ADOPT*.md"]

[[acceptance]]
text = "Given a repo with tests and a model but no verified_by, When frob next runs, Then ADOPT002 names grimble status --view vmodel; a repo with verified_by stays silent"
bound = false

[[acceptance]]
text = "Given a repo with several authors and no tickets branch, When frob next runs, Then ADOPT005 names frob ticket branch init; a repo with the branch stays silent"
bound = false

[[acceptance]]
text = "Given a last check with standing Errors and no frob-baseline.toml, When frob next runs, Then ADOPT008 names frob baseline adopt RULE; a repo with a baseline stays silent"
bound = false
+++

## Start here

Detectors live in crates/gob-check/src/adoption.rs (Facts, adopt0NN fns); registrations in crates/frob-check/src/adoption.rs; design in docs/design/shared/adoption.md section 2 rows 28, 31, 34. ADOPT008 reads a tiny local tally that frob check writes (.frob/last-check.json) so next stays cheap. Gaps only: no severity, never fail a build.

Standalone: Read-only adoption detectors ADOPT002, ADOPT005, ADOPT008 (AD8 remainder); no parent epic owns them
