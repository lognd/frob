+++
id = "01MAFWTG0Z0TQGK3SN8VW9HXGT"
title = "GRL: one rule form, parity for new and changed rules"
type = "epic"
category = "todo"
priority = "medium"
reporter = "lognd"
created = "2026-12-22T22:09:18Z"
updated = "2026-12-25T14:48:07Z"
idempotency_key = "ledger-hygiene-epic-grl-v2-parity"

[[acceptance]]
text = "PARITY001 is green and no shipped rule uses an old form"
bound = false
+++

One form per D49. New or changed native rules need a GRL form (PARITY001); old gaps are a list that only shrinks; procedural rules say why none. Native rules are not replaced.

Why this text is new: Parity for every old check is no longer required. Decided in D49, D17 (docs/design/shared/open-points-2026-12/03-language.md#d49; docs/design/grimble/review-2026-12/01-decisions.md#d17). The old text stands in the history of this ticket.
