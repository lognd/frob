+++
id = "01MB84DPK76WE6SG9PZVXFQQHM"
title = "COV001 batch 6: behaviour tests for ledger id, privacy and sync-policy helpers"
type = "task"
category = "done"
outcome = "done"
priority = "medium"
points = 3
reporter = "lognd"
created = "2027-01-01T08:03:53Z"
updated = "2027-01-01T13:54:22Z"
labels = ["standalone", "no-story"]
scope = ["crates/frob-ledger/src/id.rs", "crates/frob-ledger/src/privacy.rs", "crates/frob-ledger/src/sync_policy.rs", "crates/frob-ledger/src/slug.rs"]

[[acceptance]]
text = "Given nine public ledger helpers without a reaching test, When the tests run, Then each is asserted on real inputs and outputs"
bound = true
+++

## Start here

Add tests bound with frob:tests for view_age (sync_policy), display_handle, compute_handles, TicketId.mint, TicketId.random_part, EventId.mint (id), find_home_path, find_home_root (privacy), slugify (slug).

Standalone: COV001 test burn-down batch, no owning epic

Standalone: COV001 test burn-down batch, no owning epic
