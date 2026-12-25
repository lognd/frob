+++
id = "01MAN778G2W079WM4DEXXPKGAT"
title = "An incident's regression test shows which model statement it proves"
type = "task"
category = "todo"
priority = "medium"
points = 2
parent = "01MA2YSA6PYY0V0R1XPFAEP0MK"
reporter = "lognd"
created = "2026-12-24T23:47:14Z"
updated = "2026-12-25T14:48:31Z"
idempotency_key = "review-2026-12-N26"
labels = ["no-story"]
scope = ["crates/frob/**", "crates/frob-evidence/**"]

[[acceptance]]
text = "`frob ticket show` prints `proves NAME (from the model)` or the hint"
bound = false

[[acceptance]]
text = "Closing an incident gets no new required field"
bound = false
+++

An incident ticket has at least one regression test, read from git or typed (FL29); evidence-classes.md says so for the typed one (docs/design/frob/evidence-classes.md:198-203). If that test stands behind a `verified_by`, print the statement. If not, print one hint. Ask for nothing. Decision text with a snippet: docs/design/grimble/review-2026-12/01-decisions.md (D29). No story: a slice of the language design.

Why this text is new: FL29: tests are read from git, a typed line is the exception. Decided in FL29 (docs/design/shared/open-points-2026-12/04-frob.md#fl29). The old text stands in the history of this ticket.
