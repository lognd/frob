+++
id = "01MB8Z5H4EK1HEBHN8RMAJCCNP"
title = "work-truth W5b: grimble docs plan renders a plan file as the markdown slice table"
type = "task"
category = "todo"
priority = "medium"
points = 3
reporter = "lognd"
created = "2027-01-01T15:51:17Z"
updated = "2027-01-01T15:51:17Z"
labels = ["no-story", "standalone"]

[[acceptance]]
text = "Given a plan file design/plan/X.grmb, When grimble docs plan X runs, Then it prints the slice table (item, state, lane, size, needs, ticket, obligations) as markdown"
bound = false
+++

## Start here
crates/grimble/src/plan_view.rs (data, render) and docs/design/grimble/work-truth.md 2.3 and slice W5. First piece of W5b: the renderer verb. Generated blocks in pages, GEN001 and the derived header stay open.

Standalone: work-truth W5b first piece; no epic covers the plan-block generation
