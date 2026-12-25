+++
id = "01M9NNEVZ70K9EH96Q91A0YE0J"
title = "init --agent leaves agent install/doctor failing; settings.json names a frob that is not on PATH"
type = "bug"
category = "todo"
priority = "medium"
points = 3
parent = "01MAGAR67NSPJH9BMN0FYNVP8Y"
reporter = "lognd"
created = "2026-12-12T17:40:21Z"
updated = "2026-12-25T14:41:50Z"

[[acceptance]]
text = "In a fresh repo both exit 0 and the MCP server starts"
bound = false
+++

`agent sync` is now part of `agent install` and `agent status` part of `doctor`. After `frob init --agent` both must work without hand edits, pre-approve only commands that exist, and write a startable MCP command.

Why this text is new: FL23 and the command list: agent sync and agent status joined other commands. Decided in FL23 (docs/design/shared/open-points-2026-12/04-frob.md#fl23). The old text stands in the history of this ticket.
