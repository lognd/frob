+++
id = "01M8M95E32C3X6FMTG5G2MX04T"
title = "Evidence store dir: path can write outside the repo"
type = "bug"
category = "done"
outcome = "done"
priority = "medium"
points = 3
reporter = "lognd"
created = "2026-11-29T18:30:33Z"
updated = "2026-11-30T06:25:50Z"
labels = ["no-story"]

[[acceptance]]
text = "Given an evidence store dir: path that leaves the repository when evidence is stored then it is refused and nothing is written"
bound = true
+++

crates/frob-evidence/src/store.rs write_dir/resolve accept .. ; reject at config load. (no parent story: found by the 2026-11 release audit; see audit reports.)
