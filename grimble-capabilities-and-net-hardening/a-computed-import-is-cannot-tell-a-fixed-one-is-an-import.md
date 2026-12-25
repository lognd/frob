+++
id = "01M9NBA8GS6Q0TETE3AEWYEFHB"
title = 'A computed import is "cannot tell", a fixed one is an import'
type = "bug"
category = "todo"
priority = "medium"
points = 5
parent = "01MA2PTDJ3SZXGSGV2DD5XG0P9"
reporter = "lognd"
created = "2026-12-12T14:43:05Z"
updated = "2026-12-25T14:45:48Z"
persona = "a repo owner relying on grimble to deny undeclared effects"
capability = "grimble resolves effects through dynamic import"
outcome_text = "await import('fs') then writeFileSync is a denied use or Unresolved"

[[acceptance]]
text = "The three import lines of the output in D63 are a test"
bound = false

[[acceptance]]
text = "`runpy`, `spec_from_file_location`, `Worker` and `fork` are judged the same way"
bound = false

[[acceptance]]
text = "A name that begins with `data:`, `blob:`, `http:` or `https:` is `code.eval`, also as a fixed text"
bound = false

[[acceptance]]
text = "A fixed text that leads to no tracked file and to no package of a manifest is Unresolved"
bound = false

[[acceptance]]
text = "`import('fs')` counts as use of `fs`"
bound = false

[[acceptance]]
text = "`import.meta.glob`, a `link` of kind `plugin` and `accept opaque-value` are ways out"
bound = false

[[acceptance]]
text = "GUAR011 compares a known front with what the image holds"
bound = false
+++

`import(x)`, `require(x)` and `importlib.import_module(x)`: a fixed text is an import; a fixed folder with a fixed ending is an import of every file that fits; everything else is one `opaque-value`, no longer a certain `code.eval`. See D63.

Why this text is new: D63. Decided in docs/design/shared/open-points-2026-12/05-tickets.md. The old text stands in the history of this ticket.
