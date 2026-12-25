+++
id = "01MA2Z1VWWPXNES0YNQZYX1J76"
title = "Remove frob check --ticket-scope (inert on siblings); --base stays"
type = "task"
category = "todo"
priority = "medium"
points = 3
parent = "01MAFZ4E1R8GHF1WN3K9WVJV9T"
reporter = "lognd"
created = "2026-12-17T21:38:09Z"
updated = "2026-12-25T14:48:49Z"
labels = ["blocked-on-owner"]

[[acceptance]]
text = "The flag is gone and --base changes what the siblings compare against"
bound = false
+++

`check --base REF` stays and means the same in all three programs. Remove --ticket-scope from frob check and the sibling contract.

Why this text is new: FL23 keeps --base on check; FL19 has grimble and crunk compare against it. Decided in FL23, FL19 (docs/design/shared/open-points-2026-12/04-frob.md#fl23, #fl19). The old text stands in the history of this ticket.
