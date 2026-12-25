+++
id = "01M7EXSBHBB6H9BJCHG3DXT5FD"
title = "gob-check: generic SARIF stage without id_map (ext.<tool>.<ruleId>)"
type = "task"
category = "todo"
priority = "medium"
points = 3
parent = "01MA2PTBG4GWBS2AMWM0FKXJZT"
reporter = "lognd"
created = "2026-11-15T06:19:49Z"
updated = "2026-12-25T14:42:14Z"
idempotency_key = "static-research-k1"
labels = ["no-story"]

[[acceptance]]
text = "A fixture SARIF without id_map yields ext findings"
bound = false

[[acceptance]]
text = "A configured id_map entry wins"
bound = false
+++

Unmapped results become ext.<tool>.<ruleId> Errors, with no severity from SARIF level and no dismiss; off via [rules.ID] enabled = false with because. The tool still needs its planted-mistake example.

Why this text is new: No severities; rule dismiss goes; TOOL001 rules apply. Decided in D17, FL20, D56 (docs/design/grimble/review-2026-12/01-decisions.md#d17; docs/design/shared/open-points-2026-12/04-frob.md#fl20; docs/design/shared/open-points-2026-12/03-language.md#d56). The old text stands in the history of this ticket.
