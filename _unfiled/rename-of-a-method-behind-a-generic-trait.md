+++
id = "01MAKA8Z01HSP32JCKCXQ7T7YH"
title = "Rename of a method behind a generic trait"
type = "task"
category = "todo"
priority = "medium"
points = 5
reporter = "lognd"
created = "2026-12-24T06:02:06Z"
updated = "2026-12-25T14:48:27Z"
labels = ["standalone"]

[[acceptance]]
text = "frob refactor rename accepts generic and impl-qualified symrefs (e.g. impl Trait for T methods), with tests and docs"
bound = false

[[acceptance]]
text = "Renaming `path::W[Tr<u8>].go` to `run` where W also has `impl Tr<u16>` gives `W[Tr<u8>].run`, or is refused with E-RENAME-QUALIFIED; one test and one line in refactoring.md with a generic trait"
bound = false
+++

Follow-up to the frob refactor rename first slice on dev-next (df3ee396d60); see docs/design/shared/refactoring.md.

Standalone: refactor rename first slice follow-up (refactoring.md status, commit df3ee396d60); no refactoring epic exists

Why this text is new: Built except for this case. Decided in docs/design/shared/open-points-2026-12/05-tickets.md. The old text stands in the history of this ticket.
