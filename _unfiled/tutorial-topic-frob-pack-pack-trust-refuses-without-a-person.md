+++
id = "01MB845NZT9313M1C73RR5GRD0"
title = "Tutorial topic frob pack: pack trust refuses without a person"
type = "task"
category = "todo"
priority = "medium"
points = 2
reporter = "lognd"
created = "2027-01-01T07:59:31Z"
updated = "2027-01-01T07:59:31Z"
labels = ["standalone"]
scope = ["docs/tutorial/frob/pack.md", "crates/frob/embedded/docs/tutorial/frob/pack.md"]

[[acceptance]]
text = "Given a repo with no terminal, When the reader runs the pack tutorial fences, Then pack trust and pack trust --tools --yes exit 3 with E-TRUST-NEEDS-HUMAN"
bound = false
+++

## Start here
Add docs/tutorial/frob/pack.md, register it in menu, MANIFEST and tutorial_cmd.rs, embed a copy.

Standalone: tutorial topic follow-up to remote and mirror topics
