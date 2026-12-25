+++
id = "01M8MZAQPR0EHVHTH7HHGGY94N"
title = "grimble explain makes effective authority readable"
type = "task"
category = "todo"
priority = "medium"
points = 2
parent = "01MAGAR0M8AB7HZV8EJHJJ1EHH"
reporter = "lognd"
created = "2026-11-30T00:57:55Z"
updated = "2026-12-25T14:46:19Z"
labels = ["no-story"]

[[acceptance]]
text = "On an allowed call reached through an alias and two policies, the output names each with file and line"
bound = false
+++

`grimble explain PLACE` prints the permission, every `use`, `extend`, alias and policy it came through, also for an allowed call. No separate design decision is needed.

Why this text is new: Small point 2 decided how authority is presented. Decided in small point 2 of docs/design/shared/open-points-2026-12/03-language.md#small. The old text stands in the history of this ticket.
