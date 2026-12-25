+++
id = "01MAKF7T90GM2NM0EHC2NCBBZ7"
title = "refactor move SYMREF: rewrite owns globs and capability grants"
type = "task"
category = "todo"
priority = "medium"
points = 5
reporter = "lognd"
created = "2026-12-24T07:28:52Z"
updated = "2026-12-25T14:42:03Z"
labels = ["standalone"]

[[acceptance]]
text = "Moving a granted symbol plans the rewritten owns and grant lines, and grimble check raises no new finding after apply"
bound = false
+++

A symbol move proposes the new owns and grant text in its plan, written with --apply-plan ID. No lock rows are carried.

Why this text is new: Lock rows are gone; a renamed place asks no new approval. Decided in FL21, FL23 (docs/design/shared/open-points-2026-12/04-frob.md#fl21, #fl23). The old text stands in the history of this ticket.
