+++
id = "01M8MR4Y16VVTPVP024B0231VX"
title = "tool-trust user-store grants are per program digest, not per stage"
type = "bug"
category = "done"
outcome = "done"
priority = "medium"
points = 5
reporter = "lognd"
created = "2026-11-29T22:52:25Z"
updated = "2026-11-30T09:52:39Z"
labels = ["no-story"]

[[acceptance]]
text = "Given a grant for sh from stage A, when stage B runs sh with other args, then B is untrusted."
bound = true
+++

Bind the grant subject to the stage hash (name, args, requires, setup, env); warn on interpreters/shells. No story: security hardening found by the 2026-11 re-audit.
