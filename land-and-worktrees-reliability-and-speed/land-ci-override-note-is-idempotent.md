+++
id = "01M7EX82P5PK04PJVD1W6KPSAY"
title = "land CI-override note is idempotent"
type = "task"
category = "todo"
priority = "medium"
points = 1
parent = "01MAGAR1Q8HHMK4RHBMC5F8954"
reporter = "lognd"
created = "2026-11-15T06:10:23Z"
updated = "2027-01-01T02:30:52Z"
labels = ["no-story", "good-first"]
scope = ["crates/frob-land/src/land.rs"]

[[acceptance]]
text = "Landing twice adds one override note (test)"
bound = false

[[acceptance]]
text = "Given a ticket that already carries a decision comment equal to the override note, When land records the base-CI override again, Then no second comment is appended (test)"
bound = false
+++

Source: frob-audit-core.md L2. Evidence: record_ci_override in crates/frob-land/src/land.rs appends a duplicate decision comment on every retry. Remedy: skip if an identical note exists.

## Start here

Open crates/frob-land/src/land.rs and find `fn record_ci_override`. First step: before `ledger.append`, read `ledger.events(id)?` and skip when a `Comment` event with subtype `Decision` and the same body already exists. `train_close.rs` (`fn items`, the `seen` check) already does exactly this, so copy that shape. Then add a unit test in the same file calling it twice and counting the comments.
