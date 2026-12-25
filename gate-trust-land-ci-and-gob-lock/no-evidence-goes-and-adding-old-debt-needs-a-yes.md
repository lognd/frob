+++
id = "01M9NEQQPG1Q5EFZV5TH4C0KCZ"
title = "`--no-evidence` goes, and adding old debt needs a yes"
type = "bug"
category = "todo"
priority = "high"
points = 3
parent = "01M9NEN4NMB1D1AH928HNZNW45"
reporter = "lognd"
created = "2026-12-12T15:42:51Z"
updated = "2026-12-25T14:49:03Z"
persona = "repository owner"
capability = "be asked before a rule's standing findings are muted or a ticket lands without evidence"
outcome_text = "the two cheapest ways around the check and the done guard need a person"
idempotency_key = "rules-gate-w1-t7"
scope = ["crates/gob-rules/src/baseline.rs", "crates/frob/src/baseline_cmd.rs", "crates/frob-check/src/baseline*", "crates/frob-land/src/verb.rs"]

[[links]]
kind = "blocked-by"
target = "01MAPTA22WXCVVB10TWETW1G9M"

[[acceptance]]
text = "`frob land K --no-evidence` answers as printed in FL29"
bound = false

[[acceptance]]
text = "A table in the baseline that the base does not have needs its yes, also when it was typed by hand"
bound = false

[[acceptance]]
text = "No message offers either of the two"
bound = false
+++

The two cheapest ways around the check. `--no-evidence` leaves `land` and `ticket close`; `baseline adopt` adds lines only with a yes for `baseline:TOOL.RULE.TICKET`, whoever types it. The tests for a terminal or an agent's mark go, because an agent may be the reviewer. Lands after F39 (~ETW1G9M).

Why this text is new: FL22 and FL29. Decided in FL21, FL22 (docs/design/shared/open-points-2026-12/04-frob.md#fl21, #fl22). The old text stands in the history of this ticket.
