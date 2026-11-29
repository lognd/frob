+++
id = "01M8M95C441MQ0A72AN3J8J4GK"
title = "pid_alive treats every non-Linux pid as alive, so stale check/land locks never reclaim"
type = "bug"
category = "todo"
priority = "high"
points = 3
reporter = "lognd"
created = "2026-11-29T18:30:31Z"
updated = "2026-11-29T19:03:19Z"
labels = ["no-story"]
+++

crates/gob-exec/src/liveness.rs; probe with OpenProcess on Windows and kill(pid,0) on unix. (no parent story: found by the 2026-11 release audit; see audit reports.)
