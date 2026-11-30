+++
id = "01M8M95D6FDNEEJ47NSWFA2508"
title = "frob refresh always fails E-SYNC-NO-BASE (refs/heads/ prefixed twice)"
type = "bug"
category = "done"
outcome = "done"
priority = "high"
points = 3
reporter = "lognd"
created = "2026-11-29T18:30:32Z"
updated = "2026-11-30T06:14:11Z"
labels = ["no-story"]

[[acceptance]]
text = "Given a full refs/heads/ base when frob refresh probes it then the prefix is stripped once and the probe succeeds"
bound = true
+++

crates/frob/src/refresh_cmd.rs:129,:159 pass full ref to probe(); strip prefix. (no parent story: found by the 2026-11 release audit; see audit reports.)
