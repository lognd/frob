+++
id = "01M3Z6XVPGS23NYVXDF0BTGRT5"
title = "M2: universal model, grimble foundation, neatness and CI families"
type = "epic"
category = "todo"
priority = "high"
reporter = "lognd"
created = "2026-10-02T21:04:38Z"
updated = "2026-12-25T14:41:39Z"

[[acceptance]]
text = "Given this repository, when grimble check runs standalone and frob check orchestrates it, then CYCLE, SYS and CAP findings appear with Unresolved reported for every partial language and no silent pass"
bound = false

[[acceptance]]
text = "Given a public function with an effects claim, when frob check runs, then the claim is verified, contradicted or reported Unresolved"
bound = false
+++

Milestone 2 per decisions D56-D64: the Unresolved gate fix, gob-ir, the digest scheme and typed lock, gob-check extraction, the grimble cut G01-G19 (notes/review/grimble-review.md), the first ten NEAT rules, the GitHub Actions and Dockerfile adapters with the CI and DK rules, then the remaining D36 deferrals.

Why this text is new: The cited path and its 'Milestone 2' section are gone: shared/build-test-ci.md says the milestone plans live in git history. 'PM enforcement' is answered the other way by FL27 (no plan can fail a check). Decided in docs/design/shared/open-points-2026-12/05-tickets.md. The old text stands in the history of this ticket.
