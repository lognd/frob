+++
id = "01M8M95CTPP0NA4GAYKSKFXSKM"
title = "merge train evicts tickets whose worktree is under HOME (stores ~ display form)"
type = "bug"
category = "done"
outcome = "done"
priority = "high"
points = 3
reporter = "lognd"
created = "2026-11-29T18:30:32Z"
updated = "2026-11-30T06:10:03Z"
labels = ["no-story"]

[[acceptance]]
text = "Given a worktree under the home folder when the merge train queues it then the stored path is the real path, not the home-folded display form"
bound = true
+++

crates/frob-land/src/train.rs:1145 stores Shown form; read back at :336 and :1000 as a path. (no parent story: found by the 2026-11 release audit; see audit reports.)
