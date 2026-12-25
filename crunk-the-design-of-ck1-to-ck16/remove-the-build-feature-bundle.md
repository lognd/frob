+++
id = "01M6949243QA9QCK0MN5ZZ33Y0"
title = "Remove the build feature `bundle`"
type = "task"
category = "todo"
priority = "medium"
points = 1
parent = "01M963JGH7Y2B8R40XTJFW5WA9"
reporter = "lognd"
created = "2026-10-31T14:02:07Z"
updated = "2026-12-25T14:42:47Z"
labels = ["no-story"]
scope = ["crates/gob-dev/tests/layering.rs", "docs/design/boundaries.md"]

[[acceptance]]
text = "The feature, its two dependencies and the two rows in the layering list are gone"
bound = false

[[acceptance]]
text = "Charter.md sections 3, 4.6 and D18 no longer name it"
bound = false
+++

`bundle` in `crates/frob/Cargo.toml` would link grimble and crunk into frob. No workflow builds it, no code asks for it, and it is the only exception to "products never depend on each other".

Why this text is new: The three programs speak through one document (`gob.sibling/2`) and are released together (FL14). Nothing builds with this feature. Decided in docs/design/shared/open-points-2026-12/01-crunk.md. The old text stands in the history of this ticket.
