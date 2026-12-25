+++
id = "01M7EXW578VS2HR1AB6DG9GPXK"
title = "`attr infer` goes: who owns a file stands in the model"
type = "task"
category = "todo"
priority = "medium"
points = 1
parent = "01MAFWTH0FNE3NX3XFQWAMZ1SC"
reporter = "lognd"
created = "2026-11-15T06:21:21Z"
updated = "2026-12-25T14:45:34Z"
labels = ["no-story"]

[[acceptance]]
text = "The key, PACK007 and the paragraphs in `binding-sources.md` 2.3 and `packs-and-plugins.md` are gone"
bound = false

[[acceptance]]
text = "An `owns` line that fits no file is an Error again"
bound = false
+++

Nothing reads the rules of `attr infer`, no model uses it, and it turns an `owns` line that fits nothing from an Error into `cannot tell`.

Why this text is new: Small point 12 of page 03. Decided in D57 (docs/design/shared/open-points-2026-12/03-language.md#d57). The old text stands in the history of this ticket.
