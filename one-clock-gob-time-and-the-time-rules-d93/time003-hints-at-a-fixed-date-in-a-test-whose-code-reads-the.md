+++
id = "01M44R5WJRXFM7RP45R24CQJDM"
title = "TIME003 hints at a fixed date in a test whose code reads the clock"
type = "task"
category = "todo"
priority = "low"
points = 5
parent = "01M44R5D47XBH3E2N3B8FNMT9F"
reporter = "lognd"
created = "2026-10-05T00:42:19Z"
updated = "2026-12-25T14:41:58Z"
persona = "a developer writing tests"
capability = "be warned when a test date literal meets wall clock code"
outcome_text = "time dependent tests do not rot silently"

[[acceptance]]
text = "A fixture with a future date and a `today()` behind it gives the hint"
bound = false

[[acceptance]]
text = "Relative dates and a clock that is handed in give none"
bound = false

[[acceptance]]
text = "`frob check` does not fail because of it"
bound = false
+++

A test holds a calendar date, and code that it reaches reads the clock without a clock being handed in. That is a hint (D54); where the reach cannot be decided it says nothing. It may become a report after the draw of 40 places.

Why this text is new: D54: a date beside a clock is a likeness, no proof that the two meet. Decided in D17,D54 (docs/design/grimble/review-2026-12/01-decisions.md#d17; docs/design/shared/open-points-2026-12/03-language.md#d54). The old text stands in the history of this ticket.
