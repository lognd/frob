+++
id = "01M8P1AZE4YX0TCYNDBTXTX5VR"
title = "audit-18 frob: check-lock release compares started, git never prompts, backoff jitter"
type = "bug"
category = "done"
outcome = "done"
priority = "medium"
points = 2
reporter = "lognd"
created = "2026-11-30T10:52:15Z"
updated = "2026-12-02T05:34:36Z"

[[acceptance]]
text = "Releasing the check lock never removes a successor's record, and a git spawn sets GIT_TERMINAL_PROMPT=0"
bound = true
+++
