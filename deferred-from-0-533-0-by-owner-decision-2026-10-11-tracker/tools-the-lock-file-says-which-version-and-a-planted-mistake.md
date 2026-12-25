+++
id = "01MAPT9FBZMJEFT3B9TG9GAAN5"
title = "Tools: the lock file says which version, and a planted mistake shows that we understand the answer"
type = "story"
category = "todo"
priority = "medium"
points = 8
parent = "01M3ZX76WPYZQ4Q5WDQ72AWMZQ"
reporter = "lognd"
created = "2026-12-25T14:39:44Z"
updated = "2026-12-25T14:39:44Z"
idempotency_key = "open-2026-12-F07"
labels = ["no-story", "design:open-points-2026-12"]
scope = ["crates/gob-check/src/tools.rs", "crates/gob-check/src/tool_*.rs", "crates/gob-check/src/tools/**", "crates/frob-check/src/tool_trust.rs", "crates/gob-exec/**"]

[[links]]
kind = "blocked-by"
target = "01MAPT97G62Z9T07K1FMW164ED"

[[acceptance]]
text = "A program inside the work tree is never started, except the project's own scripts, which FL19 judges, and its generator in the job without rights"
bound = false

[[acceptance]]
text = "Not there, the wrong version or out of time: the check did not run. That is no finding, stands as `not_run=NAME` in the last line, and without it there is no mark. The planted mistake not found, or an answer nobody can read, is TOOL001, Unresolved, with the number of files nobody judged"
bound = false

[[acceptance]]
text = "A tool that the ticket adds comes from the ticket's lock file and needs a yes for `vet:NAME@VERSION`"
bound = false

[[acceptance]]
text = "`tools/NAME.toml` has the keys of FL20 and one source (`package`, `archive` with a sum for each target, `toolchain` or `command`); the version range goes; every shipped description has an `[example]`, and one with the name of a shipped tool does not load"
bound = false

[[acceptance]]
text = "Tools run before anything of the ticket is compiled, with a scrubbed environment (93GY5TG)"
bound = false

[[acceptance]]
text = "ruff, oxlint, clippy, sqlfluff, squawk, shellcheck and actionlint are tried on a real repository each"
bound = false

[[acceptance]]
text = "The project's own `args` stand in its row and run with the planted mistake too; two rows may start the same tool in two folders (`dir`)"
bound = false
+++

The package manager installs the tool into a folder outside the work tree, from the lock file of the base, frozen and without install scripts. Before the real files the tool must find the mistake planted in its description.

Words: example, finds, id_map.

Rules: TOOL001 VET001.

Decided in FL20 (docs/design/shared/open-points-2026-12/04-frob.md#fl20). Order and neighbours: docs/design/shared/open-points-2026-12/05-tickets.md, key F07.

no-story: the story behind it is the decision page; this ticket builds one part of it.
