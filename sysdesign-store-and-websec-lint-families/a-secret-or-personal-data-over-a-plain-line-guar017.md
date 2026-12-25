+++
id = "01M3AXSD8SS01FYJMKFFWRW85A"
title = "A secret or personal data over a plain line (GUAR017)"
type = "task"
category = "todo"
priority = "low"
points = 2
parent = "01M3AXSD8RPMPFSYCWPM0XQY5G"
reporter = "agent"
created = "2026-09-25T00:00:00Z"
updated = "2026-12-25T14:46:00Z"
aliases = ["T-6425"]
labels = ["v1-cluster:B1", "area:grimble", "triage:accepted", "milestone:0.538.0", "no-story"]
scope = ["src/frob/sysdesign/_lb.py", "tests/fixtures/sysdesign/sysdesign107/**"]

[[links]]
kind = "blocked-by"
target = "01M3AXSDAJ8YB45QEY8G9Z8DWV"

[[links]]
kind = "blocked-by"
target = "01M3AXSDB73R2KVGH468Z79R41"

[[acceptance]]
text = "`PERMISSIVE` and `DISABLE` fire for `Pii` and `Secret`, for the whole node and for one port"
bound = false

[[acceptance]]
text = "`STRICT` and a flow with a lower label are silent, and so is a file without such a document"
bound = false

[[acceptance]]
text = "A document without `mode`, or a template, is `cannot tell`, because then the mesh decides"
bound = false

[[acceptance]]
text = "`exempt` works when the network below encrypts"
bound = false
+++

The rule GUAR017 of page 03, word for word. It compares the label of a flow with the mesh file that the receiving node names in `config`.

Why this text is new: Small point 11 of page 03. Decided in D51, D54, D57 (docs/design/shared/open-points-2026-12/03-language.md#d51, #d54, #d57). The old text stands in the history of this ticket.
