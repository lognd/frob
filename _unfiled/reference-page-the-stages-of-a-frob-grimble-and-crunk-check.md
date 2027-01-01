+++
id = "01MB98ERZBBMB0BB1GHJSRH2M2"
title = "Reference page: the stages of a frob, grimble and crunk check run"
type = "docs"
category = "todo"
priority = "medium"
points = 1
reporter = "lognd"
created = "2027-01-01T18:33:37Z"
updated = "2027-01-01T18:33:37Z"
labels = ["no-story", "standalone"]
+++

## Start here
Read crates/gob-check/src/lib.rs (pipeline docs), crates/gob-check/src/pipeline.rs (run), crates/gob-product/src/check.rs.

## Acceptance
Given a reader of docs/reference
When they open docs/reference/check-pipeline.md
Then they see the walk, collect, rule, tool, exception, report and exit stages, each naming its crate and module, and the page is listed in docs/README.md.

Standalone: docs-only reference page; no product story applies
