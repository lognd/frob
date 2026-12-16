+++
id = "01M8MR0JWR5J3HAR4YVGCTCC5T"
title = "MCP serve exposes agent hook and mutating check flags; grimble token gate bypassable"
type = "bug"
category = "done"
outcome = "wont-fix"
priority = "high"
points = 3
reporter = "lognd"
created = "2026-11-29T22:50:01Z"
updated = "2026-12-16T15:06:12Z"
labels = ["no-story"]

[[acceptance]]
text = "Given a serve session, when tools/list is read, then agent hook is absent and check exposes only safe flags and always skips tools"
bound = false

[[acceptance]]
text = "Given grimble serve with or without --mcp or with --cwd before it, when it starts, then the token-gated server runs"
bound = false
+++

MCP audit HIGH findings: frob_agent_hook is exposed and re-locks stdin; frob_check exposes mutating flags (--widen, --allow-concurrent, --ticket) and --trust-from and runs tool stages; grimble --cwd X serve --mcp / plain serve skip the token gate. No-story: security hardening found by audit, no user story.
