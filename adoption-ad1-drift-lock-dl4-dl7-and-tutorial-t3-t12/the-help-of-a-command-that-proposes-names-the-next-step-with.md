+++
id = "01MA6MM0RF1G8C339CBD6Q1A36"
title = "The help of a command that proposes names the next step with `--apply-plan ID`"
type = "task"
category = "todo"
priority = "medium"
points = 2
parent = "01MA2PT7PQM98J6R0K2MVTJABQ"
reporter = "lognd"
created = "2026-12-19T07:52:47Z"
updated = "2026-12-25T14:49:01Z"
labels = ["standalone"]

[[links]]
kind = "blocked-by"
target = "01MAPTAJNCX1X63Y5319VB48QF"

[[links]]
kind = "blocked-by"
target = "01MAPTB5J1V0VJTTPERCPFSV1Y"

[[acceptance]]
text = "No command names itself as its next step; the list of exceptions in crates/gob-cli/walk-allowlist.txt loses these lines"
bound = false
+++

Four commands end their help with themselves (`cycle plan`, `ticket doctor`, `shrink`, `outline`). Their next step is the same command with `--apply-plan ID`; its own next step is the command that follows the change. `outline` goes with C25 (~CPFSV1Y). Then the four lines in `walk-allowlist.txt` go. Needs F23 (~9VB48QF).

Why this text is new: FL24: a proposal is applied by its name. Decided in FL23, FL24, CK15 (docs/design/shared/open-points-2026-12/04-frob.md#fl23, #fl24; docs/design/shared/open-points-2026-12/01-crunk.md#ck15). The old text stands in the history of this ticket.
