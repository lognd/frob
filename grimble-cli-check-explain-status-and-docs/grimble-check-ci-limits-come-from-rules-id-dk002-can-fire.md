+++
id = "01M7EXW4PYJBEFCRK06K9MYF4Z"
title = "grimble-check: CI limits come from [rules.ID]; DK002 can fire"
type = "task"
category = "todo"
priority = "medium"
points = 3
parent = "01MAGAR0M8AB7HZV8EJHJJ1EHH"
reporter = "lognd"
created = "2026-11-15T06:21:20Z"
updated = "2026-12-25T14:46:39Z"
labels = ["no-story"]

[[acceptance]]
text = "`max_timeout` set there changes the finding, DK002 fires in a fixture, and the page states the code default"
bound = false
+++

No `[ci]` table: limits are knobs under `[rules.ID]`.

Why this text is new: D56: numbers of shipped rules stand in [rules.ID] under the knob name. Decided in D56 (docs/design/shared/open-points-2026-12/03-language.md#d56). The old text stands in the history of this ticket.
