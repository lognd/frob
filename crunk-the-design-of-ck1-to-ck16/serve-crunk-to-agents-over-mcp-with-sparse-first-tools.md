+++
id = "01MAG7S9EGEZPH47Y0PEH2QNMQ"
title = "Serve crunk to agents over MCP with sparse-first tools"
type = "story"
category = "todo"
priority = "medium"
points = 5
parent = "01MAG7PS4YKM4A5F1EQ9MPPJFE"
reporter = "lognd"
created = "2026-12-23T01:20:52Z"
updated = "2026-12-25T14:45:44Z"
persona = "coding agent told to adopt crunk"
capability = "sparse-first tools over MCP"
outcome_text = "it can iterate on a design without loading whole files"

[[acceptance]]
text = "Every command of crunk that only reads is a tool with the same arguments and the same JSON"
bound = false

[[acceptance]]
text = "`tools/list` holds no tool that writes or starts a program"
bound = false
+++

The tools of `crunk serve` are made from the list of commands: every command that only reads (`check`, `show`, `diff`, `status`, `explain`, `next`).

Why this text is new: `query` goes and `show` and `diff` come, so the tool list is wrong (CK15). Decided in docs/design/shared/open-points-2026-12/01-crunk.md. The old text stands in the history of this ticket.
