+++
id = "01MB7WEV3X2WGCKND55BYETGBD"
title = "vmodel: a differential runner fits only an impl whose bound unit lies under compares"
type = "task"
category = "todo"
priority = "medium"
points = 3
reporter = "lognd"
created = "2027-01-01T05:44:42Z"
updated = "2027-01-01T08:38:23Z"
labels = ["standalone", "no-story"]
scope = ["crates/grimble-bind/src/plan.rs", "crates/grimble-bind/src/rules/vmod018.md", "crates/grimble-bind/tests/it/oracle.rs", "docs/design/grimble/evidence-strength.md", "docs/reference/rules/VMOD018.md", "crates/grimble/embedded/docs/reference/rules/VMOD018.md"]

[[acceptance]]
text = "Given a differential runner whose compares is not a unit the cited impl binds, when grimble binds with reach = component, then VMOD018 fires once per runner naming compares and the bound unit"
bound = false
+++

Standalone: vmodel slice
