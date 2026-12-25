+++
id = "01MA71C45E5Y1ZBE5GYC3C65FD"
title = "frob next's CI step does not stop the adoption journey"
type = "task"
category = "todo"
priority = "medium"
points = 2
parent = "01MA3PAPGRH6EQNK7BRRW6N5KR"
reporter = "lognd"
created = "2026-12-19T11:35:39Z"
updated = "2026-12-25T14:45:16Z"

[[acceptance]]
text = "On an adoption fixture, following next_command reaches the grimble steps"
bound = false
+++

The CI step offers `frob init --with ci`.

Why this text is new: `frob init --with ci` writes the workflow, so the CI step need not be a paste-by-hand stop. Decided in FL25 (docs/design/shared/open-points-2026-12/04-frob.md#fl25). The old text stands in the history of this ticket.
