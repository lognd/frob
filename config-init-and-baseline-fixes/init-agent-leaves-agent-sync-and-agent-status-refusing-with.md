+++
id = "01M9NNEVZ70K9EH96Q91A0YE0J"
title = "init --agent leaves agent sync and agent status refusing with E-AGENT-NO-MANIFEST; settings.json uses bare frob although none is on PATH"
type = "bug"
category = "todo"
priority = "medium"
points = 3
parent = "01MAGAR67NSPJH9BMN0FYNVP8Y"
reporter = "lognd"
created = "2026-12-12T17:40:21Z"
updated = "2026-12-23T04:11:40Z"
+++

After frob init --agent, frob agent sync and frob agent status both fail E-AGENT-NO-MANIFEST 'frob.toml has no [agent] items' with remedy 'add items = [hook:NAME = SRC] under [agent]', which a new user cannot write. init --agent also pre-approves 'Bash(frob agent status:*)' which can only fail. Separately init printed 'no frob on PATH' for the merge driver and used an absolute path, but .claude/settings.json mcpServers.frob.command is the bare string frob, so the MCP server will not start. Pilot 2026-12g finding 7.
