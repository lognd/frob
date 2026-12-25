+++
id = "01MA2PT63YTMYQ0PRD3KZ089FY"
title = "Burn down old findings rule by rule"
type = "epic"
category = "todo"
priority = "medium"
reporter = "lognd"
created = "2026-12-17T19:14:08Z"
updated = "2026-12-25T14:46:43Z"
idempotency_key = "e0-epic-E2"

[[acceptance]]
text = "Every listed rule has no baseline line left, or is a hint"
bound = false
+++

There are no severities to raise. Each rule's old findings sit in the baseline as PLACE = N and go down; guessing rules are hints.

Why this text is new: Only Error and Unresolved exist; nothing is elevated. Decided in D17, D54, FL22 (docs/design/grimble/review-2026-12/01-decisions.md#d17; docs/design/shared/open-points-2026-12/03-language.md#d54; docs/design/shared/open-points-2026-12/04-frob.md#fl22). The old text stands in the history of this ticket.
