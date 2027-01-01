+++
id = "01MB99PBY3RCXY6YXMTWCB48ZT"
title = "Split the pure decision from the effect in five COH002 units"
type = "chore"
category = "todo"
priority = "medium"
points = 2
reporter = "lognd"
created = "2027-01-01T18:55:14Z"
updated = "2027-01-01T18:55:14Z"
labels = ["no-story", "standalone"]
+++

## Start here

ensure_plain_dir (frob-evidence import_v1), restore (frob-release cut), clone_id (frob-worktree claim_record), isolate_build_dir (frob-worktree work), run_coverage (frob-evidence coverage).

Given a unit that branches on a computed result and performs an effect in the branch
When the decision moves to a pure classifier and the caller acts on it
Then COH002 no longer fires on the unit and behaviour is unchanged

Standalone: COH002 burn-down has no parent story
