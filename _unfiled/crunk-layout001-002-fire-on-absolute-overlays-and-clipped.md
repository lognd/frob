+++
id = "01M8MRGYTJ0JHBV77Q08FDAC8Q"
title = "crunk LAYOUT001/002 fire on absolute overlays and clipped containers; findings sweep is quadratic"
type = "bug"
category = "done"
outcome = "done"
priority = "high"
points = 3
reporter = "lognd"
created = "2026-11-29T22:58:58Z"
updated = "2026-11-30T06:33:04Z"
labels = ["no-story"]

[[acceptance]]
text = "Given an absolute overlay over a sibling, when LAYOUT002 runs, then it is not reported; given a child spilling from an overflow:hidden parent, when LAYOUT001 runs, then it is not reported."
bound = true
+++

LAYOUT001/002 compare out-of-flow (position:absolute/fixed) nodes with parents and siblings and ignore overflow clipping; the parent lookup and sibling pairing are O(n^2). No story: audit-driven bug fix of existing crunk behaviour.
