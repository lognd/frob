+++
id = "01M8M95CFGE93NDR60FPATX686"
title = "frob check overflows the stack on a junction to a parent directory"
type = "bug"
category = "done"
outcome = "done"
priority = "high"
points = 3
reporter = "lognd"
created = "2026-11-29T18:30:31Z"
updated = "2026-11-30T06:25:36Z"
labels = ["no-story"]

[[acceptance]]
text = "Given a junction or symlink to a parent directory when the coverage scan walks the tree then it does not follow the link and does not overflow the stack"
bound = true
+++

exit 0xC00000FD on Windows; find the recursing traversal; also leaves a stale lock. (no parent story: found by the 2026-11 release audit; see audit reports.)
