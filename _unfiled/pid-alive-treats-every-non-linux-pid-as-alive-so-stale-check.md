+++
id = "01M8M95C441MQ0A72AN3J8J4GK"
title = "pid_alive treats every non-Linux pid as alive, so stale check/land locks never reclaim"
type = "bug"
category = "done"
outcome = "done"
priority = "high"
points = 3
reporter = "lognd"
created = "2026-11-29T18:30:31Z"
updated = "2026-11-30T06:21:26Z"
labels = ["no-story"]

[[acceptance]]
text = "Given a lock held by a dead pid on Windows or non-Linux unix when it is checked then the process is seen as dead and the stale lock reclaims"
bound = true
+++

crates/gob-exec/src/liveness.rs; probe with OpenProcess on Windows and kill(pid,0) on unix. (no parent story: found by the 2026-11 release audit; see audit reports.)
