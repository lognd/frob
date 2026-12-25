+++
id = "01MAN76N6JSYMW380WY29SBPRD"
title = "Repair the grimble design pages that contradict each other"
type = "task"
category = "todo"
priority = "medium"
points = 5
parent = "01MAFWTH0FNE3NX3XFQWAMZ1SC"
reporter = "lognd"
created = "2026-12-24T23:46:54Z"
updated = "2026-12-25T03:33:35Z"
idempotency_key = "review-2026-12-N02"
labels = ["no-story"]
scope = ["docs/design/grimble/**", "design/usecases/**"]

[[links]]
kind = "blocks"
target = "01MAN76Q831WS83T6ERGAEYPR2"

[[acceptance]]
text = "Every row marked N02 that names no decision and no other ticket is done, and its old text is gone from the page"
bound = false

[[acceptance]]
text = "Each row that was left is named in a comment on the ticket that will do it"
bound = false

[[acceptance]]
text = "The docs rules report nothing new"
bound = false
+++

07-repairs.md lists each place where two pages say different things or a page still shows a ruled-out form. Most rows need no decision and are done here. A row that names a decision (D...) or another ticket is done there: leave it. No story: a slice of the language design.
