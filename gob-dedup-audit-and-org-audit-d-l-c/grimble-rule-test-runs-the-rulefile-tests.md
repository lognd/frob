+++
id = "01M6MJWMRD4JDYQJ7SP312PN61"
title = "grimble rule test runs the RuleFile tests"
type = "task"
category = "todo"
priority = "medium"
points = 3
parent = "01MA2PTBG4GWBS2AMWM0FKXJZT"
reporter = "lognd"
created = "2026-11-05T00:49:07Z"
updated = "2026-12-25T14:42:07Z"

[[acceptance]]
text = "Grimble rule test runs every example of a .grl file and fails on a wrong one"
bound = false
+++

Rule testing moves to grimble rule test (also crunk); it says whether each file loads and runs its examples.

Why this text is new: frob rule test is gone. Decided in D56, FL23 (docs/design/shared/open-points-2026-12/03-language.md#d56; docs/design/shared/open-points-2026-12/04-frob.md#fl23). The old text stands in the history of this ticket.
