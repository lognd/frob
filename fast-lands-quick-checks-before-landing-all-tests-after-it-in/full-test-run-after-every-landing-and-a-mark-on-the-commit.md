+++
id = "01MANH36FEW42SNTQT7R82EFWD"
title = "Full test run after every landing, and a mark on the commit that passed"
type = "task"
category = "todo"
priority = "medium"
points = 5
parent = "01M4GRTA9XBJCM2RY98HWZXYC7"
reporter = "lognd"
created = "2026-12-25T02:39:46Z"
updated = "2026-12-25T14:47:23Z"
idempotency_key = "throughput-2026-12-FN07"
labels = ["no-story"]
scope = [".github/workflows/**", "crates/gob-dev/**"]

[[links]]
kind = "blocked-by"
target = "01MANH33E5DDQ4264A0PW11PWV"

[[links]]
kind = "blocked-by"
target = "01MANH34XFAX6KYPRDC4KRT5SF"

[[acceptance]]
text = "Given three landings during a run, when it ends, then exactly one run starts, on the newest commit"
bound = false

[[acceptance]]
text = "Given a red step, when the job goes on, then the later steps still run and the test results of both systems are uploaded"
bound = false

[[acceptance]]
text = 'Given all tests green on both systems, when the run ends, then the commit has the mark "all tests" with the address of its run, and the uploaded result names the commit. Given one red test, it has not'
bound = false

[[acceptance]]
text = "Given a tested commit on `main`, when it is pushed, then the tests do not run again"
bound = false

[[acceptance]]
text = "A landing that changes only documentation starts no full run"
bound = false

[[acceptance]]
text = "A ticket that touches a path of FL9 lands only after a green full run on its own branch"
bound = false

[[acceptance]]
text = "Each uploaded list says which part of how many it is, and how many tests were listed before the split"
bound = false

[[acceptance]]
text = "A run that a newer landing replaced says nothing: neither green nor red"
bound = false
+++

ci.yml runs on `dev-next` instead of `experimental`, and by hand for FL9: all tests on Linux and on Windows in three parts, plus what only the current source can tell. On green, a job writes the mark "all tests" on the commit. `frob land` moves the branch in `[land] tested_branch` (here `experimental`) to the newest marked commit, never with force (FL30), because GitHub refuses a run any push that carries a changed workflow file (ci.yml says so where it moves the tag `dev`). What reads runs of `experimental` today (dev channel, profile comparison, macOS workflow, the script that reads CI errors) reads `dev-next` or the slow lane. Decision text with a snippet: docs/design/shared/throughput-2026-12/01-design.md (FL5, FL9).

Plan: docs/design/shared/throughput-2026-12/01-design.md (FL5, FL9) and 02-tickets.md, key FN07.

Why this text is new: A mark counts only with its run, and a list says whether it is whole. Decided in FL15,FL28,FL30 (docs/design/shared/open-points-2026-12/04-frob.md#fl15, #fl28, #fl30). The old text stands in the history of this ticket.
