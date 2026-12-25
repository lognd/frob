+++
id = "01M4GRTA9XBJCM2RY98HWZXYC7"
title = "Fast lands: quick checks before landing, all tests after it in batches; red has an owner, a deadline and a limit"
type = "epic"
category = "todo"
priority = "medium"
reporter = "lognd"
created = "2026-10-09T16:44:21Z"
updated = "2026-12-25T14:46:24Z"

[[acceptance]]
text = "The quick checks of FL1 run before the landing; where a workflow does them, nothing is compiled on the PC"
bound = false

[[acceptance]]
text = "After a red full run an ordinary ticket still lands; it waits only in the four cases of `E-LAND-WAITS`"
bound = false
+++

The parent of everything about landing. What is checked before and after a landing says FL1, what a red run does FL7, and what one call of `frob land` does FL30. Links that nobody can follow count as touched and are never skipped. The proof entered on 25 December belonged to the old criteria.

Why this text is new: FL7 (25 December) replaces the rule of 9 October, and the old criteria still asked for the opposite. Decided in FL1, FL7, FL30 (docs/design/shared/throughput-2026-12/01-design.md#fl1, #fl7; docs/design/shared/open-points-2026-12/04-frob.md#fl30). The old text stands in the history of this ticket.
