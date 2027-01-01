+++
id = "01MB8Q9MRYMNM2PYNKHWPVPACA"
title = "Tutorial topic: frob explain prints a rule, error code or verb page offline"
type = "task"
category = "todo"
priority = "medium"
points = 2
reporter = "lognd"
created = "2027-01-01T13:33:43Z"
updated = "2027-01-01T13:33:43Z"
labels = ["no-story", "standalone"]
scope = ["docs/tutorial/frob/explain.md", "crates/frob/embedded/docs/tutorial/frob/explain.md", "docs/tutorial/frob/menu.md", "crates/frob/embedded/docs/tutorial/frob/menu.md", "docs/tutorial/MANIFEST.toml", "crates/frob/src/tutorial_cmd.rs", "docs/README.md", "changelog.d/**"]

[[acceptance]]
text = "Given a reader of frob tutorial, when they run frob tutorial explain, then the page shows how to read a rule, error code or verb page offline and what an unknown id does"
bound = false
+++

## Start here
Copy the shape of docs/tutorial/frob/symbol.md (commit 629c473cc269); check each claim against the real binary.

Standalone: tutorial topic for an uncovered verb, no parent epic
