+++
id = "01M8MR4X2T05MNY56DRJ45Q4M7"
title = "git remote from frob.toml [sync] is passed to git without validation or -- (option injection)"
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
text = "Given remote starting with a dash, when sync runs, then it is refused before any git spawn."
bound = true
+++

gob-git remote.rs/fallback.rs and frob-land relaunch.rs pass remote straight to ls-remote/fetch/push; remote=--upload-pack=cmd is an option. Validate name, reject leading dash, put -- before positionals. No story: security hardening found by the 2026-11 re-audit.
