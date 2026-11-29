+++
id = "01M8M8PKGCGP6TVWC4FXXEMXWE"
title = "Report line and column come from the git-normalized text the offsets were computed on, not the raw CRLF working copy"
type = "bug"
category = "done"
outcome = "done"
priority = "medium"
points = 3
reporter = "lognd"
created = "2026-11-29T18:22:27Z"
updated = "2026-11-29T19:06:34Z"
labels = ["no-story"]
scope = ["crates/frob-check/**"]

[[acceptance]]
text = "Given a committed file under core.autocrlf=true whose working copy is CRLF, when frob check reports a finding, then its line and column equal those of the same file checked with LF endings, with and without a BOM."
bound = true
+++

frob check built its file:line:col resolver by reading the raw working copy while finding spans are offsets into git-normalized (LF) text, so on a CRLF checkout the line drifted by one line per ten and the column by one per line. Sibling reports, tool-finding locations and sibling exception spans had the same raw reads.
