+++
id = "01MB7ZKES5VVYEQ97K1S4PX3FE"
title = "COV001 batch 5: behaviour tests for release and lease helpers"
type = "task"
category = "todo"
priority = "medium"
points = 2
reporter = "lognd"
created = "2027-01-01T06:39:38Z"
updated = "2027-01-01T08:38:25Z"
labels = ["standalone", "no-story"]
scope = ["crates/frob-release/src/changelog.rs", "crates/frob-release/src/criteria.rs", "crates/frob-release/src/config.rs", "crates/frob-lease/src/overlap.rs"]

[[acceptance]]
text = "Given eight public helpers without a reaching test, When the tests run, Then each is asserted on real inputs and outputs"
bound = false
+++

## Start here

Add tests bound with frob:tests for initial_header, is_generated, heading_version (frob-release changelog), is_ci_criterion, is_circular (criteria), is_preview, is_multi (config), has_wildcard, literal_prefix (frob-lease overlap).

Standalone: COV001 test burn-down batch, no owning epic
