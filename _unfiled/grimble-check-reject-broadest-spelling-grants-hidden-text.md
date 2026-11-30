+++
id = "01M8MZA9XARRYWDV01KSC6Q3A3"
title = "grimble check: reject broadest-spelling grants, hidden text, over-broad host patterns (audit-16 F6-F10)"
type = "security"
category = "done"
outcome = "done"
priority = "high"
points = 2
reporter = "lognd"
created = "2026-11-30T00:57:41Z"
updated = "2026-11-30T09:57:15Z"
labels = ["no-story"]

[[acceptance]]
text = "Given a grouping atom, hostless network grant, open host without expiry, misspelt ceiling, over-broad host wildcard or hidden text when grimble check runs then each is an error"
bound = true
+++

Hardening of the grimble surface found by audit 16. No story: internal security hardening with no user-facing feature.
