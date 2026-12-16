+++
id = "01M8MR0MG2TE71AR7AKKS51B4V"
title = "crunk serve_patch path confinement follows symlinks; MCP docs drift and test gaps"
type = "bug"
category = "done"
outcome = "wont-fix"
priority = "medium"
points = 3
reporter = "lognd"
created = "2026-11-29T22:50:04Z"
updated = "2026-12-16T15:06:14Z"
labels = ["no-story"]

[[acceptance]]
text = "Given a symlink inside the root pointing outside, when serve_patch targets it, then it is refused"
bound = false
+++

MCP audit: crunk serve_patch confines paths lexically only; docs drift (D29 vs D134, tool list); test gaps. No-story: hardening found by audit.
