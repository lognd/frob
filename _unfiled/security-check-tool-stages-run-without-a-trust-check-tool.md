+++
id = "01M8M95B0EWH1C2EHWYJVDGC9S"
title = "Security: [[check.tool]] stages run without a trust check (tool_trust None)"
type = "bug"
category = "todo"
priority = "high"
points = 5
reporter = "lognd"
created = "2026-11-29T18:30:30Z"
updated = "2026-11-29T19:03:10Z"
labels = ["no-story"]
+++

crates/frob-check/src/options.rs:118 passes tool_trust None, so a hostile frob.toml runs arbitrary commands under frob check even with --trust-from. Wire a ToolTrust so unreviewed stages are Unresolved untrusted. (no parent story: found by the 2026-11 release audit; see audit reports.)
