+++
id = "01MB9EG6RZ4EX5PJ9XGXQ99DKM"
title = "History substrate for smell rules: git reader, filters, ticket grouping, rename map, shallow detection, bitset cache, [history] config"
type = "task"
category = "todo"
priority = "medium"
points = 3
reporter = "lognd"
created = "2027-01-01T20:19:16Z"
updated = "2027-01-02T03:29:47Z"
idempotency_key = "plan-T1"
labels = ["no-story", "standalone"]

[[acceptance]]
text = "Given fixture repos (bulk, release, rename, cherry-pick, shallow), when the substrate reads them, then bulk and release commits are filtered, renames are followed, cherry-picks are not double counted and a shallow clone is detected."
bound = false

[[acceptance]]
text = "Given the same repository, when read cold and warm, then the output is identical."
bound = false

[[acceptance]]
text = "Given a 100k-commit synthetic repository, when read cold, then it completes in under 2 s."
bound = false
+++

Build the shared history substrate (gob-git) used by HIST001-004, R7, hotspots and the J15 line. Knobs: window, base, group, max_files, max_nodes, exclude, skip_subjects, fix_scopes_ignored.

## Start here

Read [docs/design/shared/smell-litmus-research.md](docs/design/shared/smell-litmus-research.md) section 3.0 and plan row T1 (section 8). Follow its file list and acceptance; this ticket is one row of that plan.


Standalone: planned by smell-litmus-research.md
