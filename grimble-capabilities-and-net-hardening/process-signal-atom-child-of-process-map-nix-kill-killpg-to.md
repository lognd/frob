+++
id = "01MA43EM037C8YPHP2HZKTSA48"
title = "process.signal atom (child of process): map nix kill/killpg to it instead of process.spawn"
type = "task"
category = "todo"
priority = "medium"
points = 3
parent = "01MA2PTDJ3SZXGSGV2DD5XG0P9"
reporter = "lognd"
created = "2026-12-18T08:14:15Z"
updated = "2026-12-23T08:06:36Z"
labels = ["standalone"]

[[acceptance]]
text = "core-effects has a process.signal atom under process; nix kill and killpg map to it; grants for liveness.rs and runner.rs cover it"
bound = false
+++

Standalone: follow-up from the independent caps review
