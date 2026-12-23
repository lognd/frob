+++
id = "01M9NZQCEHDAYATFNZA3YQ4DRA"
title = "docs: README and quickstart describe frob init as three writes; it also installs post-checkout and post-merge hooks, an eol pin and the merge driver; frob doc remap, refresh and schema are in no guide"
type = "task"
category = "todo"
priority = "low"
points = 2
parent = "01M67VDQ8WGS0SYG4J4NFXNQJE"
reporter = "lognd"
created = "2026-12-12T20:39:46Z"
updated = "2026-12-23T03:47:15Z"
labels = ["docs-audit"]
scope = ["README.md", "docs/guides/quickstart.md", "docs/guides/less-common-verbs.md"]

[[acceptance]]
text = "README and quickstart init paragraphs mention the post-checkout and post-merge hooks and the eol pin, linking hooks.md"
bound = false

[[acceptance]]
text = "less-common-verbs.md lists frob doc remap, frob refresh and frob schema with when to use each"
bound = false
+++

frob init in a scratch repo printed about 50 added knobs and installed hooks and an eol pin; hooks.md documents the hooks but README and quickstart say only frob.toml, the merge-driver attributes line and the .frob/ ignore.
