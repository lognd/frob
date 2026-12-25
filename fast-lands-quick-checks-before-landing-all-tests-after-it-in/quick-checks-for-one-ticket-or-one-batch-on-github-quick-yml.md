+++
id = "01MANH35Q8T3JRXR62RM3C4TJB"
title = "Quick checks for one ticket or one batch on GitHub: quick.yml"
type = "task"
category = "todo"
priority = "medium"
points = 5
parent = "01M4GRTA9XBJCM2RY98HWZXYC7"
reporter = "lognd"
created = "2026-12-25T02:39:46Z"
updated = "2026-12-25T14:46:45Z"
idempotency_key = "throughput-2026-12-FN04"
labels = ["no-story", "creates:.github/workflows/quick.yml"]
scope = [".github/workflows/quick.yml", ".github/scripts/**", "crates/gob-dev/**"]

[[links]]
kind = "blocked-by"
target = "01MA66P51DS0M8GDRG18E4NFRH"

[[links]]
kind = "blocked-by"
target = "01MANH32P6G0R2B7233HK93WQN"

[[links]]
kind = "blocked-by"
target = "01MANH33E5DDQ4264A0PW11PWV"

[[links]]
kind = "blocked-by"
target = "01MANH3479YJ7RCJ620N4YHAN3"

[[acceptance]]
text = 'Given a branch try/<HANDLE>, when quick.yml runs with `--ref dev-next`, then the commit it pushed (the ticket plus the generated files) carries the mark "quick checks" with the address of its run, and the uploaded result names that commit'
bound = false

[[acceptance]]
text = "Given somebody pushes to the branch while it runs, when it ends, then every job has looked at the same commit and the mark stands on that one"
bound = false

[[acceptance]]
text = "`quick.yml` on `dev-next` itself is green before the first ticket has to pass it"
bound = false

[[acceptance]]
text = "Given `-f tests=frob-lease::it`, when it runs, then these tests run too"
bound = false

[[acceptance]]
text = "Given a ticket that edits quick.yml or one of its scripts, when its quick checks run, then the version of `dev-next` is used"
bound = false

[[acceptance]]
text = "Given a tree with seven old errors and one new one, when it runs, then it is red and prints exactly the new one, with file and line"
bound = false

[[acceptance]]
text = "Given a second push of the same ticket, when its run starts, then the older run of that ticket is cancelled and no other"
bound = false

[[acceptance]]
text = "No job that runs code of the ticket has a token that can write"
bound = false

[[acceptance]]
text = "The first 20 runs are measured in a comment: median and worst tenth from start to verdict, and how long they waited for a machine"
bound = false

[[acceptance]]
text = "Every commit of a try names its ticket, in the first line or as `Frob-Ticket:`; only a revert and `chore: generated files` need not"
bound = false

[[acceptance]]
text = "When the pinned checker cannot read a tree's settings, the run builds the checker from the tree and says so (FL31)"
bound = false
+++

One workflow for `try/<HANDLE>` and `batch/<name>`, with the jobs generate, text, lint, structure and verdict. Reuse `cargo dev ci --fast --since` (rustfmt, clippy, rustdoc on the touched crates) and `new_findings()` from .github/scripts/cone-compare.py. The four outside tools (zizmor, actionlint, cargo-deny, cargo-shear) belong to the job lint. GitHub starts a workflow by hand only when the file is on `main` too: it gets there with the next release, or as a commit of its own. Decision text with a snippet: docs/design/shared/throughput-2026-12/01-design.md (FL1, FL2, FL3, FL8).

Plan: docs/design/shared/throughput-2026-12/01-design.md (FL1, FL2, FL3, FL8) and 02-tickets.md, key FN04.

Why this text is new: A mark counts only with its run, and each commit names its ticket. Decided in FL15,FL31 (docs/design/shared/open-points-2026-12/04-frob.md#fl15, #fl31). The old text stands in the history of this ticket.
