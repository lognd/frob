+++
id = "01M7EXXP5JKPMV1M017ST0KS1S"
title = "A piece of a schema file can be a `shape`: OpenAPI first, then protobuf"
type = "task"
category = "todo"
priority = "medium"
points = 5
parent = "01MAFWTH0FNE3NX3XFQWAMZ1SC"
reporter = "lognd"
created = "2026-11-15T06:22:11Z"
updated = "2026-12-25T14:47:46Z"
labels = ["no-story"]

[[links]]
kind = "blocked-by"
target = "01M7EXXP1YXB5DY9WKF73E4B3S"

[[acceptance]]
text = "An OpenAPI file as shape yields members to the diff"
bound = false

[[acceptance]]
text = "Adapter failure is Unresolved"
bound = false

[[acceptance]]
text = "A field of the schema works as `key`, as `owner ... key`, and with a label of its own (D36)"
bound = false

[[acceptance]]
text = "A `shape` that names a TypeScript or Go type is compared member by member like Rust and Python, instead of `fidelity`; the notes ~6ZD3259 in skew.rs and language-v2.md name an open ticket"
bound = false

[[acceptance]]
text = "A member whose type changed is an Error, or at least stops the check (today Unresolved `diff-unknown`)"
bound = false
+++

Research: ~/projects/frob-research-lifecycle.md rec 1, part 2 of 3. Blocked by the member diff ticket. Start with OpenAPI plus one more; others follow.
