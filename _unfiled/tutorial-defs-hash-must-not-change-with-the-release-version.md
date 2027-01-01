+++
id = "01MB80N0VT1QHK51DV9AX0YJQZ"
title = "Tutorial defs hash must not change with the release version"
type = "bug"
category = "todo"
priority = "medium"
points = 2
reporter = "lognd"
created = "2027-01-01T06:57:58Z"
updated = "2027-01-01T06:57:58Z"
labels = ["standalone"]
scope = ["crates/gob-cli/src/tutorial_known.rs"]

[[acceptance]]
text = "Given a release version bump, When the rule pages are regenerated, Then tutorial defs hashes are unchanged"
bound = false
+++

## Start here

Rule pages start with a GENERATED header naming the frob version; tutorial_known.rs hashes the whole page into defs, so each bump invalidates every page that uses a rule. Strip the header before hashing.

Standalone: regression from the 0.533.13 bump; no open parent
