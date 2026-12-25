+++
id = "01M9NZQCEHDAYATFNZA3YQ4DRA"
title = "README and quickstart list everything `frob init` writes"
type = "task"
category = "todo"
priority = "low"
points = 2
parent = "01M67VDQ8WGS0SYG4J4NFXNQJE"
reporter = "lognd"
created = "2026-12-12T20:39:46Z"
updated = "2026-12-25T14:42:24Z"
labels = ["docs-audit"]
scope = ["README.md", "docs/guides/quickstart.md", "docs/guides/less-common-verbs.md"]

[[acceptance]]
text = "Both init paragraphs match a run of `frob init` in an empty repository"
bound = false
+++

List the files and hooks init writes today, without a merge driver; use `refactor move` and `sync` for the old verbs.

Why this text is new: The merge driver goes, doc remap becomes refactor move, and init writes level 0 plus other files. Decided in FL17, FL23, FL25 (docs/design/shared/open-points-2026-12/04-frob.md#fl17, #fl23, #fl25). The old text stands in the history of this ticket.
