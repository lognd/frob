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
updated = "2026-12-25T14:44:29Z"
labels = ["standalone"]

[[acceptance]]
text = "A shared target directory does not bake another worktree's repo_root into a build. The `work --wait` half is dropped"
bound = false
+++

Two work trees that share a build folder must not see each other's paths: `env!("CARGO_MANIFEST_DIR")` of the first build stays in the second one. `work --wait` is not built (FL16), so that half of the ticket is gone.

Why this text is new: `work --wait` goes. Decided in FL16 (docs/design/shared/open-points-2026-12/04-frob.md#fl16). The old text stands in the history of this ticket.
