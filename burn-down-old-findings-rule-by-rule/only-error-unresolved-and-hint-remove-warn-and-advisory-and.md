+++
id = "01M5XETK612GJ5QZZZXBA6CSGY"
title = "Only Error, Unresolved and hint: remove Warn and Advisory and baseline the old findings"
type = "epic"
category = "todo"
priority = "high"
parent = "01MA2PT63YTMYQ0PRD3KZ089FY"
reporter = "lognd"
created = "2026-10-27T01:15:34Z"
updated = "2026-12-25T14:45:08Z"

[[acceptance]]
text = "No severity level remains and every former Warn or Advisory rule is an Error, a hint or off with a reason"
bound = false
+++

Exact rules are Errors with old findings as `PLACE = N`; guessing rules are hints; a release-only rule says `release_only`; no `frob:waive`.

Why this text is new: Guesses become hints, not waivable errors; exceptions are accept and exempt. Decided in D17, D54, D58, FL22 (docs/design/grimble/review-2026-12/01-decisions.md#d17; docs/design/shared/open-points-2026-12/03-language.md#d54, #d58; docs/design/shared/open-points-2026-12/04-frob.md#fl22). The old text stands in the history of this ticket.
