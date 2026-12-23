+++
id = "01MAG7S9EGEZPH47Y0PEH2QNMQ"
title = "Serve crunk to agents over MCP with sparse-first tools"
type = "story"
category = "todo"
priority = "medium"
points = 8
parent = "01MAG7PS4YKM4A5F1EQ9MPPJFE"
reporter = "lognd"
created = "2026-12-23T01:20:52Z"
updated = "2026-12-23T01:20:52Z"
persona = "coding agent told to adopt crunk"
capability = "sparse-first tools over MCP"
outcome_text = "it can iterate on a design without loading whole files"

[[acceptance]]
text = "Given a project, when the agent calls check(only=[A11Y007], tier=T1), then it receives structured findings with next-step breadcrumbs without loading whole files."
bound = false
+++

M3. Depends on W1 and crunk-query. Tools: outline, node, search, check, explain, render, tokens, code_map. See docs/design/crunk/research/synthesis.md sections 4 and 6; section 6 wins where it disagrees with a catalogue row.
