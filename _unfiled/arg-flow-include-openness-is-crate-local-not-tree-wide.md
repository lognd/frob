+++
id = "01MA4NAKR9JWQ057JT1EKQJEHD"
title = "arg_flow: include! openness is crate-local, not tree-wide"
type = "task"
category = "todo"
priority = "medium"
points = 3
reporter = "lognd"
created = "2026-12-18T13:26:38Z"
updated = "2026-12-19T00:08:42Z"
labels = ["standalone"]

[[acceptance]]
text = "A pub fn of an unpublished crate is open only when the crate or a crate depending on it has include!; a sibling crate without it closes and callback bounds verify"
bound = false
+++

Standalone: include! text in gob-symbols and grimble-bind opened every pub fn tree-wide
