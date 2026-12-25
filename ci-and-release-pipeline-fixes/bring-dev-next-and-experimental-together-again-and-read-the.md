+++
id = "01MANH32P6G0R2B7233HK93WQN"
title = "Bring `dev-next` and `experimental` together again, and read the ledger against `dev-next`"
type = "chore"
category = "todo"
priority = "medium"
points = 3
parent = "01MAGAR54YDQTVZHSXT30KA66Z"
reporter = "lognd"
created = "2026-12-25T02:39:43Z"
updated = "2026-12-25T02:39:43Z"
idempotency_key = "throughput-2026-12-FN02"
labels = ["no-story"]
scope = [".github/workflows/**", "frob.toml", "design/model.grmb"]

[[acceptance]]
text = "The merge commit is pushed to `dev-next` and to `experimental`, and `git log origin/dev-next..origin/experimental` prints nothing"
bound = false

[[acceptance]]
text = "In ci.yml and release.yml the newer side wins: macOS in its own workflow, the Windows tests in three parts, sccache for the binaries"
bound = false

[[acceptance]]
text = "The CI of today has run on the merged commit (it starts with the push to `experimental`), and every red check has a repair ticket"
bound = false

[[acceptance]]
text = 'frob.toml says `[tickets] ref = "refs/heads/dev-next"`, and a ticket that landed only there counts as landed'
bound = false
+++

The branches split at `ca3e2f1d788` on 23 December. `dev-next` lacks 37 commits: release 0.533.12, the workflow for macOS, the Windows tests in three parts, sccache for the binaries. `experimental` lacks 116 commits, and no CI run has ever seen them. Merge `experimental` into `dev-next` once, with a merge commit. At least ten files conflict, among them ci.yml, release.yml, design/model.grmb, docs/contributing/release.md and two tests of the release workflows. Decision text with a snippet: docs/design/shared/throughput-2026-12/01-design.md (FL5).

Plan: docs/design/shared/throughput-2026-12/01-design.md (FL5) and 02-tickets.md, key FN02.
