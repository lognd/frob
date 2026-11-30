+++
id = "01M8MR4WKYJQK2B37FHENHYYRR"
title = "agent hook: pre_bash returns permissionDecision allow for compound commands, bypassing the host permission prompt"
type = "bug"
category = "done"
outcome = "done"
priority = "high"
points = 3
reporter = "lognd"
created = "2026-11-29T22:52:24Z"
updated = "2026-11-30T09:52:37Z"
labels = ["no-story"]

[[acceptance]]
text = "Given 'cat x && rm -rf ~', when the hook runs, then it returns no allow decision and no rewrite."
bound = true
+++

frob agent hook pre_bash auto-allows cat/find/ls/git log commands even with && ; || $( or -exec. Never return allow; refuse to rewrite compound commands. No story: security hardening found by the 2026-11 re-audit.
