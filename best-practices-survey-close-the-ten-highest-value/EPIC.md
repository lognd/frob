+++
id = "01MA2YS9EW765XG9NXNDTXZY7J"
title = "Best-practices survey: close the ten highest-value enforcement gaps and the docs-claim-more-than-checks gaps"
type = "epic"
category = "todo"
priority = "medium"
reporter = "lognd"
created = "2026-12-17T21:33:28Z"
updated = "2026-12-25T14:45:39Z"

[[acceptance]]
text = "Each of the ten ranked gaps in survey section 6 is implemented with a rule and a test, or dropped with a recorded reason"
bound = false

[[acceptance]]
text = "Section 5 and 8 claims-versus-checks mismatches are fixed in docs or code"
bound = false

[[acceptance]]
text = "The survey page is on dev-next before any criterion that names one of its sections is judged"
bound = false
+++

The survey (branch design/best-practices-survey, commit ded1a48be5) is on no published branch; it is brought to docs/scratch/DTXZY7J-survey/ first.

Why this text is new: Both criteria point into sections of a survey that is not on origin/dev-next, and neither its branch design/best-practices-survey nor commit ded1a48be5 is in the clone. A builder cannot read sections 5, 6 and 8. Decided in docs/design/shared/open-points-2026-12/05-tickets.md. The old text stands in the history of this ticket.
