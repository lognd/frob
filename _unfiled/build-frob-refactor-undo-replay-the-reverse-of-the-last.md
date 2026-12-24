+++
id = "01MAJWJHNGV42XMSXTNP9DP6YB"
title = "Build frob refactor undo: replay the reverse of the last applied refactor"
type = "task"
category = "todo"
priority = "medium"
points = 3
reporter = "lognd"
created = "2026-12-24T02:02:41Z"
updated = "2026-12-24T02:02:41Z"
labels = ["standalone"]

[[acceptance]]
text = "frob refactor undo reverts the last --apply of move or rename from its recorded reverse plan; refuses when files changed since; tests and docs"
bound = false
+++

Standalone: refactoring.md slice gap found by the refactor capability audit 2026-12-23
