+++
id = "01M8MR0M1XS5S179PFAGZXH0SH"
title = "MCP serve robustness: invalid UTF-8, line bounds, output bounds, panic isolation, JSON-RPC conformance"
type = "bug"
category = "done"
outcome = "wont-fix"
priority = "medium"
points = 3
reporter = "lognd"
created = "2026-11-29T22:50:04Z"
updated = "2026-12-16T15:06:13Z"
labels = ["no-story"]

[[acceptance]]
text = "Given invalid UTF-8 or an oversized line, when sent to serve, then a JSON-RPC error is returned and the server keeps serving"
bound = false

[[acceptance]]
text = "Given a tool that panics, when called, then an internal error reply is returned and the server keeps serving"
bound = false
+++

MCP audit MED/LOW findings: invalid UTF-8 kills server, unbounded lines, unbounded output and Count argv allocation, no panic isolation, JSON-RPC conformance. No-story: hardening found by audit.
