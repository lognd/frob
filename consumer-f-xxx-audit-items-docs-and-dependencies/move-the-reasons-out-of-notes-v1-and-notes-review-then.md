+++
id = "01MANM4TY3BVTGP0YKYYD5R45T"
title = "Move the reasons out of notes/v1 and notes/review, then delete those pages"
type = "docs"
category = "todo"
priority = "medium"
points = 3
parent = "01M4H0WWHV461NXWVCCNKAH3YP"
reporter = "lognd"
created = "2026-12-25T03:33:06Z"
updated = "2026-12-25T03:33:06Z"
idempotency_key = "pages-2026-12-PN05"
labels = ["no-story"]
scope = ["docs/decisions/decisions.toml", "docs/design/frob/tickets.md", "docs/design/grimble/binding-identity.md", "docs/design/grimble/binding.md", "docs/design/grimble/grmb-model-substrate.md", "docs/design/shared/architecture.md", "docs/design/shared/build-test-ci.md", "docs/design/shared/charter.md", "docs/design/shared/cli-contract.md", "docs/design/shared/code-model.md", "docs/design/shared/documentation.md", "docs/design/shared/packs-and-plugins.md", "docs/design/shared/rules.md", "docs/design/shared/security.md", "docs/migration/selection.md", "docs/migration/v1-selection.toml", "notes/research/lint-requirements.md", "notes/review/audit-design.md", "notes/review/design-consistency.md", "notes/review/grimble-review.md", "notes/review/mirror-audit.md", "notes/review/plugin-security-audit.md", "notes/review/trust-ux-audit.md", "notes/v1/agent-usage.md", "notes/v1/cli-surface.md", "notes/v1/gap/B-backlog.md", "notes/v1/gates-and-rules.md", "notes/v1/graph-lang-dsl.md", "notes/v1/ops-and-integrations.md", "notes/v1/strata.md", "notes/v1/tickets.md"]

[[links]]
kind = "blocked-by"
target = "01MANM4QMKTSESMQNRHGB57GZF"

[[acceptance]]
text = "Every listed line has its reason in place or is gone"
bound = false

[[acceptance]]
text = "The listed pages are gone, no others, and the ticket names the last commit that had them"
bound = false

[[acceptance]]
text = "DOC002 and DOC006 report nothing new"
bound = false
+++

The owner agreed on 24 December 2026 (question 1). `pages.move_reason_first.PN05` lists for each page the lines that point at it. For each line: write the reason where the line stands, in a sentence or two, or drop the pointer when it carries none. Then delete the page. Decision text with a snippet: docs/design/shared/pages-2026-12/README.md (PG2).

Plan: docs/design/shared/pages-2026-12/README.md, key PN05. The file tickets.json beside it names the ticket behind each key.
No story: upkeep of this repository's own pages and checks.
