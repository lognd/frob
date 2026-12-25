+++
id = "01M3DG64CCYCERCGN8D5E0V6W3"
title = "`next` finds frameworks in every member of a workspace and suggests their pack"
type = "bug"
category = "todo"
priority = "low"
points = 5
parent = "01M2Y1SS0MVHB8M891RN134SE7"
reporter = "agent"
created = "2026-09-26T00:00:00Z"
updated = "2026-12-25T14:42:41Z"
aliases = ["T-6540"]
labels = ["v1-cluster:B2", "area:grimble", "triage:accepted", "milestone:0.538.0"]
scope = ["src/frob/webapp/__init__.py", "src/frob/lang/_project_detect.py", "tests/unit/test_webapp_workspace_detection.py", "docs/design/crunk.md"]

[[acceptance]]
text = "In a repository with a web client and a Python service below the root both are found"
bound = false

[[acceptance]]
text = "A member without a web framework is not in the list"
bound = false

[[acceptance]]
text = "Without the table no rule of the pack runs, and `next` says so"
bound = false
+++

Detection walks npm and pnpm workspaces, uv members and the ways in that a manifest names. It switches nothing on: `next` prints the finished table `[packs.web] paths = [...]` with the members where it found one.

Why this text is new: D57: a table switches a pack on, never a guess. Decided in docs/design/shared/open-points-2026-12/01-crunk.md. The old text stands in the history of this ticket.
