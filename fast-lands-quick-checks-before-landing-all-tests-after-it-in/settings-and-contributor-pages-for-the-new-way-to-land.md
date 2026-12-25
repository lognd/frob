+++
id = "01MANH34XFAX6KYPRDC4KRT5SF"
title = "Settings and contributor pages for the new way to land"
type = "task"
category = "todo"
priority = "medium"
points = 2
parent = "01M4GRTA9XBJCM2RY98HWZXYC7"
reporter = "lognd"
created = "2026-12-25T02:39:45Z"
updated = "2026-12-25T02:39:45Z"
idempotency_key = "throughput-2026-12-FN03"
labels = ["no-story"]
scope = ["frob.toml", ".github/workflows/ci.yml", "docs/contributing/**", "docs/design/shared/build-test-ci.md", "docs/design/frob/evidence-classes.md"]

[[links]]
kind = "blocked-by"
target = "01MANH31YZHTRYBF47YNN879KK"

[[links]]
kind = "blocked-by"
target = "01MANH32P6G0R2B7233HK93WQN"

[[acceptance]]
text = "frob.toml sets `[worktree] target_slots = 3`, and the second build of a builder on the same slot starts warm"
bound = false

[[acceptance]]
text = "ci.yml: one group per branch, `cancel-in-progress: false`, `if: ${{ !cancelled() }}` on every check and test step, the test results are uploaded always"
bound = false

[[acceptance]]
text = "docs/contributing/agents.md and dev-loop.md say what a builder runs on the PC and what never (FL2), and that generated files stay out of a ticket (FL11)"
bound = false

[[acceptance]]
text = "build-test-ci.md and evidence-classes.md carry the changed decisions from the table at the end of 01-design.md, and no page says that landing or `frob check` runs tests"
bound = false
+++

No new code. Switches on what is built, stops the runs from hiding results, and says on the contributor pages who runs what. The two procedures outside the repository get the text of section 5 when the owner agrees. Decision text with a snippet: docs/design/shared/throughput-2026-12/01-design.md (FL2, FL5, FL11).

Plan: docs/design/shared/throughput-2026-12/01-design.md (FL2, FL5, FL11) and 02-tickets.md, key FN03.
