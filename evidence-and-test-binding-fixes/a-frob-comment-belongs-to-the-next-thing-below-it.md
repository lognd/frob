+++
id = "01M1T07NYVYZPAAWEN5KHAA6D2"
title = "A `frob:` comment belongs to the next thing below it"
type = "task"
flavour = "ux"
category = "todo"
priority = "low"
points = 2
parent = "01MAGAR3ZBT5YTTR9D02X288FF"
reporter = "human"
created = "2026-09-06T00:00:00Z"
updated = "2026-12-25T14:46:40Z"
aliases = ["T-4059"]
labels = ["v1-cluster:C4a", "triage:accepted", "no-story"]
scope = ["src/frob/graph/dsl.py"]

[[acceptance]]
text = "Code between the comment and the thing is an Error at the comment"
bound = false

[[acceptance]]
text = "A `frob:tests` above something that is no test is reported when the file is read"
bound = false
+++

Between the comment and the thing only comments, attributes and blank lines may stand. A `frob:tests` that points the wrong way is reported when it is read, not later as a missing test.

Why this text is new: Decided on 25 December 2026. Decided in docs/design/shared/open-points-2026-12/05-tickets.md. The old text stands in the history of this ticket.
