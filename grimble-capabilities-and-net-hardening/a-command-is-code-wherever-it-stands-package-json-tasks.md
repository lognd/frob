+++
id = "01M9X0DYR6THWN44H8E3PHH2JG"
title = "A command is code wherever it stands: package.json, tasks, hooks, Makefile, CI"
type = "task"
category = "todo"
priority = "medium"
points = 5
parent = "01MA2PTDJ3SZXGSGV2DD5XG0P9"
reporter = "lognd"
created = "2026-12-15T14:06:47Z"
updated = "2026-12-25T14:42:19Z"

[[acceptance]]
text = "The output of D62 for `scripts.setup` and `scripts.clean` is a test"
bound = false

[[acceptance]]
text = "A download piped into a shell is `code.eval` in every place, also in a workflow and a Dockerfile"
bound = false

[[acceptance]]
text = "Text handed to an interpreter (`node -e`, `python -c`) is read like a file of that language, and what cannot be read is `code.eval`"
bound = false

[[acceptance]]
text = "`npx`, `uvx`, `pipx run`, `go run X@V` and `docker run` ask for `vet:NAME@VERSION`, and without a version nobody can say yes"
bound = false

[[acceptance]]
text = "A program without a row is counted and not asked about"
bound = false

[[acceptance]]
text = "A command put together at run time is one `opaque-value` per place, and another one at that place is new"
bound = false

[[acceptance]]
text = "The message about `postinstall` says that it runs on every computer"
bound = false
+++

Where commands stand is a list of rows (the table of D62), and a project's pack may add places. The node that owns the file needs the permission, under the place `package.json::scripts.clean`. First package.json, `.vscode/tasks.json`, `.claude/settings.json` and `.mcp.json`, then Makefile and `.gitlab-ci.yml`. Needs VREBB3Y (files that begin with `#!`). See D62.

Why this text is new: D62. Decided in docs/design/shared/open-points-2026-12/05-tickets.md. The old text stands in the history of this ticket.
