+++
id = "01M7EXTHSYPCDGP9VN2P28FR5V"
title = "crunk tokens -q prints nothing"
type = "task"
category = "todo"
priority = "medium"
points = 1
parent = "01MA2PTBG4GWBS2AMWM0FKXJZT"
reporter = "lognd"
created = "2026-11-15T06:20:28Z"
updated = "2026-12-25T14:47:04Z"
idempotency_key = "crunkplan-a0fb1c9fa1f6"
labels = ["no-story"]

[[acceptance]]
text = "`crunk tokens -q` on a clean project writes nothing to stdout and exits 0"
bound = false
+++

`crunk tokens -q` still prints the result envelope. Quiet must print nothing.

Files: crates/crunk/src/tokens.rs.

Why this text is new: design/scenes is replaced by drawings and the outline verb is not in the command list (CK2, CK15). Decided in docs/design/shared/open-points-2026-12/01-crunk.md. The old text stands in the history of this ticket.
