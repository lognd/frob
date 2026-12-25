+++
id = "01M7EXQZZ5QGF8B2ZBP0KWVKBA"
title = "LOG001: a knob that lists the CLI output functions"
type = "task"
category = "todo"
priority = "medium"
points = 3
parent = "01MA2PTDJ3SZXGSGV2DD5XG0P9"
reporter = "lognd"
created = "2026-11-15T06:19:05Z"
updated = "2026-12-25T14:41:41Z"
labels = ["no-story"]

[[acceptance]]
text = "A declared output function is not flagged"
bound = false
+++

A list under `[rules.LOG001]` with `because`, instead of per-place exceptions (defer no longer exists).

Why this text is new: FL22 removes defer; D56 says where a rule's lists stand. Decided in FL22, D56 (docs/design/shared/open-points-2026-12/04-frob.md#fl22; docs/design/shared/open-points-2026-12/03-language.md#d56). The old text stands in the history of this ticket.
