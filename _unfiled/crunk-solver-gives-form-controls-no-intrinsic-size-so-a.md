+++
id = "01M8MM9TAQQCX1EM7S704TF8NH"
title = "crunk solver gives form controls no intrinsic size, so a checkout input overflows its card in Chrome but check passes"
type = "bug"
category = "done"
outcome = "done"
priority = "medium"
points = 3
reporter = "lognd"
created = "2026-11-29T21:45:10Z"
updated = "2026-11-30T06:29:26Z"
labels = ["no-story"]

[[acceptance]]
text = "A text input, select and textarea lay out with browser-default intrinsic size when width is auto"
bound = true

[[acceptance]]
text = "A regression test from the pilot checkout card row fails before and passes after"
bound = true
+++

Pilot finding: text inputs have no intrinsic width in the T1 solver (browsers give ~11.5em), so rows of width:100% fields shrink below what Chrome allows and the overflow is missed by LAYOUT001. (reason no-story: pilot bug fix)
