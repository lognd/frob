+++
id = "01MANDD295MS66SMH0NZTYHK91"
title = "From whatever starts the program to everything it can reach: one walk"
type = "task"
category = "todo"
priority = "medium"
points = 8
parent = "01MAFWTH0FNE3NX3XFQWAMZ1SC"
reporter = "lognd"
created = "2026-12-25T01:35:15Z"
updated = "2026-12-25T01:41:12Z"
idempotency_key = "review-2026-12-N31"
labels = ["no-story"]
scope = ["crates/grimble-bind/**", "crates/gob-frameworks/**", "docs/design/grimble/**", "docs/reference/**"]

[[links]]
kind = "blocks"
target = "01M1T07NW0RWWC17B7TY6SCDZ6"

[[links]]
kind = "blocks"
target = "01M9X0DW8AKN5YK27C97NNQ0GC"

[[links]]
kind = "blocks"
target = "01M9X0DWNQS7BMW42QX50SDGW9"

[[acceptance]]
text = "`grimble explain` prints the shortest way from a start to a symbol, or the call where the walk stopped"
bound = false

[[acceptance]]
text = "Test code is no start"
bound = false

[[acceptance]]
text = "A framework without a table, a node without a start and a call that cannot be followed are three reasons of Unresolved, each with the line that closes it"
bound = false

[[acceptance]]
text = "Each framework table has a collection of small projects and gives Errors only when that shows no false alarm; until then `check` says in one line what it did not look at"
bound = false
+++

Starts are read, nobody writes them: `[project.scripts]`, `[[bin]]`, `bin` in package.json, the command in the `config` file of a node, the page a browser loads, schedules, jobs of a workflow; for a library its `surface`. Routes and subscriptions come from the framework tables (R60). The walk follows calls and links (links.md 3), also the written ones. N32, N37, R57 and R58 use it. Decision text with a snippet: docs/design/grimble/review-2026-12/01-decisions.md (D32). No story: a slice of the language design.
