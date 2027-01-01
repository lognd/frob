+++
id = "01MB8H943F9HW7SQ6AAP61Q10E"
title = "Tutorial topic: frob teach and teach reset"
type = "task"
category = "todo"
priority = "medium"
points = 2
reporter = "lognd"
created = "2027-01-01T11:48:35Z"
updated = "2027-01-01T11:48:35Z"
labels = ["no-story", "standalone"]
scope = ["docs/tutorial/frob/teach.md", "docs/tutorial/frob/menu.md", "docs/tutorial/MANIFEST.toml", "docs/README.md", "crates/frob/embedded/docs/tutorial/frob/*.md", "crates/frob/src/tutorial_cmd.rs", "changelog.d/*.md"]

[[acceptance]]
text = "Given a reader runs frob tutorial teach, When the page prints, Then it explains frob teach reset and resetting one rule, and every example runs in the tutorial test"
bound = false
+++

Add the teach tutorial topic like profile.

## Start here

Copy docs/tutorial/frob/profile.md for shape; source is crates/frob/src/teach_cmd.rs.

Standalone: standalone tutorial page, no story covers tutorial topics
