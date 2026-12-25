+++
id = "01M9PV61AVNF5CKV0W06N5T3SV"
title = "grimble rule new scaffolds a rule that loads and passes rule test"
type = "bug"
category = "todo"
priority = "medium"
points = 2
parent = "01MAGAR0M8AB7HZV8EJHJJ1EHH"
reporter = "lognd"
created = "2026-12-13T04:39:38Z"
updated = "2026-12-25T14:44:05Z"

[[acceptance]]
text = "`rule new` then `rule test` passes, and `check --only ID` on a broken file names the load error"
bound = false
+++

The scaffold is in the new form (`catalog`, `for`, `forbid`, `report`, a fire and a clean example); `check` runs project rules, and a file that does not load says so.

Why this text is new: D49 replaces the scaffolded form; D56 decides check runs project rules. Decided in D49, D51, D56 (docs/design/shared/open-points-2026-12/03-language.md#d49, #d51, #d56). The old text stands in the history of this ticket.
