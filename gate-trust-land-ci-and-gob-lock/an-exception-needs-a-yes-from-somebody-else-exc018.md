+++
id = "01M9NEQAMZD198KTHS80VJVA3Z"
title = "An exception needs a yes from somebody else (EXC018)"
type = "task"
category = "todo"
priority = "high"
points = 8
parent = "01M9NEN4NMB1D1AH928HNZNW45"
reporter = "lognd"
created = "2026-12-12T15:42:38Z"
updated = "2026-12-25T14:48:53Z"
persona = "the repository owner"
capability = "know that no finding was silenced by the agent that caused it"
outcome_text = "fixing the code is cheaper for an agent than suppressing the finding"
idempotency_key = "rules-gate-w1-t6"
labels = ["no-story"]
scope = ["crates/frob-obligations/**", "crates/frob-check/src/exception_growth.rs"]

[[links]]
kind = "blocked-by"
target = "01MAPT96VKWFTN754M6AVBJXE0"

[[acceptance]]
text = "A new `accept` or `exempt` without a yes is EXC018 with the command that asks for it"
bound = false

[[acceptance]]
text = "A later change of the code below asks nothing again; a later end does"
bound = false

[[acceptance]]
text = "As long as the base lists no reviewer it is one line with the number, and nothing waits"
bound = false
+++

EXC018 is switched on after `frob approve accept:PLACE:RULE --review` works (F08 (~AVBJXE0)). Until then every run prints how many exceptions nobody else has seen.

Why this text is new: Small point 16 of page 04: first the way to say yes, then the duty. Decided in FL21, FL22, FL19, D54 (docs/design/shared/open-points-2026-12/04-frob.md#fl21, #fl22, #fl19; docs/design/shared/open-points-2026-12/03-language.md#d54). The old text stands in the history of this ticket.
