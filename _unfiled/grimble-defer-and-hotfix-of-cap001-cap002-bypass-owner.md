+++
id = "01M8MRTCNNMQX8XJKW2JPWCPHW"
title = "grimble: defer and hotfix of CAP001/CAP002 bypass owner, horizon and the repeated-key and kind-test checks"
type = "bug"
category = "todo"
priority = "high"
points = 3
reporter = "lognd"
created = "2026-11-29T23:04:08Z"
updated = "2026-11-29T23:04:08Z"
labels = ["no-story"]

[[acceptance]]
text = "Given a defer or hotfix of CAP001 without owner= or past the horizon, when the model is checked, then MDL013 fires; given a repeated key or a kind test node owning a production glob, then MDL013 or MDL008 fires."
bound = false
+++

A defer or hotfix of a CAP rule needed no owner and was exempt from accept_max_days; repeated keys in an exception clause passed; a kind test node could own production globs. No story: grimble re-audit finding fix.
