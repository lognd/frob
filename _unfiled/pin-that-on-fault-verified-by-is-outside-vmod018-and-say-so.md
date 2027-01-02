+++
id = "01MBAJKG7HPPP5FAC672WRCETM"
title = "Pin that on_fault verified_by is outside VMOD018 and say so on the rule page"
type = "task"
category = "todo"
priority = "medium"
points = 1
reporter = "lognd"
created = "2027-01-02T06:50:12Z"
updated = "2027-01-02T06:50:12Z"
labels = ["no-story", "standalone"]
scope = ["crates/grimble-bind/tests/it/vmod018.rs", "crates/grimble-bind/src/rules/vmod018.md"]

[[acceptance]]
text = "Given a test cited only in an on_fault verified_by that never reaches any bound unit, When grimble check runs with reach = component, Then there is no VMOD018 finding and a non-test citation there still raises VMOD014"
bound = false
+++

## Start here
docs/design/grimble/reach-rules.md 8.1 (decision). Add the pin test beside crates/grimble-bind/tests/it/vmod018.rs; add one sentence to What it does in crates/grimble-bind/src/rules/vmod018.md and regenerate the embedded copy crates/grimble/embedded/docs/reference/rules/VMOD018.md. component_obs is unchanged.

Standalone: follow-up of the on_fault reach decision (reach-rules.md 8.1); no parent story
