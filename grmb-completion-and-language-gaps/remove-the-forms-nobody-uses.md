+++
id = "01MAN76VDAR02EM75NCR67PVHD"
title = "Remove the forms nobody uses"
type = "task"
category = "todo"
priority = "medium"
points = 5
parent = "01MAFWTH0FNE3NX3XFQWAMZ1SC"
reporter = "lognd"
created = "2026-12-24T23:47:00Z"
updated = "2026-12-25T14:47:23Z"
idempotency_key = "review-2026-12-N07"
labels = ["no-story"]
scope = ["crates/grimble-model/**", "crates/grimble-bind/**", "crates/grimble-check/**", "docs/design/grimble/**"]

[[links]]
kind = "blocks"
target = "01MAN76W5T6TGW981DV4VT5W4B"

[[acceptance]]
text = "Each removed word is MDL000 with the form to write instead"
bound = false

[[acceptance]]
text = "The removed keywords are free as names"
bound = false

[[acceptance]]
text = "In a step with several outcomes a `verified_by` that names none is refused, and the message lists them"
bound = false

[[acceptance]]
text = "The page examples that used them (table in D24) are rewritten"
bound = false
+++

Out: `namespace`, `dimension` (its rows become pack data), the five test-side V-model levels, `boundary ... when "text"`, `verified_by X for PART` and its braces (`for outage` on a double stays), `template` (write `exempt ATOM at SEL owner= because=`), `decision`, `decides`, `supersedes` (write a `system_design` row and a claim). None has a use under design/. `ceiling` and the bare `never` go with N08. Decision text with a snippet: docs/design/grimble/review-2026-12/01-decisions.md (D10, D11, D18, D24). No story: a slice of the language design.

Why this text is new: The line that takes the place of `template` needs an owner. Decided in FL22 (docs/design/shared/open-points-2026-12/04-frob.md#fl22). The old text stands in the history of this ticket.
