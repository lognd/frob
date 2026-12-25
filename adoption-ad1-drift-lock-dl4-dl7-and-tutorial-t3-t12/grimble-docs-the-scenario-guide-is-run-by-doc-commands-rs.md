+++
id = "01M7EXVHX599JX6NQHDABBGBN0"
title = "grimble docs: the scenario guide is run by doc_commands.rs"
type = "task"
category = "todo"
priority = "medium"
points = 3
parent = "01MA2PT7PQM98J6R0K2MVTJABQ"
reporter = "lognd"
created = "2026-11-15T06:21:01Z"
updated = "2026-12-25T14:44:55Z"
labels = ["no-story"]

[[acceptance]]
text = "doc_commands.rs runs the commands of docs/guides/grimble-scenarios-and-rules.md in CI"
bound = false
+++

Audit: the notes `frob-audit2-grimble` M8 (tutorial). docs/guides/grimble-scenarios-and-rules.md exists; its commands are only parsed. Remedy: doc_commands.rs runs them.

Why this text is new: The guide now exists (docs/guides/grimble-scenarios-and-rules.md, 264ba275a66). Its commands are only parsed (crates/frob/tests/it/guide_verbs.rs), not run by doc_commands.rs. Decided in docs/design/shared/open-points-2026-12/05-tickets.md. The old text stands in the history of this ticket.
