+++
id = "01MAPT9MSSAZNEQXW4CG6NPQ56"
title = '`frob next` and `status --view work`: one order, one meaning of "can start"'
type = "story"
category = "todo"
priority = "medium"
points = 5
parent = "01M48Q294B33TB7C0GSATZRGJB"
reporter = "lognd"
created = "2026-12-25T14:39:49Z"
updated = "2026-12-25T14:39:49Z"
idempotency_key = "open-2026-12-F28"
labels = ["no-story", "design:open-points-2026-12"]
scope = ["crates/frob-pm/**", "crates/frob/src/next_cmd.rs", "crates/frob/src/board_cmd.rs", "crates/frob-ledger/**"]

[[links]]
kind = "blocked-by"
target = "01MAPT8YYSBKG4C82DPSVKN680"

[[links]]
kind = "blocked-by"
target = "01MAPT92R8NW192ANAX614SC7T"

[[acceptance]]
text = 'One function answers "can start" for all lists, for `work K` and for the close: in `todo`, every field of `[pm] ready_requires` is there, every blocker is met; in the plan of a cycle a blocker in the same cycle counts as met'
bound = false

[[acceptance]]
text = "The order is the same in `next`, `work --next` and the board; no rank and no saved query exists"
bound = false

[[acceptance]]
text = "The view of FL27 is printed from the same data as its JSON, and every state in it is computed"
bound = false

[[acceptance]]
text = "`--acceptance` with a number says that only a measurement closes it and where the number belongs"
bound = false

[[acceptance]]
text = "A label no ticket has needs `--new-label`; `milestone:`, `area:` and `component:` are refused with the right command"
bound = false

[[acceptance]]
text = "`board show`, `lease list` and `ticket list --for-me` go in this change, because `status --view work` and `next` take their place"
bound = false

[[acceptance]]
text = "A ticket that waits for a dropped one, and an epic whose tickets were all dropped, are lines with the commands to choose from; so is a ticket in `todo` that lacks a field of `[pm] ready_requires` (files, points, criterion, parent), with the command that adds it, the most wanted first"
bound = false

[[acceptance]]
text = "`ticket list --search H-013` also searches the aliases, and the list shows the alias of a ticket that has one"
bound = false

[[acceptance]]
text = "An epic without tickets, a commit on the landing branch that names no ticket, and a green try that nobody lands are lines in `frob next`"
bound = false
+++

What is critical; a due date that has passed or lies within the length of a cycle; priority, its own or that of an open ticket that waits for it; how many wait for it; age. The part of the product is computed from the files in the scope.

Words: can start, --new-label, --view work.

Takes away: `frob board show`, `frob lease list`, `frob next` `--ci`, `frob ticket list` `--product`, `frob ticket new` `--assignee` `--capability` `--class` `--flavour` `--new-scope` `--persona` `--so-that`.

Decided in FL27 (docs/design/shared/open-points-2026-12/04-frob.md#fl27). Order and neighbours: docs/design/shared/open-points-2026-12/05-tickets.md, key F28.

no-story: the story behind it is the decision page; this ticket builds one part of it.
