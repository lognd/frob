+++
id = "01MANH31YZHTRYBF47YNN879KK"
title = "Put the landing plan of December 2026 into the repository"
type = "chore"
category = "done"
outcome = "done"
priority = "medium"
points = 1
parent = "01M4GRTA9XBJCM2RY98HWZXYC7"
reporter = "lognd"
created = "2026-12-25T02:39:42Z"
updated = "2026-12-31T16:01:03Z"
idempotency_key = "throughput-2026-12-FN01"
labels = ["no-story"]
scope = ["docs/design/shared/throughput-2026-12/**", "docs/design/README.md", "docs/design/pages.toml"]

[[acceptance]]
text = "docs/design/shared/throughput-2026-12/ holds the pages 00 to 03 and tickets.json"
bound = true

[[acceptance]]
text = "docs/design/README.md links to it in one line that calls it a proposal, and docs/design/pages.toml lists its pages"
bound = true
+++

**Already landed** on dev-next as 54ba3194aca (adapted: the proposal says "ready to land"); it holds the plan as docs/design/shared/throughput-2026-12/, one line in docs/design/README.md and its entries in docs/design/pages.toml. It is a proposal and says so. It is meant to disappear: 02-tickets.md and tickets.json as soon as the tickets are in the ledger, the rest when the last ticket of this list is closed. By then its decisions stand in build-test-ci.md and evidence-classes.md.
