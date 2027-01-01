+++
id = "01MB7YCZ9QB29DZXMAPB5QDV8X"
title = "Tutorial topic: frob mirror (show, list, alias, recreate)"
type = "task"
category = "todo"
priority = "medium"
points = 2
reporter = "lognd"
created = "2027-01-01T06:18:38Z"
updated = "2027-01-01T06:18:38Z"
labels = ["standalone"]
scope = ["docs/tutorial/frob/**"]

[[acceptance]]
text = "Given a scratch repo with a ticket, When the mirror tutorial topic runs, Then mirror show, list and alias run, recreate fails closed with E-MIRROR-NEEDS-HUMAN, and the tutorial test passes"
bound = false
+++

## Start here
Add docs/tutorial/frob/mirror.md, register it in tutorial_cmd.rs and menu.md, add the MANIFEST row and the embedded copy, following the claim and cycle topic commits.

Standalone: tutorial coverage of the mirror verb family
