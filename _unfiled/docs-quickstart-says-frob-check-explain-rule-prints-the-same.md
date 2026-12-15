+++
id = "01M9NZQ1T4G2BD8YWD3XHR0P4X"
title = "docs: quickstart says frob check --explain RULE prints the same page as frob explain, but it rejects COV001, LOG001 and DUP004 that frob explain COV001 accepts"
type = "bug"
category = "done"
outcome = "fixed"
priority = "low"
points = 2
reporter = "lognd"
created = "2026-12-12T20:39:35Z"
updated = "2026-12-15T15:36:33Z"
labels = ["docs-audit", "no-criteria"]
scope = ["docs/guides/quickstart.md"]

[[acceptance]]
text = "frob check --explain RULE and frob explain RULE accept the same set of ids, or quickstart states the difference"
bound = false

[[acceptance]]
text = "quickstart says which tool explains grimble and crunk rules (grimble explain LOG001, crunk explain) since frob explain LOG001 answers did you mean CFG001, COV001, DOC001"
bound = false
+++

frob check --explain COV001 -> E-USAGE no rule COV001 (remedy null); frob explain COV001 prints the page; frob check --explain DOC001 works; frob explain DUP004 and LOG001 -> E-USAGE with unrelated suggestions; grimble explain DUP004 works.
