+++
id = "01MB8V2D6C9N7C57Q63Y4NCZZM"
title = "VMOD018 reach check also covers on_fault verified_by clauses"
type = "task"
category = "done"
outcome = "wont-fix"
priority = "medium"
points = 3
reporter = "lognd"
created = "2027-01-01T14:39:41Z"
updated = "2027-01-02T06:50:52Z"
labels = ["no-story", "standalone"]
scope = ["crates/grimble-bind/src/plan.rs", "crates/grimble-bind/tests/it/vmod018.rs", "docs/reference/rules/VMOD018.md"]

[[acceptance]]
text = "Given a test cited in an on_fault verified_by that never reaches the bound unit, When grimble check runs with reach = component, Then VMOD018 is an Error; an honest twin is clean"
bound = false
+++

## Start here
crates/grimble-bind/src/plan.rs component_obs: also iterate n.ambient_clauses as not_evidence_obs does. Tests mirror crates/grimble-bind/tests/it/vmod018.rs.

Standalone: audit slice 2: one fix to one rule, no parent story
