+++
id = "01MA65B2QD3B62ZS9T48G38618"
title = "A shared CARGO_TARGET_DIR bakes another worktree's manifest directory into a build"
type = "task"
category = "todo"
priority = "medium"
points = 2
parent = "01MAGAR8JEG92DY51CMKSAEPVH"
reporter = "lognd"
created = "2026-12-19T03:25:45Z"
updated = "2026-12-25T14:41:08Z"
labels = ["standalone"]

[[acceptance]]
text = "frob work --wait under run_in_background keeps running and reports its real exit; documented; a shared CARGO_TARGET_DIR does not bake another worktree's CARGO_MANIFEST_DIR (repo_root) into a build (lithos 2026-12-19)"
bound = false
+++

Standalone: Owner request 2026-12-19: red base CI blocks only main; friction from lithos log
