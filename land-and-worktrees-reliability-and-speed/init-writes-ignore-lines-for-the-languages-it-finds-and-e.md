+++
id = "01M9NNEMJ9QFJS457QGK8CTQ71"
title = "`init` writes ignore lines for the languages it finds, and E-LAND-DIRTY prints the missing line"
type = "bug"
category = "todo"
priority = "medium"
points = 2
parent = "01MAGAR1Q8HHMK4RHBMC5F8954"
reporter = "lognd"
created = "2026-12-12T17:40:14Z"
updated = "2026-12-25T14:46:38Z"

[[acceptance]]
text = "A new Python project gets the lines for `__pycache__` and `.venv`; a line that is there is not doubled"
bound = false

[[acceptance]]
text = "E-LAND-DIRTY names the files and the ignore line for each"
bound = false
+++

The message never says "add everything".

Why this text is new: Decided on 25 December 2026. Decided in docs/design/shared/open-points-2026-12/05-tickets.md. The old text stands in the history of this ticket.
