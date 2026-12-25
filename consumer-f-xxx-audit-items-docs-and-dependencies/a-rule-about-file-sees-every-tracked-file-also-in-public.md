+++
id = "01M1T07NZC7AR72KWPFS24T511"
title = "A rule about `File` sees every tracked file, also in `public/`"
type = "security"
category = "todo"
priority = "low"
points = 2
parent = "01M1T07NZ7QPBX3WD3ZVWSJX8H"
reporter = "agent"
created = "2026-09-06T00:00:00Z"
updated = "2026-12-25T14:49:07Z"
aliases = ["T-4076"]
labels = ["v1-cluster:B4", "triage:accepted"]
scope = ["src/frob/gates/_refs_schema.py"]

[[links]]
kind = "blocked-by"
target = "01M1T07NW8K8QP6PXTM4RBRQHB"

[[links]]
kind = "blocked-by"
target = "01MAPTA5HNWHP5M4QYD5B25CD6"

[[acceptance]]
text = "The rule of the text finds a file in `public/` that the project did not name"
bound = false

[[acceptance]]
text = "A file that is not tracked is seen only when the rule asks for `tracked = false`"
bound = false
+++

So that a project can say which files may be served: `for f: File where f.path ~ "public/**" forbid not f.path ~ ...`. Needs L12 (~5B25CD6).

Why this text is new: Small point 2 of page 04. Decided in small point 2 of docs/design/shared/open-points-2026-12/04-frob.md#small. The old text stands in the history of this ticket.
