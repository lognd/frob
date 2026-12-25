+++
id = "01MAPT9QCJ67RNQK5BFQT44EGV"
title = "One run on `release/X.Y` tests, builds and starts everything that will be published"
type = "story"
category = "todo"
priority = "medium"
points = 5
parent = "01M4065Y4N6DQG30TRSP2QNP8T"
reporter = "lognd"
created = "2026-12-25T14:39:52Z"
updated = "2026-12-25T14:40:54Z"
idempotency_key = "open-2026-12-F43"
labels = ["no-story", "design:open-points-2026-12"]
scope = [".github/workflows/**", "crates/gob-dev/src/wheel_smoke.rs", "crates/gob-dev/src/publish.rs", "crates/frob-release/**"]

[[links]]
kind = "blocked-by"
target = "01MANH36FEW42SNTQT7R82EFWD"

[[acceptance]]
text = "A wheel that does not start, a crate that lacks a file, or a file missing from the build matrix makes the run red while the number is still free"
bound = false

[[acceptance]]
text = "`release.json` names commit, run, files and sums; the run uploads it with the files"
bound = false

[[acceptance]]
text = "macOS is built from the same commit at the same time and holds up nothing"
bound = false

[[acceptance]]
text = "`[ci] build` names the workflow that tests and builds what will be published, `[ci] publish` the one that uploads it; `[ci] release` goes"
bound = false
+++

Cut off from F01 (~GJKTPRV), which brings the command. The run takes one commit, tests it, builds all archives, wheels and crates, starts each program once and writes `release.json` with the sum of every file.

Decided in FL14 (docs/design/shared/open-points-2026-12/04-frob.md#fl14). Order and neighbours: docs/design/shared/open-points-2026-12/05-tickets.md, key F43.

no-story: the story behind it is the decision page; this ticket builds one part of it.
