+++
id = "01MB934977JCGM0PQD1J6G12DY"
title = "Tutorial topic: frob tutorial coord (coord status)"
type = "task"
category = "todo"
priority = "medium"
points = 2
reporter = "lognd"
created = "2027-01-01T17:00:31Z"
updated = "2027-01-01T17:00:31Z"
labels = ["no-story", "standalone"]

[[acceptance]]
text = "Given a repository with frob.toml and no running full check, When an agent runs frob tutorial coord and the example, Then it learns the verb only reads, prints no live full checks and exits 0"
bound = false
+++

## Start here

Add docs/tutorial/frob/coord.md (and its embedded mirror), register it in tutorial_cmd.rs, both menus and MANIFEST.toml. Read crates/frob/src/coord_cmd.rs first.

Standalone: tutorial coverage gap for frob coord noted by the independent reviewer
