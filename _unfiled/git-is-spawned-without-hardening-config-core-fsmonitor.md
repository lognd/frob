+++
id = "01M8MR4YZHTYSKHDFEJMPZB4JY"
title = "git is spawned without hardening config (core.fsmonitor, hooksPath, sshCommand, diff.external)"
type = "bug"
category = "done"
outcome = "done"
priority = "medium"
points = 3
reporter = "lognd"
created = "2026-11-29T22:52:26Z"
updated = "2026-11-30T09:52:40Z"
labels = ["no-story"]

[[acceptance]]
text = "Given a repo config with core.fsmonitor=cmd, when frob runs git, then cmd is not executed."
bound = true
+++

Pass -c core.fsmonitor=false -c core.hooksPath=<empty> -c protocol.ext.allow=never and GIT_CONFIG_NOSYSTEM=1 on every spawn in gob-git/gob-exec. No story: security hardening found by the 2026-11 re-audit.
