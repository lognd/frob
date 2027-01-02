+++
id = "01MBB7Z2D3KP23TXNTEA7DDKN3"
title = "grimble: clippy -D warnings clean for grimble-model, and reuse the shared crossing table in the L4 pass"
type = "chore"
category = "todo"
priority = "medium"
points = 1
reporter = "lognd"
created = "2027-01-02T13:03:31Z"
updated = "2027-01-02T13:03:31Z"
labels = ["standalone"]

[[acceptance]]
text = "Given the grimble crates, when clippy runs with -D warnings, then grimble-model, grimble, grimble-bind and grimble-check report no warnings. Given a bind, when the L4 crossing pass runs, then it reads the table Cx::crossing_table built and builds no second one, with identical findings."
bound = false
+++

Standalone: Lint and startup tidy with no behaviour change
