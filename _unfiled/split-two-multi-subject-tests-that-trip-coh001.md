+++
id = "01MB8BXAPAME6BSFNSGRFVRAMW"
title = "split two multi-subject tests that trip COH001"
type = "chore"
category = "done"
outcome = "done"
priority = "medium"
points = 2
reporter = "lognd"
created = "2027-01-01T10:14:45Z"
updated = "2027-01-01T12:12:26Z"
labels = ["no-story", "standalone"]
scope = ["crates/frob-ledger/src/privacy.rs", "crates/frob-pm/src/merge.rs"]

[[acceptance]]
text = "Given the two tests, When frob check runs, Then COH001 reports neither file"
bound = true
+++

## Start here
Split the tests in privacy.rs and merge.rs so each asserts one subject.

Standalone: CI cleanup chore, no parent story
