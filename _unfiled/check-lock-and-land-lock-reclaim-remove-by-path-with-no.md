+++
id = "01M8NH6JFJKK0WCQ7D0M6PDBFT"
title = "check lock and land lock reclaim remove by path with no identity re-check"
type = "bug"
category = "done"
outcome = "done"
priority = "medium"
points = 2
reporter = "lognd"
created = "2026-11-30T06:10:13Z"
updated = "2026-11-30T10:15:33Z"

[[acceptance]]
text = "A stale-lock reclaim in check and in land keeps a live lock that replaced the stale record"
bound = true
+++

frob-check concurrent.rs discard_stale_lock and frob-land lock.rs replace_lock can delete a lock another process just acquired (two holders); off Unix replace_lock has no same-file check at all.
