+++
id = "01MB82NRD9JTQSYBK550SM3AYM"
title = "Refresh grimble and crunk tutorial defs after the rule-page banner strip"
type = "task"
category = "todo"
priority = "medium"
points = 2
reporter = "lognd"
created = "2027-01-01T07:33:20Z"
updated = "2027-01-01T08:38:21Z"
labels = ["standalone", "no-story"]
scope = ["docs/tutorial/grimble/**", "crates/grimble/embedded/docs/tutorial/grimble/**", "docs/tutorial/crunk/**", "crates/crunk/embedded/docs/tutorial/crunk/**"]

[[acceptance]]
text = "Given the rule-page hash ignores the generated banner, When grimble's and crunk's tutorial tests run, Then every page passes TUT060"
bound = false
+++

## Start here

The shared hash change in crates/gob-cli/src/tutorial_known.rs left product page defs stale. Set each page's defs to the digest TUT060 prints, in docs and the embedded copy.

Standalone: follow-up to banner-strip fix 01MB80N0VT1QHK51DV9AX0YJQZ
