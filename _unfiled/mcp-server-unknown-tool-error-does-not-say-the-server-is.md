+++
id = "01M9NNF125911XS90V8EZY8WB3"
title = "MCP server: unknown-tool error does not say the server is read-only or list the tools; max-bytes is typed string"
type = "bug"
category = "done"
outcome = "fixed"
priority = "medium"
points = 2
reporter = "lognd"
created = "2026-12-12T17:40:27Z"
updated = "2026-12-15T15:34:37Z"
labels = ["no-criteria"]

[[acceptance]]
text = "Given an unknown or mutating tool called over MCP, when the server refuses it, then the error says serve is read-only and points to the CLI verbs"
bound = false

[[acceptance]]
text = "Given the frob_agent_brief tool schema, when it is listed, then max-bytes is typed as an integer"
bound = false
+++

tools/call frob_work returns -32602 'unknown tool' with no hint that serve exposes read-only verbs only, so an agent cannot lease, test or land over MCP and gets no pointer to the CLI. The frob_agent_brief inputSchema declares max-bytes as string although it is a byte count. Add the hint listing mutating verbs live on the CLI and fix the schema type. Pilot 2026-12g finding 9.
