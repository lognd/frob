+++
id = "01M8MR4YF97H8206VC83NRBAMB"
title = "evidence command provider allows git --no-index/--contents/--output/--ext-diff/--textconv reading arbitrary files into transcripts"
type = "bug"
category = "done"
outcome = "done"
priority = "medium"
points = 3
reporter = "lognd"
created = "2026-11-29T22:52:26Z"
updated = "2026-11-30T09:52:39Z"
labels = ["no-story"]

[[acceptance]]
text = "Given git diff --no-index with an absolute path, when the provider runs, then it is denied."
bound = true
+++

Deny these flags and absolute or .. path args; run git with GIT_CONFIG_NOSYSTEM and diff.external empty. No story: security hardening found by the 2026-11 re-audit.
