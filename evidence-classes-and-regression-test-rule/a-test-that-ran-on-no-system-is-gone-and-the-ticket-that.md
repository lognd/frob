+++
id = "01MAPTA2PJNFY87KMTFEW7FRMM"
title = "A test that ran on no system is gone, and the ticket that switched it off stays open"
type = "task"
category = "todo"
priority = "medium"
points = 3
parent = "01MAMTB76B4XGMP317ZCTG18WY"
reporter = "lognd"
created = "2026-12-25T14:40:04Z"
updated = "2026-12-25T14:40:04Z"
idempotency_key = "open-2026-12-F40"
labels = ["no-story", "design:open-points-2026-12"]
scope = ["crates/frob-evidence/**", "crates/frob-tests/**", ".github/workflows/**"]

[[links]]
kind = "blocked-by"
target = "01MAPTA1EYSSZTPB35PJNJ6GVN"

[[acceptance]]
text = "A ticket whose commit switched a test off stays open until it runs again or a waiver has its yes; the same for a single system on which it ran before"
bound = false

[[acceptance]]
text = "Skipped on one system and run on another is only shown; while a list is missing nobody owes anything"
bound = false

[[acceptance]]
text = "A test leaves early only through one shared helper, `skip(reason)`, which fails when CI sets its variable (as `CRUNK_REQUIRE_PLAYWRIGHT` does today). A new `return` before the first assertion counts like a missing assertion"
bound = false
+++

Judged from the complete lists of all systems and the slow lane; comments are never read. DP3S737 becomes this.

Decided in FL29 (docs/design/shared/open-points-2026-12/04-frob.md#fl29). Order and neighbours: docs/design/shared/open-points-2026-12/05-tickets.md, key F40.

no-story: the story behind it is the decision page; this ticket builds one part of it.
