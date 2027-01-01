+++
id = "01MB805GEJA5Q9KJHRAQXVKSHA"
title = "vmodel: a differential runner with an independent oracle fills the differential slot (evidence-strength 4.2)"
type = "task"
category = "todo"
priority = "medium"
points = 3
reporter = "lognd"
created = "2027-01-01T06:49:31Z"
updated = "2027-01-01T08:38:24Z"
labels = ["standalone", "no-story"]
scope = ["crates/grimble-bind/src/tier.rs", "crates/grimble-bind/src/plan.rs", "crates/grimble-bind/tests/it/oracle.rs", "docs/design/grimble/evidence-strength.md"]

[[acceptance]]
text = "Given a critical impl cites a case runner with oracle and compares and a unit test, When the oracle reach check passes, Then the runner fills the differential slot and VMOD021 is silent; When the check fails, is off, or is Unresolved, Then the runner counts as test only (Unresolved when it could fill the slot)"
bound = false
+++

## Start here
docs/design/grimble/evidence-strength.md section 4 kinds table and status of slice 7e/7f. Code: crates/grimble-bind/src/tier.rs slots, plan.rs oracle_obs and slots_of, evidence/oracle.rs. Test: crates/grimble-bind/tests/it/oracle.rs.

Standalone: slice of the evidence-strength plan, no epic
