+++
id = "01M9NNEZ4K33YS03RQX8534HRQ"
title = "agent brief default standing rules carry frob's own repo conventions into any project ('Log with tracing, never print; ASCII only.')"
type = "bug"
category = "todo"
priority = "medium"
points = 2
parent = "01MAGAR7A1NF1GRHTX78MNW08H"
reporter = "lognd"
created = "2026-12-12T17:40:25Z"
updated = "2026-12-23T04:14:13Z"
+++

In a Rust/TS/Python scratch project, frob agent brief (and the MCP tool frob_agent_brief) lists the default [agent] brief_rules from crates/frob/src/config.rs:46, including 'Log with tracing, never print; ASCII only.' which is a frob-repository convention and wrong for a user project. Make the default rules project-neutral. Pilot 2026-12g finding 8.
