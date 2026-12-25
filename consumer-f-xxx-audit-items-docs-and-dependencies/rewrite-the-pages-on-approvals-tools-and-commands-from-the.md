+++
id = "01MAPT8RXYVH0P5JJECCSP8WNH"
title = "Rewrite the pages on approvals, tools and commands from the decisions"
type = "docs"
category = "todo"
priority = "high"
points = 5
parent = "01M4H0WWHV461NXWVCCNKAH3YP"
reporter = "lognd"
created = "2026-12-25T14:39:21Z"
updated = "2026-12-25T14:39:21Z"
idempotency_key = "open-2026-12-F36"
labels = ["no-story", "design:open-points-2026-12"]
scope = ["docs/design/shared/drift-lock-v2.md", "docs/design/shared/security.md", "docs/design/shared/adoption.md", "docs/design/shared/config-consolidation.md", "docs/design/shared/rules.md", "docs/design/shared/verb-cohesion.md", "docs/design/grimble/independent-approval.md"]

[[links]]
kind = "blocked-by"
target = "01MAPT8PBAGJBZ1NB17R2Z5V4R"

[[acceptance]]
text = "These pages name no key, flag, code or command that the decisions removed"
bound = false

[[acceptance]]
text = "Every line of the table of page 04 that belongs to these pages is done"
bound = false

[[acceptance]]
text = "`verb-cohesion.md` keeps the grammar and names the page that holds the list"
bound = false
+++

docs/design/shared: drift-lock-v2.md becomes a page about the two files of FL21; security.md 2.2, 2.4, 2.7 and 2.11; adoption.md; config-consolidation.md 4.8; baseline and exceptions in rules.md; the part on settings in architecture.md; the list of verbs in verb-cohesion.md becomes 08-commands.md, which also holds the list of settings, with the sections on crunk (8.1, 8.2, 8.4). And docs/design/grimble/independent-approval.md, with 5.2, 7 and 12.2 on crunk.

Decided in FL19 to FL25, FL31 (docs/design/shared/open-points-2026-12/04-frob.md#fl19 to #fl25, #fl31). Order and neighbours: docs/design/shared/open-points-2026-12/05-tickets.md, key F36.

no-story: the story behind it is the decision page; this ticket builds one part of it.
