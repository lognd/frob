+++
id = "01M9NNEMJ9QFJS457QGK8CTQ71"
title = "land E-LAND-DIRTY remedy says add everything while untracked target/ build output is in the dirty list; init never ignores build dirs"
type = "bug"
category = "todo"
priority = "medium"
points = 2
parent = "01MAGAR1Q8HHMK4RHBMC5F8954"
reporter = "lognd"
created = "2026-12-12T17:40:14Z"
updated = "2026-12-23T03:26:49Z"
+++

Rust scratch project: after frob test the worktree has Cargo.lock and target/** untracked; frob land fails E-LAND-DIRTY listing 40+ target/ files with a remedy to stage all and commit, which would commit build output. init writes only a .frob/ ignore. Detect well-known build dirs (target, node_modules, __pycache__, .venv) in the dirty list and say add them to the ignore file, or have init add language-appropriate ignores. Pilot 2026-12g finding 4.
