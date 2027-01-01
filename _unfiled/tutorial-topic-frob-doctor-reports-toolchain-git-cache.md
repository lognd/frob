+++
id = "01MB8SH9YQFCWAS57HZHZXEK87"
title = "Tutorial topic: frob doctor reports toolchain, git, cache, config and ledger health"
type = "task"
category = "todo"
priority = "medium"
points = 2
reporter = "lognd"
created = "2027-01-01T14:12:51Z"
updated = "2027-01-01T14:12:51Z"
labels = ["no-story", "standalone"]
scope = ["docs/tutorial/frob/doctor.md", "crates/frob/embedded/docs/tutorial/frob/doctor.md", "docs/tutorial/frob/menu.md", "crates/frob/embedded/docs/tutorial/frob/menu.md", "docs/tutorial/MANIFEST.toml", "crates/frob/src/tutorial_cmd.rs", "docs/README.md", "changelog.d/**"]

[[acceptance]]
text = "Given a reader of frob tutorial, when they run frob tutorial doctor, then the page shows how to read the health report, what never fails it, and the extra flags"
bound = false
+++

## Start here
Copy the shape of docs/tutorial/frob/explain.md (commit f3ca87e97ec4); check each claim against the real binary.

Standalone: tutorial topic for an uncovered verb, no parent epic
