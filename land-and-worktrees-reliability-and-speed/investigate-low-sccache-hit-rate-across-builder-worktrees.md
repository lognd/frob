+++
id = "01MA66WPWMZR9MR5T1GV8R4CDY"
title = "Investigate low sccache hit rate across builder worktrees"
type = "chore"
category = "done"
outcome = "wont-fix"
priority = "medium"
points = 2
parent = "01MAGAR1Q8HHMK4RHBMC5F8954"
reporter = "lognd"
created = "2026-12-19T03:52:52Z"
updated = "2026-12-25T02:36:58Z"
labels = ["standalone"]

[[acceptance]]
text = "cause of the sub-50% sccache hit rate found (per-agent target dirs, absolute paths in keys, non-cacheable crates or cap eviction) and either fixed or documented with measured numbers"
bound = false
+++

Standalone: build-speed check 2026-12-19: sccache hit rate 44.5% at 40 GiB cap
