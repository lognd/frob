+++
id = "01M4CTDVKQVPSY0SF4XTNT2Q1E"
title = "Audit 2026-10-07: structural fixes for land cost, build cost and adoption readiness"
type = "epic"
category = "todo"
priority = "high"
reporter = "lognd"
created = "2026-10-08T03:55:32Z"
updated = "2026-12-25T14:47:54Z"

[[acceptance]]
text = "Given the audit tickets, when the epic closes, then every HIGH and MEDIUM finding is fixed or dropped with a reason"
bound = false
+++

Findings in notes/review/audit-2026-10-07.md (deleted since; git show 38d21afff0d has it) (1 HIGH, 18 MEDIUM, 14 LOW). Outcome: a red full run has an owner, a deadline and a limit, a land re-check costs seconds not minutes, product builds stop pulling gix under the model crates, config and repository are opened once per command, CI stops duplicating work. Owner goal 2026-10-07: the repository usable for another project soon.

Why this text is new: 'lands no longer go onto a red base' is answered the other way by FL7: landing goes on, with an owner, a deadline and a limit. The cited note notes/review/audit-2026-10-07.md is no longer on origin/dev-next. Decided in docs/design/shared/open-points-2026-12/05-tickets.md. The old text stands in the history of this ticket.
