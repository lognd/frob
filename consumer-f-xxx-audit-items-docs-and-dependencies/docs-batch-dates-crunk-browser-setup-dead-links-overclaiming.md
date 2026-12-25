+++
id = "01M7X35SWWSG5ZB79424FA4PC8"
title = "Docs batch: dates, crunk browser setup, dead links, overclaiming fragment"
type = "docs"
category = "todo"
priority = "medium"
points = 3
parent = "01M67VDQ8WGS0SYG4J4NFXNQJE"
reporter = "lognd"
created = "2026-11-20T18:23:22Z"
updated = "2026-12-25T14:42:30Z"
scope = ["docs/**", "changelog.d/**"]

[[acceptance]]
text = "The quickstart cycle command works today, and crunk.md names the browser install steps and `show` exit codes"
bound = false

[[acceptance]]
text = "The quickstart says what `frob doctor` lists today: node when a package.json stands at the root, vitest and jest when a package.json names them; the words 'it does not yet probe vitest or jest' go"
bound = false
+++

Same findings, written for `crunk show`, `diff`, `check` and `needs = pixels` instead of gallery and tiers.

Why this text is new: crunk gallery commands and tiers go; show, diff and check remain. Decided in CK15, CK16, FL23 (docs/design/shared/open-points-2026-12/01-crunk.md#ck15, #ck16; docs/design/shared/open-points-2026-12/04-frob.md#fl23). The old text stands in the history of this ticket.
